//! Rips in the paper world open for its inhabitants and close behind them.
use super::*;
use crate::data::PaperTearConfig;

#[derive(Component)]
pub(super) struct TearPiece {
    center: Vec2,
    along: Vec2,
    normal: Vec2,
    offset: f32,
    side: f32,
    jagged: f32,
    opening: f32,
    edge: f32,
    length: f32,
    age: f32,
    duration: f32,
    z: f32,
}

/// The horizontal, vertical and diagonal rips echo the three paper bodies.
pub(super) fn tear(
    commands: &mut Commands,
    config: &PaperTearConfig,
    enemy: &EnemyBody,
    at: Vec2,
    duration: f32,
) {
    let name: &str = &enemy.type_id;
    let angle = if name.contains("scribe") {
        std::f32::consts::FRAC_PI_2
    } else if name.contains("inkwing") {
        std::f32::consts::FRAC_PI_4
    } else {
        0.0
    };
    let along = Vec2::from_angle(angle);
    let normal = along.perp();
    let center = at + Vec2::Y * (enemy.visible_top_offset - enemy.feet_offset) * 0.5;
    let length = config.length_h * H_WORLD_UNITS;
    let opening = config.opening_h * H_WORLD_UNITS;
    let edge = config.edge_h * H_WORLD_UNITS;
    let edge_color = if name.starts_with("vermilion_") {
        Color::from(config.vermilion)
    } else {
        Color::from(config.edge)
    };
    // Uneven segments make the torn edges read as paper rather than a portal.
    const SEGMENTS: usize = 13;
    for i in 0..SEGMENTS {
        let offset = (i as f32 + 0.5) / SEGMENTS as f32 - 0.5;
        let jagged = match i % 7 {
            0 => 0.35,
            1 => -0.25,
            2 => 0.18,
            3 => -0.4,
            4 => 0.22,
            5 => -0.1,
            _ => 0.3,
        };
        for side in [-1.0, 0.0, 1.0] {
            let z = if side == 0.0 { 2.9 } else { 3.2 };
            commands.spawn((
                Sprite::from_color(
                    if side == 0.0 {
                        Color::from(config.ink)
                    } else {
                        edge_color
                    },
                    Vec2::ONE,
                ),
                Transform::from_translation(center.extend(z)),
                TearPiece {
                    center,
                    along,
                    normal,
                    offset,
                    side,
                    jagged,
                    opening,
                    edge,
                    length: length / SEGMENTS as f32 + 1.0,
                    age: 0.0,
                    duration: duration.max(0.01),
                    z,
                },
                world::RoomEntity,
            ));
        }
    }
}

pub(super) fn move_tears(
    mut commands: Commands,
    time: Res<Time>,
    mut pieces: Query<(Entity, &mut TearPiece, &mut Transform, &mut Sprite)>,
) {
    for (entity, mut piece, mut transform, mut sprite) in &mut pieces {
        piece.age += time.delta_secs();
        let t = (piece.age / piece.duration).min(1.0);
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        // First the line tears outward, then its lips peel open and snap shut.
        let reach = (t / 0.2).min(1.0);
        let open = ((t - 0.15) / 0.2).clamp(0.0, 1.0) * ((0.95 - t) / 0.25).clamp(0.0, 1.0);
        let visible = (piece.offset.abs() * 2.0 <= reach) as u8 as f32;
        let taper = (1.0 - piece.offset.abs() * 1.7).max(0.12);
        let width = piece.opening * open * taper;
        let displacement = piece.side * (width * 0.5 + piece.edge * piece.jagged);
        transform.translation = (piece.center
            + piece.along * piece.offset * piece.length * SEGMENT_COUNT
            + piece.normal * displacement)
            .extend(piece.z);
        transform.rotation =
            Quat::from_rotation_z(piece.along.to_angle() + piece.side * piece.jagged * open * 0.25);
        sprite.custom_size = Some(Vec2::new(
            piece.length,
            if piece.side == 0.0 {
                width.max(2.0)
            } else {
                piece.edge * (0.5 + open)
            },
        ));
        sprite.color = sprite
            .color
            .with_alpha(visible * ((1.0 - t) * 12.0).min(1.0));
    }
}

const SEGMENT_COUNT: f32 = 13.0;

#[derive(Component)]
pub(super) struct Folding {
    scale: Vec3,
}
impl Folding {
    pub(super) fn new(scale: Vec3) -> Self {
        Self { scale }
    }
}

/// The caught pose folds flat into the closing tear.
pub(super) fn fold_the_dead(
    mut bodies: Query<(&Folding, &combat::DeadEnemy, &mut Transform, &mut Sprite)>,
) {
    for (fold, dead, mut transform, mut sprite) in &mut bodies {
        let t = dead.timer.fraction();
        let drawn_in = ((t - 0.18) / 0.6).clamp(0.0, 1.0);
        transform.scale = Vec3::new(
            fold.scale.x * (1.0 - drawn_in * 0.96),
            fold.scale.y * (1.0 - drawn_in * 0.25),
            fold.scale.z,
        );
        sprite.color = sprite.color.with_alpha((1.0 - drawn_in * 1.5).max(0.0));
    }
}
