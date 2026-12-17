//! Bodies that run with a herd (their type's `herd`): one of them falling
//! sends the rest of the herd near it running from the hero, startled, and
//! once they have run their while they make back for one another before
//! they come on again. Neither running nor gathering, they attack no one.
//! `update_enemy_ai` walks each to the post kept here.

use super::*;

/// Where a body of a herd is with the herd, and how long it has left of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Herding {
    Scattering { left_s: f32 },
    Regrouping { left_s: f32 },
}

/// How far from the hero a scattering body makes for, at most.
const SCATTER_H: f32 = 12.0;

/// Scatters the herds one of theirs fell near, and keeps the posts of those
/// running and gathering.
pub(in crate::game) fn keep_the_herds(
    mut commands: Commands,
    (time, data, sheets): (Res<Time>, Res<GameData>, Res<SpriteSheets>),
    session: Res<RunSession>,
    fallen: Query<(&EnemyBody, &Transform), Added<DeadEnemy>>,
    mut herds: Query<(Entity, &mut EnemyBody, &mut EnemyMind, &Transform), Without<DeadEnemy>>,
    players: Query<&Transform, (With<PlayerBody>, Without<EnemyBody>)>,
) {
    let Ok(hero) = players.single() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let room_width = data
        .rooms
        .get(&session.room_id)
        .map_or(f32::INFINITY, |room| room.size.width_h * H_WORLD_UNITS);
    let herd_of = |enemy: &EnemyBody| {
        data.enemies
            .types
            .get(&enemy.type_id)
            .and_then(|profile| profile.herd)
            .filter(|_| enemy.health > 0.0)
    };
    // A body of a herd falling startles every one of any herd near it.
    for (dead, at) in &fallen {
        let dead_herds = data
            .enemies
            .types
            .get(&dead.type_id)
            .is_some_and(|profile| profile.herd.is_some());
        if !dead_herds {
            continue;
        }
        for (_, mut enemy, mut mind, transform) in &mut herds {
            let Some(herd) = herd_of(&enemy) else {
                continue;
            };
            if transform.translation.distance(at.translation) > herd.range_h * H_WORLD_UNITS {
                continue;
            }
            mind.herding = Some(Herding::Scattering {
                left_s: herd.scatter_s,
            });
            enemy.engaged = true;
            if !enemy.busy() {
                idle_life::startle(&mut commands, &data, &sheets, &mut enemy, transform);
            }
        }
    }
    // Where the herd stands now: the middle of every one of each herd type.
    let standing = herds
        .iter()
        .filter(|(_, enemy, ..)| herd_of(enemy).is_some())
        .map(|(entity, _, _, transform)| (entity, transform.translation.x))
        .collect::<Vec<_>>();
    for (entity, enemy, mut mind, transform) in &mut herds {
        let Some(herd) = herd_of(&enemy) else {
            mind.herding = None;
            mind.herd_post = None;
            continue;
        };
        let x = transform.translation.x;
        let others = standing
            .iter()
            .filter(|(other, other_x)| {
                *other != entity && (other_x - x).abs() <= herd.range_h * H_WORLD_UNITS
            })
            .map(|(_, other_x)| *other_x)
            .collect::<Vec<_>>();
        mind.herding = match mind.herding {
            Some(Herding::Scattering { left_s }) if left_s > dt => Some(Herding::Scattering {
                left_s: left_s - dt,
            }),
            Some(Herding::Scattering { .. }) => Some(Herding::Regrouping {
                left_s: herd.regroup_s,
            }),
            Some(Herding::Regrouping { left_s }) => {
                let middle = others.iter().sum::<f32>() / others.len().max(1) as f32;
                let together =
                    others.is_empty() || (middle - x).abs() <= herd.together_h * H_WORLD_UNITS;
                (left_s > dt && !together).then_some(Herding::Regrouping {
                    left_s: left_s - dt,
                })
            }
            None => None,
        };
        mind.herd_post = match mind.herding {
            Some(Herding::Scattering { .. }) => {
                let away = if x < hero.translation.x { -1.0 } else { 1.0 };
                Some(
                    (hero.translation.x + away * SCATTER_H * H_WORLD_UNITS)
                        .clamp(HALF_BODY_WIDTH, room_width - HALF_BODY_WIDTH),
                )
            }
            Some(Herding::Regrouping { .. }) => {
                Some(others.iter().sum::<f32>() / others.len().max(1) as f32)
            }
            None => None,
        };
    }
}
