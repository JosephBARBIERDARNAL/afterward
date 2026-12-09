//! A body held up by the light of its glowing core (`EnemyDeath::Drain`),
//! the Marsh folk of Chapter 3. The killing blow seizes it in its pose; the
//! core drinks the light out of the rest of it, which darkens to a husk while
//! motes of its light are drawn in, and swells, flickering. Then it bursts
//! into shards of its own pixels and the husk crumbles to ash, both falling
//! as the shatter's rubble does. Tuned from `moments.enemy_exit.drain` of
//! `config/gameplay.yaml`.
//!
//! The `kindle` entrance plays it backwards (`entrances`): the core comes
//! first and pours its light into the husk, read the same way (`read_body`).

use super::*;
use crate::{
    data::EmissiveConfig,
    game::{random::RandomState, sprites::SpriteSheet, world::RoomEntity},
};
use bevy::{
    asset::RenderAssetUsages,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    sprite::Anchor,
};
use std::f32::consts::TAU;

/// Where the core flickers as it overloads, as a share of the drinking.
const FLICKER_FROM: f32 = 0.6;
/// How many times a second it flickers.
const FLICKER_HZ: f32 = 30.0;
/// How much brighter than its art the core burns as it flickers, and its
/// shards as they fly.
const OVERLOAD: f32 = 2.6;
const SHARD_GLOW: f32 = 1.5;

/// A body downed to be drained: how long since, what it is made of once
/// read, and the core drawn over it.
#[derive(Component)]
pub(in crate::game) struct Draining {
    since_s: f32,
    body: Option<Body>,
    core: Option<Entity>,
    read: bool,
    burst: bool,
}

impl Draining {
    pub(in crate::game) fn new() -> Self {
        Self {
            since_s: 0.0,
            body: None,
            core: None,
            read: false,
            burst: false,
        }
    }
}

/// What a frame of a body is made of: specks of its husk and, where it has
/// one, its glowing core. Points are about the body's origin, in its source
/// pixels, up the world and facing the way it does: as a child of the body
/// stands.
pub(in crate::game) struct Body {
    /// One speck of the husk for every square of it `ash_px` wide.
    pub(in crate::game) husk: Vec<(Vec2, Color)>,
    pub(in crate::game) core: Option<Core>,
}

/// The glowing pixels of a frame, cut out as an image of their own.
pub(in crate::game) struct Core {
    pub(in crate::game) image: Handle<Image>,
    pub(in crate::game) middle: Vec2,
    /// Its size, in source pixels, and its colour taken as a whole.
    pub(in crate::game) size: Vec2,
    pub(in crate::game) color: Color,
    /// Its pixels about its middle.
    pub(in crate::game) pixels: Vec<(Vec2, Color)>,
}

/// The core drawn over a body being drained, which swells and flickers.
#[derive(Component)]
pub(in crate::game) struct DrainedCore;

/// Reads the frame `sprite` shows of `sheet`, drawn about `anchor`: which of
/// its pixels glow (judged as the lighting judges them, `emissive`), cut out
/// into an image of their own, and specks of the rest. Nothing without the
/// art loaded on this side.
pub(in crate::game) fn read_body(
    (sprite, sheet, anchor): (&Sprite, &SpriteSheet, Vec2),
    layouts: &Assets<TextureAtlasLayout>,
    images: &mut Assets<Image>,
    emissive: &EmissiveConfig,
    ash_px: u16,
) -> Option<Body> {
    let atlas = sprite.texture_atlas.as_ref()?;
    let cell = *layouts.get(&atlas.layout)?.textures.get(atlas.index)?;
    let art = images
        .get(&sheet.image)
        .filter(|image| image.data.is_some())?;
    let size = sheet.frame_size;
    let facing = if sprite.flip_x { -1.0 } else { 1.0 };
    let local =
        |at: Vec2| Vec2::new((at.x - size.x * 0.5) * facing, size.y * 0.5 - at.y) - anchor * size;
    let (bright, saturated) = (
        emissive.brightness + emissive.softness * 0.5,
        emissive.saturation + emissive.softness * 0.5,
    );
    let step = u32::from(ash_px.max(1));
    let mut husk = Vec::new();
    let mut glowing = Vec::new();
    for y in 0..cell.height() {
        for x in 0..cell.width() {
            let Ok(color) = art.get_color_at(cell.min.x + x, cell.min.y + y) else {
                continue;
            };
            if color.alpha() < 0.5 {
                continue;
            }
            let [red, green, blue, _] = color.to_srgba().to_f32_array();
            let brightest = red.max(green).max(blue);
            let dullest = red.min(green).min(blue);
            if brightest >= bright && (brightest - dullest) / brightest.max(1e-4) >= saturated {
                glowing.push((UVec2::new(x, y), color));
            } else if x % step == 0 && y % step == 0 {
                husk.push((local(UVec2::new(x, y).as_vec2() + step as f32 * 0.5), color));
            }
        }
    }
    let core = (!glowing.is_empty()).then(|| {
        let (min, max) = glowing
            .iter()
            .fold((UVec2::MAX, UVec2::MIN), |(min, max), (at, _)| {
                (min.min(*at), max.max(*at))
            });
        let extent = max - min + 1;
        let mut data = vec![0; (extent.x * extent.y * 4) as usize];
        for (at, color) in &glowing {
            let at = *at - min;
            let index = ((at.y * extent.x + at.x) * 4) as usize;
            if let Some(pixel) = data.get_mut(index..index + 4) {
                pixel.copy_from_slice(&color.to_srgba().to_u8_array());
            }
        }
        let middle_px = (min + max + 1).as_vec2() * 0.5;
        let middle = local(middle_px);
        let sum = glowing
            .iter()
            .map(|(_, color)| LinearRgba::from(*color).to_vec3())
            .sum::<Vec3>();
        Core {
            image: images.add(Image::new(
                Extent3d {
                    width: extent.x,
                    height: extent.y,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                data,
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::default(),
            )),
            middle,
            size: extent.as_vec2(),
            color: Color::from(LinearRgba::from_vec3(sum / glowing.len() as f32)),
            pixels: glowing
                .iter()
                .map(|(at, color)| (local(at.as_vec2() + 0.5) - middle, *color))
                .collect(),
        }
    });
    Some(Body { husk, core })
}

/// What draining a body needs besides itself.
#[derive(SystemParam)]
pub(in crate::game) struct DrainAssets<'w> {
    sheets: Res<'w, SpriteSheets>,
    layouts: Res<'w, Assets<TextureAtlasLayout>>,
    images: ResMut<'w, Assets<Image>>,
    random: ResMut<'w, RandomState>,
}

/// The bodies downed to be drained.
type Drained<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static EnemyBody,
        &'static mut Draining,
        &'static Transform,
        &'static mut Sprite,
        &'static AnimatedSprite,
        &'static Anchor,
    ),
    With<DeadEnemy>,
>;

type DrainedCores = (With<DrainedCore>, Without<Draining>);

/// Drains every body downed to be: reads it as it goes down, darkens it
/// while its core drinks and swells, then bursts the core and crumbles the
/// husk. Runs after `update_dead_enemies`, which would show the body again.
pub(in crate::game) fn drain_the_dead(
    (mut commands, time, data): (Commands, Res<Time>, Res<GameData>),
    mut assets: DrainAssets,
    mut dead: Drained,
    mut cores: Query<(&mut Transform, &mut Sprite), DrainedCores>,
) {
    let config = &data.gameplay.moments.enemy_exit.drain;
    let husk_color = Color::from(config.husk_color);
    for (entity, enemy, mut draining, transform, mut sprite, animation, anchor) in &mut dead {
        if draining.burst {
            sprite.color = sprite.color.with_alpha(0.0);
            continue;
        }
        let scale = transform.scale.x;
        let at = transform.translation.truncate();
        if !draining.read {
            draining.read = true;
            draining.body = assets.sheets.0.get(&animation.sheet).and_then(|sheet| {
                read_body(
                    (&sprite, sheet, anchor.0),
                    &assets.layouts,
                    &mut assets.images,
                    &data.gameplay.lighting.emissive,
                    config.ash_px,
                )
            });
            if let Some(Body {
                husk,
                core: Some(core),
            }) = draining.body.as_ref()
            {
                let shown = Some(
                    commands
                        .spawn((
                            Sprite {
                                image: core.image.clone(),
                                flip_x: sprite.flip_x,
                                ..default()
                            },
                            Transform::from_translation(core.middle.extend(0.05)),
                            DrainedCore,
                            ChildOf(entity),
                        ))
                        .id(),
                );
                // Its light is drawn out of the husk into the core.
                let to = at + core.middle * scale;
                let random = &mut assets.random;
                for _ in 0..config.motes {
                    let Some((from, _)) = husk.get(random.index(husk.len())) else {
                        break;
                    };
                    let timing = (
                        random.roll() * config.drain_s * 0.4,
                        config.drain_s * (0.45 + 0.15 * random.roll()),
                    );
                    motes::Mote::send(
                        &mut commands,
                        (at + *from * scale, to),
                        (random.roll() - 0.5) * 1.4,
                        true,
                        timing,
                        core.color,
                    );
                }
                draining.core = shown;
            }
        }

        draining.since_s += time.delta_secs();
        let drunk = draining.since_s / config.drain_s;
        if drunk < 1.0 {
            sprite.color = Color::WHITE.mix(&husk_color, drunk.sqrt()).with_alpha(1.0);
            if let Some((mut core_transform, mut core_sprite)) =
                draining.core.and_then(|core| cores.get_mut(core).ok())
            {
                core_transform.scale = Vec3::splat(1.0 + config.swell * drunk * drunk);
                let flicker =
                    drunk >= FLICKER_FROM && (draining.since_s * FLICKER_HZ).fract() < 0.5;
                core_sprite.color = if flicker {
                    Color::from(LinearRgba::WHITE * OVERLOAD)
                } else {
                    Color::WHITE
                };
            }
            continue;
        }

        draining.burst = true;
        sprite.color = sprite.color.with_alpha(0.0);
        if let Some(core) = draining.core.take() {
            commands.entity(core).despawn();
        }
        let Some(body) = draining.body.take() else {
            continue;
        };
        let z = transform.translation.z + 0.1;
        let random = &mut assets.random;
        let middle = body
            .core
            .as_ref()
            .map_or(at, |core| at + core.middle * scale);
        // The husk crumbles where it stands, slumping a little.
        for (speck, color) in &body.husk {
            let velocity =
                Vec2::new((random.roll() - 0.5) * 0.8, random.roll() * 0.6) * H_WORLD_UNITS;
            commands.spawn((
                Sprite::from_color(
                    color.mix(&husk_color, 0.85),
                    Vec2::splat(f32::from(config.ash_px)),
                ),
                Transform::from_translation((at + *speck * scale).extend(z))
                    .with_scale(Vec3::splat(scale)),
                Rubble::new(velocity, 0.0, f32::from(config.ash_px) * 0.5 * scale, scale),
                RoomEntity,
            ));
        }
        let Some(core) = body.core else {
            continue;
        };
        // The core bursts: the moment holds and shakes, its light flares and
        // its pixels fly.
        let tall_h = (enemy.feet_offset + enemy.visible_top_offset) / H_WORLD_UNITS;
        commands.spawn(impact::Impact {
            freeze_s: config.burst_freeze_s,
            shake_h: config.burst_shake_h * tall_h,
            along: Vec2::ZERO,
            hold_s: 0.0,
        });
        lighting::flare(
            &mut commands,
            middle,
            &data.gameplay.lighting.lights.kill,
            Some(core.color),
        );
        let [red, green, _] = core.color.to_srgba().to_f32_array_no_alpha();
        play_effect(
            &mut commands,
            &assets.sheets,
            if red > green {
                "crimson_marsh_orb_burst"
            } else {
                "marsh_orb_burst"
            },
            middle.extend(z + 0.05),
            core.size.max_element() * (1.0 + config.swell) * 2.0 * scale / H_WORLD_UNITS,
            false,
        );
        for (pixel, color) in &core.pixels {
            let out = pixel.normalize_or(Vec2::from_angle(random.roll() * TAU));
            let velocity = (out * config.push_h_s * (0.4 + 0.6 * random.roll())
                + Vec2::Y * config.lift_h_s * random.roll())
                * H_WORLD_UNITS;
            commands.spawn((
                Sprite::from_color(
                    Color::from(LinearRgba::from(*color) * SHARD_GLOW),
                    Vec2::ONE,
                ),
                Transform::from_translation(
                    (middle + *pixel * scale * (1.0 + config.swell)).extend(z),
                )
                .with_scale(Vec3::splat(scale)),
                Rubble::new(
                    velocity,
                    (random.roll() * 2.0 - 1.0) * TAU,
                    0.5 * scale,
                    scale,
                ),
                RoomEntity,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame's glowing pixels are cut out as its core, the rest read as
    /// specks of husk, both about the body's origin and facing its way.
    #[test]
    fn a_frame_splits_into_its_glowing_core_and_its_husk() {
        let (dark, jade) = ([48, 55, 64, 255], [78, 204, 163, 255]);
        // An 8 by 8 frame: a dark body over its lower half, two glowing
        // pixels at the top right, and air elsewhere.
        let mut data = vec![0; 8 * 8 * 4];
        for y in 4..8 {
            for x in 0..8 {
                data.splice((y * 8 + x) * 4..(y * 8 + x) * 4 + 4, dark);
            }
        }
        for x in [6, 7] {
            data.splice((8 + x) * 4..(8 + x) * 4 + 4, jade);
        }
        let mut images = Assets::<Image>::default();
        let image = images.add(Image::new(
            Extent3d {
                width: 8,
                height: 8,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        ));
        let mut layouts = Assets::<TextureAtlasLayout>::default();
        let layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(8),
            1,
            1,
            None,
            None,
        ));
        let sheet = SpriteSheet {
            image: image.clone(),
            layout: layout.clone(),
            frame_size: Vec2::splat(8.0),
            frames: 1,
            fps: 1.0,
        };
        let emissive = EmissiveConfig {
            brightness: 0.34,
            saturation: 0.5,
            softness: 0.2,
            gain: 1.0,
        };
        for flip_x in [false, true] {
            let sprite = Sprite {
                image: image.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: layout.clone(),
                    index: 0,
                }),
                flip_x,
                ..default()
            };
            let body = read_body(
                (&sprite, &sheet, Vec2::ZERO),
                &layouts,
                &mut images,
                &emissive,
                2,
            )
            .expect("the art is loaded");
            let facing = if flip_x { -1.0 } else { 1.0 };
            let core = body.core.expect("two pixels glow");
            assert_eq!(core.pixels.len(), 2);
            assert_eq!(core.size, Vec2::new(2.0, 1.0));
            assert_eq!(core.middle, Vec2::new(3.0 * facing, 2.5));
            assert_eq!(
                images
                    .get(&core.image)
                    .and_then(|cut| cut.get_color_at(1, 0).ok())
                    .map(|color| color.to_srgba().to_u8_array()),
                Some(jade),
                "the core is cut out into an image of its own"
            );
            // One speck for every two-pixel square of the dark half.
            assert_eq!(body.husk.len(), 8);
            assert!(body.husk.iter().all(|(at, _)| at.y < 0.0));
        }
    }
}
