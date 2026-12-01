//! The crossing from one room into the next, made in the dark rather than
//! with the camera sliding across (`room_flow.drift`). As the hero comes
//! apart (`drift::come_apart`), the dark closes in on them (`Iris`); with the
//! screen black but for the smoke, the room being left is taken away and the
//! next one stood up, the camera already where it opens; the smoke drifts
//! over the dark to the new room's spawn (`GameScreen::Crossing`), and the
//! light opens back out from the hero as they form there (`room_intro`).

use super::*;
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

/// What the crossing carries over from the room being left: where the camera
/// stood over it, and where the smoke sets off from.
#[derive(Resource, Default)]
pub(super) struct Crossing {
    camera: Vec2,
    smoke_from: Option<Vec2>,
}

/// The dark round a hole of light, closing in on the hero as they leave a
/// room and opening out from them as they form in the next. The hole is
/// clear up to about `radius` from `center` (world units) and dark past it.
#[derive(Component)]
pub(super) struct Iris {
    pub(super) center: Vec2,
    pub(super) radius: f32,
}

/// The pieces the iris is drawn with: the hole, and the dark on each side of
/// it, reaching far past the view whatever the hole's size.
#[derive(Component, Clone, Copy)]
pub(super) enum IrisPiece {
    Hole,
    Left,
    Right,
    Below,
    Above,
}

/// The image of the hole: clear up to `HOLE_CLEAR` of the way from its middle
/// to its side, dark from `HOLE_EDGE` out, made once at startup.
#[derive(Resource)]
pub(super) struct IrisHole(Handle<Image>);

impl FromWorld for IrisHole {
    fn from_world(world: &mut World) -> Self {
        let size = HOLE_PX;
        let half = size as f32 / 2.0;
        let mut pixels = Vec::with_capacity((size * size * 4) as usize);
        for y in 0..size {
            for x in 0..size {
                let offset = Vec2::new(x as f32 + 0.5 - half, y as f32 + 0.5 - half);
                let reach = offset.length() / half;
                // Dark from the edge out, clear well inside it, and stepped in
                // between in a few flat rings, as the light is.
                let t = ((reach - HOLE_CLEAR) / (HOLE_EDGE - HOLE_CLEAR)).clamp(0.0, 1.0);
                let stepped = (t * HOLE_RINGS).ceil() / HOLE_RINGS;
                pixels.extend_from_slice(&[
                    0,
                    0,
                    0,
                    u8::try_from((stepped * 255.0).round() as i32).unwrap_or(u8::MAX),
                ]);
            }
        }
        let mut image = Image::new(
            Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.sampler = ImageSampler::linear();
        Self(world.resource_mut::<Assets<Image>>().add(image))
    }
}

impl Iris {
    /// Stands an iris over the room about `center`, wide open.
    fn spawn(commands: &mut Commands, hole: &IrisHole, center: Vec2) {
        commands
            .spawn((
                Transform::from_xyz(0.0, 0.0, IRIS_Z),
                Visibility::default(),
                Iris {
                    center,
                    radius: f32::MAX,
                },
                Unlit,
                RoomEntity,
            ))
            .with_children(|iris| {
                iris.spawn((
                    Sprite {
                        image: hole.0.clone(),
                        ..default()
                    },
                    Transform::default(),
                    IrisPiece::Hole,
                ));
                for piece in [
                    IrisPiece::Left,
                    IrisPiece::Right,
                    IrisPiece::Below,
                    IrisPiece::Above,
                ] {
                    iris.spawn((
                        Sprite::from_color(Color::BLACK, Vec2::ONE),
                        Transform::default(),
                        piece,
                    ));
                }
            });
    }
}

/// How far the hole must open, from `center`, to clear the whole view.
fn wide_open(data: &GameData, center: Vec2, camera: Vec2) -> f32 {
    let view = Vec2::new(
        data.gameplay.viewport_width_h(),
        data.gameplay.viewport.height_h,
    ) * H_WORLD_UNITS;
    ((center - camera).abs() + view / 2.0).length() + H_WORLD_UNITS
}

/// The hole's size `t` (0 to 1) of the way from shut to wide open: it opens to
/// a pool `hug_h` round the hero over the first part, then out to the edges.
fn opened(t: f32, hug: f32, wide: f32) -> f32 {
    let pool = (t / HUG_SHARE).clamp(0.0, 1.0);
    let out = ((t - HUG_SHARE) / (1.0 - HUG_SHARE)).clamp(0.0, 1.0);
    let eased_pool = pool * pool * (3.0 - 2.0 * pool);
    hug * eased_pool + (wide - hug).max(0.0) * out * out
}

/// What the iris reads off the moment.
#[derive(SystemParam)]
pub(super) struct IrisMoment<'w> {
    data: Res<'w, GameData>,
    timer: Res<'w, PhaseTimer>,
    hole: Res<'w, IrisHole>,
}

/// As the hero comes apart, the dark closes in on them: down to a pool round
/// them, then shut as the last of them goes.
pub(super) fn close_in_on_the_hero(
    mut commands: Commands,
    moment: IrisMoment,
    mut irises: Query<&mut Iris>,
    players: Query<&Transform, With<PlayerBody>>,
    camera: Query<&Transform, With<RoomCamera>>,
) {
    let IrisMoment { data, timer, hole } = moment;
    let Ok(player) = players.single() else {
        return;
    };
    let center = player.translation.truncate();
    let Ok(mut iris) = irises.single_mut() else {
        Iris::spawn(&mut commands, &hole, center);
        return;
    };
    let camera = camera
        .single()
        .map_or(center, |camera| camera.translation.truncate());
    let hug = data.gameplay.room_flow.drift.hug_h * H_WORLD_UNITS;
    iris.center = center;
    iris.radius = opened(
        1.0 - timer.0.fraction(),
        hug,
        wide_open(&data, center, camera),
    );
}

/// As the hero forms in the new room, the light opens back out from them, and
/// the iris goes once the view is clear.
pub(super) fn open_out_from_the_hero(
    mut commands: Commands,
    moment: IrisMoment,
    mut irises: Query<(Entity, &mut Iris)>,
    players: Query<&Transform, With<PlayerBody>>,
    camera: Query<&Transform, With<RoomCamera>>,
) {
    let IrisMoment { data, timer, .. } = moment;
    let drift = &data.gameplay.room_flow.drift;
    let (Ok((entity, mut iris)), Ok(player)) = (irises.single_mut(), players.single()) else {
        return;
    };
    let t = timer.0.elapsed_secs() / drift.reveal_s.max(f32::EPSILON);
    if t >= 1.0 {
        commands.entity(entity).despawn();
        return;
    }
    let center = player.translation.truncate();
    let camera = camera
        .single()
        .map_or(center, |camera| camera.translation.truncate());
    iris.center = center;
    iris.radius = opened(
        t,
        drift.hug_h * H_WORLD_UNITS,
        wide_open(&data, center, camera),
    );
}

/// Lays the iris's pieces round its hole.
pub(super) fn draw_the_iris(
    irises: Query<(&Iris, &Children)>,
    mut pieces: Query<(&IrisPiece, &mut Transform, &mut Sprite)>,
) {
    for (iris, children) in &irises {
        // The hole's image is clear up to `HOLE_CLEAR` of the way to its
        // side, so it reaches `side` from the middle; the dark lies past that
        // on every side.
        let side = iris.radius.min(DARK_REACH) / HOLE_CLEAR;
        let seam = SEAM_H * H_WORLD_UNITS;
        let c = iris.center;
        for child in children.iter() {
            let Ok((piece, mut transform, mut sprite)) = pieces.get_mut(child) else {
                continue;
            };
            let (at, size) = match piece {
                IrisPiece::Hole => (c, Vec2::splat(side * 2.0)),
                IrisPiece::Left => (
                    Vec2::new(c.x - side - DARK_REACH / 2.0 + seam, c.y),
                    Vec2::new(DARK_REACH, DARK_REACH * 2.0),
                ),
                IrisPiece::Right => (
                    Vec2::new(c.x + side + DARK_REACH / 2.0 - seam, c.y),
                    Vec2::new(DARK_REACH, DARK_REACH * 2.0),
                ),
                IrisPiece::Below => (
                    Vec2::new(c.x, c.y - side - DARK_REACH / 2.0 + seam),
                    Vec2::new(side * 2.0 + seam * 2.0, DARK_REACH),
                ),
                IrisPiece::Above => (
                    Vec2::new(c.x, c.y + side + DARK_REACH / 2.0 - seam),
                    Vec2::new(side * 2.0 + seam * 2.0, DARK_REACH),
                ),
            };
            transform.translation = at.extend(0.0);
            sprite.custom_size = Some(size);
        }
    }
}

/// Everything of the room being left but what crosses the dark with the hero.
type LeftBehind = (
    With<RoomEntity>,
    Without<RoomCamera>,
    Without<Iris>,
    Without<motes::Mote>,
);

/// Takes the room being left away in the dark, keeping what crosses over: the
/// iris and the specks of smoke still flying. Where the camera stood and
/// where the hero came apart are kept for `start_the_crossing`.
pub(super) fn leave_the_room(
    mut commands: Commands,
    mut crossing: ResMut<Crossing>,
    players: Query<&Transform, With<PlayerBody>>,
    camera: Query<&Transform, With<RoomCamera>>,
    leaving: Query<Entity, LeftBehind>,
) {
    crossing.smoke_from = players
        .single()
        .ok()
        .map(|player| player.translation.truncate());
    crossing.camera = camera
        .single()
        .map_or(Vec2::ZERO, |camera| camera.translation.truncate());
    for entity in &leaving {
        commands.entity(entity).despawn();
    }
}

/// What starting the crossing reads and writes.
#[derive(SystemParam)]
pub(super) struct CrossingStart<'w> {
    data: Res<'w, GameData>,
    session: Res<'w, RunSession>,
    crossing: ResMut<'w, Crossing>,
    timer: ResMut<'w, PhaseTimer>,
    next_screen: ResMut<'w, NextState<GameScreen>>,
}

/// `world::spawn_room` has just stood the next room up and the camera where
/// it opens. What crossed over keeps its place on screen — moved by as much
/// as the camera was — and the smoke sets off over the dark from where the
/// hero came apart, on screen, to the new room's spawn.
pub(super) fn start_the_crossing(
    mut commands: Commands,
    start: CrossingStart,
    camera: Query<&Transform, With<RoomCamera>>,
    mut motes: Query<&mut motes::Mote>,
    mut irises: Query<&mut Iris>,
) {
    let CrossingStart {
        data,
        session,
        mut crossing,
        mut timer,
        mut next_screen,
    } = start;
    let drift = &data.gameplay.room_flow.drift;
    let moved = camera
        .single()
        .map_or(Vec2::ZERO, |camera| camera.translation.truncate())
        - crossing.camera;
    for mut mote in &mut motes {
        mote.shift(moved);
    }
    for mut iris in &mut irises {
        iris.center += moved;
    }
    timer.0 = Timer::from_seconds(drift.dark_s, TimerMode::Once);
    next_screen.set(GameScreen::Crossing);
    if let (Some(from), Some(room)) = (crossing.smoke_from.take(), data.rooms.get(&session.room_id))
    {
        let to = Vec2::new(room.player_spawn.x_h, room.player_spawn.y_h + 0.5) * H_WORLD_UNITS;
        drift::Smoke::send(&mut commands, (from + moved, to), drift.dark_s, drift);
    }
}

/// Waits out the smoke's flight over the dark, then lets the room open.
pub(super) fn update_the_crossing(
    time: Res<Time>,
    mut timer: ResMut<PhaseTimer>,
    mut next_screen: ResMut<NextState<GameScreen>>,
) {
    timer.0.tick(time.delta());
    if timer.0.is_finished() {
        next_screen.set(GameScreen::RoomIntro);
    }
}

/// Over everything drawn in the room, the hero included, under the smoke and
/// its specks, which cross the dark.
const IRIS_Z: f32 = 9.5;
/// The hole's image, in pixels a side.
const HOLE_PX: u32 = 256;
/// Where, from the image's middle to its side, the hole is clear, and where
/// its edge turns wholly dark; the rings between them.
const HOLE_CLEAR: f32 = 0.3;
const HOLE_EDGE: f32 = 0.5;
const HOLE_RINGS: f32 = 4.0;
/// How far the dark reaches past the hole, in world units: well past any view.
const DARK_REACH: f32 = 1.0e5;
/// How far the dark's pieces overlap, in H, so no seam shows between them.
const SEAM_H: f32 = 0.02;
/// The share of the opening spent opening to the pool round the hero.
const HUG_SHARE: f32 = 0.35;
