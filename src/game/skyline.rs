//! The city the screens standing over no room are drawn over — the main menu,
//! the screen a run ends on — and that a crossing into a new chapter streaks
//! across: the backdrop of the menus' chapter (`MenusChapter`), panning
//! slowly by, the far towers crawling and the near ones passing, with the lit
//! windows breathing as they do behind a room.
//!
//! It is laid once, under one root kept on the camera and exactly covering the
//! viewport, behind everything while a menu stands over it and in front of the
//! room while a crossing into a new chapter does.

use super::*;
use crate::data::{Backdrop, LayerAnimation, ProfileLayer, TextureFiltering};
use bevy::image::ImageLoaderSettings;

/// Behind everything else the camera draws.
const SKYLINE_Z: f32 = -100.0;
/// Where a crossing into a new chapter stands that chapter's city instead:
/// over the room.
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

/// The skyline of the chapter being entered, standing over the new room for
/// as long as the crossing into it lasts. The menus' own has none of this.
#[derive(Component)]
pub(super) struct CrossedSkyline;

/// One tile of a layer: which of the tiles laid side by side it is, how wide
/// a tile is, how far it slides before it is wrapped round, and how fast its
/// layer slides, in world units per second.
#[derive(Component)]
pub(super) struct SkylineTile {
    slot: f32,
    width: f32,
    turn: f32,
    speed: f32,
}

/// The chapter the menus' skyline draws, drawn as the game opens; none
/// before, which reads as `effects.skyline.chapter`.
#[derive(Resource, Default)]
pub(in crate::game) struct MenusChapter(Option<u8>);

impl MenusChapter {
    pub(in crate::game) fn id(&self, data: &GameData) -> u8 {
        self.0.unwrap_or(data.gameplay.effects.skyline.chapter)
    }
}

/// Lays the menus' skyline, hidden until a screen stands over it: that of
/// `effects.skyline.chapter`, or, once a game saved on this machine has
/// cleared `rooms_to_show` rooms of a chapter after it, that of one of those
/// drawn at random.
pub(super) fn spawn_the_skyline(
    mut commands: Commands,
    (data, save): (Res<GameData>, Res<PlayerSave>),
    mut random: ResMut<RandomState>,
    asset_server: Res<AssetServer>,
    mut assets: ShaderAssets,
) {
    let config = &data.gameplay.effects.skyline;
    let reached = save
        .chapters_reached(config.rooms_to_show)
        .into_iter()
        .filter(|chapter_id| *chapter_id > config.chapter && data.chapters.contains_key(chapter_id))
        .collect::<Vec<_>>();
    let chapter_id = if reached.is_empty() {
        config.chapter
    } else {
        reached
            .get(random.index(reached.len()))
            .copied()
            .unwrap_or(config.chapter)
    };
    commands.insert_resource(MenusChapter(Some(chapter_id)));
    lay_the_skyline(&mut commands, &data, &asset_server, &mut assets, chapter_id);
}

/// Lays the skyline of the chapter a crossing leads into, hidden until the
/// crossing raises its veil. `update_the_crossing` takes it away.
pub(super) fn spawn_the_crossed_skyline(
    mut commands: Commands,
    data: Res<GameData>,
    asset_server: Res<AssetServer>,
    mut assets: ShaderAssets,
    crossing: Res<Crossing>,
) {
    let Some(chapter_id) = crossing.into_chapter else {
        return;
    };
    let skyline = lay_the_skyline(&mut commands, &data, &asset_server, &mut assets, chapter_id);
    commands
        .entity(skyline)
        .insert((CrossedSkyline, RoomEntity));
}

/// Lays a chapter's skyline, hidden, and gives its root.
fn lay_the_skyline(
    commands: &mut Commands,
    data: &GameData,
    asset_server: &AssetServer,
    assets: &mut ShaderAssets,
    chapter_id: u8,
) -> Entity {
    let config = &data.gameplay.effects.skyline;
    let chapter = data.chapter(chapter_id);
    let look = &chapter.look;
    let view = Vec2::new(
        data.gameplay.viewport_width_h(),
        data.gameplay.viewport.height_h,
    ) * H_WORLD_UNITS;
    // As a room mixes its backdrop (`world::draw_room`): the skies it draws
    // blended in equal parts, a plain colour being a sky one view in size,
    // then the layers of every profile dealt from the furthest to the nearest.
    struct Layer<'a> {
        image: Option<(&'a str, TextureFiltering)>,
        color: Color,
        tile: Vec2,
        /// Whether every other tile is reflected, so its sides meet.
        mirrored: bool,
        parallax: f32,
        /// The look's own `layer_drift`, in H per second, rightwards.
        drift: f32,
        animation: Option<LayerAnimation>,
        /// The size of the profile's tile in its source pixels.
        source_size: Vec2,
    }
    let mut skies = Vec::new();
    let mut scenery = Vec::new();
    for backdrop in &look.background_profiles {
        match backdrop {
            Backdrop::Profile(name) => {
                let Some(profile) = data.backgrounds.profiles.get(name) else {
                    continue;
                };
                let tile = Vec2::new(profile.tile_width_h(), profile.tile_h) * H_WORLD_UNITS;
                let source_size = Vec2::new(
                    profile.source_size_px.width as f32,
                    profile.source_size_px.height as f32,
                );
                if look.shows_layer(name, ProfileLayer::Sky) {
                    skies.push(Layer {
                        image: Some((profile.backdrop.as_str(), profile.filtering)),
                        color: Color::WHITE.with_alpha(look.layer_opacity(name, ProfileLayer::Sky)),
                        tile,
                        mirrored: profile.mirror_repeat,
                        parallax: 0.0,
                        drift: look.layer_drift(name, ProfileLayer::Sky),
                        animation: None,
                        source_size,
                    });
                }
                scenery.extend(
                    profile
                        .layers
                        .iter()
                        .enumerate()
                        .filter(|(index, _)| look.shows_layer(name, ProfileLayer::Scenery(*index)))
                        .map(|(index, layer)| Layer {
                            image: Some((layer.asset.as_str(), profile.filtering)),
                            color: Color::WHITE
                                .with_alpha(look.layer_opacity(name, ProfileLayer::Scenery(index))),
                            tile,
                            mirrored: profile.mirror_repeat,
                            parallax: layer.parallax,
                            drift: layer
                                .drift_h_s(look.layer_drift(name, ProfileLayer::Scenery(index))),
                            animation: layer.animation,
                            source_size,
                        }),
                );
            }
            Backdrop::Color(color) => skies.push(Layer {
                image: None,
                color: Color::from(*color),
                tile: view,
                mirrored: false,
                parallax: 0.0,
                drift: 0.0,
                animation: None,
                source_size: view,
            }),
        }
    }
    for (drawn, sky) in skies.iter_mut().enumerate() {
        sky.color = sky.color.with_alpha(sky.color.alpha() / (drawn + 1) as f32);
    }
    scenery.sort_by(|first, second| first.parallax.total_cmp(&second.parallax));
    // As a room draws its backdrop: the haze of its chapter's mood
    // thickest over the sky and thinnest over the nearest layer drawn.
    let mood = &chapter.mood;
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
    // Black behind it all, so the room a crossing stands it over never shows
    // through a look with no sky, or before the layers' images are in.
    let ground = assets.city_lights.add(CityLightsMaterial::new(
        Handle::default(),
        Color::BLACK,
        0,
        &data.gameplay.effects.city_lights,
        Color::NONE,
    ));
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
        let material = assets.city_lights.add(
            CityLightsMaterial::new(
                image,
                layer.color,
                depth,
                &data.gameplay.effects.city_lights,
                haze_at(layer.parallax),
            )
            .animated(layer.animation, layer.source_size),
        );
        // Enough tiles side by side to cover the view wherever the slide
        // stands.
        // A mirrored layer wraps round by two tiles, so each keeps its side.
        let turns = if layer.mirrored { 2 } else { 1 };
        let slots = (view.x / layer.tile.x).ceil() as i32 + turns;
        for slot in -1..slots {
            let reflected = layer.mirrored && slot % 2 != 0;
            let width = if reflected {
                -layer.tile.x
            } else {
                layer.tile.x
            };
            tiles.push((
                Mesh2d(assets.quad.0.clone()),
                MeshMaterial2d(material.clone()),
                Transform::from_xyz(0.0, 0.0, depth as f32 * LAYER_STEP_Z).with_scale(Vec3::new(
                    width,
                    layer.tile.y,
                    1.0,
                )),
                SkylineTile {
                    slot: slot as f32,
                    width: layer.tile.x,
                    turn: layer.tile.x * turns as f32,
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
    let in_front = (materials.len() + 1) as f32;
    for (material, depth) in [(&ground, -1.0), (&veil, in_front)] {
        tiles.push((
            Mesh2d(assets.quad.0.clone()),
            MeshMaterial2d(material.clone()),
            Transform::from_xyz(0.0, 0.0, depth * LAYER_STEP_Z).with_scale(view.extend(1.0)),
            SkylineTile {
                slot: 0.0,
                width: view.x,
                turn: view.x,
                speed: 0.0,
            },
        ));
    }
    materials.push((ground, 1.0));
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
        })
        .id()
}

/// Shows the menus' skyline under the screens that stand over no room,
/// wherever the camera was left standing, and the entered chapter's in front
/// of the room while the veil is up.
pub(in crate::game) fn show_the_skyline(
    screen: Res<State<GameScreen>>,
    settings_return: Res<SettingsReturn>,
    veil: Res<SkylineVeil>,
    mut materials: ResMut<Assets<CityLightsMaterial>>,
    camera: Query<&Transform, (With<RoomCamera>, Without<Skyline>)>,
    mut roots: Query<(
        &mut Transform,
        &mut Visibility,
        &mut Skyline,
        Has<CrossedSkyline>,
    )>,
) {
    let Ok(camera) = camera.single() else {
        return;
    };
    let over_the_skyline = settings_return.over_the_skyline(*screen.get());
    for (mut transform, mut visibility, mut skyline, crossed) in &mut roots {
        let (shown, depth, opacity) = if crossed {
            (veil.0 > 0.0, VEIL_Z, veil.0)
        } else {
            (over_the_skyline, SKYLINE_Z, 1.0)
        };
        transform.translation = camera.translation.truncate().extend(depth);
        *visibility = if shown {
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
/// slid a whole turn.
pub(in crate::game) fn slide_the_skyline(
    time: Res<Time>,
    mut tiles: Query<(&mut Transform, &SkylineTile)>,
) {
    let elapsed_s = time.elapsed_secs();
    for (mut transform, tile) in &mut tiles {
        let slid = (elapsed_s * tile.speed).rem_euclid(tile.turn);
        transform.translation.x = tile.slot * tile.width - slid;
    }
}
