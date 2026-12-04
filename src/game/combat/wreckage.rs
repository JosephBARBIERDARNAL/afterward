//! A body that breaks as it dies (`wreckage` of its type): on the frame its
//! dead clip stops drawing it, its pieces are thrown from where each sat on
//! it, spin, bounce on the floors until they settle, and fade where they lie.
//! Tuned from `wreckage` of `enemies/enemy_types.yaml`.

use super::*;
use crate::game::{
    collision::{PlatformSurface, Platforms},
    random::RandomState,
    world::RoomEntity,
};
use std::f32::consts::TAU;

/// How far a piece's lowest point lies under its middle, in its source
/// pixels: what it lands on.
const PIECE_RADIUS_PX: f32 = 3.0;

/// How far from the body's middle, in its source pixels, a piece is thrown
/// out at the full `spread_h_s`.
const SPREAD_PX: f32 = 20.0;

/// A dead body whose pieces have been thrown.
#[derive(Component)]
pub(in crate::game) struct Broken;

/// A piece thrown off a body: how it flies and turns (radians a second), and
/// how long since it was thrown. A piece that has settled no longer moves.
#[derive(Component)]
pub(in crate::game) struct Wreck {
    velocity: Vec2,
    spin: f32,
    age_s: f32,
}

/// The dead bodies whose pieces are yet to be thrown.
type Unbroken<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static EnemyBody,
        &'static Transform,
        &'static Sprite,
        &'static AnimatedSprite,
    ),
    (With<DeadEnemy>, Without<Broken>),
>;

/// Throws the pieces of every dead body whose dead clip has come to the frame
/// it breaks on.
pub(in crate::game) fn break_up_the_dead(
    (mut commands, data, sheets): (Commands, Res<GameData>, Res<SpriteSheets>),
    (mut random, mut sounds): (ResMut<RandomState>, ResMut<SoundQueue>),
    dead: Unbroken,
) {
    let motion = data.enemies.wreckage;
    for (entity, enemy, transform, sprite, animation) in &dead {
        let Some(wreckage) = data
            .enemies
            .types
            .get(&enemy.type_id)
            .and_then(|profile| profile.wreckage.as_ref())
        else {
            continue;
        };
        if animation.sheet != format!("{}_dead", enemy.type_id)
            || animation.frame < wreckage.break_frame
        {
            continue;
        }
        commands.entity(entity).insert(Broken);
        let Some(sheet) = sheets.0.get(&wreckage.sheet) else {
            continue;
        };
        sounds.push(SoundCue::Wreckage);
        let scale = transform.scale.x;
        let facing = if sprite.flip_x { -1.0 } else { 1.0 };
        let feet = transform.translation.truncate() - Vec2::Y * enemy.feet_offset;
        for (index, &[across, up]) in wreckage.pieces_px.iter().enumerate() {
            // Out from the middle the way it sat, the further out the
            // harder, shaken so the body bursts rather than splits in two;
            // and up, the higher on the body the harder.
            let side = (across * facing / SPREAD_PX + random.roll() - 0.5).clamp(-1.0, 1.0);
            let height = (up * scale / H_WORLD_UNITS).clamp(0.2, 1.0);
            let velocity = Vec2::new(
                side * motion.spread_h_s,
                motion.lift_h_s * (0.45 + 0.35 * height + 0.2 * random.roll()),
            ) * H_WORLD_UNITS;
            commands.spawn((
                Sprite {
                    flip_x: sprite.flip_x,
                    ..Sprite::from_atlas_image(
                        sheet.image.clone(),
                        TextureAtlas {
                            layout: sheet.layout.clone(),
                            index: index.min(sheet.frames.saturating_sub(1)),
                        },
                    )
                },
                Transform::from_translation(
                    (feet + Vec2::new(across * facing, up) * scale)
                        .extend(transform.translation.z + 0.1),
                )
                .with_scale(Vec3::splat(scale)),
                Wreck {
                    velocity,
                    spin: (random.roll() * 2.0 - 1.0) * motion.spin_turns_s * TAU,
                    age_s: 0.0,
                },
                RoomEntity,
            ));
        }
    }
}

/// Moves the pieces thrown: falling, bouncing on what they land on, settling,
/// and fading out once they have lain long enough.
pub(in crate::game) fn tumble_the_wreckage(
    (mut commands, time, data): (Commands, Res<Time>, Res<GameData>),
    surfaces: Query<&PlatformSurface>,
    mut pieces: Query<(Entity, &mut Wreck, &mut Transform, &mut Sprite)>,
) {
    let motion = data.enemies.wreckage;
    let platforms = Platforms(surfaces.iter().collect());
    let delta_s = time.delta_secs();
    for (entity, mut piece, mut transform, mut sprite) in &mut pieces {
        piece.age_s += delta_s;
        if piece.age_s >= motion.last_s {
            commands.entity(entity).despawn();
            continue;
        }
        sprite.color = sprite
            .color
            .with_alpha(((motion.last_s - piece.age_s) / motion.fade_s).min(1.0));
        if piece.velocity == Vec2::ZERO {
            continue;
        }
        piece.velocity.y -= motion.gravity_h_s2 * H_WORLD_UNITS * delta_s;
        let radius = PIECE_RADIUS_PX * transform.scale.y;
        let before = transform.translation.y - radius;
        transform.translation += (piece.velocity * delta_s).extend(0.0);
        transform.rotate_z(piece.spin * delta_s);
        if piece.velocity.y >= 0.0 {
            continue;
        }
        let Some((_, floor)) = platforms.landing(
            transform.translation.x,
            before,
            transform.translation.y - radius,
            0.0,
            false,
        ) else {
            continue;
        };
        transform.translation.y = floor + radius;
        let rebound = -piece.velocity.y * motion.bounce;
        if rebound < motion.settle_h_s * H_WORLD_UNITS {
            piece.velocity = Vec2::ZERO;
            piece.spin = 0.0;
        } else {
            piece.velocity = Vec2::new(piece.velocity.x * motion.slide, rebound);
            piece.spin *= motion.slide;
        }
    }
}
