//! The statuses over time: burn and poison tick, chill melts, a freeze
//! thaws, and what the powers left on the floor works on whoever stands in
//! it; and what a body carries is seen on it.

use super::{
    blows::{BlowSource, LandingResources, MeleeEnemiesQuery},
    powers::{Ground, Power, PowerResources, living, strike},
    statuses::{Infliction, PowerKind, Powers, Statuses},
    *,
};

/// Burn and poison tick, chill melts and a freeze thaws; Inferno, Pandemic,
/// Absolute Zero (every two seconds) and Storm do what they do over time; and what lies on the
/// floor burns or poisons whoever stands in it.
pub(in crate::game) fn run_the_statuses(
    mut commands: Commands,
    resources: PowerResources,
    mut players: Query<(&mut PlayerBody, &Transform), Without<EnemyBody>>,
    mut enemies: MeleeEnemiesQuery,
    mut ground: Query<(Entity, &mut Ground)>,
) {
    let PowerResources {
        time,
        data,
        mut session,
        mut random,
        sheets,
        mut sounds,
    } = resources;
    let Ok((mut player, player_transform)) = players.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    if session.fight_won(&data) || player.dying_s.is_some() {
        for (entity, ..) in &ground {
            commands.entity(entity).despawn();
        }
        for (_, mut enemy, ..) in enemies.iter_mut() {
            enemy.statuses = Statuses {
                tinted: enemy.statuses.tinted,
                ..default()
            };
        }
        return;
    }
    let book = Powers::of(&session, &data);
    // What lies on the floor.
    for (entity, mut lying) in &mut ground {
        lying.left_s -= dt;
        if lying.left_s <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        lying.next_stack_s -= dt;
        let poisons = lying.burn_dps == 0.0 && lying.next_stack_s <= 0.0;
        if poisons {
            lying.next_stack_s = data.gameplay.statuses.cloud.stack_every_s;
        }
        for (_, mut enemy, transform, ..) in enemies.iter_mut() {
            if enemy.health <= 0.0 || enemy.hurtbox(&transform).intersect(lying.area).is_empty() {
                continue;
            }
            // Standing in fire keeps a body burning; it is not a hit, so it
            // stokes nothing, however long the body stands there.
            if lying.burn_dps > 0.0 {
                enemy.statuses.kindle(lying.burn_dps, &book);
            } else if poisons {
                let armored = enemy.armor > 0;
                let stack = Infliction {
                    poison_stacks: 1,
                    ..default()
                };
                enemy.statuses.inflict(stack, &book, armored);
            }
        }
    }

    let bodies = living(&enemies);
    let mut ticks = Vec::new();
    let mut passed = Vec::new();
    for (entity, mut enemy, transform, ..) in enemies.iter_mut() {
        if enemy.health <= 0.0 {
            continue;
        }
        let statuses = &mut enemy.statuses;
        if statuses.burning() {
            match book.inferno_dps_per_s {
                Some(growth) => statuses.burn_dps += growth * dt,
                None => statuses.burn_s = (statuses.burn_s - dt).max(0.0),
            }
            if !statuses.burning() {
                statuses.burn_dps = 0.0;
                statuses.burn_base = 0.0;
            }
        }
        if statuses.poison > 0 {
            statuses.poison_s -= dt;
            if statuses.poison_s <= 0.0 {
                statuses.poison = 0;
            }
        }
        if statuses.frozen() {
            statuses.frozen_s = (statuses.frozen_s - dt).max(0.0);
        } else if statuses.chill > 0 {
            statuses.melt_s -= dt;
            if statuses.melt_s <= 0.0 {
                statuses.chill -= 1;
                statuses.melt_s = book.melt_s;
            }
        }
        // Burn and poison deal their damage together, every tick, never to
        // armor.
        statuses.tick_s -= dt;
        if statuses.tick_s <= 0.0 {
            statuses.tick_s += book.tick_s;
            let chilled = if statuses.chill > 0 || statuses.frozen() {
                book.chilled_poison
            } else {
                1.0
            };
            let burn = statuses.burn_dps * book.tick_s;
            let poison = f32::from(statuses.poison) * book.stack_dps * book.tick_s * chilled;
            if enemy.armor == 0 {
                let body = enemy.hurtbox(&transform);
                if burn > 0.0 {
                    ticks.push((entity, body, burn, PowerKind::Fire));
                }
                if poison > 0.0 {
                    ticks.push((entity, body, poison, PowerKind::Poison));
                }
            }
            // Cold Venom: each tick of poison chills the body.
            if poison > 0.0 && chilled > 1.0 {
                passed.push((
                    entity,
                    Infliction {
                        chill: 1,
                        ..default()
                    },
                ));
            }
        }
        // Pandemic passes a stack on, Absolute Zero a stack of chill, every
        // second.
        let statuses = &mut enemy.statuses;
        statuses.spread_s -= dt;
        if statuses.spread_s <= 0.0 {
            statuses.spread_s = 2.0;
            let middle = enemy.hurtbox(&transform).center();
            let near = |reach_h: f32| {
                bodies
                    .iter()
                    .filter(|(other, at, _)| {
                        *other != entity && at.distance(middle) <= reach_h * H_WORLD_UNITS
                    })
                    .map(|(other, ..)| *other)
                    .collect::<Vec<_>>()
            };
            if let Some(reach) = book.pandemic_reach.filter(|_| enemy.statuses.poison > 0)
                && let Some(other) = near(reach).into_iter().next()
            {
                passed.push((
                    other,
                    Infliction {
                        poison_stacks: 1,
                        ..default()
                    },
                ));
            }
            if let Some(reach) = book.cold_reach.filter(|_| enemy.statuses.frozen()) {
                for other in near(reach) {
                    passed.push((
                        other,
                        Infliction {
                            chill: 1,
                            ..default()
                        },
                    ));
                }
            }
        }
    }
    for (entity, inflicts) in passed {
        if let Ok((_, mut enemy, ..)) = enemies.get_mut(entity) {
            let armored = enemy.armor > 0;
            enemy.statuses.inflict(inflicts, &book, armored);
        }
    }
    for (entity, body, damage, kind) in ticks {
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
            (BlowSource::Tick(kind), Infliction::default()),
            &mut enemies,
        );
    }
    // Storm: lightning on the nearest enemy, while there is one to fight.
    if session.has_bonus("storm") && !bodies.is_empty() {
        player.storm_s -= dt;
        if player.storm_s <= 0.0 {
            player.storm_s = session.bonus_effect(&data, "storm", "storm_interval_s");
            commands.write_message(Power::Bolt {
                target: None,
                near: player_transform.translation.truncate(),
                reach_h: session.bonus_effect(&data, "storm", "storm_reach_h"),
                damage: session.bonus_effect(&data, "storm", "bolt_damage"),
            });
        }
    }
}

/// A body dressed in what it carries, and the mind that may have turned it
/// berserk.
type DressedBody<'a> = (
    Entity,
    &'a mut EnemyBody,
    &'a Transform,
    &'a mut Sprite,
    &'a mut AnimatedSprite,
    Option<&'a EnemyMind>,
);

/// What a body carries is seen on it: a status's tint over the sprite while
/// it is not winding up or flaring from a wound (which say more urgent
/// things), or a berserk one's rage, and the flames, bubbles or frost of
/// `effects/vfx/` worn on it. A frozen body's clip stands still.
pub(in crate::game) fn dress_the_statuses(
    mut commands: Commands,
    data: Res<GameData>,
    sheets: Res<SpriteSheets>,
    mut enemies: Query<DressedBody>,
    mut worn: Query<(Entity, &StatusWorn, &mut Transform), Without<EnemyBody>>,
) {
    let colors = &data.gameplay.statuses.colors;
    let mut standing = worn
        .iter()
        .map(|(entity, status, _)| ((status.enemy, status.sheet.clone()), entity))
        .collect::<BTreeMap<_, _>>();
    for (entity, mut enemy, transform, mut sprite, mut animation, mind) in &mut enemies {
        let alive = enemy.health > 0.0;
        let statuses = enemy.statuses.clone();
        // The clip stands still while the body is frozen.
        if statuses.frozen() && alive {
            animation.timer.pause();
        } else if animation.timer.is_paused() {
            animation.timer.unpause();
        }
        let tint = if !alive {
            None
        } else if statuses.frozen() {
            Some(colors.frozen)
        } else if statuses.chill > 0 {
            Some(colors.chill)
        } else if statuses.burning() {
            Some(colors.burn)
        } else if statuses.poison > 0 {
            Some(colors.poison)
        } else {
            // A berserk body wears its rage under any status.
            data.enemies
                .types
                .get(&enemy.type_id)
                .and_then(|profile| profile.berserk.as_ref())
                .filter(|_| mind.is_some_and(|mind| mind.berserk))
                .map(|berserk| berserk.tint)
        };
        if enemy.windup_remaining <= 0.0 && enemy.flash_s <= 0.0 && alive {
            match tint {
                Some(color) => {
                    sprite.color = Color::from(color);
                    enemy.statuses.tinted = true;
                }
                None if enemy.statuses.tinted => {
                    sprite.color = Color::WHITE;
                    enemy.statuses.tinted = false;
                }
                None => {}
            }
        }
        let body = enemy.hurtbox(transform);
        // `dz` stands it in front of the body (above 0) or behind it.
        let mut wear = |sheet: &str, size_h: f32, at: Vec2, dz: f32| {
            let place = at.extend(transform.translation.z + dz);
            if let Some(worn_entity) = standing.remove(&(entity, sheet.to_owned())) {
                if let Ok((_, _, mut worn_transform)) = worn.get_mut(worn_entity) {
                    worn_transform.translation = place;
                }
                return;
            }
            if let Some(played) = play_effect(&mut commands, &sheets, sheet, place, size_h, false) {
                commands
                    .entity(played)
                    .remove::<HitEffect>()
                    .insert(StatusWorn {
                        enemy: entity,
                        sheet: sheet.to_owned(),
                    });
                commands
                    .entity(played)
                    .entry::<AnimatedSprite>()
                    .and_modify(|mut animation| animation.looping = true);
            }
        };
        if !alive {
            continue;
        }
        if statuses.burning() {
            // A column of flame spinning round it, standing on its feet.
            let size_h = data.gameplay.statuses.burn.worn_h;
            let feet = Vec2::new(body.center().x, body.min.y);
            wear(
                "vfx_fire_tornado",
                size_h,
                feet + Vec2::Y * size_h * H_WORLD_UNITS / 2.0,
                -0.1,
            );
        }
        if statuses.poison > 0 {
            wear("vfx_poisoned", 0.7, body.center(), 0.2);
        }
        if statuses.frozen() {
            wear("vfx_frozen", 0.8, body.center(), 0.2);
        }
        // A boss that has turned into its second phase wears its rage from
        // the moment it burst (`phase_shift.rs`), standing on its feet.
        if let Some(turn) = data
            .enemies
            .types
            .get(&enemy.type_id)
            .and_then(|profile| profile.phase_two.as_ref())
            .and_then(|phase| phase.transition.as_ref())
            && enemy.phase_two_announced
            && enemy
                .phase_shift_s
                .is_none_or(|elapsed_s| elapsed_s >= turn.burst_at_s)
        {
            let feet = Vec2::new(body.center().x, body.min.y);
            wear(
                &turn.aura.sheet,
                turn.aura.size_h,
                feet + Vec2::Y * turn.aura.size_h * H_WORLD_UNITS / 2.0,
                -0.2,
            );
        }
    }
    for entity in standing.into_values() {
        commands.entity(entity).despawn();
    }
}

/// An effect a body wears while it carries a status, looping until it no
/// longer does.
#[derive(Component)]
pub(in crate::game) struct StatusWorn {
    enemy: Entity,
    sheet: String,
}
