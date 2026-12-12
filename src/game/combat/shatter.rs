//! A body of stone and crystal breaking as it dies (`EnemyDeath::Shatter`).
//! The blow cracks it: fault lines of light run out over it from the wound
//! while it trembles, whole. Then it breaks along them into angular shards
//! of the very frame it is drawn on, flashing as they part, with splinters of
//! ice and grit thrown out of the wound and dust billowing off it. The shards
//! fall, knock once on the floor, lie a beat and crumble away, unlike a
//! robot's wreckage, thrown in its own cut pieces to spin and bounce. Tuned
//! from `moments.enemy_exit.shatter` of `config/gameplay.yaml`.
//!
//! The pebbles the `heave` entrance spits out of the floor are rubble too,
//! and crumble the same way.

use super::*;
use crate::game::{
    collision::{PlatformSurface, Platforms},
    random::RandomState,
    world::RoomEntity,
};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    sprite::Anchor,
};
use std::f32::consts::TAU;

/// The least share of a shard that must be drawn for it to break off at all:
/// the rest of the frame is the air about the body.
const SOLID_SHARE: f32 = 0.25;
/// How long a shard flashes the crack's colour as it parts.
const FLASH_S: f32 = 0.14;
/// How much of the dust clips shows through: a haze, not a wall.
const DUST_ALPHA: f32 = 0.6;
/// How thick a fault line is, in the body's source pixels.
const CRACK_PX: f32 = 1.0;

/// A body cracked by the blow that downed it, to break once it has stood
/// its beat.
#[derive(Component)]
pub(in crate::game) struct Shattering {
    /// The way the blow went.
    along: Vec2,
    /// Where it stood, which it trembles about.
    x: f32,
    since_s: f32,
    /// The shards it will break into, in the pixels of its frame (down from
    /// its top), and where the wound is among them; worked out as it cracks.
    fracture: Option<Fracture>,
    broken: bool,
}

impl Shattering {
    pub(in crate::game) fn new(along: Vec2, x: f32) -> Self {
        Self {
            along: along.normalize_or_zero(),
            x,
            since_s: 0.0,
            fracture: None,
            broken: false,
        }
    }
}

struct Fracture {
    shards: Vec<Vec<Vec2>>,
    wound: Vec2,
    /// The fault lines drawn over the body while it stands cracked.
    cracks: Vec<Entity>,
}

/// A fault line running over a cracked body, shown once the crack has run
/// `reached` of its way out from the wound.
#[derive(Component)]
pub(in crate::game) struct FaultLine {
    reached: f32,
}

/// The wear a body of stone shows as it is worn down, before it breaks: the
/// fault lines of its fracture, opened a few at a time where each blow
/// lands.
#[derive(Component)]
pub(in crate::game) struct Weathered {
    lines: Vec<WearLine>,
}

/// One fault line of a body's wear: from `from` to `to` of its frame, and
/// how long since it opened, if it has.
struct WearLine {
    entity: Entity,
    from: Vec2,
    to: Vec2,
    open_s: Option<f32>,
}

#[cfg(test)]
impl Weathered {
    pub(in crate::game) fn lines(&self) -> impl Iterator<Item = Entity> + '_ {
        self.lines.iter().map(|line| line.entity)
    }
}

/// A blow that landed on a body of stone and left it standing, the way it
/// went: the wear opens where it went in.
#[derive(Component)]
pub(in crate::game) struct Chipped {
    pub(in crate::game) along: Vec2,
}

/// A shard of a broken body, a splinter, grit or a pebble: how it flies and
/// turns (radians a second), how long since it set off, and since when it
/// crumbles.
#[derive(Component)]
pub(in crate::game) struct Rubble {
    velocity: Vec2,
    spin: f32,
    /// How far its lowest point lies under its middle, which it lands on.
    radius: f32,
    scale: f32,
    age_s: f32,
    crumbling_from_s: Option<f32>,
    /// A shard flashes as it parts, and puffs dust where it lands.
    shard: Option<Handle<ColorMaterial>>,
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
            shard: None,
        }
    }
}

/// What breaking a body needs to read it, and to throw its pieces.
#[derive(SystemParam)]
pub(in crate::game) struct ShatterArt<'w> {
    sheets: Res<'w, SpriteSheets>,
    layouts: Res<'w, Assets<TextureAtlasLayout>>,
    images: Res<'w, Assets<Image>>,
}

#[derive(SystemParam)]
pub(in crate::game) struct ShatterAssets<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<ColorMaterial>>,
    random: ResMut<'w, RandomState>,
}

/// The bodies downed to shatter.
type Cracked<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static EnemyBody,
        &'static mut Shattering,
        &'static mut Transform,
        &'static mut Sprite,
        &'static AnimatedSprite,
        &'static Anchor,
        Option<&'static Weathered>,
    ),
    With<DeadEnemy>,
>;

/// How a body's frame lies: its source pixels, how it is drawn, and which
/// of its pixels are drawn at all.
struct Frame<'a> {
    size: Vec2,
    /// The frame's cell on its sheet, and the sheet's size, for the shards'
    /// art.
    cell: URect,
    sheet_size: Vec2,
    sheet: Handle<Image>,
    /// The art as loaded on this side, where it is: without it, every pixel
    /// of the hurtbox's width counts as drawn.
    image: Option<&'a Image>,
    scale: f32,
    facing: f32,
    /// Where its middle stands in the world.
    middle: Vec2,
}

impl<'a> Frame<'a> {
    /// The frame `sprite` shows of the sheet `key`, for a body standing at
    /// `at` at `scale`, drawn about `anchor`.
    fn read(
        art: &'a ShatterArt,
        sprite: &Sprite,
        key: &str,
        at: Vec2,
        scale: f32,
        anchor: Vec2,
    ) -> Option<Self> {
        let sheet = art.sheets.0.get(key)?;
        let atlas = sprite.texture_atlas.as_ref()?;
        let layout = art.layouts.get(&atlas.layout)?;
        Some(Self {
            size: sheet.frame_size,
            cell: *layout.textures.get(atlas.index)?,
            sheet_size: layout.size.as_vec2(),
            sheet: sheet.image.clone(),
            image: art
                .images
                .get(&sheet.image)
                .filter(|image| image.data.is_some()),
            scale,
            facing: if sprite.flip_x { -1.0 } else { 1.0 },
            middle: at - anchor * sheet.frame_size * scale,
        })
    }

    /// The part of the frame the body stands in, from the top of it down.
    fn body(&self, enemy: &EnemyBody) -> Rect {
        let top = (self.size.y * 0.5
            - (enemy.home_y + enemy.visible_top_offset - self.middle.y) / self.scale)
            .clamp(0.0, self.size.y - 1.0);
        let half = if self.image.is_some() {
            self.size.x * 0.5
        } else {
            enemy.hurtbox_size.x * 0.5 / self.scale
        };
        Rect::new(
            self.size.x * 0.5 - half,
            top,
            self.size.x * 0.5 + half,
            self.size.y,
        )
    }

    /// Where a blow going `along` went into the body: on the side it came
    /// from. The frame is drawn the way the body faces, and measured down
    /// from its top.
    fn wound(&self, enemy: &EnemyBody, along: Vec2) -> Vec2 {
        let region = self.body(enemy);
        region.center() + Vec2::new(-along.x * self.facing, along.y) * region.half_size() * 0.45
    }

    fn drawn(&self, at: Vec2) -> bool {
        let Some(image) = self.image else {
            return true;
        };
        let at = at.clamp(Vec2::ZERO, self.size - 1.0).as_uvec2() + self.cell.min;
        image
            .get_color_at(at.x, at.y)
            .is_ok_and(|color| color.alpha() > 0.5)
    }

    /// A point of the frame in the world.
    fn world(&self, at: Vec2) -> Vec2 {
        self.middle + self.local(at) * self.scale
    }

    /// A point of the frame about the middle of the frame, in its pixels,
    /// facing the way the body does, up the world.
    fn local(&self, at: Vec2) -> Vec2 {
        Vec2::new(
            (at.x - self.size.x * 0.5) * self.facing,
            self.size.y * 0.5 - at.y,
        )
    }
}

/// Cracks every body downed to shatter, then breaks it once it has stood
/// its beat. Runs after `update_dead_enemies`, which would show the body
/// again.
pub(in crate::game) fn shatter_the_dead(
    (mut commands, time, data): (Commands, Res<Time>, Res<GameData>),
    (art, mut assets, mut sounds): (ShatterArt, ShatterAssets, ResMut<SoundQueue>),
    mut dead: Cracked,
    mut faults: Query<(&FaultLine, &mut Transform), Without<DeadEnemy>>,
) {
    let config = &data.gameplay.moments.enemy_exit.shatter;
    for (entity, enemy, mut shattering, mut transform, mut sprite, animation, anchor, weathered) in
        &mut dead
    {
        if shattering.broken {
            sprite.color = sprite.color.with_alpha(0.0);
            continue;
        }
        let scale = transform.scale.x;
        let at = Vec2::new(shattering.x, transform.translation.y);
        let Some(frame) = Frame::read(&art, &sprite, &animation.sheet, at, scale, anchor.0) else {
            continue;
        };
        if shattering.fracture.is_none() {
            // The blow's own cracks run out over the wear it showed, which
            // stays on it until it breaks.
            let worn = weathered
                .map(|weathered| {
                    commands.entity(entity).remove::<Weathered>();
                    weathered.lines.iter().map(|line| line.entity).collect()
                })
                .unwrap_or_default();
            let fracture = fracture(
                &frame,
                enemy,
                shattering.along,
                config.shard_px,
                &mut assets.random,
            );
            let glow = Color::from(
                (LinearRgba::from(Color::from(config.crack_color)) * 1.4).with_alpha(0.85),
            );
            let cracks = fault_lines(&mut commands, entity, &frame, anchor.0, &fracture, glow);
            shattering.fracture = Some(Fracture {
                cracks: [cracks, worn].concat(),
                ..fracture
            });
        }

        shattering.since_s += time.delta_secs();
        let cracked = shattering.since_s / config.crack_s.max(f32::EPSILON);
        if cracked < 1.0 {
            // It stands whole, trembling, while the fault lines run out over
            // it from the wound.
            for crack in shattering
                .fracture
                .iter()
                .flat_map(|fracture| &fracture.cracks)
            {
                if let Ok((fault, mut line)) = faults.get_mut(*crack) {
                    line.scale.x = ((cracked * 1.4 - fault.reached) / 0.25).clamp(0.0, 1.0);
                }
            }
            let side = if (shattering.since_s * 30.0).fract() < 0.5 {
                1.0
            } else {
                -1.0
            };
            transform.translation.x =
                shattering.x + side * config.tremble_h * H_WORLD_UNITS * cracked;
            // Lit a little from within as it gives.
            sprite.color = Color::WHITE
                .mix(&Color::from(config.crack_color), 0.35 * cracked)
                .with_alpha(1.0);
            continue;
        }

        shattering.broken = true;
        transform.translation.x = shattering.x;
        sprite.color = sprite.color.with_alpha(0.0);
        let Some(fracture) = shattering.fracture.take() else {
            continue;
        };
        for crack in &fracture.cracks {
            commands.entity(*crack).despawn();
        }
        let along = shattering.along;
        let z = transform.translation.z + 0.1;
        let feet_y = enemy.home_y - enemy.feet_offset;
        throw_the_shards(
            &mut commands,
            &mut assets,
            config,
            &frame,
            &fracture,
            (along, feet_y, z),
        );
        let wound = frame.world(fracture.wound);
        // It bursts: the rock breaks with a sound of its own, the moment
        // holds and shakes, the heavier the body the harder, and the crystal
        // lights the room as it goes.
        sounds.push_at(SoundCue::Shatter, transform.translation.x);
        let tall_h = (enemy.feet_offset + enemy.visible_top_offset) / H_WORLD_UNITS;
        commands.spawn(impact::Impact {
            freeze_s: config.burst_freeze_s,
            shake_h: config.burst_shake_h * tall_h,
            along,
            hold_s: 0.0,
        });
        lighting::flare(
            &mut commands,
            wound,
            &data.gameplay.lighting.lights.kill,
            Some(Color::from(config.crack_color)),
        );
        throw_the_splinters(&mut commands, &mut assets, config, wound, along, z, scale);
        // Dust bursts off the floor where it stood, and rises off it.
        for (key, size_h) in [
            ("vfx_dust_land", config.dust_h),
            ("vfx_dust_jump", config.dust_h * 1.3),
        ] {
            dust(
                &mut commands,
                &art.sheets,
                key,
                Vec3::new(
                    shattering.x,
                    feet_y + size_h * 0.5 * H_WORLD_UNITS,
                    z + 0.05,
                ),
                (size_h, along.x < 0.0),
                Color::from(config.dust_color),
            );
        }
    }
}

/// Works out where a body breaks: shards gathered about the wound, smaller
/// there, larger away from it, each a convex piece of the frame cut by the
/// points it lies nearest. Pieces of air are left out.
fn fracture(
    frame: &Frame,
    enemy: &EnemyBody,
    along: Vec2,
    shard_px: f32,
    random: &mut RandomState,
) -> Fracture {
    let region = frame.body(enemy);
    let wound = frame.wound(enemy, along);
    let solid = |at: Vec2| frame.drawn(at);
    let pick = |random: &mut RandomState, near: bool| {
        for _ in 0..10 {
            let at = if near {
                wound
                    + Vec2::from_angle(random.roll() * TAU) * shard_px * 1.6 * random.roll().sqrt()
            } else {
                region.min + region.size() * Vec2::new(random.roll(), random.roll())
            };
            let at = at.clamp(region.min, region.max);
            if solid(at) {
                return Some(at);
            }
        }
        None
    };
    let count = usize::try_from(
        (region.width().min(frame.size.x) * region.height() / (shard_px * shard_px)).round() as i64,
    )
    .unwrap_or(0)
    .clamp(8, 40);
    let seeds = (0..count)
        .filter_map(|index| pick(random, index * 5 < count * 2))
        .collect::<Vec<_>>();
    let corners = vec![
        region.min,
        Vec2::new(region.max.x, region.min.y),
        region.max,
        Vec2::new(region.min.x, region.max.y),
    ];
    let shards = seeds
        .iter()
        .map(|seed| {
            seeds
                .iter()
                .filter(|other| *other != seed)
                .fold(corners.clone(), |shard, other| {
                    clip(shard, (*seed + *other) * 0.5, *other - *seed)
                })
        })
        .filter(|shard| shard.len() >= 3 && solid_share(shard, &solid) >= SOLID_SHARE)
        .collect();
    Fracture {
        shards,
        wound,
        cracks: Vec::new(),
    }
}

/// What of a convex `shape` lies on the near side of the line through `at`
/// across `normal`.
fn clip(shape: Vec<Vec2>, at: Vec2, normal: Vec2) -> Vec<Vec2> {
    let side = |point: Vec2| (point - at).dot(normal);
    let mut kept = Vec::with_capacity(shape.len() + 1);
    for (point, next) in shape.iter().zip(shape.iter().cycle().skip(1)) {
        let (point, next) = (point, *next);
        let (here, there) = (side(*point), side(next));
        if here <= 0.0 {
            kept.push(*point);
        }
        if (here < 0.0) != (there < 0.0) && (here - there).abs() > f32::EPSILON {
            kept.push(*point + (next - *point) * (here / (here - there)));
        }
    }
    kept
}

/// The middle of a shape, as the average of its corners.
fn centroid(shape: &[Vec2]) -> Vec2 {
    shape.iter().sum::<Vec2>() / shape.len().max(1) as f32
}

/// The share of a convex shape whose pixels are drawn, sampled every other
/// pixel.
fn solid_share(shape: &[Vec2], solid: &impl Fn(Vec2) -> bool) -> f32 {
    let (min, max) = shape
        .iter()
        .fold((Vec2::MAX, Vec2::MIN), |(min, max), point| {
            (min.min(*point), max.max(*point))
        });
    let inside = |at: Vec2| {
        shape
            .iter()
            .zip(shape.iter().cycle().skip(1))
            .all(|(point, next)| (*next - *point).perp_dot(at - *point) >= 0.0)
    };
    let (mut drawn, mut all) = (0u32, 0u32);
    let mut y = min.y + 1.0;
    while y < max.y {
        let mut x = min.x + 1.0;
        while x < max.x {
            let at = Vec2::new(x, y);
            if inside(at) {
                all += 1;
                if solid(at) {
                    drawn += 1;
                }
            }
            x += 2.0;
        }
        y += 2.0;
    }
    drawn as f32 / all.max(1) as f32
}

/// The fault lines along the shards' edges where the body is drawn, and how
/// far out from the wound each lies, from 0 to 1.
fn fault_segments(frame: &Frame, fracture: &Fracture) -> Vec<(Vec2, Vec2, f32)> {
    let reach = fracture
        .shards
        .iter()
        .flatten()
        .map(|point| point.distance(fracture.wound))
        .fold(1.0, f32::max);
    fracture
        .shards
        .iter()
        .flat_map(|shard| shard.iter().zip(shard.iter().cycle().skip(1)))
        .filter(|(from, to)| from.distance(**to) >= 2.0 && runs_over(frame, **from, **to))
        .map(|(from, to)| {
            let reached = from
                .distance(fracture.wound)
                .min(to.distance(fracture.wound))
                / reach;
            (*from, *to, reached)
        })
        .collect()
}

/// Whether a line of the frame runs over the body as it is drawn there.
fn runs_over(frame: &Frame, from: Vec2, to: Vec2) -> bool {
    [0.2, 0.5, 0.8]
        .iter()
        .all(|share| frame.drawn(from.lerp(to, *share)))
}

/// Where a line from `from` to `to` of the frame stands on the body drawn
/// about `anchor`: about its origin, in its own pixels, which its scale is
/// its own.
fn line_on(frame: &Frame, anchor: Vec2, (from, to): (Vec2, Vec2)) -> Transform {
    let way = frame.local(to) - frame.local(from);
    Transform::from_translation((frame.local(from) - anchor * frame.size).extend(0.05))
        .with_rotation(Quat::from_rotation_z(way.to_angle()))
}

/// Draws the fault lines over the cracked body, each to run out once the
/// crack reaches it.
fn fault_lines(
    commands: &mut Commands,
    body: Entity,
    frame: &Frame,
    anchor: Vec2,
    fracture: &Fracture,
    color: Color,
) -> Vec<Entity> {
    fault_segments(frame, fracture)
        .into_iter()
        .map(|(from, to, reached)| {
            let line = commands
                .spawn((
                    Sprite::from_color(color, Vec2::new(from.distance(to), CRACK_PX)),
                    Anchor::CENTER_LEFT,
                    line_on(frame, anchor, (from, to)).with_scale(Vec3::new(0.0, 1.0, 1.0)),
                    FaultLine { reached },
                ))
                .id();
            commands.entity(body).add_child(line);
            line
        })
        .collect()
}

/// Breaks the body into its shards: each a piece of the frame it was drawn
/// on, flashing as it parts, flung out from the wound, hardest nearest it.
fn throw_the_shards(
    commands: &mut Commands,
    assets: &mut ShatterAssets,
    config: &crate::data::ShatterExitConfig,
    frame: &Frame,
    fracture: &Fracture,
    (along, feet_y, z): (Vec2, f32, f32),
) {
    let wound = frame.world(fracture.wound);
    let reach = fracture
        .shards
        .iter()
        .map(|shard| frame.world(centroid(shard)).distance(wound))
        .fold(f32::EPSILON, f32::max);
    let flash = LinearRgba::from(Color::from(config.crack_color)) * 2.0;
    for shard in &fracture.shards {
        let middle = centroid(shard);
        let positions = shard
            .iter()
            .map(|point| ((frame.local(*point) - frame.local(middle)) * frame.scale).extend(0.0))
            .collect::<Vec<_>>();
        let uvs = shard
            .iter()
            .map(|point| ((frame.cell.min.as_vec2() + *point) / frame.sheet_size).to_array())
            .collect::<Vec<_>>();
        let radius = positions
            .iter()
            .map(|point| point.truncate().length())
            .fold(0.0, f32::max);
        // A fan from the first corner, wound the way it is drawn.
        let mut indices = Vec::new();
        for corner in 1..u32::try_from(shard.len()).unwrap_or(0).saturating_sub(1) {
            if frame.facing > 0.0 {
                indices.extend([0, corner + 1, corner]);
            } else {
                indices.extend([0, corner, corner + 1]);
            }
        }
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(indices));
        let material = assets.materials.add(ColorMaterial {
            color: Color::from(flash.with_alpha(1.0)),
            alpha_mode: bevy::sprite_render::AlphaMode2d::Blend,
            texture: Some(frame.sheet.clone()),
            ..default()
        });
        // None starts in the floor, or it would never land on it.
        let at = frame.world(middle);
        let at = Vec2::new(at.x, at.y.max(feet_y + radius));
        let random = &mut assets.random;
        let near = 1.0 - at.distance(wound) / reach;
        let out = (at - wound).normalize_or(Vec2::Y);
        let velocity = ((out * (0.3 + 0.4 * near) + along * (0.6 + 0.8 * near)) * config.push_h_s
            + Vec2::new(
                (random.roll() - 0.5) * 0.6,
                config.lift_h_s * (0.3 + 0.7 * random.roll()),
            ))
            * H_WORLD_UNITS;
        commands.spawn((
            Mesh2d(assets.meshes.add(mesh)),
            MeshMaterial2d(material.clone()),
            Transform::from_translation(at.extend(z)),
            Rubble {
                shard: Some(material),
                ..Rubble::new(
                    velocity,
                    (random.roll() * 2.0 - 1.0) * config.spin_turns_s * TAU,
                    radius,
                    1.0,
                )
            },
            RoomEntity,
        ));
    }
}

/// Throws splinters of ice and grit out of the wound, faster and further
/// than the shards.
fn throw_the_splinters(
    commands: &mut Commands,
    assets: &mut ShatterAssets,
    config: &crate::data::ShatterExitConfig,
    wound: Vec2,
    along: Vec2,
    z: f32,
    scale: f32,
) {
    let splinter = assets.meshes.add(Triangle2d::new(
        Vec2::new(0.0, 2.6),
        Vec2::new(-0.9, -1.3),
        Vec2::new(1.0, -0.9),
    ));
    let ice = assets.materials.add(ColorMaterial::from(Color::from(
        (LinearRgba::from(Color::from(config.splinter_color)) * 1.6).with_alpha(1.0),
    )));
    let random = &mut assets.random;
    let fling = |random: &mut RandomState, hard: f32| {
        (along * (0.6 + 0.6 * random.roll())
            + Vec2::new((random.roll() - 0.5) * 1.6, 0.4 + random.roll()))
            * config.push_h_s
            * hard
            * H_WORLD_UNITS
    };
    for _ in 0..config.splinters {
        let size = scale * (0.8 + 0.8 * random.roll());
        commands.spawn((
            Mesh2d(splinter.clone()),
            MeshMaterial2d(ice.clone()),
            Transform::from_translation(wound.extend(z + 0.02))
                .with_rotation(Quat::from_rotation_z(random.roll() * TAU))
                .with_scale(Vec3::splat(size)),
            Rubble::new(
                fling(random, 1.7),
                (random.roll() * 2.0 - 1.0) * config.spin_turns_s * 3.0 * TAU,
                1.3 * size,
                size,
            ),
            RoomEntity,
        ));
    }
    for _ in 0..config.grit {
        commands.spawn((
            Sprite::from_color(Color::from(config.grit_color), Vec2::splat(1.5)),
            Transform::from_translation(wound.extend(z + 0.01)).with_scale(Vec3::splat(scale)),
            Rubble::new(fling(random, 1.3), 0.0, 0.75 * scale, scale),
            RoomEntity,
        ));
    }
}

/// Plays a dust clip `size_h` tall at `at`, mirrored when asked, in the
/// stone's own dust colour.
fn dust(
    commands: &mut Commands,
    sheets: &SpriteSheets,
    key: &str,
    at: Vec3,
    (size_h, flip_x): (f32, bool),
    color: Color,
) {
    if let Some(played) = play_effect(commands, sheets, key, at, size_h, flip_x) {
        commands
            .entity(played)
            .entry::<Sprite>()
            .and_modify(move |mut sprite| sprite.color = color.with_alpha(DUST_ALPHA));
    }
}

/// Drops the rubble: falling and turning, knocking once on what it lands on
/// and settling, then lying a beat and crumbling away; a shard flashes as it
/// parts and puffs dust where it first lands.
pub(in crate::game) fn crumble_the_rubble(
    (mut commands, time, data): (Commands, Res<Time>, Res<GameData>),
    (sheets, mut materials): (Res<SpriteSheets>, ResMut<Assets<ColorMaterial>>),
    surfaces: Query<&PlatformSurface>,
    mut rubble: Query<(Entity, &mut Rubble, &mut Transform)>,
) {
    let config = &data.gameplay.moments.enemy_exit.shatter;
    let platforms = Platforms(surfaces.iter().collect());
    let delta_s = time.delta_secs();
    let flash = Color::from(config.crack_color);
    for (entity, mut piece, mut transform) in &mut rubble {
        piece.age_s += delta_s;
        if let Some(material) = piece.shard.as_ref()
            && piece.age_s <= FLASH_S * 2.0
            && let Some(mut material) = materials.get_mut(material)
        {
            let lit = (1.0 - piece.age_s / FLASH_S).max(0.0);
            material.color = Color::from(LinearRgba::from(flash) * (1.0 + lit))
                .mix(&Color::WHITE, 1.0 - lit)
                .with_alpha(1.0);
        }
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
        if piece.velocity == Vec2::ZERO {
            continue;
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
        transform.translation.y = floor + piece.radius;
        let rebound = -piece.velocity.y * config.bounce;
        let first = piece.crumbling_from_s.is_none();
        if rebound > 1.5 * H_WORLD_UNITS {
            // It knocks once on the floor and skids.
            piece.velocity = Vec2::new(piece.velocity.x * 0.5, rebound);
            piece.spin *= 0.5;
        } else {
            piece.velocity = Vec2::ZERO;
            piece.spin = 0.0;
            let landed_s = piece.age_s;
            piece
                .crumbling_from_s
                .get_or_insert(landed_s + config.lies_s);
        }
        // A shard puffs dust off the floor where it first lands, the more
        // the larger it is.
        if first && piece.shard.is_some() {
            let size_h = (piece.radius / H_WORLD_UNITS).clamp(0.1, 0.3);
            dust(
                &mut commands,
                &sheets,
                "vfx_dust_land",
                Vec3::new(
                    transform.translation.x,
                    floor + size_h * 0.5 * H_WORLD_UNITS,
                    transform.translation.z + 0.05,
                ),
                (size_h, piece.velocity.x < 0.0),
                Color::from(config.dust_color),
            );
        }
    }
}

/// The living bodies of stone, the wear they show, and the blow that just
/// landed on them.
type Wearing<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static EnemyBody,
        &'static Transform,
        &'static Sprite,
        &'static AnimatedSprite,
        &'static Anchor,
        Option<&'static mut Weathered>,
        Option<&'static Chipped>,
    ),
    Without<DeadEnemy>,
>;

/// The fault lines the wear draws.
type WearLines<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Sprite),
    (Without<EnemyBody>, Without<FaultLine>),
>;

/// Wears cracks into a body of stone where each blow lands on it: the fault
/// lines nearest the wound open, more of them the harder it was hit,
/// flashing as they open and settling as they stay. They show only where
/// the body is drawn on the frame it is drawn on, following it as it moves.
pub(in crate::game) fn weather_the_stone(
    (mut commands, time, data): (Commands, Res<Time>, Res<GameData>),
    (art, mut random): (ShatterArt, ResMut<RandomState>),
    mut bodies: Wearing,
    mut lines: WearLines,
) {
    let config = &data.gameplay.moments.enemy_exit.shatter;
    let flash = LinearRgba::from(Color::from(config.crack_color)) * 2.5;
    let settled = Color::from(config.crack_color).with_alpha(config.wear_alpha);
    for (entity, enemy, transform, sprite, animation, anchor, weathered, chipped) in &mut bodies {
        let Some(frame) = Frame::read(
            &art,
            sprite,
            &animation.sheet,
            transform.translation.truncate(),
            transform.scale.x,
            anchor.0,
        ) else {
            continue;
        };
        // Its fracture is worked out from the first blow, and kept.
        let mut built = None;
        if let (Some(chipped), None) = (chipped, weathered.as_ref()) {
            let fracture = fracture(&frame, enemy, chipped.along, config.shard_px, &mut random);
            let lines = fault_segments(&frame, &fracture)
                .into_iter()
                .map(|(from, to, _)| {
                    let line = commands
                        .spawn((
                            Sprite::from_color(
                                settled.with_alpha(0.0),
                                Vec2::new(from.distance(to), CRACK_PX),
                            ),
                            Anchor::CENTER_LEFT,
                            line_on(&frame, anchor.0, (from, to)),
                        ))
                        .id();
                    commands.entity(entity).add_child(line);
                    WearLine {
                        entity: line,
                        from,
                        to,
                        open_s: None,
                    }
                })
                .collect();
            built = Some(Weathered { lines });
        }
        let wear = match (built.as_mut(), weathered) {
            (Some(built), _) => built,
            (None, Some(weathered)) => weathered.into_inner(),
            (None, None) => continue,
        };
        if let Some(chipped) = chipped {
            commands.entity(entity).remove::<Chipped>();
            // As many open as it has lost, and at least a couple a blow,
            // nearest where this one went in.
            let worn = 1.0 - enemy.health / enemy.max_health.max(f32::EPSILON);
            let total = wear.lines.len() as f32;
            let open = wear
                .lines
                .iter()
                .filter(|line| line.open_s.is_some())
                .count();
            let wanted = usize::try_from((total * worn * config.wear_spread).ceil() as i64)
                .unwrap_or(0)
                .max(open + 2);
            let wound = frame.wound(enemy, chipped.along);
            let near = |line: &WearLine| line.from.lerp(line.to, 0.5).distance(wound);
            let mut closed = wear
                .lines
                .iter_mut()
                .filter(|line| line.open_s.is_none())
                .collect::<Vec<_>>();
            closed.sort_by(|a, b| near(a).total_cmp(&near(b)));
            for line in closed.into_iter().take(wanted.saturating_sub(open)) {
                line.open_s = Some(0.0);
            }
        }
        let delta_s = time.delta_secs();
        for line in &mut wear.lines {
            let Ok((mut placed, mut drawn)) = lines.get_mut(line.entity) else {
                continue;
            };
            *placed = line_on(&frame, anchor.0, (line.from, line.to));
            let Some(open_s) = line.open_s.as_mut() else {
                continue;
            };
            *open_s += delta_s;
            let lit = (1.0 - *open_s / config.wear_flash_s.max(f32::EPSILON)).max(0.0);
            drawn.color = if runs_over(&frame, line.from, line.to) {
                Color::from(flash.with_alpha(1.0)).mix(&settled, 1.0 - lit)
            } else {
                settled.with_alpha(0.0)
            };
        }
        if let Some(built) = built {
            commands.entity(entity).insert(built);
        }
    }
}
