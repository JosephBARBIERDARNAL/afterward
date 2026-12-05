//! The city the screens standing over no room are drawn over — the main menu,
//! the screen a run ends on — and that a crossing into a new chapter streaks
//! across: the backdrop of `effects.skyline.room`, panning
//! slowly by, the far towers crawling and the near ones passing, with the lit
//! windows breathing as they do behind a room.
//!
//! It is laid once, under one root kept on the camera and exactly covering the
//! viewport, behind everything while a menu stands over it and in front of the
//! room while a crossing into a new chapter does.

use super::*;
use crate::data::{Backdrop, ProfileLayer, TextureFiltering};
use bevy::image::ImageLoaderSettings;

/// Behind everything else the camera draws.
const SKYLINE_Z: f32 = -100.0;
/// In front of it instead, while a crossing into a new chapter stands the
/// city over the room.
const VEIL_Z: f32 = 50.0;

/// How opaque the skyline stands in front of the room: 0 while the room is in
/// the clear, 1 while the city covers it (crossing into a new chapter).
#[derive(Resource, Default)]
pub(in crate::game) struct SkylineVeil(pub(in crate::game) f32);
/// How far apart its layers stand, from the sky to the dark veil over them.
const LAYER_STEP_Z: f32 = 0.1;

/// The root every piece of the skyline hangs from, and the materials it fades
/// in and out with the veil.
#[derive(Component)]
pub(super) struct Skyline {
    /// Each layer's material and how opaque it is drawn while the skyline is
    /// whole.
    materials: Vec<(Handle<CityLightsMaterial>, f32)>,
    /// How opaque it was last drawn, so a material is only touched when that
    /// changes.
    opacity: f32,
}

/// One tile of a layer: which of the tiles laid side by side it is, how wide
/// a tile is, and how fast its layer slides, in world units per second.
#[derive(Component)]
pub(super) struct SkylineTile {
    slot: f32,
    width: f32,
    speed: f32,
}

/// Lays the skyline, hidden until a screen stands over it.
pub(super) fn spawn_the_skyline(
    mut commands: Commands,
    data: Res<GameData>,
    asset_server: Res<AssetServer>,
    mut assets: ShaderAssets,
) {
    let config = &data.gameplay.effects.skyline;
    let Some(room) = data.rooms.get(&config.room) else {
        return;
    };
    let view = Vec2::new(
        data.gameplay.viewport_width_h(),
        data.gameplay.viewport.height_h,
    ) * H_WORLD_UNITS;
    // As the room mixes its backdrop (`world::draw_room`): the skies it draws
    // blended in equal parts, a plain colour being a sky one view in size,
    // then the layers of every profile dealt from the furthest to the nearest.
    struct Layer<'a> {
        image: Option<(&'a str, TextureFiltering)>,
        color: Color,
        tile: Vec2,
        parallax: f32,
        /// The room's own `layer_drift`, in H per second, rightwards.
        drift: f32,
    }
    let mut skies = Vec::new();
    let mut scenery = Vec::new();
    for backdrop in &room.background_profiles {
        match backdrop {
            Backdrop::Profile(name) => {
                let Some(profile) = data.backgrounds.profiles.get(name) else {
                    continue;
                };
                let tile = Vec2::new(profile.tile_width_h(), profile.tile_h) * H_WORLD_UNITS;
                if room.shows_layer(name, ProfileLayer::Sky) {
                    skies.push(Layer {
                        image: Some((profile.backdrop.as_str(), profile.filtering)),
                        color: Color::WHITE.with_alpha(room.layer_opacity(name, ProfileLayer::Sky)),
                        tile,
                        parallax: 0.0,
                        drift: room.layer_drift(name, ProfileLayer::Sky),
                    });
                }
                scenery.extend(
                    profile
                        .layers
                        .iter()
                        .enumerate()
                        .filter(|(index, _)| room.shows_layer(name, ProfileLayer::Scenery(*index)))
                        .map(|(index, layer)| Layer {
                            image: Some((layer.asset.as_str(), profile.filtering)),
                            color: Color::WHITE
                                .with_alpha(room.layer_opacity(name, ProfileLayer::Scenery(index))),
                            tile,
                            parallax: layer.parallax,
                            drift: room.layer_drift(name, ProfileLayer::Scenery(index)),
                        }),
                );
            }
            Backdrop::Color(color) => skies.push(Layer {
                image: None,
                color: Color::from(*color),
                tile: view,
                parallax: 0.0,
                drift: 0.0,
            }),
        }
    }
    for (drawn, sky) in skies.iter_mut().enumerate() {
        sky.color = sky.color.with_alpha(sky.color.alpha() / (drawn + 1) as f32);
    }
    scenery.sort_by(|first, second| first.parallax.total_cmp(&second.parallax));
    // As the room draws its backdrop: the haze of its chapter's mood
    // thickest over the sky and thinnest over the nearest layer drawn.
    let mood = data.gameplay.lighting.mood(room.chapter_id);
    let nearest = scenery
        .last()
        .map_or(1.0, |layer| layer.parallax)
        .max(f32::EPSILON);
    let haze_at = |parallax: f32| {
        let thickness = mood.haze_far + (mood.haze_near - mood.haze_far) * (parallax / nearest);
        Color::from(mood.haze).with_alpha(thickness.clamp(0.0, 1.0))
    };

    let mut materials = Vec::new();
    let mut tiles = Vec::new();
    for (depth, layer) in skies.into_iter().chain(scenery).enumerate() {
        let image = layer
            .image
            .map_or_else(Handle::default, |(asset, filtering)| {
                asset_server
                    .load_builder()
                    .with_settings(move |settings: &mut ImageLoaderSettings| {
                        settings.sampler = filtering.into();
                    })
                    .load(asset.to_string())
            });
        let alpha = layer.color.alpha();
        let material = assets.city_lights.add(CityLightsMaterial::new(
            image,
            layer.color,
            depth,
            &data.gameplay.effects.city_lights,
            haze_at(layer.parallax),
        ));
        // Enough tiles side by side to cover the view wherever the slide
        // stands.
        let slots = (view.x / layer.tile.x).ceil() as i32 + 1;
        for slot in -1..slots {
            tiles.push((
                Mesh2d(assets.quad.0.clone()),
                MeshMaterial2d(material.clone()),
                Transform::from_xyz(0.0, 0.0, depth as f32 * LAYER_STEP_Z)
                    .with_scale(layer.tile.extend(1.0)),
                SkylineTile {
                    slot: slot as f32,
                    width: layer.tile.x,
                    // The pan slides leftwards, the room's drift rightwards.
                    speed: (config.drift_h_s * layer.parallax - layer.drift) * H_WORLD_UNITS,
                },
            ));
        }
        materials.push((material, alpha));
    }
    // The dark veil over the layers, so the menus stand out against them:
    // drawn as a layer is, so the lighting pass takes it for the backdrop.
    let veil = assets.city_lights.add(CityLightsMaterial::new(
        Handle::default(),
        Color::BLACK.with_alpha(config.dim),
        materials.len(),
        &data.gameplay.effects.city_lights,
        Color::NONE,
    ));
    tiles.push((
        Mesh2d(assets.quad.0.clone()),
        MeshMaterial2d(veil.clone()),
        Transform::from_xyz(0.0, 0.0, (materials.len() + 1) as f32 * LAYER_STEP_Z)
            .with_scale(view.extend(1.0)),
        SkylineTile {
            slot: 0.0,
            width: view.x,
            speed: 0.0,
        },
    ));
    materials.push((veil, config.dim));
    commands
        .spawn((
            Transform::from_xyz(0.0, 0.0, SKYLINE_Z),
            Visibility::Hidden,
            Skyline {
                materials,
                opacity: 1.0,
            },
        ))
        .with_children(|root| {
            for tile in tiles {
                root.spawn(tile);
            }
        });
}

/// Shows the skyline under the screens that stand over no room, wherever the
/// camera was left standing — and stands it in front of the room instead
/// while the veil is up.
pub(in crate::game) fn show_the_skyline(
    screen: Res<State<GameScreen>>,
    settings_return: Res<SettingsReturn>,
    veil: Res<SkylineVeil>,
    mut materials: ResMut<Assets<CityLightsMaterial>>,
    camera: Query<&Transform, (With<RoomCamera>, Without<Skyline>)>,
    mut roots: Query<(&mut Transform, &mut Visibility, &mut Skyline)>,
) {
    let Ok(camera) = camera.single() else {
        return;
    };
    // The main menu's own scene covers it there.
    let over_the_skyline = settings_return.over_the_skyline(*screen.get())
        && !settings_return.over_the_title(*screen.get());
    let (depth, opacity) = if veil.0 > 0.0 {
        (VEIL_Z, veil.0)
    } else {
        (SKYLINE_Z, 1.0)
    };
    for (mut transform, mut visibility, mut skyline) in &mut roots {
        transform.translation = camera.translation.truncate().extend(depth);
        *visibility = if over_the_skyline || veil.0 > 0.0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        // Bit for bit: the materials are only touched when it moved.
        if skyline.opacity.to_bits() != opacity.to_bits() {
            skyline.opacity = opacity;
            for (handle, alpha) in &skyline.materials {
                if let Some(mut material) = materials.get_mut(handle) {
                    material.set_opacity(alpha * opacity);
                }
            }
        }
    }
}

/// Slides every layer on at its own pace, wrapping a tile round once it has
/// slid a whole tile's width.
pub(in crate::game) fn slide_the_skyline(
    time: Res<Time>,
    mut tiles: Query<(&mut Transform, &SkylineTile)>,
) {
    let elapsed_s = time.elapsed_secs();
    for (mut transform, tile) in &mut tiles {
        let slid = (elapsed_s * tile.speed).rem_euclid(tile.width);
        transform.translation.x = tile.slot * tile.width - slid;
    }
}
