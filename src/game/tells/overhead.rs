//! What hangs over an enemy while a power has a hold on it, redrawn from its
//! state each frame, one row each in its power's colour:
//! - a burn, a bar emptying as it runs out;
//! - poison, a pip for each stack;
//! - chill, a bar filling toward the freeze, and once frozen a bar emptying
//!   as it thaws.

use super::*;
use crate::game::combat::{DeadEnemy, Powers};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum OverheadKind {
    BurnBar,
    PoisonPip(u8),
    ChillBar,
    FrozenBar,
}

/// One piece hung over `enemy`. A bar keeps the fullest value it has shown,
/// which is what it empties from: a mark renewed or a fresh wind-up fills
/// it again.
#[derive(Component)]
pub(crate) struct Overhead {
    pub(crate) enemy: Entity,
    pub(crate) kind: OverheadKind,
    full: f32,
}

/// How a piece is drawn this frame.
struct Piece {
    kind: OverheadKind,
    /// The middle of the piece.
    at: Vec2,
    size: Vec2,
    color: Color,
    /// The icon's sheet, or none for a plain bar.
    sheet: Option<&'static str>,
    /// For a bar, what is left of it, emptying from its right.
    left: Option<f32>,
}

/// How wide a bar is drawn, in world units.
const BAR_WIDTH: f32 = 34.0;
/// How far over the body the health bar stands (`feedback::update_health_bars`).
const HEALTH_BAR_RISE: f32 = 6.0;

pub(crate) fn update_overheads(
    mut commands: Commands,
    data: Res<GameData>,
    session: Res<RunSession>,
    sheets: Res<SpriteSheets>,
    enemies: Query<(Entity, &EnemyBody, &Transform), Without<DeadEnemy>>,
    mut overheads: Query<(Entity, &mut Overhead, &mut Transform, &mut Sprite), Without<EnemyBody>>,
) {
    let powers = Powers::of(&session, &data);
    let colors = &data.gameplay.statuses.colors;
    let mut standing = overheads
        .iter()
        .map(|(entity, overhead, ..)| ((overhead.enemy, overhead.kind), entity))
        .collect::<BTreeMap<_, _>>();
    for (enemy_entity, enemy, transform) in &enemies {
        if enemy.health <= 0.0 {
            continue;
        }
        let statuses = &enemy.statuses;
        let x = transform.translation.x;
        let health_bar_y = transform.translation.y + enemy.visible_top_offset + HEALTH_BAR_RISE;
        // Over the shield icons when there are any.
        let mut row_y = health_bar_y + if enemy.armor > 0 { 26.0 } else { 9.0 };
        let mut pieces = Vec::new();
        let mut bar = |kind, color: HexColor, left: f32, row_y: f32| {
            pieces.push(Piece {
                kind,
                at: Vec2::new(x, row_y),
                size: Vec2::new(BAR_WIDTH, 3.0),
                color: Color::from(color),
                sheet: None,
                left: Some(left),
            });
        };
        if statuses.burning() {
            bar(OverheadKind::BurnBar, colors.burn, statuses.burn_s, row_y);
            row_y += 6.0;
        }
        if statuses.frozen() {
            bar(
                OverheadKind::FrozenBar,
                colors.frozen,
                statuses.frozen_s,
                row_y,
            );
            row_y += 6.0;
        } else if statuses.chill > 0 {
            // It fills toward the freeze rather than emptying.
            let fraction = f32::from(statuses.chill) / f32::from(powers.freeze_at);
            pieces.push(Piece {
                kind: OverheadKind::ChillBar,
                at: Vec2::new(x - BAR_WIDTH * (1.0 - fraction) / 2.0, row_y),
                size: Vec2::new(BAR_WIDTH * fraction.min(1.0), 3.0),
                color: Color::from(colors.chill),
                sheet: None,
                left: None,
            });
            row_y += 6.0;
        }
        for stack in 0..statuses.poison {
            let span = 5.0;
            let first = x - span * (f32::from(statuses.poison) - 1.0) / 2.0;
            pieces.push(Piece {
                kind: OverheadKind::PoisonPip(stack),
                at: Vec2::new(first + span * f32::from(stack), row_y),
                size: Vec2::splat(3.0),
                color: Color::from(colors.poison),
                sheet: None,
                left: None,
            });
        }

        for piece in pieces {
            let key = (enemy_entity, piece.kind);
            let Some(entity) = standing.remove(&key) else {
                let sheet = piece
                    .sheet
                    .and_then(|key| sheets.0.get(key).map(|sheet| (key, sheet)));
                let mut sprite = match sheet {
                    Some((_, sheet)) => Sprite::from_atlas_image(
                        sheet.image.clone(),
                        TextureAtlas {
                            layout: sheet.layout.clone(),
                            index: 0,
                        },
                    ),
                    None => Sprite::from_color(Color::WHITE, Vec2::ONE),
                };
                sprite.color = piece.color;
                sprite.custom_size = Some(piece.size);
                let mut spawned = commands.spawn((
                    sprite,
                    Transform::from_xyz(piece.at.x, piece.at.y, 9.0),
                    Overhead {
                        enemy: enemy_entity,
                        kind: piece.kind,
                        full: piece.left.unwrap_or(0.0),
                    },
                    Unlit,
                    RoomEntity,
                ));
                // An icon that moves pops in and holds.
                if let Some((key, sheet)) = sheet
                    && sheet.frames > 1
                {
                    spawned.insert(AnimatedSprite {
                        sheet: key.to_owned(),
                        frame: 0,
                        frames: sheet.frames,
                        timer: Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating),
                        looping: false,
                    });
                }
                continue;
            };
            let Ok((_, mut overhead, mut transform, mut sprite)) = overheads.get_mut(entity) else {
                continue;
            };
            sprite.color = piece.color;
            let (at, size) = match piece.left {
                Some(left) => {
                    overhead.full = overhead.full.max(left);
                    let fraction = (left / overhead.full.max(f32::EPSILON)).clamp(0.0, 1.0);
                    (
                        Vec2::new(
                            piece.at.x - piece.size.x * (1.0 - fraction) / 2.0,
                            piece.at.y,
                        ),
                        Vec2::new(piece.size.x * fraction, piece.size.y),
                    )
                }
                None => (piece.at, piece.size),
            };
            sprite.custom_size = Some(size);
            transform.translation = at.extend(9.0);
        }
    }
    for entity in standing.into_values() {
        commands.entity(entity).despawn();
    }
}
