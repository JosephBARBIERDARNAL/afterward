//! A boss's health, written across the top of the screen rather than hung
//! over its body: its name over a long bar, gold while armor holds. A boss
//! that splits stands one bar per body, stacked.

use super::*;
use crate::game::combat::{DeadEnemy, HEALTH_BAR, SHIELDED_HEALTH_BAR};

const BAR_WIDTH_PX: f32 = 420.0;
const BAR_HEIGHT_PX: f32 = 14.0;

/// The column at the top middle of the screen the bars stand in.
#[derive(Component)]
pub(super) struct BossBars;

/// One boss's row: its name over its bar.
#[derive(Component)]
pub(super) struct BossBar {
    enemy: Entity,
    fill: Entity,
}

pub(super) fn spawn_boss_bars(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: px(16),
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
                    ..default()
                },
                BackgroundColor(HEALTH_BAR),
            ))
            .id();
        let trough = commands
            .spawn((
                Node {
                    width: px(BAR_WIDTH_PX),
                    height: px(BAR_HEIGHT_PX),
                    border: UiRect::all(px(2)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.75)),
                BorderColor::all(Color::srgb(0.08, 0.08, 0.1)),
            ))
            .add_child(fill)
            .id();
        let name = commands
            .spawn((
                Text::new(enemy.type_id.replace('_', " ").to_uppercase()),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                TextShadow {
                    offset: Vec2::ONE,
                    color: Color::srgba(0.0, 0.0, 0.0, 0.8),
                },
                FontRole::Display,
            ))
            .id();
        let row = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(3),
                    ..default()
                },
                BossBar {
                    enemy: entity,
                    fill,
                },
            ))
            .add_children(&[name, trough])
            .id();
        commands.entity(root).add_child(row);
    }
}
