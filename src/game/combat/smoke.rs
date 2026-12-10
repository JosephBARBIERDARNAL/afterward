//! The hero's smoke (`smoke` of `config/gameplay.yaml`), the one thing the
//! run's bonuses all work on. The hero's own blows and kills fill it
//! (`blows.rs`), a dash through an attack fills it more, and a wound knocks
//! some of it out as wisps that hang a moment to be taken back. Release
//! (Attack held) lets everything held go at once around the hero; the
//! techniques spend it too (`techniques.rs`, `player_melee.rs`). It is kept
//! from room to room, and a run starts empty.
//!
//! The more the hero holds, the more they shed; brimming, they glow.

use super::{
    blows::{Blow, BlowSource, LandingResources, MeleeEnemiesQuery, land_the_blow},
    powers::{Ground, Power, living, strike},
    statuses::{Infliction, PowerKind, Powers},
    *,
};
use crate::game::motes::{Mote, Speck};

/// What became of the smoke, answered by `answer_the_smoke`: the motes it is
/// seen with, and what the bonuses make of it.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) enum SmokeMoment {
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

/// A puff of smoke drifting away as it plays (`puff`), fading as it goes.
#[derive(Component)]
pub(crate) struct Drifting {
    velocity: Vec2,
    alpha: f32,
    age_s: f32,
    life_s: f32,
}

/// Plays a puff of the smoke cloud at `at`, `size_h` tall, tinted `color`
/// and starting `alpha` opaque, drifting `velocity` (world units a second)
/// and slowing as it fades.
pub(super) fn puff(
    commands: &mut Commands,
    sheets: &SpriteSheets,
    at: Vec3,
    size_h: f32,
    (color, alpha): (Color, f32),
    velocity: Vec2,
) {
    const SHEET: &str = "vfx_smoke_puff";
    let Some(life_s) = sheets
        .0
        .get(SHEET)
        .map(|sheet| sheet.frames as f32 / sheet.fps)
    else {
        return;
    };
    let flip = (at.x * 0.37 + at.y * 0.11).sin() > 0.0;
    let Some(played) = play_effect(commands, sheets, SHEET, at, size_h, flip) else {
        return;
    };
    commands.entity(played).insert(Drifting {
        velocity,
        alpha,
        age_s: 0.0,
        life_s,
    });
    commands
        .entity(played)
        .entry::<Sprite>()
        .and_modify(move |mut sprite| sprite.color = color.with_alpha(alpha));
}

/// Carries every puff along its drift, slowing, and fades it out.
pub(in crate::game) fn drift_the_puffs(
    time: Res<Time>,
    mut puffs: Query<(&mut Drifting, &mut Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (mut drifting, mut transform, mut sprite) in &mut puffs {
        drifting.age_s += dt;
        let velocity = drifting.velocity;
        drifting.velocity = velocity * (1.0 - 1.5 * dt).max(0.0);
        transform.translation += velocity.extend(0.0) * dt;
        let left = (1.0 - drifting.age_s / drifting.life_s).clamp(0.0, 1.0);
        sprite.color = sprite.color.with_alpha(drifting.alpha * left.sqrt());
    }
}

/// Pays `amount` into the smoke, as far as there is room for it.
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
    let room = (session.smoke_capacity(data) - session.smoke).max(0.0);
    let taken = amount.min(room);
    session.smoke += taken;
    commands.write_message(SmokeMoment::Gained {
        amount: taken,
        overflow: amount - taken,
        at,
    });
}

/// Spends `amount` of the smoke, if there is that much: otherwise nothing is
/// spent, and the hero is seen refused.
pub(crate) fn spend(
    commands: &mut Commands,
    session: &mut RunSession,
    amount: f32,
    at: Vec2,
) -> bool {
    if session.smoke + 0.01 < amount {
        commands.write_message(SmokeMoment::Refused { at });
        return false;
    }
    session.smoke = (session.smoke - amount).max(0.0);
    commands.write_message(SmokeMoment::Spent { amount, at });
    true
}

/// What a technique costs, `base` in `smoke.costs`: less with Smoulder.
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
    let paid = data.gameplay.smoke.gain.dodge
        * session.bonus_multiplier(data, "second_wind", "dodge_smoke_multiplier");
    gain(commands, data, session, paid, at);
    if session.bonus_effect(data, "second_wind", "dash_back") > 0.0 {
        player.dash_cooldown_s = 0.0;
        player.air_dashes_used = 0;
    }
}

/// What a wound knocks out of the smoke: a share of it, thrown out as wisps
/// round `at`. Grounded strikes back at `attacker` for it.
pub(super) fn knock_out(
    commands: &mut Commands,
    data: &GameData,
    session: &mut RunSession,
    at: Vec2,
    attacker: Option<Entity>,
) {
    let smoke = &data.gameplay.smoke;
    let lost = session.smoke
        * smoke.lost_share
        * session.bonus_multiplier(data, "tight_seal", "lost_multiplier");
    if lost < 0.5 {
        return;
    }
    session.smoke -= lost;
    let wisps = smoke.wisps.most.max(1);
    let count = (lost / 4.0).ceil().clamp(1.0, f32::from(wisps));
    let life_s =
        smoke.wisps.life_s * session.bonus_multiplier(data, "tight_seal", "wisp_life_multiplier");
    let colors = &data.gameplay.smoke.colors;
    let count_whole = u8::try_from(count as i64).unwrap_or(1);
    for k in 0..count_whole {
        // Thrown out to both sides and a little up, so they hang where a
        // step or a jump can reach them.
        let angle = std::f32::consts::PI * (0.1 + 0.8 * (f32::from(k) + 0.5) / count);
        let velocity = Vec2::from_angle(angle)
            * Vec2::new(1.0, 0.45)
            * smoke.wisps.scatter_h_s
            * H_WORLD_UNITS;
        let color = colors
            .get(usize::from(k) % colors.len().max(1))
            .map_or(Color::WHITE, |color| Color::from(*color));
        // `take_back_the_wisps` dresses it in the smoke's cloud.
        commands.spawn((
            Transform::from_translation(at.extend(7.3)),
            Visibility::default(),
            Unlit,
            Glowing {
                color,
                radius_h: smoke.wisps.size_h * 1.2,
                brightness: 1.0,
            },
            Wisp {
                amount: lost / count,
                velocity,
                left_s: life_s,
                life_s,
            },
            RoomEntity,
        ));
    }
    commands.write_message(SmokeMoment::Lost { amount: lost, at });
    if session.has_bonus("grounded") {
        commands.write_message(Power::Bolt {
            target: attacker,
            near: at,
            reach_h: data.gameplay.statuses.shock.reach_h,
            damage: session.bonus_effect(data, "grounded", "bolt_damage"),
        });
    }
}

/// Smoke a wound knocked out, hanging where it slowed until it is taken back
/// or fades.
#[derive(Component)]
pub(crate) struct Wisp {
    amount: f32,
    velocity: Vec2,
    left_s: f32,
    life_s: f32,
}

/// A wisp not yet drawn: it takes the colour of its glow.
type BareWisps<'w, 's> = Query<'w, 's, (Entity, &'static Glowing), (With<Wisp>, Without<Sprite>)>;

/// Dresses each wisp a wound threw in a small cloud of the smoke, held on its
/// thickest frame.
pub(in crate::game) fn dress_the_wisps(
    mut commands: Commands,
    data: Res<GameData>,
    sheets: Res<SpriteSheets>,
    bare: BareWisps,
) {
    if let Some(sheet) = sheets.0.get("vfx_smoke_puff") {
        let size_h = data.gameplay.smoke.wisps.size_h;
        for (entity, glow) in &bare {
            let mut sprite = Sprite::from_atlas_image(
                sheet.image.clone(),
                TextureAtlas {
                    layout: sheet.layout.clone(),
                    index: 4,
                },
            );
            sprite.custom_size =
                Some(sheet.frame_size * size_h * H_WORLD_UNITS / sheet.frame_size.y);
            sprite.color = glow.color;
            commands.entity(entity).insert(sprite);
        }
    }
}

/// The wisps drift to a hang and fade; the hero takes one back by touching it.
pub(in crate::game) fn take_back_the_wisps(
    mut commands: Commands,
    time: Res<Time>,
    data: Res<GameData>,
    mut session: ResMut<RunSession>,
    players: Query<&Transform, (With<PlayerBody>, Without<Wisp>)>,
    mut wisps: Query<(Entity, &mut Wisp, &mut Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs().min(0.05);
    let hero = players
        .single()
        .ok()
        .map(|transform| transform.translation.truncate());
    let config = &data.gameplay.smoke.wisps;
    let reach = config.reach_h * H_WORLD_UNITS;
    for (entity, mut wisp, mut transform, mut sprite) in &mut wisps {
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
        // It breathes, and thins as it fades.
        transform.scale = Vec3::splat(1.0 + 0.12 * (phase * 1.3).sin());
        let shown = (wisp.left_s / wisp.life_s * 3.0).min(1.0);
        sprite.color = sprite.color.with_alpha(0.9 * shown);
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

/// The violets of the hero's smoke, in turn.
fn smoke_color(data: &GameData, k: usize) -> Color {
    let colors = &data.gameplay.smoke.colors;
    colors
        .get(k % colors.len().max(1))
        .map_or(Color::WHITE, |color| Color::from(*color))
}

/// What `answer_the_smoke` reads.
#[derive(SystemParam)]
pub(in crate::game) struct AnswerResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    session: Res<'w, RunSession>,
    sheets: Res<'w, SpriteSheets>,
    sounds: ResMut<'w, SoundQueue>,
}

/// Shows what became of the smoke, and does what the bonuses make of it:
/// Discharge's arcs as it is spent, Pyre's and Storm's as it overflows.
pub(in crate::game) fn answer_the_smoke(
    mut commands: Commands,
    resources: AnswerResources,
    mut moments: MessageReader<SmokeMoment>,
    mut players: Query<(&mut PlayerBody, &Transform), Without<EnemyBody>>,
    mut enemies: Query<&mut EnemyBody>,
    mut heard_s: Local<f32>,
) {
    let AnswerResources {
        time,
        data,
        session,
        sheets,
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
    for (k, moment) in moments.read().enumerate() {
        match *moment {
            SmokeMoment::Gained {
                amount,
                overflow,
                at,
            } => {
                // Drawn in to the hero from where it came from: a stream of
                // embers, heard as a short draw of breath.
                if amount > 0.0 {
                    let motes =
                        usize::try_from((amount / 1.5).ceil().clamp(2.0, 10.0) as i64).unwrap_or(2);
                    for m in 0..motes {
                        let spread =
                            Vec2::from_angle(m as f32 * 2.4 + k as f32) * 0.35 * H_WORLD_UNITS;
                        let mote = Mote::send(
                            &mut commands,
                            (at + spread, hero),
                            1.4,
                            true,
                            (m as f32 * 0.025, 0.32),
                            smoke_color(&data, m + k),
                        );
                        commands
                            .entity(mote)
                            .insert(Speck::new(0.035 + 0.01 * (m % 2) as f32, m as f32));
                    }
                    if *heard_s <= 0.0 {
                        *heard_s = data.gameplay.smoke.sound.gained_every_s;
                        sounds.push(SoundCue::SmokeGained);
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
            SmokeMoment::Spent { amount, at } => {
                // Thrown out of the hero in a few puffs (a Release throws
                // its own wave besides).
                let puffs =
                    usize::try_from((amount / 12.0).ceil().clamp(1.0, 4.0) as i64).unwrap_or(1);
                for m in 0..puffs {
                    let way = Vec2::from_angle(0.6 + m as f32 * 1.9);
                    puff(
                        &mut commands,
                        &sheets,
                        (at + way * 0.2 * H_WORLD_UNITS).extend(7.3),
                        0.4,
                        (smoke_color(&data, m), 0.5),
                        way * 1.0 * H_WORLD_UNITS,
                    );
                }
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
            SmokeMoment::Refused { at } => {
                // A grey puff out of the chest, nothing more.
                puff(
                    &mut commands,
                    &sheets,
                    (at + Vec2::Y * 0.15 * H_WORLD_UNITS).extend(7.3),
                    0.5,
                    (Color::srgb(0.6, 0.6, 0.66), 0.7),
                    Vec2::Y * 0.6 * H_WORLD_UNITS,
                );
                sounds.push(SoundCue::SmokeRefused);
            }
            SmokeMoment::Lost { amount, at } => {
                // Torn out of the hero in a burst of puffs.
                let puffs =
                    usize::try_from((amount / 6.0).ceil().clamp(2.0, 6.0) as i64).unwrap_or(2);
                for m in 0..puffs {
                    let way =
                        Vec2::from_angle(0.4 + m as f32 * std::f32::consts::TAU / puffs as f32);
                    puff(
                        &mut commands,
                        &sheets,
                        (at + way * 0.25 * H_WORLD_UNITS).extend(7.3),
                        0.45,
                        (smoke_color(&data, m), 0.6),
                        way * 1.6 * H_WORLD_UNITS,
                    );
                }
                sounds.push(SoundCue::SmokeLost);
            }
        }
    }
}

/// What a brimming hero wears: the glow and the flames round them.
#[derive(Component)]
pub(crate) struct BrimGlow;

/// How many puffs the hero has shed, and how many more are owed.
#[derive(Resource, Default)]
pub(in crate::game) struct Shedding {
    shed: u32,
    owed: f32,
}

/// What `shed_the_smoke` reads.
#[derive(SystemParam)]
pub(in crate::game) struct ShedResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    session: Res<'w, RunSession>,
    sheets: Res<'w, SpriteSheets>,
    sounds: ResMut<'w, SoundQueue>,
    shedding: ResMut<'w, Shedding>,
}

/// The hero sheds puffs of smoke the more they hold, and brimming, wears
/// violet flames and a glow, the moment they brim heard and seen.
pub(in crate::game) fn shed_the_smoke(
    mut commands: Commands,
    resources: ShedResources,
    players: Query<(Entity, &PlayerBody, &Transform, Has<BareFace>)>,
    worn: Query<Entity, With<BrimGlow>>,
) {
    let ShedResources {
        time,
        data,
        session,
        sheets,
        mut sounds,
        mut shedding,
    } = resources;
    let Ok((entity, player, transform, bare_faced)) = players.single() else {
        return;
    };
    let shed = &data.gameplay.smoke.shed;
    let capacity = session.smoke_capacity(&data).max(1.0);
    let held = if bare_faced || player.dying_s.is_some() {
        0.0
    } else {
        (session.smoke / capacity).clamp(0.0, 1.0)
    };
    let brimming = held > 0.0 && session.brimming(&data);
    let middle = transform.translation.truncate();
    match (brimming, worn.is_empty()) {
        (true, true) => {
            commands.entity(entity).with_child((
                Transform::from_xyz(0.0, 0.0, -0.05),
                Visibility::default(),
                Glowing {
                    color: smoke_color(&data, 0),
                    radius_h: shed.glow_radius_h,
                    brightness: shed.glow_brightness,
                },
                BrimGlow,
            ));
            // The flames, standing on the hero's feet, behind the body.
            if let Some(aura) = play_effect(
                &mut commands,
                &sheets,
                "vfx_smoke_aura",
                Vec3::new(0.0, (shed.aura_h / 2.0 - 0.5) * H_WORLD_UNITS, -0.1),
                shed.aura_h,
                false,
            ) {
                commands
                    .entity(aura)
                    .remove::<(HitEffect, RoomEntity, Unlit)>()
                    .insert(BrimGlow);
                commands
                    .entity(aura)
                    .entry::<AnimatedSprite>()
                    .and_modify(|mut animation| animation.looping = true);
                commands
                    .entity(aura)
                    .entry::<Sprite>()
                    .and_modify(|mut sprite| sprite.color = sprite.color.with_alpha(0.6));
                commands.entity(entity).add_child(aura);
            }
            // Brimming: the smoke flares round the hero, and is heard.
            for m in 0..10 {
                let way = Vec2::from_angle(m as f32 * std::f32::consts::TAU / 10.0);
                let mote = Mote::send(
                    &mut commands,
                    (middle + way * 0.9 * H_WORLD_UNITS, middle),
                    1.0,
                    true,
                    (0.0, 0.3),
                    smoke_color(&data, m),
                );
                commands.entity(mote).insert(Speck::new(0.04, m as f32));
            }
            lighting::flare(
                &mut commands,
                middle,
                &data.gameplay.lighting.lights.power,
                Some(smoke_color(&data, 1)),
            );
            sounds.push(SoundCue::SmokeBrimming);
        }
        (false, false) => {
            for worn in &worn {
                commands.entity(worn).despawn();
            }
        }
        _ => {}
    }
    shedding.owed += time.delta_secs() * shed.puffs_per_s * held;
    while shedding.owed >= 1.0 {
        shedding.owed -= 1.0;
        shedding.shed = shedding.shed.wrapping_add(1);
        let along = (shedding.shed as f32 * 0.618_034).fract();
        // Off the body, behind it, rising and drifting away from where it
        // faces.
        let from = middle
            + Vec2::new(
                (along - 0.5) * 0.4 * H_WORLD_UNITS,
                ((along * 7.0).fract() - 0.6) * 0.8 * H_WORLD_UNITS,
            );
        let [least, most] = shed.puff_h;
        puff(
            &mut commands,
            &sheets,
            from.extend(transform.translation.z - 0.2),
            least + (most - least) * (along * 3.0).fract(),
            (smoke_color(&data, shedding.shed as usize), shed.alpha),
            Vec2::new(-player.facing * (0.1 + 0.3 * (along * 5.0).fract()), 1.0)
                * shed.rise_h_s
                * H_WORLD_UNITS,
        );
    }
}

#[derive(SystemParam)]
pub(in crate::game) struct ReleaseResources<'w> {
    time: Res<'w, Time>,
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
pub(in crate::game) fn release_the_smoke(
    mut commands: Commands,
    resources: ReleaseResources,
    mut players: Query<(&mut PlayerBody, &Transform, Has<BareFace>), Without<EnemyBody>>,
    mut enemies: MeleeEnemiesQuery,
) {
    let ReleaseResources {
        time,
        keys,
        controls,
        data,
        mut session,
        mut random,
        sheets,
        mut sounds,
    } = resources;
    let Ok((mut player, transform, bare_faced)) = players.single_mut() else {
        return;
    };
    let release = &data.gameplay.smoke.release;
    if !controls.pressed(GameAction::Attack, &keys) {
        player.attack_held_s = 0.0;
        player.release_ready = true;
        return;
    }
    player.attack_held_s += time.delta_secs().min(0.05);
    let free = player.dying_s.is_none()
        && !player.held_still
        && !bare_faced
        && player.climbing.is_none()
        && player.ledge_climb.is_none()
        && player.pounce.is_none()
        && player.dash_s.is_none()
        && !player.slamming;
    if !free {
        player.release_ready = false;
    }
    if !player.release_ready || player.attack_held_s < release.hold_s {
        return;
    }
    player.release_ready = false;
    let middle = transform.translation.truncate();
    if session.smoke < release.least {
        commands.write_message(SmokeMoment::Refused { at: middle });
        return;
    }
    let spent = session.smoke;
    let base = data.gameplay.smoke.capacity;
    let full = session.smoke_capacity(&data);
    let brimming = session.brimming(&data);
    session.smoke = 0.0;
    commands.write_message(SmokeMoment::Spent {
        amount: spent,
        at: middle,
    });

    // The wave: from `radius_h[0]` with the least it goes with to
    // `radius_h[1]` with a full gauge, further still past it.
    let [least_h, full_h] = release.radius_h;
    let past = ((spent - release.least) / (base - release.least).max(1.0)).clamp(0.0, 1.5);
    let radius_h = least_h + (full_h - least_h) * past;
    let radius = radius_h * H_WORLD_UNITS;
    let damage = release.damage_at_full * spent / base;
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
    let heal_at_full = effect("breath", "heal_at_full");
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

    // Seen: the swirl on the hero bursting, a ring swept along the floor to
    // the wave's reach, the smoke thrown out in clouds and embers, the room
    // lit by it and the camera thrown; heard as a whoosh over a low blow,
    // and a heavier blow on top when it went brimming.
    let feet = middle - Vec2::Y * 0.5 * H_WORLD_UNITS;
    if let Some(cast) = play_effect(
        &mut commands,
        &sheets,
        "vfx_smoke_cast",
        middle.extend(7.4),
        (1.6 + 0.6 * past).min(2.6),
        player.facing < 0.0,
    ) {
        // From where the swirl has gathered, so it bursts as the wave goes.
        commands
            .entity(cast)
            .entry::<AnimatedSprite>()
            .and_modify(|mut animation| animation.frame = 4);
        commands
            .entity(cast)
            .entry::<Sprite>()
            .and_modify(|mut sprite| {
                if let Some(atlas) = sprite.texture_atlas.as_mut() {
                    atlas.index = 4;
                }
            });
    }
    // The ring's frame is 120 by 52 pixels, the ring itself 100 across.
    play_effect(
        &mut commands,
        &sheets,
        "vfx_smoke_ring",
        (feet + Vec2::Y * 0.1 * H_WORLD_UNITS).extend(7.2),
        radius_h * 2.0 * 52.0 / 100.0,
        false,
    );
    // A few clouds thrown low along the floor to either side, rolling out
    // to the wave's reach.
    let clouds = usize::try_from((4.0 + 4.0 * past.min(1.0)) as i64).unwrap_or(4);
    for m in 0..clouds {
        let side = if m % 2 == 0 { 1.0 } else { -1.0 };
        let out = 0.15 + 0.2 * (m / 2) as f32;
        puff(
            &mut commands,
            &sheets,
            (feet + Vec2::new(side * out * radius, 0.25 * H_WORLD_UNITS)).extend(7.3),
            0.5 + 0.25 * past.min(1.0),
            (smoke_color(&data, m), 0.55),
            Vec2::new(side * (0.9 - 0.15 * (m / 2) as f32), 0.15) * radius * 1.4,
        );
    }
    let rays = usize::try_from((20.0 + 20.0 * past) as i64).unwrap_or(20);
    for m in 0..rays {
        let way = Vec2::from_angle(m as f32 * std::f32::consts::TAU / rays as f32);
        let reach = radius * (0.8 + 0.3 * ((m * 5) % 4) as f32 / 4.0);
        let mote = Mote::send(
            &mut commands,
            (middle + way * 0.3 * H_WORLD_UNITS, middle + way * reach),
            0.4,
            false,
            ((m % 3) as f32 * 0.02, 0.45),
            smoke_color(&data, m),
        );
        commands
            .entity(mote)
            .insert(Speck::new(0.03 + 0.01 * (m % 3) as f32, m as f32));
    }
    lighting::flare(
        &mut commands,
        middle,
        &data.gameplay.lighting.lights.power,
        Some(smoke_color(&data, 0)),
    );
    let impact = &data.gameplay.player.melee.impact;
    commands.spawn(impact::Impact {
        freeze_s: if brimming { 0.08 } else { 0.04 },
        shake_h: if brimming {
            impact.heavy_shake_h * 1.5
        } else {
            impact.heavy_shake_h
        },
        along: Vec2::ZERO,
        hold_s: 0.0,
    });
    sounds.push(SoundCue::SmokeRelease);
    sounds.push(SoundCue::SmokeReleaseBoom);
    if brimming {
        sounds.push(SoundCue::SmokeReleaseFull);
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
        let fuse_s = fuse_s * (spent / full).min(1.0);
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
        let healed = heal_at_full * (spent / full).min(1.0);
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
