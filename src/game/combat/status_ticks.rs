//! The statuses over time: a burn ticks, and the fire the powers left on
//! the floor burns whoever stands in it; and what a body carries is seen on
//! it.

use super::{
    blows::{BlowSource, LandingResources, MeleeEnemiesQuery},
    powers::{Ground, Power, PowerResources, living, strike},
    statuses::{Infliction, PowerKind, Powers, Statuses},
    *,
};

/// A burn ticks; Inferno and Storm do what they do over time; and the fire
/// lying on the floor burns whoever stands in it.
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
        for (_, mut enemy, transform, ..) in enemies.iter_mut() {
            if enemy.health <= 0.0 || enemy.hurtbox(&transform).intersect(lying.area).is_empty() {
                continue;
            }
            // Standing in fire keeps a body burning; it is not a hit, so it
            // stokes nothing, however long the body stands there.
            enemy.statuses.kindle(lying.burn_dps, &book);
        }
    }

    let bodies = living(&enemies);
    let mut ticks = Vec::new();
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
        // A burn deals its damage every tick, never to armor.
        statuses.tick_s -= dt;
        if statuses.tick_s <= 0.0 {
            statuses.tick_s += book.tick_s;
            let burn = statuses.burn_dps * book.tick_s;
            if enemy.armor == 0 && burn > 0.0 {
                ticks.push((entity, enemy.hurtbox(&transform), burn));
            }
        }
    }
    for (entity, body, damage) in ticks {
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
            (BlowSource::Tick(PowerKind::Fire), Infliction::default()),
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
    Option<&'a EnemyMind>,
);

/// What a body carries is seen on it: a status's tint over the sprite while
/// it is not winding up or flaring from a wound (which say more urgent
/// things), or a berserk one's rage, and the flames of `effects/vfx/` worn
/// on it.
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
    for (entity, mut enemy, transform, mut sprite, mind) in &mut enemies {
        let alive = enemy.health > 0.0;
        let statuses = enemy.statuses.clone();
        let tint = if !alive {
            None
        } else if statuses.burning() {
            Some(colors.burn)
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
        // A boss that has turned wears whatever its phase gives it to wear
        // from the moment it burst (`phase_shift.rs`), standing on its feet.
        // One given nothing carries only what it arcs with.
        if let Some(turn) = data
            .enemies
            .types
            .get(&enemy.type_id)
            .and_then(|profile| profile.phases.get(enemy.phases_announced.saturating_sub(1)))
            .and_then(|phase| phase.transition.as_ref())
            && enemy.phases_announced > 0
            && enemy
                .phase_shift_s
                .is_none_or(|elapsed_s| elapsed_s >= turn.burst_at_s)
            && let Some(aura) = turn.aura.as_ref()
        {
            let feet = Vec2::new(body.center().x, body.min.y);
            wear(
                &aura.sheet,
                aura.size_h,
                feet + Vec2::Y * aura.size_h * H_WORLD_UNITS / 2.0,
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
