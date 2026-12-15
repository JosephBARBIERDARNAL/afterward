//! The hero's dust (`dust` of `config/gameplay.yaml`), the one thing the
//! run's bonuses all work on. The hero's own blows and kills fill it
//! (`blows.rs`), a dash through an attack fills it more, and a wound knocks
//! some of it out as wisps that hang a moment to be taken back. Release
//! (its own key) lets every whole unit held go at once around the hero; the
//! techniques spend it too (`techniques.rs`, `player_melee.rs`). It is kept
//! from room to room, and a run starts empty.
//!
//! Every bit of it is seen as flecks (`flecks.rs`): the more the hero holds,
//! the more they shed; brimming, the flecks run thick and catch the light.

use super::flecks::{FLECK_Z, FleckLook, FleckMotion, fleck, scatter};
use super::{
    blows::{Blow, BlowSource, LandingResources, MeleeEnemiesQuery, land_the_blow},
    powers::{Ground, Power, living, strike},
    statuses::{Infliction, PowerKind, Powers},
    *,
};

/// What became of the dust, answered by `answer_the_dust`: the motes it is
/// seen with, and what the bonuses make of it.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) enum DustMoment {
    /// `amount` came in from `at`, and `overflow` more that there was no room
    /// for.
    Gained {
        amount: f32,
        overflow: f32,
        at: Vec2,
    },
    /// `amount` was spent at once, at `at`.
    Spent { amount: f32, at: Vec2 },
    /// There was not enough for what was asked.
    Refused { at: Vec2 },
    /// A wound knocked `amount` out of the hero at `at`.
    Lost { amount: f32, at: Vec2 },
}

/// The violets of the hero's dust, in turn; the `bright` one, now and then,
/// when `bright` of them should be.
fn dust_color(data: &GameData, seed: &mut u32, bright: f32) -> Color {
    let dust = &data.gameplay.dust;
    if scatter(seed) < bright {
        return Color::from(dust.bright);
    }
    let colors = &dust.colors;
    let pick = usize::try_from((scatter(seed) * colors.len() as f32) as i64).unwrap_or(0);
    colors
        .get(pick.min(colors.len().saturating_sub(1)))
        .map_or(Color::WHITE, |color| Color::from(*color))
}

/// A fleck's look: one to three pixels long, the dust's violets (`bright`
/// of them the bright one), living about `life_s`.
fn look(data: &GameData, seed: &mut u32, bright: f32, life_s: f32) -> FleckLook {
    FleckLook {
        length: 1.0 + 2.0 * scatter(seed),
        height: 1.0,
        color: dust_color(data, seed, bright),
        alpha: 0.85 + 0.15 * scatter(seed),
        life_s: life_s * (0.7 + 0.6 * scatter(seed)),
    }
}

/// Throws `count` flecks out of `at` every way, squashed toward the level
/// by `flat` (1 a circle, 0 a line), the fastest at `speed` (world units a
/// second): a drag of `drag` a second carries one about `speed / drag`.
fn burst(
    commands: &mut Commands,
    data: &GameData,
    seed: &mut u32,
    at: Vec2,
    count: usize,
    (speed, drag, flat): (f32, f32, f32),
    (life_s, bright): (f32, f32),
) {
    for _ in 0..count {
        let way = Vec2::from_angle(scatter(seed) * std::f32::consts::TAU) * Vec2::new(1.0, flat);
        let pace = speed * (0.15 + 0.85 * scatter(seed));
        let from = at + way * 0.15 * H_WORLD_UNITS;
        fleck(
            commands,
            from.extend(FLECK_Z),
            look(data, seed, bright, life_s),
            FleckMotion::Drift {
                velocity: way * pace,
                drag,
                wind: Vec2::ZERO,
            },
        );
    }
}

/// Pays `amount` into the dust, as far as there is room for it.
pub(crate) fn gain(
    commands: &mut Commands,
    data: &GameData,
    session: &mut RunSession,
    amount: f32,
    at: Vec2,
) {
    if amount <= 0.0 {
        return;
    }
    let room = (session.dust_capacity(data) - session.dust).max(0.0);
    let taken = amount.min(room);
    session.dust += taken;
    commands.write_message(DustMoment::Gained {
        amount: taken,
        overflow: amount - taken,
        at,
    });
}

/// Spends `amount` of the dust, if there is that much: otherwise nothing is
/// spent, and the hero is seen refused.
pub(crate) fn spend(
    commands: &mut Commands,
    session: &mut RunSession,
    amount: f32,
    at: Vec2,
) -> bool {
    if session.dust + 0.01 < amount {
        commands.write_message(DustMoment::Refused { at });
        return false;
    }
    session.dust = (session.dust - amount).max(0.0);
    commands.write_message(DustMoment::Spent { amount, at });
    true
}

/// What a technique costs, `base` in `dust.costs`: less with Smoulder.
pub(crate) fn cost(session: &RunSession, data: &GameData, base: f32) -> f32 {
    base * session.bonus_multiplier(data, "smoulder", "cost_multiplier")
}

/// What a dash through an attack pays, once a dash, and what Second Wind
/// adds to it.
pub(super) fn dodged(
    commands: &mut Commands,
    data: &GameData,
    session: &mut RunSession,
    player: &mut PlayerBody,
    at: Vec2,
) {
    if player.dodge_paid {
        return;
    }
    player.dodge_paid = true;
    let paid = data.gameplay.dust.gain.dodge
        * session.bonus_multiplier(data, "second_wind", "dodge_dust_multiplier");
    gain(commands, data, session, paid, at);
    if session.bonus_effect(data, "second_wind", "dash_back") > 0.0 {
        player.dash_cooldown_s = 0.0;
        player.air_dashes_used = 0;
    }
}

/// What a wound knocks out of the dust: a share of it, thrown out as wisps
/// round `at`. Grounded strikes back at `attacker` for it.
pub(super) fn knock_out(
    commands: &mut Commands,
    data: &GameData,
    session: &mut RunSession,
    at: Vec2,
    attacker: Option<Entity>,
) {
    let dust = &data.gameplay.dust;
    let lost = session.dust
        * dust.lost_share
        * session.bonus_multiplier(data, "tight_seal", "lost_multiplier");
    if lost < 0.5 {
        return;
    }
    session.dust -= lost;
    let wisps = dust.wisps.most.max(1);
    let count = (lost / 4.0).ceil().clamp(1.0, f32::from(wisps));
    let life_s =
        dust.wisps.life_s * session.bonus_multiplier(data, "tight_seal", "wisp_life_multiplier");
    let count_whole = u8::try_from(count as i64).unwrap_or(1);
    for k in 0..count_whole {
        // Thrown out to both sides and a little up, so they hang where a
        // step or a jump can reach them.
        let angle = std::f32::consts::PI * (0.1 + 0.8 * (f32::from(k) + 0.5) / count);
        let velocity =
            Vec2::from_angle(angle) * Vec2::new(1.0, 0.45) * dust.wisps.scatter_h_s * H_WORLD_UNITS;
        // A swarm of flecks (`take_back_the_wisps`), lit faintly.
        commands.spawn((
            Transform::from_translation(at.extend(FLECK_Z)),
            Visibility::default(),
            Glowing {
                color: Color::from(dust.bright),
                radius_h: dust.wisps.size_h,
                brightness: 0.45,
            },
            Wisp {
                amount: lost / count,
                velocity,
                left_s: life_s,
                life_s,
                owed: 0.0,
            },
            RoomEntity,
        ));
    }
    commands.write_message(DustMoment::Lost { amount: lost, at });
    if session.has_bonus("grounded") {
        commands.write_message(Power::Bolt {
            target: attacker,
            near: at,
            reach_h: data.gameplay.statuses.shock.reach_h,
            damage: session.bonus_effect(data, "grounded", "bolt_damage"),
        });
    }
}

/// Dust a wound knocked out, hanging where it slowed until it is taken back
/// or fades.
#[derive(Component)]
pub(crate) struct Wisp {
    amount: f32,
    velocity: Vec2,
    left_s: f32,
    life_s: f32,
    /// Flecks owed to its swarm.
    owed: f32,
}

/// The wisps drift to a hang and fade, each a swarm of flecks thinning as
/// it goes; the hero takes one back by touching it.
pub(in crate::game) fn take_back_the_wisps(
    mut commands: Commands,
    time: Res<Time>,
    data: Res<GameData>,
    mut session: ResMut<RunSession>,
    players: Query<&Transform, (With<PlayerBody>, Without<Wisp>)>,
    mut wisps: Query<(Entity, &mut Wisp, &mut Transform)>,
    mut seed: Local<u32>,
) {
    let dt = time.delta_secs().min(0.05);
    let hero = players
        .single()
        .ok()
        .map(|transform| transform.translation.truncate());
    let config = &data.gameplay.dust.wisps;
    let reach = config.reach_h * H_WORLD_UNITS;
    for (entity, mut wisp, mut transform) in &mut wisps {
        wisp.left_s -= dt;
        if wisp.left_s <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        // Thrown out, slowing hard, then bobbing where it came to hang.
        let velocity = wisp.velocity;
        wisp.velocity = velocity * (1.0 - 4.0 * dt).max(0.0);
        let phase = wisp.left_s * 5.0 + entity.index_u32() as f32;
        transform.translation +=
            (velocity + Vec2::Y * phase.sin() * 0.15 * H_WORLD_UNITS).extend(0.0) * dt;
        // A swarm of flecks, milling about where it hangs, thinning as it
        // fades.
        let shown = (wisp.left_s / wisp.life_s * 3.0).min(1.0);
        wisp.owed += dt * config.flecks_per_s * shown;
        let middle = transform.translation.truncate();
        while wisp.owed >= 1.0 {
            wisp.owed -= 1.0;
            let at = middle
                + Vec2::from_angle(scatter(&mut seed) * std::f32::consts::TAU)
                    * scatter(&mut seed).sqrt()
                    * config.size_h
                    / 2.0
                    * H_WORLD_UNITS;
            fleck(
                &mut commands,
                at.extend(FLECK_Z),
                look(&data, &mut seed, 0.25, 0.35),
                FleckMotion::Drift {
                    velocity: (middle - at).perp() * 2.5,
                    drag: 2.0,
                    wind: Vec2::ZERO,
                },
            );
        }
        if let Some(hero) = hero
            && wisp.life_s - wisp.left_s >= config.grace_s
            && transform.translation.truncate().distance(hero) <= reach
        {
            let at = transform.translation.truncate();
            gain(&mut commands, &data, &mut session, wisp.amount, at);
            commands.entity(entity).despawn();
        }
    }
}

/// What `answer_the_dust` reads.
#[derive(SystemParam)]
pub(in crate::game) struct AnswerResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    session: Res<'w, RunSession>,
    sounds: ResMut<'w, SoundQueue>,
}

/// Shows what became of the dust, and does what the bonuses make of it:
/// Discharge's arcs as it is spent, Pyre's and Storm's as it overflows.
pub(in crate::game) fn answer_the_dust(
    mut commands: Commands,
    resources: AnswerResources,
    mut moments: MessageReader<DustMoment>,
    mut players: Query<(&mut PlayerBody, &Transform), Without<EnemyBody>>,
    mut enemies: Query<&mut EnemyBody>,
    (mut heard_s, mut seed): (Local<f32>, Local<u32>),
) {
    let AnswerResources {
        time,
        data,
        session,
        mut sounds,
    } = resources;
    *heard_s = (*heard_s - time.delta_secs()).max(0.0);
    let Ok((mut player, transform)) = players.single_mut() else {
        moments.clear();
        return;
    };
    player.storm_s = (player.storm_s - time.delta_secs()).max(0.0);
    let hero = transform.translation.truncate();
    let effect = |id: &str, key: &str| session.bonus_effect(&data, id, key);
    let fighting = !session.fight_won(&data);
    for moment in moments.read() {
        match *moment {
            DustMoment::Gained {
                amount,
                overflow,
                at,
            } => {
                // Drawn in to the hero from where it came from: a stream of
                // flecks, heard as a short draw of breath.
                if amount > 0.0 {
                    let flecks =
                        usize::try_from((amount * 4.0).ceil().clamp(8.0, 24.0) as i64).unwrap_or(8);
                    for _ in 0..flecks {
                        let from = at
                            + Vec2::from_angle(scatter(&mut seed) * std::f32::consts::TAU)
                                * scatter(&mut seed)
                                * 0.4
                                * H_WORLD_UNITS;
                        let to = hero
                            + Vec2::new(
                                (scatter(&mut seed) - 0.5) * 0.3,
                                (scatter(&mut seed) - 0.5) * 0.6,
                            ) * H_WORLD_UNITS;
                        fleck(
                            &mut commands,
                            from.extend(FLECK_Z),
                            look(&data, &mut seed, 0.35, 0.32),
                            FleckMotion::Gather { from, to },
                        );
                    }
                    if *heard_s <= 0.0 {
                        *heard_s = data.gameplay.dust.sound.gained_every_s;
                        sounds.push(SoundCue::DustGained);
                    }
                }
                if overflow <= 0.0 || !fighting {
                    continue;
                }
                if session.has_bonus("pyre") {
                    let book = Powers::of(&session, &data);
                    let (stoke, most) =
                        (effect("pyre", "stoke_dps"), effect("pyre", "stoke_max_dps"));
                    for mut enemy in &mut enemies {
                        if enemy.health > 0.0 && enemy.statuses.burning() {
                            enemy.statuses.stoke(stoke, most, &book);
                        }
                    }
                }
                if session.has_bonus("storm") && player.storm_s <= 0.0 {
                    player.storm_s = effect("storm", "storm_interval_s");
                    commands.write_message(Power::Bolt {
                        target: None,
                        near: hero,
                        reach_h: effect("storm", "storm_reach_h"),
                        damage: effect("storm", "bolt_damage"),
                    });
                }
            }
            DustMoment::Spent { amount, at } => {
                // Thrown out of the hero (a Release throws its own wave
                // besides).
                let flecks =
                    usize::try_from((amount / 2.0).ceil().clamp(6.0, 24.0) as i64).unwrap_or(6);
                burst(
                    &mut commands,
                    &data,
                    &mut seed,
                    at,
                    flecks,
                    (2.5 * H_WORLD_UNITS, 4.0, 0.7),
                    (0.45, 0.1),
                );
                if session.has_bonus("discharge") && fighting {
                    let step = effect("discharge", "discharge_step").max(1.0);
                    let arcs = u32::try_from((amount / step + 0.001).floor() as i64).unwrap_or(0);
                    for _ in 0..arcs.min(8) {
                        commands.write_message(Power::Arc {
                            from: at,
                            damage: effect("discharge", "arc_damage"),
                            jumps: u8::try_from(effect("discharge", "arc_jumps") as i64)
                                .unwrap_or(0),
                            hit: Vec::new(),
                        });
                    }
                }
            }
            DustMoment::Refused { at } => {
                // A few flecks out of the chest that fall away, nothing more.
                for _ in 0..6 {
                    let from = at + Vec2::Y * 0.15 * H_WORLD_UNITS;
                    fleck(
                        &mut commands,
                        from.extend(FLECK_Z),
                        look(&data, &mut seed, 0.0, 0.4),
                        FleckMotion::Drift {
                            velocity: Vec2::new(
                                (scatter(&mut seed) - 0.5) * 1.2,
                                0.4 + 0.4 * scatter(&mut seed),
                            ) * H_WORLD_UNITS,
                            drag: 2.0,
                            wind: Vec2::NEG_Y * 2.0 * H_WORLD_UNITS,
                        },
                    );
                }
                sounds.push(SoundCue::DustRefused);
            }
            DustMoment::Lost { amount, at } => {
                // Torn out of the hero in a burst of flecks.
                let flecks =
                    usize::try_from((amount / 1.5).ceil().clamp(12.0, 40.0) as i64).unwrap_or(12);
                burst(
                    &mut commands,
                    &data,
                    &mut seed,
                    at,
                    flecks,
                    (4.0 * H_WORLD_UNITS, 4.0, 0.8),
                    (0.5, 0.1),
                );
            }
        }
    }
}

/// The faint light a brimming hero wears.
#[derive(Component)]
pub(crate) struct BrimGlow;

/// How many flecks the hero owes the air, and the spread they are drawn
/// from.
#[derive(Resource, Default)]
pub(in crate::game) struct Shedding {
    seed: u32,
    owed: f32,
    /// The whole units held last frame: one more is heard filling.
    units: u8,
}

/// The way a fleck shed `offset` off the hero's middle leaves: blown off
/// them by the air their `velocity` makes (back off a run, down off a rise,
/// up off a fall; back from where they face while they hardly move), or,
/// `still` (0..1), out of the body every way, a little up and never down
/// into the floor.
fn shed_way(offset: Vec2, velocity: Vec2, facing: f32, still: f32) -> Vec2 {
    let blown = (-velocity.normalize_or(Vec2::X * facing) + Vec2::Y * 0.25).normalize();
    // The body is tall and narrow: its edge is as far out sideways at a
    // fifth of H as up or down at half of it.
    let mut out = Vec2::new(offset.x / 0.2, offset.y / 0.5).normalize_or(Vec2::Y);
    // What leaves the legs spreads along the floor rather than into it.
    out.y = out.y.max(-0.15);
    let out = (out + Vec2::Y * 0.35).normalize();
    blown.lerp(out, still).normalize_or(out)
}

/// What `shed_the_dust` reads.
#[derive(SystemParam)]
pub(in crate::game) struct ShedResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    session: Res<'w, RunSession>,
    sounds: ResMut<'w, SoundQueue>,
    shedding: ResMut<'w, Shedding>,
}

/// The hero sheds flecks of dust the more they hold, blown back off the
/// body as the bare-faced hero's are; brimming, they run thick, some of them
/// bright, and a faint light is worn, the moment they brim heard and seen.
pub(in crate::game) fn shed_the_dust(
    mut commands: Commands,
    resources: ShedResources,
    players: Query<(Entity, &PlayerBody, &Transform)>,
    worn: Query<Entity, With<BrimGlow>>,
) {
    let ShedResources {
        time,
        data,
        session,
        mut sounds,
        mut shedding,
    } = resources;
    let Ok((entity, player, transform)) = players.single() else {
        return;
    };
    let shed = &data.gameplay.dust.shed;
    let capacity = session.dust_capacity(&data).max(1.0);
    let held = if player.dying_s.is_some() {
        0.0
    } else {
        (session.dust / capacity).clamp(0.0, 1.0)
    };
    let brimming = held > 0.0 && session.brimming(&data);
    let middle = transform.translation.truncate();
    let mut seed = shedding.seed;
    let seed = &mut seed;
    match (brimming, worn.is_empty()) {
        (true, true) => {
            commands.entity(entity).with_child((
                Transform::from_xyz(0.0, 0.0, -0.05),
                Visibility::default(),
                Glowing {
                    color: Color::from(data.gameplay.dust.bright),
                    radius_h: shed.glow_radius_h,
                    brightness: shed.glow_brightness,
                },
                BrimGlow,
            ));
            // Brimming: the dust is drawn in round the hero, and is heard.
            for _ in 0..40 {
                let to = middle
                    + Vec2::new((scatter(seed) - 0.5) * 0.3, (scatter(seed) - 0.5) * 0.8)
                        * H_WORLD_UNITS;
                let from = to
                    + Vec2::from_angle(scatter(seed) * std::f32::consts::TAU)
                        * (0.8 + 0.5 * scatter(seed))
                        * H_WORLD_UNITS;
                fleck(
                    &mut commands,
                    from.extend(FLECK_Z),
                    look(&data, seed, 0.4, 0.35),
                    FleckMotion::Gather { from, to },
                );
            }
        }
        (false, false) => {
            for worn in &worn {
                commands.entity(worn).despawn();
            }
        }
        _ => {}
    }
    // A unit filling is heard.
    let units = session.whole_units(&data);
    if units > shedding.units {
        sounds.push(SoundCue::DustUnitFilled);
    }
    shedding.units = units;
    let rate = shed.flecks_per_s * held * if brimming { 1.6 } else { 1.0 };
    let mut owed = shedding.owed + time.delta_secs() * rate;
    let [shortest, longest] = shed.life_s;
    let still = if player.strike.is_some() {
        1.0
    } else {
        (1.0 - player.velocity.length() / (shed.still_below_h_s * H_WORLD_UNITS)).clamp(0.0, 1.0)
    };
    let [near, far] = shed.reach;
    let reach = near + (far - near) * held;
    while owed >= 1.0 {
        owed -= 1.0;
        // Off anywhere on the body, as the bare-faced hero's are.
        let offset =
            Vec2::new((scatter(seed) - 0.5) * 0.4, (scatter(seed) - 0.55) * 0.95) * H_WORLD_UNITS;
        let way = shed_way(offset, player.velocity, player.facing, still);
        let life_s = shortest + (longest - shortest) * scatter(seed);
        let mut fleck_look = look(&data, seed, if brimming { 0.3 } else { 0.0 }, life_s);
        fleck_look.alpha *= 0.9;
        fleck(
            &mut commands,
            (middle + offset).extend(transform.translation.z - 0.05),
            fleck_look,
            FleckMotion::Drift {
                velocity: way
                    * (0.4 + 0.8 * scatter(seed))
                    * reach
                    * shed.drift_h_s
                    * H_WORLD_UNITS,
                drag: 0.6,
                wind: (way * 0.6 * (1.0 - 0.5 * still) + Vec2::Y * 0.15) * reach * H_WORLD_UNITS,
            },
        );
    }
    shedding.owed = owed;
    shedding.seed = *seed;
}

#[derive(SystemParam)]
pub(in crate::game) struct ReleaseResources<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    controls: Res<'w, ControlBindings>,
    data: Res<'w, GameData>,
    session: ResMut<'w, RunSession>,
    random: ResMut<'w, RandomState>,
    sheets: Res<'w, SpriteSheets>,
    sounds: ResMut<'w, SoundQueue>,
}

/// Release: Attack held `release.hold_s` lets everything the hero holds go
/// at once, a wave reaching the further and landing the harder the more
/// went; and with it what the bonuses on spending make of it.
pub(in crate::game) fn release_the_dust(
    mut commands: Commands,
    resources: ReleaseResources,
    mut players: Query<(&mut PlayerBody, &Transform), Without<EnemyBody>>,
    mut enemies: MeleeEnemiesQuery,
) {
    let ReleaseResources {
        keys,
        controls,
        data,
        mut session,
        mut random,
        sheets,
        mut sounds,
    } = resources;
    let Ok((mut player, transform)) = players.single_mut() else {
        return;
    };
    let release = &data.gameplay.dust.release;
    if !controls.just_pressed(GameAction::Release, &keys) {
        return;
    }
    let free = player.dying_s.is_none()
        && !player.held_still
        && player.climbing.is_none()
        && player.ledge_climb.is_none()
        && player.pounce.is_none()
        && player.dash_s.is_none()
        && !player.slamming;
    if !free {
        return;
    }
    let middle = transform.translation.truncate();
    // Every whole unit goes; what fills the next stays.
    let units = session.whole_units(&data);
    if units == 0 {
        commands.write_message(DustMoment::Refused { at: middle });
        return;
    }
    let spent = f32::from(units) * data.gameplay.dust.unit;
    let brimming = session.brimming(&data);
    session.dust = (session.dust - spent).max(0.0);
    commands.write_message(DustMoment::Spent {
        amount: spent,
        at: middle,
    });

    // The wave: the further and the harder the more units went.
    let at_units = |by: &[f32]| {
        by.get(usize::from(units) - 1)
            .or(by.last())
            .copied()
            .unwrap_or_default()
    };
    let radius_h = at_units(&release.radius_h);
    let radius = radius_h * H_WORLD_UNITS;
    let damage = at_units(&release.damage);
    // How far up the units it went, 0 for one, 1 for three: what the
    // wave's look grows with.
    let past = (f32::from(units) - 1.0) / 2.0;
    // What the bonuses on spending ask for, read before the wave lands on
    // the run it pays into.
    let effect = |id: &str, key: &str| session.bonus_effect(&data, id, key);
    let (stun_s, bolt_damage) = (
        effect("capacitor", "stun_s"),
        effect("capacitor", "bolt_damage"),
    );
    let flashover = effect("flashover", "flashover_multiplier");
    let (fuse_s, fuse_dps) = (
        effect("slow_fuse", "fire_s"),
        effect("slow_fuse", "burn_dps"),
    );
    let heal_per_unit = effect("breath", "heal_per_unit");
    let capacitor = brimming && session.has_bonus("capacitor");
    let flinch_s = if capacitor {
        release.flinch_s.max(stun_s)
    } else {
        release.flinch_s
    };

    player.strike = None;
    player.attack_buffer_s = 0.0;
    player.combo_step = 0;
    player.combo_window_s = 0.0;
    player.start_action(
        PlayerAction::Release,
        data.player_animations.clips.release.duration_s(),
    );

    // Seen: the dust thrown out of the hero every way to the wave's reach in
    // long, heavy flecks, more of it and brighter the more units went; a
    // bright core bursting close in; a column of it thrown up off the body;
    // a sheet of it skimming the floor to either side; the room lit by it
    // and the camera thrown. Heard as a whoosh over a low blow, and a heavier
    // blow on top when it went brimming.
    let feet = middle - Vec2::Y * 0.5 * H_WORLD_UNITS;
    let mut seed = u32::try_from((middle.x.abs() * 7.0 + middle.y.abs() * 3.0) as i64).unwrap_or(0);
    let drag = 4.5;
    let many = |least: f32, more: f32| usize::try_from((least + more * past) as i64).unwrap_or(0);
    // The wave, out to the reach and a little past it.
    for _ in 0..many(360.0, 300.0) {
        let way =
            Vec2::from_angle(scatter(&mut seed) * std::f32::consts::TAU) * Vec2::new(1.0, 0.75);
        let pace = radius * drag * 1.25 * (0.2 + 0.8 * scatter(&mut seed));
        let mut wave_look = look(&data, &mut seed, 0.25 + 0.25 * past, 0.9);
        wave_look.length = 2.0 + 3.0 * scatter(&mut seed);
        wave_look.height = if scatter(&mut seed) < 0.4 { 2.0 } else { 1.0 };
        fleck(
            &mut commands,
            (middle + way * 0.2 * H_WORLD_UNITS).extend(FLECK_Z),
            wave_look,
            FleckMotion::Drift {
                velocity: way * pace,
                drag,
                wind: Vec2::ZERO,
            },
        );
    }
    // The bright core, close in and quick.
    burst(
        &mut commands,
        &data,
        &mut seed,
        middle,
        many(90.0, 60.0),
        (radius * 2.2, 6.0, 0.9),
        (0.45, 0.6),
    );
    // A column thrown up off the body, falling back slowly.
    for _ in 0..many(70.0, 70.0) {
        let from = middle + Vec2::new((scatter(&mut seed) - 0.5) * 0.5, -0.4) * H_WORLD_UNITS;
        let mut column_look = look(&data, &mut seed, 0.3, 1.1);
        column_look.length = 1.0 + 2.0 * scatter(&mut seed);
        fleck(
            &mut commands,
            from.extend(FLECK_Z),
            column_look,
            FleckMotion::Drift {
                velocity: Vec2::new(
                    (scatter(&mut seed) - 0.5) * 1.5,
                    3.0 + 4.0 * scatter(&mut seed) * (1.0 + past),
                ) * H_WORLD_UNITS,
                drag: 2.2,
                wind: Vec2::NEG_Y * 1.5 * H_WORLD_UNITS,
            },
        );
    }
    // The sheet skimming the floor.
    for side in [-1.0, 1.0] {
        for _ in 0..many(50.0, 50.0) {
            let from = feet + Vec2::Y * scatter(&mut seed) * 0.35 * H_WORLD_UNITS;
            let mut floor_look = look(&data, &mut seed, 0.2, 0.7);
            floor_look.length = 3.0 + 3.0 * scatter(&mut seed);
            floor_look.height = if scatter(&mut seed) < 0.5 { 2.0 } else { 1.0 };
            fleck(
                &mut commands,
                from.extend(FLECK_Z),
                floor_look,
                FleckMotion::Drift {
                    velocity: Vec2::new(
                        side * radius * drag * (0.7 + 0.6 * scatter(&mut seed)),
                        0.3 * H_WORLD_UNITS * scatter(&mut seed),
                    ),
                    drag,
                    wind: Vec2::ZERO,
                },
            );
        }
    }
    let lights = &data.gameplay.lighting.lights;
    let bright = Color::from(data.gameplay.dust.bright);
    lighting::flare(&mut commands, middle, &lights.power, Some(bright));
    if units > 1 {
        lighting::flare(&mut commands, middle, &lights.critical, Some(bright));
    }
    let impact = &data.gameplay.player.melee.impact;
    commands.spawn(impact::Impact {
        freeze_s: 0.05 + 0.04 * past,
        shake_h: impact.heavy_shake_h * (1.3 + 0.7 * past),
        along: Vec2::ZERO,
        hold_s: 0.0,
    });
    sounds.push(SoundCue::DustRelease);
    sounds.push(SoundCue::DustReleaseBoom);
    if brimming {
        sounds.push(SoundCue::DustReleaseFull);
    }

    // What the bonuses on spending make of it, before the wave lands.
    let reached = living(&enemies)
        .into_iter()
        .filter(|(_, at, _)| at.distance(middle) <= radius)
        .collect::<Vec<_>>();
    if capacitor && bolt_damage > 0.0 {
        for (entity, at, _) in &reached {
            commands.write_message(Power::Bolt {
                target: Some(*entity),
                near: *at,
                reach_h: radius_h,
                damage: bolt_damage,
            });
        }
    }
    if capacitor {
        for (_, at, body) in &reached {
            play_effect_over(
                &mut commands,
                &sheets,
                "vfx_stunned",
                Vec3::new(at.x, body.max.y + 0.2 * H_WORLD_UNITS, 8.0),
                0.28,
                flinch_s,
                false,
            );
        }
    }
    if brimming && session.has_bonus("flashover") {
        let burning = enemies
            .iter()
            .filter(|(_, enemy, ..)| enemy.health > 0.0 && enemy.statuses.burning())
            .map(|(entity, enemy, enemy_transform, ..)| {
                let left = enemy.statuses.burn_dps * enemy.statuses.burn_s;
                (entity, enemy.hurtbox(enemy_transform), left * flashover)
            })
            .collect::<Vec<_>>();
        for (entity, body, damage) in burning {
            if let Ok((_, mut enemy, ..)) = enemies.get_mut(entity) {
                enemy.statuses.burn_s = 0.0;
                enemy.statuses.burn_dps = 0.0;
            }
            play_effect(
                &mut commands,
                &sheets,
                PowerKind::Fire.burst(),
                Vec3::new(body.center().x, body.min.y + 0.75 * H_WORLD_UNITS, 7.0),
                data.gameplay.statuses.burn.burst_h,
                false,
            );
            sounds.push(SoundCue::FireBurst);
            strike(
                LandingResources {
                    commands: &mut commands,
                    data: &data,
                    session: &mut session,
                    random: &mut random,
                    sheets: &sheets,
                    sounds: &mut sounds,
                },
                &mut player,
                (entity, body),
                damage,
                (BlowSource::Power(PowerKind::Fire), Infliction::default()),
                &mut enemies,
            );
        }
    }
    if session.has_bonus("slow_fuse") && player.grounded {
        let fuse_s = fuse_s * f32::from(units);
        let spacing = data.gameplay.statuses.fire_trail.spacing_h * H_WORLD_UNITS;
        let feet = middle - Vec2::Y * 0.5 * H_WORLD_UNITS;
        let patches = (radius / spacing).floor().max(1.0) as i32;
        for side in [-1.0, 1.0] {
            for n in 0..patches {
                let at = feet + Vec2::X * side * (n as f32 + 0.5) * spacing;
                Ground::fire(&mut commands, &data, &sheets, (at, side), fuse_dps, fuse_s);
            }
        }
        sounds.push(SoundCue::FireTrailLit);
    }
    if session.has_bonus("breath") {
        let healed = heal_per_unit * f32::from(units);
        let before = session.health;
        session.health = (session.health + healed).min(session.max_health);
        if session.health > before {
            spawn_damage_number(
                &mut commands,
                &data.gameplay.effects.tells,
                transform.translation,
                Number::Healed(session.health - before),
            );
        }
    }

    land_the_blow(
        LandingResources {
            commands: &mut commands,
            data: &data,
            session: &mut session,
            random: &mut random,
            sheets: &sheets,
            sounds: &mut sounds,
        },
        &mut player,
        Blow {
            area: Rect::from_center_size(middle, Vec2::splat(radius * 2.0)),
            from_x: middle.x,
            source: BlowSource::Release,
            damage,
            flinch_s,
            target: None,
            inflicts: Infliction::default(),
            boost: 1.0,
        },
        &mut enemies,
    );
}
