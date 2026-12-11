//! A body of the dunes stripped away by the wind as it dies (`EnemyDeath::
//! Erode`). The killing blow seizes it in its pose for a beat; then the
//! wind, blowing the way the blow went, strips it off a grain at a time,
//! the side it was struck on first and the far side last, its rows going
//! unevenly so it leaves in streaks. Each grain flies off downwind as a
//! mote of sand that drifts and fades. Its glowing glass is not blown away:
//! it drops as small shards that knock once on the floor, lie glinting a
//! moment, then go dark and fade. Tuned from `moments.enemy_exit.erode` of
//! `config/gameplay.yaml`.
//!
//! The body is redrawn for it on an image of its own, cut from the frame it
//! was caught in, which loses its grains as they go. Its clock is its
//! corpse's (`DeadEnemy`), which the win holds still: the last body of a
//! fight stands seized until the win takes it (`room_won`).

use super::{drain::glows, *};
use crate::{
    data::{EmissiveConfig, ErodeExitConfig},
    game::{
        collision::{PlatformSurface, Platforms},
        random::RandomState,
        world::RoomEntity,
    },
};
use bevy::{
    asset::RenderAssetUsages,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    sprite::Anchor,
};

/// How much darker than its art a shard goes once its glint is spent.
const SHARD_DARK: f32 = 0.2;
/// How fast a mote of sand loses its speed, a share a second.
const SAND_DRAG: f32 = 1.5;

/// A body downed to be stripped by the wind blowing `wind` (-1 or 1 across
/// the world), and what it is made of once read.
#[derive(Component)]
pub(in crate::game) struct Eroding {
    wind: f32,
    read: bool,
    worn: Option<Worn>,
}

impl Eroding {
    /// The wind blows the way the blow went; one struck straight down or up
    /// is blown the way it was shoved, or right.
    pub(in crate::game) fn new(along: Vec2) -> Self {
        Self {
            wind: if along.x < 0.0 { -1.0 } else { 1.0 },
            read: false,
            worn: None,
        }
    }
}

/// A body as the wind wears it: its frame redrawn on an image of its own,
/// and the grains still on it, the last to go first in line.
struct Worn {
    image: Handle<Image>,
    grains: Vec<Grain>,
}

/// A square of a body's frame that goes at once: where on the image, where
/// about the body's origin (in its source pixels, up the world and facing
/// its way), its colour taken as a whole, whether it is glass, and how far
/// into the sweep it goes.
struct Grain {
    min: UVec2,
    size: UVec2,
    at: Vec2,
    color: Color,
    glass: bool,
    goes_at: f32,
}

/// A grain of sand blown off a body, drifting downwind and fading.
#[derive(Component)]
pub(in crate::game) struct SandMote {
    velocity: Vec2,
    size: f32,
    age_s: f32,
}

/// A shard of a body's glass: falling, knocking once on the floor, then
/// lying glinting until it goes dark and fades.
#[derive(Component)]
pub(in crate::game) struct GlassShard {
    velocity: Vec2,
    /// How far its lowest point lies under its middle, which it lands on.
    radius: f32,
    color: LinearRgba,
    knocked: bool,
    age_s: f32,
    lying_from_s: Option<f32>,
}

/// Reads a frame into its grains, `grain` source pixels wide: which of its
/// pixels are drawn, which glow (`glass`), and how far into the sweep each
/// goes when the wind blows `wind` across it and the body faces `facing`.
/// `ragged` is how much a row's own lead or lag counts against how far
/// across it lies; `row_seed` gives that for each row. The grains come
/// last to go first.
fn grains_of(
    pixel: impl Fn(u32, u32) -> Option<(Color, bool)>,
    (size, anchor, facing): (UVec2, Vec2, f32),
    (grain, wind, ragged): (u32, f32, f32),
    row_seed: impl Fn(u32) -> f32,
) -> Vec<Grain> {
    let mut grains = Vec::new();
    for top in (0..size.y).step_by(grain as usize) {
        for left in (0..size.x).step_by(grain as usize) {
            let extent = UVec2::new(grain.min(size.x - left), grain.min(size.y - top));
            let (mut sum, mut count, mut glass) = (Vec3::ZERO, 0, false);
            for y in top..top + extent.y {
                for x in left..left + extent.x {
                    if let Some((color, glows)) = pixel(x, y) {
                        sum += LinearRgba::from(color).to_vec3();
                        count += 1;
                        glass |= glows;
                    }
                }
            }
            if count == 0 {
                continue;
            }
            let middle = Vec2::new(left as f32, top as f32) + extent.as_vec2() * 0.5;
            let at = Vec2::new(
                (middle.x - size.x as f32 * 0.5) * facing,
                size.y as f32 * 0.5 - middle.y,
            ) - anchor * size.as_vec2();
            // From the side the wind comes from, 0, to the far side, 1.
            let across = (at.x * wind / size.x as f32 + 0.5).clamp(0.0, 1.0);
            grains.push(Grain {
                min: UVec2::new(left, top),
                size: extent,
                at,
                color: Color::from(LinearRgba::from_vec3(sum / count as f32)),
                glass,
                goes_at: across * (1.0 - ragged) + row_seed(top / grain) * ragged,
            });
        }
    }
    grains.sort_by(|a, b| b.goes_at.total_cmp(&a.goes_at));
    grains
}

/// What stripping a body needs besides itself.
#[derive(SystemParam)]
pub(in crate::game) struct ErodeAssets<'w> {
    sheets: Res<'w, SpriteSheets>,
    layouts: Res<'w, Assets<TextureAtlasLayout>>,
    images: ResMut<'w, Assets<Image>>,
    random: ResMut<'w, RandomState>,
}

/// The bodies downed to be stripped.
type Eroded<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Eroding,
        &'static DeadEnemy,
        &'static Transform,
        &'static mut Sprite,
        &'static AnimatedSprite,
        &'static Anchor,
    ),
>;

/// Strips every body downed to be: reads it as it goes down and redraws it
/// on an image of its own, then lets the wind take its grains as the sweep
/// reaches them, sand blown off downwind and glass dropped. Runs after
/// `update_dead_enemies`, which would show the body again.
pub(in crate::game) fn erode_the_dead(
    (mut commands, data): (Commands, Res<GameData>),
    mut assets: ErodeAssets,
    mut dead: Eroded,
) {
    let config = &data.gameplay.moments.enemy_exit.erode;
    let sand = Color::from(config.sand_color);
    for (entity, mut eroding, dead_enemy, transform, mut sprite, animation, anchor) in &mut dead {
        if !eroding.read {
            eroding.read = true;
            let wind = eroding.wind;
            eroding.worn = read(
                (entity, &sprite, &animation.sheet, anchor.0),
                (wind, config),
                &mut assets,
                &data.gameplay.lighting.emissive,
            )
            .map(|(image, frame, grains)| {
                commands.entity(entity).with_child((
                    Sprite {
                        image: image.clone(),
                        flip_x: sprite.flip_x,
                        ..default()
                    },
                    // A body is drawn about its origin, half an `Anchor` off
                    // the middle of its frame.
                    Transform::from_translation((-anchor.0 * frame).extend(0.01)),
                ));
                Worn { image, grains }
            });
        }
        let wind = eroding.wind;
        let Some(worn) = eroding.worn.as_mut() else {
            continue;
        };
        // The body itself is not drawn while its image stands in for it.
        sprite.color = sprite.color.with_alpha(0.0);
        let swept = (dead_enemy.timer.elapsed_secs() - config.hold_s) / config.sweep_s;
        let mut going = Vec::new();
        while let Some(grain) = worn.grains.pop_if(|grain| grain.goes_at <= swept) {
            going.push(grain);
        }
        if going.is_empty() {
            continue;
        }
        let Some(mut image) = assets.images.get_mut(&worn.image) else {
            continue;
        };
        let scale = transform.scale.x;
        let at = transform.translation.truncate();
        let z = transform.translation.z + 0.1;
        let random = &mut assets.random;
        let size = f32::from(config.grain_px);
        let width = image.width();
        for grain in going {
            for y in grain.min.y..grain.min.y + grain.size.y {
                for x in grain.min.x..grain.min.x + grain.size.x {
                    let alpha = ((y * width + x) * 4 + 3) as usize;
                    if let Some(alpha) = image.data.as_mut().and_then(|data| data.get_mut(alpha)) {
                        *alpha = 0;
                    }
                }
            }
            let from = at + grain.at * scale;
            if grain.glass {
                // Glass is too heavy for the wind: it drops where it was.
                let velocity =
                    Vec2::new(wind * 0.3 * random.roll(), 0.6 * random.roll()) * H_WORLD_UNITS;
                let color = LinearRgba::from(grain.color) * config.glint;
                commands.spawn((
                    Sprite::from_color(Color::from(color), Vec2::splat(size)),
                    Transform::from_translation(from.extend(z)).with_scale(Vec3::splat(scale)),
                    GlassShard {
                        velocity,
                        radius: size * 0.5 * scale,
                        color,
                        knocked: false,
                        age_s: 0.0,
                        lying_from_s: None,
                    },
                    RoomEntity,
                ));
                continue;
            }
            let velocity = Vec2::new(
                wind * config.streak_h_s * (0.5 + 0.5 * random.roll()),
                config.lift_h_s * (random.roll() * 2.0 - 1.0),
            ) * H_WORLD_UNITS;
            commands.spawn((
                Sprite::from_color(grain.color.mix(&sand, config.sand_tint), Vec2::splat(size)),
                Transform::from_translation(from.extend(z)).with_scale(Vec3::splat(scale)),
                SandMote {
                    velocity,
                    size,
                    age_s: 0.0,
                },
                RoomEntity,
            ));
        }
    }
}

/// Reads the frame a body was caught in into its grains, and redraws it on
/// an image of its own to be worn away. Nothing without the art loaded on
/// this side.
fn read(
    (entity, sprite, sheet, anchor): (Entity, &Sprite, &str, Vec2),
    (wind, config): (f32, &ErodeExitConfig),
    assets: &mut ErodeAssets,
    emissive: &EmissiveConfig,
) -> Option<(Handle<Image>, Vec2, Vec<Grain>)> {
    let sheet = assets.sheets.0.get(sheet)?;
    let atlas = sprite.texture_atlas.as_ref()?;
    let cell = *assets
        .layouts
        .get(&atlas.layout)?
        .textures
        .get(atlas.index)?;
    let art = assets
        .images
        .get(&sheet.image)
        .filter(|image| image.data.is_some())?;
    let size = cell.size();
    let pixel = |x: u32, y: u32| {
        art.get_color_at(cell.min.x + x, cell.min.y + y)
            .ok()
            .filter(|color| color.alpha() >= 0.5)
            .map(|color| (color, glows(color, emissive)))
    };
    let mut data = vec![0; (size.x * size.y * 4) as usize];
    for y in 0..size.y {
        for x in 0..size.x {
            if let Some((color, _)) = pixel(x, y) {
                let index = ((y * size.x + x) * 4) as usize;
                if let Some(slot) = data.get_mut(index..index + 4) {
                    slot.copy_from_slice(&color.to_srgba().to_u8_array());
                }
            }
        }
    }
    // Each body's rows lead and lag the sweep their own way.
    let seed = (entity.index_u32() % 97) as f32;
    let grains = grains_of(
        pixel,
        (size, anchor, if sprite.flip_x { -1.0 } else { 1.0 }),
        (u32::from(config.grain_px), wind, config.ragged),
        |row| {
            ((row as f32 * 12.989 + seed * 78.233).sin() * 43_758.547)
                .fract()
                .abs()
        },
    );
    let image = assets.images.add(Image::new(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ));
    Some((image, size.as_vec2(), grains))
}

/// Blows the sand off downwind, slowing and fading, and drops the glass:
/// falling, knocking once on the floor, then lying glinting until it goes
/// dark and fades.
pub(in crate::game) fn blow_the_sand(
    (mut commands, time, data): (Commands, Res<Time>, Res<GameData>),
    surfaces: Query<&PlatformSurface>,
    mut sand: Query<(Entity, &mut SandMote, &mut Transform, &mut Sprite), Without<GlassShard>>,
    mut glass: Query<(Entity, &mut GlassShard, &mut Transform, &mut Sprite), Without<SandMote>>,
) {
    let config = &data.gameplay.moments.enemy_exit.erode;
    let delta_s = time.delta_secs();
    for (entity, mut mote, mut transform, mut sprite) in &mut sand {
        mote.age_s += delta_s;
        let t = mote.age_s / config.mote_life_s;
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let slowing = (1.0 - SAND_DRAG * delta_s).max(0.0);
        mote.velocity *= slowing;
        transform.translation += (mote.velocity * delta_s).extend(0.0);
        // Drawn out along the wind the faster it goes.
        let speed_h = mote.velocity.x.abs() / H_WORLD_UNITS;
        sprite.custom_size = Some(Vec2::new(mote.size * (1.0 + speed_h), mote.size));
        sprite.color = sprite.color.with_alpha(1.0 - t * t);
    }
    let platforms = Platforms(surfaces.iter().collect());
    for (entity, mut shard, mut transform, mut sprite) in &mut glass {
        shard.age_s += delta_s;
        if let Some(from_s) = shard.lying_from_s {
            let lain_s = shard.age_s - from_s;
            let fading = (lain_s - config.shard_lie_s) / config.shard_fade_s;
            if fading >= 1.0 {
                commands.entity(entity).despawn();
                continue;
            }
            // It glints as it lies, then goes dark and fades.
            let glint = 1.0 + 0.5 * (lain_s * 14.0 + transform.translation.x).sin().max(0.0);
            let dark = fading.clamp(0.0, 1.0);
            let lit = 1.0 + (glint - 1.0) * (1.0 - dark);
            sprite.color = Color::from(shard.color * (lit * (1.0 - dark * (1.0 - SHARD_DARK))))
                .with_alpha(1.0 - dark);
            continue;
        }
        shard.velocity.y -= config.gravity_h_s2 * H_WORLD_UNITS * delta_s;
        let before = transform.translation.y - shard.radius;
        transform.translation += (shard.velocity * delta_s).extend(0.0);
        if shard.velocity.y >= 0.0 {
            continue;
        }
        let Some((_, floor)) = platforms.landing(
            transform.translation.x,
            before,
            transform.translation.y - shard.radius,
            0.0,
            false,
        ) else {
            continue;
        };
        transform.translation.y = floor + shard.radius;
        if shard.knocked {
            shard.velocity = Vec2::ZERO;
            shard.lying_from_s = Some(shard.age_s);
        } else {
            // It knocks once on the floor.
            shard.knocked = true;
            shard.velocity = Vec2::new(shard.velocity.x * 0.5, -shard.velocity.y * config.bounce);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame is read into grains, the side the wind comes from going
    /// first, its glowing pixels kept apart as glass, and air left out.
    #[test]
    fn the_wind_takes_a_frame_from_its_near_side_and_keeps_its_glass() {
        // A 4 by 2 frame: its left half drawn, a glowing pixel at its right
        // end, air between.
        let dark = Color::srgb(0.2, 0.15, 0.1);
        let glass = Color::srgb(0.5, 0.8, 1.0);
        let pixel = |x: u32, _y: u32| match x {
            0 | 1 => Some((dark, false)),
            3 => Some((glass, true)),
            _ => None,
        };
        for (wind, facing) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)] {
            let grains = grains_of(
                pixel,
                (UVec2::new(4, 2), Vec2::ZERO, facing),
                (1, wind, 0.0),
                |_| 0.0,
            );
            assert_eq!(grains.len(), 6, "the air is left out");
            assert_eq!(grains.iter().filter(|grain| grain.glass).count(), 2);
            let first = grains.last().expect("grains");
            let last = grains.first().expect("grains");
            assert!(
                first.at.x * wind < last.at.x * wind,
                "the near side goes first: {} then {}",
                first.at.x,
                last.at.x
            );
            // The glass stands on the right of the frame, mirrored when the
            // body faces left.
            let glass_x = grains.iter().find(|grain| grain.glass).map(|g| g.at.x);
            assert_eq!(glass_x, Some(1.5 * facing));
        }
    }
}
