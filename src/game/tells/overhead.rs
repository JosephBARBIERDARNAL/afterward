//! What hangs over an enemy while poison has a hold on it: a pip for each
//! stack, in poison's colour, redrawn from its state each frame. A burn, a
//! chill and a freeze show on the body alone (its tint and its loop,
//! `combat/statuses.rs`); a stack count is the one thing a tint cannot say.

use super::*;
use crate::game::combat::DeadEnemy;

/// The pip of one stack of poison hung over `enemy`.
#[derive(Component)]
pub(crate) struct Overhead {
    pub(crate) enemy: Entity,
    pub(crate) stack: u8,
}

/// How far apart the pips stand, and how big each is, in world units.
const PIP_SPAN: f32 = 5.0;
const PIP_SIZE: f32 = 3.0;
/// How far over the body the health bar stands (`feedback::update_health_bars`).
const HEALTH_BAR_RISE: f32 = 6.0;

pub(crate) fn update_overheads(
    mut commands: Commands,
    data: Res<GameData>,
    enemies: Query<(Entity, &EnemyBody, &Transform), Without<DeadEnemy>>,
    mut overheads: Query<(Entity, &Overhead, &mut Transform), Without<EnemyBody>>,
) {
    let color = Color::from(data.gameplay.statuses.colors.poison);
    let mut standing = overheads
        .iter()
        .map(|(entity, overhead, _)| ((overhead.enemy, overhead.stack), entity))
        .collect::<BTreeMap<_, _>>();
    for (enemy_entity, enemy, transform) in &enemies {
        if enemy.health <= 0.0 {
            continue;
        }
        let poison = enemy.statuses.poison;
        let x = transform.translation.x;
        let health_bar_y = transform.translation.y + enemy.visible_top_offset + HEALTH_BAR_RISE;
        // Over the shield icons when there are any.
        let y = health_bar_y + if enemy.armor > 0 { 26.0 } else { 9.0 };
        let first = x - PIP_SPAN * (f32::from(poison) - 1.0) / 2.0;
        for stack in 0..poison {
            let at = Vec2::new(first + PIP_SPAN * f32::from(stack), y).extend(9.0);
            match standing.remove(&(enemy_entity, stack)) {
                Some(entity) => {
                    if let Ok((_, _, mut transform)) = overheads.get_mut(entity) {
                        transform.translation = at;
                    }
                }
                None => {
                    commands.spawn((
                        Sprite::from_color(color, Vec2::splat(PIP_SIZE)),
                        Transform::from_translation(at),
                        Overhead {
                            enemy: enemy_entity,
                            stack,
                        },
                        Unlit,
                        RoomEntity,
                    ));
                }
            }
        }
    }
    for entity in standing.into_values() {
        commands.entity(entity).despawn();
    }
}
