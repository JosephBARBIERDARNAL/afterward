//! What a chapter's mood lays in a room beyond its lights: beams of light
//! falling slantwise through it, specks drifting in the air, dark shapes
//! passing in front of it (the silhouette props the room places), and a sky that is never quite still behind the
//! city — searchlights sweeping it, beacons blinking on the spires, lights
//! crossing it far off.
//!
//! All of it is laid out the same way for a room every time (`Scatter` is
//! seeded with the room's id), and goes with the room.

use super::*;
use crate::{
    data::{Backdrop, ForegroundConfig, Look, MoodConfig, ProfileLayer},
    game::random::RandomState,
};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

/// How far the specks spread round the view, so none pops in at its edge.
const SPECK_MARGIN: f32 = 1.15;
/// Where things stand: specks behind the room, among the bodies and in front
/// of everything; the foreground's shapes. The sky's pieces stand among its
/// layers (`sky_depth`).
const SPECK_BEHIND_Z: f32 = -9.5;
const SPECK_AMONG_Z: f32 = 5.5;
const SPECK_FRONT_Z: f32 = 8.5;
pub(in crate::game) const SILHOUETTE_Z: f32 = 8.0;
const BEACON_Z: f32 = 0.01;
/// How far the sky's pieces move with the camera: little, as the far layers.
const SEARCHLIGHT_PARALLAX: f32 = 0.08;
const FLYER_PARALLAX: f32 = 0.15;
/// A searchlight's beam, in H, and how far it sweeps either way.
const SEARCHLIGHT_SIZE_H: Vec2 = Vec2::new(2.4, 16.0);
const SEARCHLIGHT_SWING_DEG: f32 = 28.0;
/// The plane's image, in its pixels, and where its fin's tip stands from its
/// middle (`art/sky/plane.typ`).
const PLANE_PX: Vec2 = Vec2::new(20.0, 7.0);
const PLANE_FIN_PX: Vec2 = Vec2::new(-7.5, 3.0);
/// How long a beacon stays lit in each blink, as a share of its period.
const BEACON_ON: f32 = 0.18;
/// A spire is a column of the skyline standing this many pixels clear of
/// the ones beside it, within this many pixels.
const SPIRE_DROP_PX: usize = 5;
const SPIRE_REACH_PX: usize = 3;

/// The room whose mood is laid out, so it is laid once.
#[derive(Component)]
#[require(OfTheAir)]
pub(super) struct Ambience(PlannedRoom);

/// On all that fills the air and the sky over a room rather than standing in
/// it: each room lays its own.
#[derive(Component, Default)]
pub(in crate::game) struct OfTheAir;

#[derive(Component)]
#[require(OfTheAir)]
pub(super) struct FloorMist {
    home_x: f32,
    drift: f32,
    phase: f32,
}

/// A speck drifting in the air: where it is (moving with the room), how it
/// moves, how deep it stands, and how it twinkles.
#[derive(Component)]
#[require(OfTheAir)]
pub(in crate::game) struct Speck {
    home: Vec2,
    velocity: Vec2,
    wander: f32,
    depth: f32,
    alpha: f32,
    twinkle_s: f32,
    phase: f32,
    color: LinearRgba,
    flake: Option<Flutter>,
    paper: bool,
}

/// How a snowflake comes down: swinging `sway` either way at `rate` (radians
/// a second), turned to `turn` and turning at `spin`.
struct Flutter {
    sway: f32,
    rate: f32,
    turn: f32,
    spin: f32,
}

/// The shapes a speck is drawn in, soft-edged so none reads as a square: a
/// round mote, the wide blur of one drifting close past the eye, and a
/// six-armed snowflake.
#[derive(Resource)]
pub(super) struct SpeckShapes {
    mote: Handle<Image>,
    blur: Handle<Image>,
    flake: Handle<Image>,
    paper: Handle<Image>,
}

impl FromWorld for SpeckShapes {
    fn from_world(world: &mut World) -> Self {
        let paper = world
            .resource::<AssetServer>()
            .load("effects/paper/scrap.png");
        let mut images = world.resource_mut::<Assets<Image>>();
        // A soft image of `width` by `height`, its alpha given by `shape` at
        // each point, from -1 to 1 across and up.
        let mut soft = |width: u32, height: u32, shape: &dyn Fn(Vec2) -> f32| {
            let mut data = Vec::with_capacity((width * height * 4) as usize);
            for y in 0..height {
                for x in 0..width {
                    let at = Vec2::new(
                        (x as f32 + 0.5) / width as f32 * 2.0 - 1.0,
                        (y as f32 + 0.5) / height as f32 * 2.0 - 1.0,
                    );
                    let alpha = shape(at).clamp(0.0, 1.0);
                    data.extend_from_slice(&[
                        255,
                        255,
                        255,
                        u8::try_from((alpha * 255.0) as i32).unwrap_or(u8::MAX),
                    ]);
                }
            }
            let mut image = Image::new(
                Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                data,
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::RENDER_WORLD,
            );
            image.sampler = ImageSampler::linear();
            images.add(image)
        };
        let mote = soft(16, 16, &|at| (-(at.length_squared()) * 5.0).exp());
        // A disc, out of focus: even across, brightest at its rim.
        let blur = soft(32, 32, &|at| {
            let reach = at.length();
            let edge = 1.0 - ((reach - 0.82) / 0.18).clamp(0.0, 1.0);
            edge * (0.55 + 0.45 * reach * reach)
        });
        // Six arms, each with two pairs of branches, round a small heart in
        // a faint halo. Folded into half of one arm, every arm is the same.
        let flake = soft(48, 48, &|at| {
            let sector = std::f32::consts::FRAC_PI_3;
            let angle = at.y.atan2(at.x).rem_euclid(sector);
            let angle = angle.min(sector - angle);
            let at = Vec2::from_angle(angle) * at.length();
            let from = |start: Vec2, way: Vec2, length: f32| {
                let along = (at - start).dot(way).clamp(0.0, length);
                at.distance(start + way * along)
            };
            let branch = Vec2::from_angle(sector);
            let nearest = from(Vec2::ZERO, Vec2::X, 0.86)
                .min(from(Vec2::new(0.42, 0.0), branch, 0.3))
                .min(from(Vec2::new(0.66, 0.0), branch, 0.17))
                .min((at.length() - 0.16).max(0.0));
            ((0.13 - nearest) / 0.07).clamp(0.0, 1.0) + 0.22 * (-at.length_squared() * 5.0).exp()
        });
        Self {
            mote,
            blur,
            flake,
            paper,
        }
    }
}

/// A dark shape passing in front of the room, at `home` (its middle, in
/// world units) while the camera's middle stands at `rest`, and sliding
/// `parallax` times as fast as the room past it as the camera moves off.
/// Drawn over the light, as the hero is, so it passes in front of them.
#[derive(Component)]
#[require(Unlit)]
pub(in crate::game) struct Silhouette {
    home: Vec2,
    rest: Vec2,
    parallax: f32,
}

impl Silhouette {
    /// A silhouette prop the room places, its middle at `home_h`, in a room
    /// `room_h` big seen through a view `view_h` big. It stands where it is placed while the camera is
    /// as near it as the room lets it come, so the room shows it as the
    /// editor does.
    pub(in crate::game) fn placed(
        home_h: Vec2,
        (room_h, view_h): (Vec2, Vec2),
        foreground: &ForegroundConfig,
    ) -> Self {
        let half_view = view_h / 2.0;
        let rest_h = home_h.clamp(half_view, (room_h - half_view).max(half_view));
        Self {
            home: home_h * H_WORLD_UNITS,
            rest: rest_h * H_WORLD_UNITS,
            parallax: foreground.parallax,
        }
    }
}

/// A searchlight sweeping the sky from behind the city.
#[derive(Component)]
#[require(OfTheAir)]
pub(super) struct Searchlight {
    home_x: f32,
    sweep_s: f32,
    phase: f32,
}

/// A light crossing the sky far off.
#[derive(Component)]
#[require(OfTheAir)]
pub(super) struct Flyer {
    home_x: f32,
    height: f32,
    speed: f32,
    span: f32,
}

/// A beacon blinking on a spire of the skyline.
#[derive(Component)]
#[require(OfTheAir)]
pub(super) struct Beacon {
    period_s: f32,
    phase: f32,
}

/// A layer of the skyline whose spires have had their beacons hung.
#[derive(Component)]
pub(super) struct Beaconed;

/// Draws numbers for a room's mood, the same for the room every time.
struct Scatter(RandomState);

impl Scatter {
    fn of_room(room_id: u16) -> Self {
        Self(RandomState(
            u64::from(room_id).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
        ))
    }

    /// A number between the two, evenly.
    fn between(&mut self, [low, high]: [f32; 2]) -> f32 {
        low + (high - low) * self.0.roll()
    }
}

/// The beam a searchlight throws: brightest at its foot, widening and
/// fading up its length, in a few flat steps.
#[derive(Resource)]
pub(super) struct SearchlightBeam(Handle<Image>);

impl FromWorld for SearchlightBeam {
    fn from_world(world: &mut World) -> Self {
        let (width, height) = (24u32, 96u32);
        let mut data = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            // Up from its foot, at the bottom of the image.
            let up = 1.0 - (y as f32 + 0.5) / height as f32;
            let half = 0.12 + 0.88 * up;
            for x in 0..width {
                let across = ((x as f32 + 0.5) / width as f32 - 0.5).abs() * 2.0 / half;
                let inside = (1.0 - across).clamp(0.0, 1.0);
                let strength = inside.sqrt() * (1.0 - up).powf(1.4);
                let stepped = (strength * 8.0).ceil() / 8.0;
                data.extend_from_slice(&[
                    255,
                    255,
                    255,
                    u8::try_from((stepped * 255.0) as i32).unwrap_or(u8::MAX),
                ]);
            }
        }
        let mut image = Image::new(
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        // Turned as it sweeps, it is sampled smoothly so its steps do not
        // crawl along its edges.
        image.sampler = ImageSampler::linear();
        Self(world.resource_mut::<Assets<Image>>().add(image))
    }
}

/// Lays the room's mood out once the room stands: its shafts of light, its
/// specks, its foreground and its sky.
pub(super) fn fill_the_room(
    mut commands: Commands,
    data: Res<GameData>,
    shown: Res<ShownRoom>,
    asset_server: Res<AssetServer>,
    (beam, shapes): (Res<SearchlightBeam>, Res<SpeckShapes>),
    mut shaders: ShaderAssets,
    laid: Query<&Ambience>,
) {
    let Some(shown) = shown.0 else {
        return;
    };
    if laid.iter().any(|laid| laid.0 == shown) {
        return;
    }
    let room_id = shown.room_id;
    let Some(room) = data.rooms.get(&room_id) else {
        return;
    };
    let chapter = data.chapter(shown.chapter_id);
    let mood = &chapter.mood;
    let mut scatter = Scatter::of_room(room_id);
    let size_h = Vec2::new(room.size.width_h, room.size.height_h);
    let view_h = Vec2::new(
        data.gameplay.viewport_width_h(),
        data.gameplay.viewport.height_h,
    );
    commands.spawn((Ambience(shown), RoomEntity));
    lay_the_shafts(&mut commands, mood, size_h, &mut scatter);
    lay_the_specks(&mut commands, mood, view_h, &shapes, &mut scatter);
    if let Some(mist) = &mood.floor_mist {
        let floor = collision::PlatformSurface::of_room(room, &data)
            .iter()
            .map(|surface| surface.top)
            .reduce(f32::min)
            .unwrap_or(0.0);
        let count = u32::try_from((size_h.x / 6.0).ceil() as i64).unwrap_or(1) + 1;
        for index in 0..count {
            let home_x = index as f32 * 6.0 * H_WORLD_UNITS;
            commands.spawn((
                Sprite {
                    image: shapes.mote.clone(),
                    custom_size: Some(Vec2::new(14.0, mist.height_h * 2.0) * H_WORLD_UNITS),
                    color: Color::from(mood.haze).with_alpha(mist.opacity),
                    ..default()
                },
                Transform::from_xyz(home_x, floor + 0.2 * mist.height_h * H_WORLD_UNITS, 2.8),
                FloorMist {
                    home_x,
                    drift: mist.drift_h * H_WORLD_UNITS,
                    phase: scatter.between([0.0, std::f32::consts::TAU]),
                },
                Unlit,
                RoomEntity,
            ));
        }
    }
    let depth = sky_depth(room.look.as_ref().unwrap_or(&chapter.look), &data);
    lay_the_sky(
        &mut commands,
        mood,
        (size_h, depth),
        (&beam, &asset_server),
        &mut shaders,
        &data,
        &mut scatter,
    );
}

/// Where the sky's pieces stand among the backdrop's layers, which
/// `world::draw_room` lays from -80, one apart, the skies first: behind the
/// two nearest layers, so the city stands in front of them.
fn sky_depth(look: &Look, data: &GameData) -> f32 {
    let skies = look.background_profiles.len();
    let scenery = look
        .background_profiles
        .iter()
        .filter_map(|backdrop| match backdrop {
            Backdrop::Profile(name) => data
                .backgrounds
                .profiles
                .get(name)
                .map(|profile| (name, profile)),
            Backdrop::Color(_) => None,
        })
        .map(|(name, profile)| {
            (0..profile.layers.len())
                .filter(|index| look.shows_layer(name, ProfileLayer::Scenery(*index)))
                .count()
        })
        .sum::<usize>();
    -80.0 + (skies + scenery.saturating_sub(2)) as f32 - 0.5
}

/// Beams falling slantwise from the room's top, cut by its platforms.
fn lay_the_shafts(commands: &mut Commands, mood: &MoodConfig, size_h: Vec2, scatter: &mut Scatter) {
    let shafts = &mood.shafts;
    let count =
        usize::try_from((shafts.per_view * size_h.x / 24.0).round().max(1.0) as i64).unwrap_or(1);
    for index in 0..count {
        // Spread along the room, each in its own stretch of it.
        let stretch = size_h.x / count as f32;
        let x = stretch * (index as f32 + scatter.between([0.15, 0.85]));
        let angle = (shafts.angle_deg + scatter.between([-4.0, 4.0])).to_radians();
        let down = Vec2::new(angle.sin(), -angle.cos());
        // Raised above the room so the beam is whole by the time it shows.
        let top = Vec2::new(x - down.x * 2.0, size_h.y + 2.0);
        let mut light = Light {
            color: LinearRgba::from(Color::from(shafts.color)),
            radius_h: 0.0,
            intensity: shafts.intensity * scatter.between([0.7, 1.2]),
            shadows: true,
            soak_h: 0.0,
            offset_h: Vec2::ZERO,
            reach_h: down * shafts.length_h,
            beam_width_h: scatter.between(shafts.width_h),
            backdrop_share: Some(1.0),
            spread_deg: None,
        };
        light.radius_h = light.beam_width_h;
        commands.spawn((
            light,
            Transform::from_translation((top * H_WORLD_UNITS).extend(0.0)),
            RoomEntity,
        ));
    }
}

fn lay_the_specks(
    commands: &mut Commands,
    mood: &MoodConfig,
    view_h: Vec2,
    shapes: &SpeckShapes,
    scatter: &mut Scatter,
) {
    let spread = view_h * H_WORLD_UNITS * SPECK_MARGIN;
    for particles in &mood.particles {
        for _ in 0..particles.count {
            let depth = scatter.between(particles.depth);
            let size = scatter.between(particles.size_px).max(0.25) * H_WORLD_UNITS / 16.0
                * depth.max(0.5);
            let base = LinearRgba::from(Color::from(particles.color));
            // An ember burns past white, so it glows and blooms.
            let color = if particles.glows { base * 2.2 } else { base };
            // One drifting close past the eye is a wide faint blur; the rest
            // are motes. The soft edge takes most of an image, so each is
            // drawn larger than the speck it shows.
            let (image, mut drawn, faint) = if particles.paper.is_some() {
                (&shapes.paper, Vec2::splat(size * 1.2), 1.0)
            } else if particles.flake.is_some() {
                // The arms reach nearly across the image.
                (&shapes.flake, Vec2::splat(size * 1.2), 1.0)
            } else if depth > 1.25 {
                (&shapes.blur, Vec2::splat(size * 3.5), 0.1)
            } else {
                (&shapes.mote, Vec2::splat(size * 2.6), 1.0)
            };
            let drift = Vec2::from(particles.velocity_h_s);
            // A streak of sand lies along the wind that carries it.
            let lean = if particles.streak > 0.0 {
                drawn.x *= particles.streak;
                Quat::from_rotation_z(drift.y.atan2(drift.x))
            } else {
                Quat::IDENTITY
            };
            let flake = particles
                .flake
                .as_ref()
                .or(particles.paper.as_ref())
                .map(|flake| Flutter {
                    sway: flake.sway_h * H_WORLD_UNITS,
                    rate: std::f32::consts::TAU / scatter.between(flake.sway_s).max(0.1),
                    turn: scatter.between([0.0, std::f32::consts::FRAC_PI_3]),
                    spin: scatter.between([-1.0, 1.0]) * flake.spin_deg_s.to_radians(),
                });
            commands.spawn((
                Sprite {
                    image: image.clone(),
                    color: Color::NONE,
                    custom_size: Some(drawn),
                    ..default()
                },
                Transform::from_xyz(
                    0.0,
                    0.0,
                    if depth > 1.1 {
                        SPECK_FRONT_Z
                    } else if depth < 0.95 {
                        SPECK_BEHIND_Z
                    } else {
                        SPECK_AMONG_Z
                    },
                )
                .with_rotation(lean),
                Speck {
                    home: Vec2::new(
                        scatter.between([0.0, spread.x]),
                        scatter.between([0.0, spread.y]),
                    ),
                    velocity: drift * H_WORLD_UNITS * scatter.between([0.6, 1.4]),
                    wander: particles.wander_h_s * H_WORLD_UNITS,
                    depth,
                    alpha: scatter.between(particles.alpha) * faint,
                    twinkle_s: particles.twinkle_s.max(0.1) * scatter.between([0.7, 1.3]),
                    phase: scatter.between([0.0, std::f32::consts::TAU]),
                    color,
                    flake,
                    paper: particles.paper.is_some(),
                },
                RoomEntity,
            ));
        }
    }
}

fn lay_the_sky(
    commands: &mut Commands,
    mood: &MoodConfig,
    (size_h, depth): (Vec2, f32),
    (beam, asset_server): (&SearchlightBeam, &AssetServer),
    shaders: &mut ShaderAssets,
    data: &GameData,
    scatter: &mut Scatter,
) {
    let sky = &mood.sky;
    if sky.searchlights > 0 {
        // Drawn as a layer is, so the light takes it for the backdrop.
        let material = shaders.city_lights.add(CityLightsMaterial::new(
            beam.0.clone(),
            Color::from(sky.searchlight_color).with_alpha(sky.searchlight_alpha),
            0,
            &data.gameplay.effects.city_lights,
            Color::NONE,
        ));
        for index in 0..sky.searchlights {
            let stretch = size_h.x / sky.searchlights as f32;
            commands.spawn((
                Mesh2d(shaders.quad.0.clone()),
                MeshMaterial2d(material.clone()),
                Transform::from_xyz(0.0, 0.0, depth)
                    .with_scale((SEARCHLIGHT_SIZE_H * H_WORLD_UNITS).extend(1.0)),
                Searchlight {
                    home_x: stretch * (index as f32 + scatter.between([0.2, 0.8])) * H_WORLD_UNITS,
                    sweep_s: sky.searchlight_sweep_s * scatter.between([0.8, 1.25]),
                    phase: scatter.between([0.0, std::f32::consts::TAU]),
                },
                RoomEntity,
            ));
        }
    }
    // A plane is drawn two of its pixels to a world unit, far smaller than
    // the room's art: it is far off. The red light on its fin blinks.
    let tail_light = LinearRgba::from(Color::from(sky.beacon_color)) * 3.0;
    for _ in 0..sky.flyers {
        let span = (size_h.x + 30.0) * H_WORLD_UNITS;
        let heading = if scatter.0.roll() < 0.5 { -1.0 } else { 1.0 };
        commands
            .spawn((
                Sprite {
                    image: ui_style::load_pixel_art(asset_server, "sky/plane.png"),
                    custom_size: Some(PLANE_PX / 2.0),
                    flip_x: heading < 0.0,
                    ..default()
                },
                Transform::from_xyz(0.0, 0.0, depth + 0.1),
                Flyer {
                    home_x: scatter.between([0.0, span]),
                    height: scatter.between([0.62, 0.85]),
                    speed: sky.flyer_speed_h_s
                        * H_WORLD_UNITS
                        * scatter.between([0.6, 1.3])
                        * heading,
                    span,
                },
                RoomEntity,
            ))
            .with_child((
                Sprite::from_color(Color::from(tail_light), Vec2::ONE),
                Transform::from_translation(
                    (PLANE_FIN_PX * Vec2::new(heading, 1.0) / 2.0).extend(0.01),
                ),
                Beacon {
                    period_s: sky.beacon_period_s * 0.6,
                    phase: scatter.between([0.0, 3.0]),
                },
            ));
    }
}

/// The camera's middle and the size of its view, in world units.
fn view_of(camera: &GlobalTransform, projection: &Projection) -> Option<(Vec2, Vec2)> {
    let Projection::Orthographic(orthographic) = projection else {
        return None;
    };
    Some((
        camera.translation().truncate() + orthographic.area.center(),
        orthographic.area.size(),
    ))
}

/// Drifts each speck on, wrapping it round the view, and twinkles it.
pub(super) fn drift_the_particles(
    time: Res<Time>,
    camera: Query<(&GlobalTransform, &Projection), With<RoomCamera>>,
    mut specks: Query<(&mut Speck, &mut Transform, &mut Sprite)>,
    mut mist: Query<(&FloorMist, &mut Transform), Without<Speck>>,
) {
    for (mist, mut transform) in &mut mist {
        transform.translation.x =
            mist.home_x + (time.elapsed_secs() * 0.15 + mist.phase).sin() * mist.drift;
    }
    let Ok((camera, projection)) = camera.single() else {
        return;
    };
    let Some((middle, view)) = view_of(camera, projection) else {
        return;
    };
    let box_size = view * SPECK_MARGIN;
    let (dt, now) = (time.delta_secs(), time.elapsed_secs());
    for (mut speck, mut transform, mut sprite) in &mut specks {
        let wander = Vec2::new(
            (now * 0.7 + speck.phase).sin(),
            (now * 0.5 + speck.phase * 1.7).cos(),
        ) * speck.wander;
        let step = (speck.velocity + wander) * dt;
        speck.home += step;
        // A snowflake swings from side to side as it falls, lifting at
        // each end of its swing and leaning into it, and slowly turns.
        let mut sway = Vec2::ZERO;
        if let Some(flake) = &speck.flake {
            let swing = now * flake.rate + speck.phase;
            sway = Vec2::new(swing.sin(), -0.3 * (2.0 * swing).cos()) * flake.sway;
            transform.rotation =
                Quat::from_rotation_z(flake.turn + now * flake.spin - 0.3 * swing.cos());
            if speck.paper {
                transform.scale.x = 0.2 + 0.8 * (swing * 0.7).cos().abs();
            }
        }
        // A deep speck crawls past, a near one rushes by.
        let drawn = speck.home + sway + middle * (1.0 - speck.depth);
        let offset = (drawn - middle + box_size / 2.0).rem_euclid(box_size) - box_size / 2.0;
        transform.translation.x = middle.x + offset.x;
        transform.translation.y = middle.y + offset.y;
        let twinkle = 0.6 + 0.4 * (now / speck.twinkle_s + speck.phase).sin();
        sprite.color = Color::from(speck.color.with_alpha(speck.alpha * twinkle));
    }
}

/// A shape of the foreground: what it is and where it stands.
type MovedSilhouette = (&'static Silhouette, &'static mut Transform);
/// Neither a shape of the foreground nor a light crossing the sky.
type NotPassing = (Without<Flyer>, Without<Silhouette>);

/// What the sky's moving pieces need.
#[derive(SystemParam)]
pub(super) struct SkyPieces<'w, 's> {
    silhouettes: Query<'w, 's, MovedSilhouette, (Without<Searchlight>, Without<Flyer>)>,
    searchlights: Query<'w, 's, (&'static Searchlight, &'static mut Transform), Without<Flyer>>,
    flyers: Query<'w, 's, (&'static Flyer, &'static mut Transform), Without<Silhouette>>,
    beacons: Query<'w, 's, (&'static Beacon, &'static mut Sprite), NotPassing>,
}

/// Moves the foreground's shapes and the sky's pieces with the camera, each
/// at its own parallax, and blinks the beacons and the flyers.
pub(super) fn move_the_sky(
    time: Res<Time>,
    camera: Query<(&GlobalTransform, &Projection), With<RoomCamera>>,
    #[cfg(debug_assertions)] screen: Res<State<GameScreen>>,
    shot: Option<Res<room_shot::RoomShot>>,
    mut pieces: SkyPieces,
) {
    let Ok((camera, projection)) = camera.single() else {
        return;
    };
    let Some((middle, view)) = view_of(camera, projection) else {
        return;
    };
    let now = time.elapsed_secs();
    // The editor and a room's picture show its own silhouettes where it
    // places them, whole.
    #[cfg(debug_assertions)]
    let editing = shot.is_some() || *screen.get() == GameScreen::Editor;
    #[cfg(not(debug_assertions))]
    let editing = shot.is_some();
    for (silhouette, mut transform) in &mut pieces.silhouettes {
        let parallax = if editing { 1.0 } else { silhouette.parallax };
        let slid = silhouette.home - (middle - silhouette.rest) * (parallax - 1.0);
        transform.translation.x = slid.x;
        transform.translation.y = slid.y;
    }
    for (searchlight, mut transform) in &mut pieces.searchlights {
        let angle = SEARCHLIGHT_SWING_DEG.to_radians()
            * (now * std::f32::consts::TAU / searchlight.sweep_s + searchlight.phase).sin();
        // The beam's foot stands below the view, behind the city.
        let foot = Vec2::new(
            searchlight.home_x + middle.x * (1.0 - SEARCHLIGHT_PARALLAX),
            middle.y - view.y * 0.45,
        );
        let half = SEARCHLIGHT_SIZE_H.y * H_WORLD_UNITS / 2.0;
        let rotation = Quat::from_rotation_z(angle);
        let center = foot + (rotation * Vec3::Y).truncate() * half;
        transform.translation.x = center.x;
        transform.translation.y = center.y;
        transform.rotation = rotation;
    }
    for (flyer, mut transform) in &mut pieces.flyers {
        let along =
            (flyer.home_x + now * flyer.speed).rem_euclid(flyer.span) - 15.0 * H_WORLD_UNITS;
        transform.translation.x = along + middle.x * (1.0 - FLYER_PARALLAX);
        transform.translation.y = middle.y - view.y / 2.0 + view.y * flyer.height;
    }
    for (beacon, mut sprite) in &mut pieces.beacons {
        let lit = ((now + beacon.phase) / beacon.period_s).fract() < BEACON_ON;
        sprite.color.set_alpha(if lit { 1.0 } else { 0.0 });
    }
}

/// Hangs beacons on the tips of the tallest spires of every layer of the
/// skyline but the sky and the nearest, once its image is in.
pub(super) fn hang_the_beacons(
    mut commands: Commands,
    data: Res<GameData>,
    shown: Res<ShownRoom>,
    images: Res<Assets<Image>>,
    materials: Res<Assets<CityLightsMaterial>>,
    layers: Query<
        (
            Entity,
            &MeshMaterial2d<CityLightsMaterial>,
            &BackgroundParallax,
        ),
        Without<Beaconed>,
    >,
    all_layers: Query<&BackgroundParallax>,
) {
    let Some(shown) = shown.0 else {
        return;
    };
    let sky = &data.chapter(shown.chapter_id).mood.sky;
    let nearest = all_layers
        .iter()
        .map(|layer| layer.factor)
        .fold(0.0, f32::max);
    for (entity, material, layer) in &layers {
        if sky.beacons == 0 || layer.factor <= 0.0 || layer.factor >= nearest {
            commands.entity(entity).insert(Beaconed);
            continue;
        }
        let Some(image) = materials
            .get(&material.0)
            .and_then(|material| images.get(&material.layer))
        else {
            continue;
        };
        commands.entity(entity).insert(Beaconed);
        let (Some(pixels), size) = (image.data.as_ref(), image.size()) else {
            continue;
        };
        let (width, height) = (size.x as usize, size.y as usize);
        if pixels.len() < width * height * 4 {
            continue;
        }
        // The first row each column of the layer is solid from.
        let tops = (0..width)
            .map(|x| {
                (0..height)
                    .find(|y| {
                        pixels
                            .get((y * width + x) * 4 + 3)
                            .is_some_and(|&alpha| alpha > 200)
                    })
                    .unwrap_or(height)
            })
            .collect::<Vec<_>>();
        // A column past either side reads as empty, though the range below
        // never reaches one.
        let top_at = |x: usize| tops.get(x).copied().unwrap_or(height);
        let mut spires = (SPIRE_REACH_PX..width.saturating_sub(SPIRE_REACH_PX))
            .filter(|&x| {
                let top = top_at(x);
                top > 1
                    && top + SPIRE_DROP_PX < height
                    && (1..=SPIRE_REACH_PX)
                        .all(|reach| top_at(x - reach) >= top && top_at(x + reach) >= top)
                    && top_at(x - SPIRE_REACH_PX) >= top + SPIRE_DROP_PX
                    && top_at(x + SPIRE_REACH_PX) >= top + SPIRE_DROP_PX
                    && top_at(x - 1) > top
            })
            .map(|x| (x, top_at(x)))
            .collect::<Vec<_>>();
        spires.sort_by_key(|spire| spire.1);
        let pixel = 1.0 / Vec2::new(width as f32, height as f32);
        let color = LinearRgba::from(Color::from(sky.beacon_color)) * 3.0;
        for (index, (x, top)) in spires.into_iter().take(sky.beacons).enumerate() {
            // In the layer's own square, which its transform stretches.
            let at = Vec2::new(
                (x as f32 + 0.5) * pixel.x - 0.5,
                0.5 - (top as f32 - 0.5) * pixel.y,
            );
            commands.entity(entity).with_child((
                Sprite::from_color(Color::from(color), Vec2::ONE),
                Transform::from_translation(at.extend(BEACON_Z))
                    .with_scale((pixel * 1.5).extend(1.0)),
                Beacon {
                    period_s: sky.beacon_period_s * (1.0 + 0.17 * index as f32),
                    phase: x as f32 * 0.37,
                },
            ));
        }
    }
}
