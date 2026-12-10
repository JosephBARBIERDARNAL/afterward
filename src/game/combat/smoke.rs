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
use crate::game::motes::Mote;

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
    let colors = &data.gameplay.room_flow.drift.colors;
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
        commands.spawn((
            Sprite::from_color(color, Vec2::splat(smoke.wisps.size_h * H_WORLD_UNITS)),
            Transform::from_translation(at.extend(9.5))
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
            Unlit,
            Glowing {
                color,
                radius_h: smoke.wisps.size_h * 2.0,
                brightness: 0.6,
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
        let bob = (wisp.left_s * 5.0 + entity.index_u32() as f32).sin();
        transform.translation += (velocity + Vec2::Y * bob * 0.15 * H_WORLD_UNITS).extend(0.0) * dt;
        transform.rotate_z(2.0 * dt);
        let shown = (wisp.left_s / wisp.life_s * 3.0).min(1.0);
        sprite.color = sprite.color.with_alpha(shown);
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

/// The colours of the hero's smoke, in turn.
fn smoke_color(data: &GameData, k: usize) -> Color {
    let colors = &data.gameplay.room_flow.drift.colors;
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
) {
    let AnswerResources {
        time,
        data,
        session,
        mut sounds,
    } = resources;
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
                // Drawn in to the hero from where it came from.
                let motes =
                    usize::try_from((amount / 2.0).ceil().clamp(1.0, 6.0) as i64).unwrap_or(1);
                for m in 0..motes {
                    let spread = Vec2::from_angle(m as f32 * 2.4 + k as f32) * 0.25 * H_WORLD_UNITS;
                    Mote::send(
                        &mut commands,
                        (at + spread, hero),
                        1.2,
                        true,
                        (m as f32 * 0.03, 0.35),
                        smoke_color(&data, m + k),
                    );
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
                // Thrown out of the hero.
                let motes =
                    usize::try_from((amount / 2.5).ceil().clamp(2.0, 24.0) as i64).unwrap_or(2);
                for m in 0..motes {
                    let way =
                        Vec2::from_angle(m as f32 * std::f32::consts::TAU / motes as f32 + 0.3);
                    Mote::send(
                        &mut commands,
                        (
                            at,
                            at + way * (0.6 + 0.4 * ((m * 7) % 5) as f32 / 5.0) * H_WORLD_UNITS,
                        ),
                        0.6,
                        false,
                        (0.0, 0.4),
                        smoke_color(&data, m),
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
                // A short puff, nothing more.
                for m in 0..5 {
                    let way = Vec2::from_angle(1.2 + m as f32 * 0.35);
                    Mote::send(
                        &mut commands,
                        (at, at + way * 0.45 * H_WORLD_UNITS),
                        0.4,
                        false,
                        (0.0, 0.3),
                        smoke_color(&data, m),
                    );
                }
                sounds.push(SoundCue::MeleeMiss);
            }
        }
    }
}

/// The glow a brimming hero wears.
#[derive(Component)]
pub(crate) struct BrimGlow;

/// How many specks the hero has shed, and how many more are owed.
#[derive(Resource, Default)]
pub(in crate::game) struct Shedding {
    shed: u32,
    owed: f32,
}

/// The hero sheds smoke the more they hold, and glows brimming.
pub(in crate::game) fn shed_the_smoke(
    mut commands: Commands,
    time: Res<Time>,
    data: Res<GameData>,
    session: Res<RunSession>,
    mut shedding: ResMut<Shedding>,
    players: Query<(Entity, &PlayerBody, &Transform, Has<BareFace>)>,
    glows: Query<Entity, With<BrimGlow>>,
) {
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
    match (brimming, glows.single()) {
        (true, Err(_)) => {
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
        }
        (false, Ok(glow)) => commands.entity(glow).despawn(),
        _ => {}
    }
    shedding.owed += time.delta_secs() * shed.motes_per_s * held * held;
    let middle = transform.translation.truncate();
    while shedding.owed >= 1.0 {
        shedding.owed -= 1.0;
        shedding.shed = shedding.shed.wrapping_add(1);
        let along = (shedding.shed as f32 * 0.618_034).fract();
        // Off anywhere on the body, rising and curling away from where it
        // faces.
        let from = middle
            + Vec2::new(
                (along - 0.5) * 0.45 * H_WORLD_UNITS,
                ((along * 7.0).fract() - 0.5) * 0.9 * H_WORLD_UNITS,
            );
        let to = from
            + Vec2::new(
                -player.facing * (0.15 + 0.3 * (along * 3.0).fract()),
                0.5 + 0.6 * (along * 5.0).fract(),
            ) * H_WORLD_UNITS;
        Mote::send(
            &mut commands,
            (from, to),
            0.8 * (along - 0.5),
            false,
            (0.0, 0.7 + 0.5 * (along * 11.0).fract()),
            smoke_color(&data, shedding.shed as usize),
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
    sounds.push(SoundCue::Drift);

    // Seen: the smoke thrown out in a ring to the wave's reach, the room lit
    // by it, the camera thrown.
    let rays = usize::try_from((24.0 + 24.0 * past) as i64).unwrap_or(24);
    for m in 0..rays {
        let way = Vec2::from_angle(m as f32 * std::f32::consts::TAU / rays as f32);
        let reach = radius * (0.75 + 0.25 * ((m * 5) % 4) as f32 / 4.0);
        Mote::send(
            &mut commands,
            (middle + way * 0.2 * H_WORLD_UNITS, middle + way * reach),
            0.5,
            false,
            ((m % 3) as f32 * 0.02, 0.4),
            smoke_color(&data, m),
        );
    }
    if let Some(ring) = play_effect(
        &mut commands,
        &sheets,
        "vfx_emp_pulse",
        middle.extend(7.2),
        radius_h * 2.0,
        false,
    ) {
        let tint = smoke_color(&data, 1);
        commands
            .entity(ring)
            .entry::<Sprite>()
            .and_modify(move |mut sprite| sprite.color = tint);
    }
    lighting::flare(
        &mut commands,
        middle,
        &data.gameplay.lighting.lights.power,
        Some(smoke_color(&data, 0)),
    );
    commands.spawn(impact::Impact {
        freeze_s: 0.04,
        shake_h: data.gameplay.player.melee.impact.shake_h,
        along: Vec2::ZERO,
        hold_s: 0.0,
    });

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
