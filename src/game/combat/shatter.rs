//! A body of stone breaking as it dies (`EnemyDeath::Shatter`): it cracks,
//! flaring and trembling whole for a beat, then breaks into chunks cut out
//! of the very frame it is drawn on. The chunks mostly drop where they were,
//! nudged away from the blow, and crumble to dust where they land, unlike
//! a robot's wreckage, thrown to spin and bounce. Tuned from
//! `moments.enemy_exit.shatter` of `config/gameplay.yaml`.
//!
//! The pebbles the `heave` entrance spits out of the floor are rubble too,
//! and crumble the same way.

use super::*;
use crate::game::{
    collision::{PlatformSurface, Platforms},
    random::RandomState,
    world::RoomEntity,
};
use bevy::sprite::Anchor;
use std::f32::consts::TAU;

/// The least share of a chunk's pixels that must be drawn for it to be cut
/// out at all: the rest is the air about the body.
const SOLID_SHARE: f32 = 0.2;

/// A body cracked by the blow that downed it, to break once it has stood
/// its beat.
#[derive(Component)]
pub(in crate::game) struct Shattering {
    /// The way the blow went.
    along: Vec2,
    /// Where it stood, which it trembles about.
    x: f32,
    since_s: f32,
    broken: bool,
}

impl Shattering {
    pub(in crate::game) fn new(along: Vec2, x: f32) -> Self {
        Self {
            along: along.normalize_or_zero(),
            x,
            since_s: 0.0,
            broken: false,
        }
    }
}

/// A chunk of a broken body, or a pebble: how it flies and turns (radians
/// a second), how long since it set off, and since when it has lain
/// crumbling.
#[derive(Component)]
pub(in crate::game) struct Rubble {
    velocity: Vec2,
    spin: f32,
    /// How far its lowest point lies under its middle, which it lands on.
    radius: f32,
    scale: f32,
    age_s: f32,
    crumbling_from_s: Option<f32>,
}

impl Rubble {
    pub(in crate::game) fn new(velocity: Vec2, spin: f32, radius: f32, scale: f32) -> Self {
        Self {
            velocity,
            spin,
            radius,
            scale,
            age_s: 0.0,
            crumbling_from_s: None,
        }
    }
}

/// What breaking a body needs to cut it up.
#[derive(SystemParam)]
pub(in crate::game) struct ShatterAssets<'w> {
    sheets: Res<'w, SpriteSheets>,
    layouts: Res<'w, Assets<TextureAtlasLayout>>,
    images: Res<'w, Assets<Image>>,
    random: ResMut<'w, RandomState>,
}

/// The bodies downed to shatter.
type Cracked<'w, 's> = Query<
    'w,
    's,
    (
        &'static EnemyBody,
        &'static mut Shattering,
        &'static mut Transform,
        &'static mut Sprite,
        &'static AnimatedSprite,
        &'static Anchor,
    ),
    With<DeadEnemy>,
>;

/// Cracks every body downed to shatter, then breaks it once it has stood
/// its beat. Runs after `update_dead_enemies`, which would show the body
/// again.
pub(in crate::game) fn shatter_the_dead(
    (mut commands, time, data): (Commands, Res<Time>, Res<GameData>),
    mut assets: ShatterAssets,
    mut dead: Cracked,
) {
    let config = &data.gameplay.moments.enemy_exit.shatter;
    for (enemy, mut shattering, mut transform, mut sprite, animation, anchor) in &mut dead {
        if shattering.broken {
            sprite.color = sprite.color.with_alpha(0.0);
            continue;
        }
        shattering.since_s += time.delta_secs();
        if shattering.since_s < config.crack_s {
            // Cracked: lit from within and trembling, still whole.
            let crack = LinearRgba::from(Color::from(config.crack_color)) * 2.5;
            sprite.color = Color::from(crack.with_alpha(1.0));
            let side = if (shattering.since_s * 30.0).fract() < 0.5 {
                1.0
            } else {
                -1.0
            };
            transform.translation.x = shattering.x + side * config.tremble_h * H_WORLD_UNITS;
            continue;
        }
        shattering.broken = true;
        transform.translation.x = shattering.x;
        sprite.color = sprite.color.with_alpha(0.0);
        let Some(sheet) = assets.sheets.0.get(&animation.sheet) else {
            continue;
        };
        let Some(atlas) = sprite.texture_atlas.as_ref() else {
            continue;
        };
        let cell = assets
            .layouts
            .get(&sheet.layout)
            .and_then(|layout| layout.textures.get(atlas.index).copied());
        // The art is read where it is loaded on this side, so chunks of
        // air are left out; without it, only the hurtbox's width is cut.
        let image = assets
            .images
            .get(&sheet.image)
            .filter(|image| image.data.is_some());
        let scale = transform.scale.x;
        let facing = if sprite.flip_x { -1.0 } else { 1.0 };
        let frame = sheet.frame_size;
        // The middle of the frame in the world.
        let middle = transform.translation.truncate() - anchor.0 * frame * scale;
        let feet_y = enemy.home_y - enemy.feet_offset;
        let top_px = (frame.y * 0.5 - (enemy.home_y + enemy.visible_top_offset - middle.y) / scale)
            .clamp(0.0, frame.y);
        let (left_px, right_px) = if image.is_some() {
            (0.0, frame.x)
        } else {
            let half = enemy.hurtbox_size.x * 0.5 / scale;
            (frame.x * 0.5 - half, frame.x * 0.5 + half)
        };
        let cuts = |from: f32, to: f32, random: &mut RandomState| {
            let mut cuts = vec![from];
            let mut at = from;
            while at < to {
                at = (at + config.chunk_px * (0.7 + 0.6 * random.roll())).min(to);
                cuts.push(at.round());
            }
            cuts
        };
        let across = cuts(left_px, right_px, &mut assets.random);
        let down = cuts(top_px, frame.y, &mut assets.random);
        let z = transform.translation.z + 0.1;
        for (top, bottom) in down.iter().zip(down.iter().skip(1)) {
            for (left, right) in across.iter().zip(across.iter().skip(1)) {
                let rect = Rect::new(*left, *top, *right, *bottom);
                if rect.width() < 1.0 || rect.height() < 1.0 {
                    continue;
                }
                if let (Some(image), Some(cell)) = (image, cell)
                    && solid_share(
                        image,
                        cell.min + rect.min.as_uvec2(),
                        rect.size().as_uvec2(),
                    ) < SOLID_SHARE
                {
                    continue;
                }
                let local = Vec2::new(
                    (rect.center().x - frame.x * 0.5) * facing,
                    frame.y * 0.5 - rect.center().y,
                ) * scale;
                let radius = rect.size().max_element() * 0.5 * scale;
                let at = Vec2::new(
                    middle.x + local.x,
                    (middle.y + local.y).max(feet_y + radius),
                );
                // Nudged along the blow and out from the middle, the
                // higher ones a little harder; mostly they drop.
                let height = ((at.y - feet_y) / H_WORLD_UNITS).clamp(0.0, 1.5);
                let random = &mut assets.random;
                let out = local.x / (frame.x * 0.5 * scale).max(f32::EPSILON);
                let velocity = (shattering.along * (0.4 + 0.6 * random.roll())
                    + Vec2::new(0.5 * out + 0.4 * (random.roll() - 0.5), 0.0))
                    * config.push_h_s
                    * (0.5 + 0.5 * height)
                    + Vec2::Y * config.lift_h_s * random.roll();
                commands.spawn((
                    Sprite {
                        rect: Some(rect),
                        flip_x: sprite.flip_x,
                        ..Sprite::from_atlas_image(sheet.image.clone(), atlas.clone())
                    },
                    Transform::from_translation(at.extend(z)).with_scale(Vec3::splat(scale)),
                    Rubble::new(
                        velocity * H_WORLD_UNITS,
                        (random.roll() * 2.0 - 1.0) * config.spin_turns_s * TAU,
                        radius,
                        scale,
                    ),
                    RoomEntity,
                ));
            }
        }
        // A puff of dust off the whole body, and glints of crystal thrown
        // out of it.
        let height = enemy.feet_offset + enemy.visible_top_offset;
        let random = &mut assets.random;
        for _ in 0..config.dust {
            let from = Vec2::new(
                shattering.x + (random.roll() - 0.5) * enemy.hurtbox_size.x,
                feet_y + random.roll() * height,
            );
            let to = Vec2::new(
                from.x + (random.roll() - 0.5) * 1.6 * H_WORLD_UNITS,
                from.y.min(feet_y + 0.3 * H_WORLD_UNITS) + 0.1 * random.roll() * H_WORLD_UNITS,
            );
            motes::Mote::send(
                &mut commands,
                (from, to),
                (random.roll() - 0.5) * 0.8,
                false,
                (random.roll() * 0.1, 0.5 + 0.5 * random.roll()),
                Color::from(config.dust_color),
            );
        }
        for _ in 0..config.glints {
            let from = Vec2::new(shattering.x, feet_y + (0.3 + 0.5 * random.roll()) * height);
            let to = from
                + (shattering.along * 0.6
                    + Vec2::new(random.roll() - 0.5, 0.3 + random.roll()) * 0.9)
                    * H_WORLD_UNITS;
            motes::Mote::send(
                &mut commands,
                (from, to),
                (random.roll() - 0.5) * 1.5,
                false,
                (0.0, 0.3 + 0.3 * random.roll()),
                Color::from(config.glint_color),
            );
        }
    }
}

/// The share of the pixels of `size` from `min` on the image that are drawn.
fn solid_share(image: &Image, min: UVec2, size: UVec2) -> f32 {
    let (mut solid, mut all) = (0u32, 0u32);
    for y in min.y..min.y + size.y {
        for x in min.x..min.x + size.x {
            all += 1;
            if image
                .get_color_at(x, y)
                .is_ok_and(|color| color.alpha() > 0.5)
            {
                solid += 1;
            }
        }
    }
    solid as f32 / all.max(1) as f32
}

/// Drops the rubble: falling and turning until it lands, then lying and
/// crumbling away, puffing dust as it starts to.
pub(in crate::game) fn crumble_the_rubble(
    (mut commands, time, data): (Commands, Res<Time>, Res<GameData>),
    surfaces: Query<&PlatformSurface>,
    mut rubble: Query<(Entity, &mut Rubble, &mut Transform)>,
) {
    let config = &data.gameplay.moments.enemy_exit.shatter;
    let platforms = Platforms(surfaces.iter().collect());
    let delta_s = time.delta_secs();
    for (entity, mut piece, mut transform) in &mut rubble {
        piece.age_s += delta_s;
        // One still falling when its time is near up crumbles in the air.
        if piece.crumbling_from_s.is_none() && piece.age_s >= config.last_s - config.crumble_s {
            piece.crumbling_from_s = Some(piece.age_s);
        }
        if let Some(from_s) = piece.crumbling_from_s {
            let crumbled = ((piece.age_s - from_s) / config.crumble_s).max(0.0);
            if crumbled >= 1.0 {
                commands.entity(entity).despawn();
                continue;
            }
            // It sinks into a heap of dust as it goes.
            transform.scale = Vec3::new(
                piece.scale * (1.0 + 0.3 * crumbled),
                piece.scale * (1.0 - crumbled),
                1.0,
            );
            if piece.velocity == Vec2::ZERO {
                transform.translation.y -= piece.radius * crumbled * delta_s / config.crumble_s;
                continue;
            }
        }
        piece.velocity.y -= config.gravity_h_s2 * H_WORLD_UNITS * delta_s;
        let before = transform.translation.y - piece.radius;
        transform.translation += (piece.velocity * delta_s).extend(0.0);
        transform.rotate_z(piece.spin * delta_s);
        if piece.velocity.y >= 0.0 {
            continue;
        }
        let Some((_, floor)) = platforms.landing(
            transform.translation.x,
            before,
            transform.translation.y - piece.radius,
            0.0,
            false,
        ) else {
            continue;
        };
        // It lands and lies, and starts crumbling with a puff of dust.
        transform.translation.y = floor + piece.radius;
        piece.velocity = Vec2::ZERO;
        let side = if piece.spin >= 0.0 { 1.0 } else { -1.0 };
        piece.spin = 0.0;
        let landed_s = piece.age_s;
        piece
            .crumbling_from_s
            .get_or_insert(landed_s + config.lies_s);
        let at = transform.translation.truncate();
        motes::Mote::send(
            &mut commands,
            (at, at + Vec2::new(side * 0.2, 0.05) * H_WORLD_UNITS),
            0.0,
            false,
            (0.0, 0.3),
            Color::from(config.dust_color),
        );
    }
}
