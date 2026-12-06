//! A boss's health, drawn across the top of the screen rather than hung over
//! its body: one long bar, gold while armor holds. A boss that splits stands
//! one bar per body, stacked.

use super::*;
use crate::game::combat::{DeadEnemy, HEALTH_BAR, SHIELDED_HEALTH_BAR};

/// Wide enough to read at a glance, narrow enough to leave the player's
/// health bar (top left) and the room counter (top right) clear.
const BAR_WIDTH_PX: f32 = 560.0;
const BAR_HEIGHT_PX: f32 = 28.0;

/// The column at the top middle of the screen the bars stand in.
#[derive(Component)]
pub(super) struct BossBars;

/// One boss's bar.
#[derive(Component)]
pub(super) struct BossBar {
    enemy: Entity,
    fill: Entity,
}

pub(super) fn spawn_boss_bars(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: px(20),
            left: px(0),
            right: px(0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(6),
            ..default()
        },
        Visibility::Hidden,
        BossBars,
        Pickable::IGNORE,
    ));
}

/// Hangs a bar for every boss standing in the room being played, keeps it
/// to the boss's health, and takes it away once the boss is down, the room
/// is left, or the player has fallen.
pub(super) fn update_boss_bars(
    mut commands: Commands,
    screen: Res<State<GameScreen>>,
    mut roots: Query<(Entity, &mut Visibility), With<BossBars>>,
    enemies: Query<(Entity, &EnemyBody), Without<DeadEnemy>>,
    players: Query<&PlayerBody>,
    bars: Query<(Entity, &BossBar)>,
    mut fills: Query<(&mut Node, &mut BackgroundColor)>,
) {
    let Ok((root, mut visibility)) = roots.single_mut() else {
        return;
    };
    let shown = screen.get().shows_the_hud();
    *visibility = if shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    let fallen = players.iter().any(|player| player.dying_s.is_some());
    for (row, bar) in &bars {
        let standing = enemies
            .get(bar.enemy)
            .ok()
            .filter(|(_, enemy)| enemy.health > 0.0);
        let Some((_, enemy)) = standing.filter(|_| shown && !fallen) else {
            commands.entity(row).despawn();
            continue;
        };
        if let Ok((mut node, mut color)) = fills.get_mut(bar.fill) {
            node.width = percent(100.0 * (enemy.health / enemy.max_health).clamp(0.0, 1.0));
            color.0 = if enemy.armor > 0 {
                SHIELDED_HEALTH_BAR
            } else {
                HEALTH_BAR
            };
        }
    }
    if !shown || fallen {
        return;
    }
    for (entity, enemy) in &enemies {
        if enemy.behavior != "boss"
            || enemy.health <= 0.0
            || bars.iter().any(|(_, bar)| bar.enemy == entity)
        {
            continue;
        }
        let fill = commands
            .spawn((
                Node {
                    width: percent(100),
                    height: percent(100),
                    border_radius: BorderRadius::all(px(2)),
                    ..default()
                },
                BackgroundColor(if enemy.armor > 0 {
                    SHIELDED_HEALTH_BAR
                } else {
                    HEALTH_BAR
                }),
            ))
            .with_children(|fill| {
                for (top, bottom, height, color) in [
                    (px(0), Val::Auto, px(3), Color::srgba(1.0, 0.83, 0.65, 0.24)),
                    (Val::Auto, px(0), px(5), Color::srgba(0.0, 0.0, 0.0, 0.25)),
                ] {
                    fill.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0),
                            right: px(0),
                            top,
                            bottom,
                            height,
                            ..default()
                        },
                        BackgroundColor(color),
                    ));
                }
            })
            .id();
        let row = commands
            .spawn((
                Node {
                    width: px(BAR_WIDTH_PX),
                    height: px(BAR_HEIGHT_PX),
                    border: UiRect::all(px(3)),
                    padding: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(5)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.10, 0.035, 0.045)),
                BorderColor {
                    top: Color::srgb(0.57, 0.51, 0.43),
                    bottom: Color::srgb(0.22, 0.20, 0.20),
                    left: Color::srgb(0.39, 0.35, 0.30),
                    right: Color::srgb(0.39, 0.35, 0.30),
                },
                BossBar {
                    enemy: entity,
                    fill,
                },
            ))
            .add_child(fill)
            .with_children(|frame| {
                for fraction in [25, 50, 75] {
                    frame.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: percent(fraction),
                            top: px(2),
                            bottom: px(2),
                            width: px(1),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.03, 0.02, 0.025, 0.45)),
                    ));
                }
            })
            .id();
        commands.entity(root).add_child(row);
    }
}
