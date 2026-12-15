//! Leaving a room on foot. Once a room is done with, the gate in its right
//! wall opens (`exit:` of a room file); the hero walks out through it, over a
//! gangway and in through the gate of the next room, the camera beside them
//! all the way. Between chapters, and from a room with no exit, the hero is
//! still carried on as smoke (`drift.rs`).
//!
//! Every room is played from its own origin, so the next room is stood up
//! there the moment the hero steps out, and all that was standing (the room
//! being left, the hero, the camera, the skyline) is moved over by as much:
//! nothing on screen shifts. What was left is taken away once the hero is in
//! and it is out of sight.

use super::*;
use crate::{
    data::{ColorwayId, FACADE_ART, GANGWAY_ART, GATE_ART, MARKER_ART, POINTER_ART, RectH},
    game::bonus_pickup::BonusPickup,
};
use bevy::sprite_render::MeshMaterial2d;

/// How many pixels of the art (`data::CROSSING_ART`) make one H.
const PX_PER_H: f32 = 48.0;
const GATE_PX: Vec2 = Vec2::new(72.0, 144.0);
const GATE_FRAMES: usize = 16;
/// The frame from which an opening gate stands wide enough to walk through.
const GATE_CLEAR_FRAME: usize = 11;
/// The rows of the gate and of a gangway section that stand on the floor,
/// and the middles of their lamps, all from the top left of a frame.
const GATE_FLOOR_PX: f32 = 132.0;
const GATE_LAMP_PX: Vec2 = Vec2::new(36.0, 12.0);
const SECTION_PX: Vec2 = Vec2::new(96.0, 128.0);
const SECTION_FLOOR_PX: f32 = 60.0;
const SECTION_LAMP_PX: Vec2 = Vec2::new(5.0, 9.0);
const LAMP_COLOR: Srgba = Srgba::rgb(0.25, 0.89, 0.94);

/// Over the platforms, behind the bodies.
const GATE_Z: f32 = 2.2;
const SECTION_Z: f32 = 1.5;
/// Behind the platforms, in front of the skyline.
const FACADE_Z: f32 = -0.5;
/// How much of a building's outside is drawn past its room, and how wide.
const FACADE_REACH_H: f32 = 14.0;
const FACADE_WIDTH_H: f32 = 22.0;
/// How far into the next room the hero is in, and its gate shuts.
const INSIDE_H: f32 = 1.7;
/// How near its place the camera stands once the crossing is over.
const SETTLED_H: f32 = 0.08;

/// A gate in the outer wall of a room.
#[derive(Component)]
pub(crate) struct Gate {
    pub(crate) exit: bool,
    pub(crate) open: bool,
    /// How far it has opened, from 0 (locked) to 1.
    pub(crate) way: f32,
}

/// Standing from the room left behind, or between it and the next: gone once
/// the hero is in.
#[derive(Component)]
pub(super) struct LeftBehind;

/// A stretch of the gangway, rising into place ahead of the hero.
#[derive(Component)]
pub(super) struct Section {
    home: Vec2,
    up: f32,
}

/// The crossing under way: where it leads from, and where the camera set off.
#[derive(Resource, Default)]
pub(super) struct Passage {
    /// How far everything was moved over, in world units.
    moved: Vec2,
    camera_from: Vec2,
    camera_velocity: Vec2,
    length: f32,
    /// How tall the room left is.
    left_height: f32,
}

/// The doorway the run leaves the room it is in through: its exit, when the
/// next room is in the same chapter and can be walked into.
pub(super) fn way_out(data: &GameData, session: &RunSession) -> Option<RectH> {
    let exit = data.rooms.get(&session.room_id)?.exit_h()?;
    let next = session.next_room()?;
    let walked_into = data.rooms.get(&next.room_id)?.entrance_h().is_some();
    let on_foot = next.chapter_id == session.chapter_id
        && data.chapter(session.chapter_id).has_gates()
        && !session.in_the_test_room();
    (walked_into && on_foot).then_some(exit)
}

/// A piece of the art `size_px` large, whose top left corner is `at_px` into
/// the image, drawn at the art's own size.
fn piece(image: Handle<Image>, at_px: Vec2, size_px: Vec2) -> Sprite {
    Sprite {
        image,
        rect: Some(Rect::from_corners(at_px, at_px + size_px)),
        custom_size: Some(size_px / PX_PER_H * H_WORLD_UNITS),
        ..default()
    }
}

/// Where the middle of a piece of art stands for its row `floor_px` to lie on
/// `floor`, in world units.
fn standing(x: f32, floor: f32, size_px: Vec2, floor_px: f32) -> Vec2 {
    Vec2::new(
        x,
        floor + (floor_px - size_px.y / 2.0) / PX_PER_H * H_WORLD_UNITS,
    )
}

/// A spot of a piece of art, from its middle, in world units.
fn spot(at_px: Vec2, size_px: Vec2) -> Vec3 {
    (Vec2::new(at_px.x - size_px.x / 2.0, size_px.y / 2.0 - at_px.y) / PX_PER_H * H_WORLD_UNITS)
        .extend(0.1)
}

fn lamp(data: &GameData, colorway: Option<&ColorwayId>, radius_h: f32) -> Glowing {
    let color = colorway
        .and_then(|id| data.colorways.colorways.get(id))
        .map_or(LAMP_COLOR, |colorway| colorway.recolor(LAMP_COLOR));
    Glowing {
        color: color.into(),
        radius_h,
        brightness: 1.0,
    }
}

/// What a shut gate stops bodies with: its whole doorway.
fn shut(doorway: &RectH, data: &GameData) -> PlatformSurface {
    let low = Vec2::new(doorway.x, doorway.y) * H_WORLD_UNITS;
    let high = Vec2::new(doorway.right(), doorway.top()) * H_WORLD_UNITS;
    solid(low, high, data)
}

fn solid(low: Vec2, high: Vec2, data: &GameData) -> PlatformSurface {
    PlatformSurface::from_corners(
        [
            low,
            Vec2::new(high.x, low.y),
            high,
            Vec2::new(low.x, high.y),
        ],
        data.surfaces.color_footstep,
        data,
    )
}

/// Stands the room's gates in its doorways, locked.
pub(super) fn spawn_gates(
    commands: &mut Commands,
    room: &RoomConfig,
    data: &GameData,
    (asset_server, colorways): (&AssetServer, &ColorwayImages),
    colorway: Option<&ColorwayId>,
) {
    for (doorway, exit) in [(room.entrance_h(), false), (room.exit_h(), true)] {
        let Some(doorway) = doorway else {
            continue;
        };
        let at = standing(
            (doorway.x + doorway.width / 2.0) * H_WORLD_UNITS,
            doorway.y * H_WORLD_UNITS,
            GATE_PX,
            GATE_FLOOR_PX,
        );
        commands.spawn((
            piece(
                colorways.texture(asset_server, GATE_ART, colorway),
                Vec2::ZERO,
                GATE_PX,
            ),
            Transform::from_translation(at.extend(GATE_Z)),
            Gate {
                exit,
                open: false,
                way: 0.0,
            },
            shut(&doorway, data),
            RoomEntity,
        ));
    }
}

/// Opens the way out once the room is done with and its bonus item is gone,
/// and lets the hero past the room's right side.
pub(super) fn open_the_way(
    mut commands: Commands,
    (data, session): (Res<GameData>, Res<RunSession>),
    (asset_server, colorways): (Res<AssetServer>, Res<ColorwayImages>),
    pickups: Query<(), With<BonusPickup>>,
    mut gates: Query<(Entity, &mut Gate), Without<LeftBehind>>,
    mut players: Query<&mut PlayerBody>,
    mut sounds: ResMut<SoundQueue>,
) {
    if !session.way_open || !pickups.is_empty() {
        return;
    }
    let (Some(exit), Some(room)) = (way_out(&data, &session), data.rooms.get(&session.room_id))
    else {
        return;
    };
    for (entity, mut gate) in &mut gates {
        if !gate.exit || gate.open {
            continue;
        }
        gate.open = true;
        sounds.push(SoundCue::DoorOpen);
        let colorway = data.chapter(session.chapter_id).look.colorway.as_ref();
        commands.entity(entity).with_child((
            Transform::from_translation(spot(GATE_LAMP_PX, GATE_PX)),
            Visibility::default(),
            lamp(&data, colorway, 1.6),
        ));
        for mut player in &mut players {
            player.strays_h[1] = 2.0;
        }
        let art = |path| colorways.texture(&asset_server, path, colorway);
        lay_the_gangway(
            &mut commands,
            &data,
            Vec2::new(room.size.width_h, exit.y) * H_WORLD_UNITS,
            art(GANGWAY_ART),
            || lamp(&data, colorway, 0.9),
        );
    }
}

/// Lays the gangway out of the room's right wall, from `start` on its floor:
/// a deck, and its sections sunk out of sight until the hero comes up to
/// them (`raise_the_gangway`). Laid as the way out opens, so it is there
/// as the camera looks past the wall; the step out carries it over.
fn lay_the_gangway(
    commands: &mut Commands,
    data: &GameData,
    start: Vec2,
    image: Handle<Image>,
    lamp: impl Fn() -> Glowing,
) {
    let length = data.gameplay.room_flow.gangway.length_h * H_WORLD_UNITS;
    let deck = solid(
        Vec2::new(start.x - H_WORLD_UNITS, start.y - H_WORLD_UNITS / 3.0),
        Vec2::new(start.x + length, start.y),
        data,
    );
    commands.spawn((deck, RoomEntity));
    let width = SECTION_PX.x / PX_PER_H * H_WORLD_UNITS;
    let sections = usize::try_from((length / width).round() as i64).unwrap_or(0);
    for index in 0..sections {
        let home = standing(
            start.x + (index as f32 + 0.5) * width,
            start.y,
            SECTION_PX,
            SECTION_FLOOR_PX,
        );
        commands
            .spawn((
                piece(image.clone(), Vec2::ZERO, SECTION_PX),
                Transform::from_translation(home.extend(SECTION_Z)),
                Section { home, up: 0.0 },
                Visibility::Hidden,
                RoomEntity,
            ))
            .with_child((
                Transform::from_translation(spot(SECTION_LAMP_PX, SECTION_PX)),
                Visibility::default(),
                lamp(),
            ));
    }
}

/// Works the gates: an opening one stops nobody once its leaves stand clear,
/// a closing one stops everybody from the moment it starts.
pub(super) fn work_the_gates(
    mut commands: Commands,
    (time, data): (Res<Time>, Res<GameData>),
    mut gates: Query<(
        Entity,
        &mut Gate,
        &mut Sprite,
        &Transform,
        Has<PlatformSurface>,
    )>,
) {
    let step = time.delta_secs().min(0.05) / data.gameplay.room_flow.gangway.gate_s;
    for (entity, mut gate, mut sprite, transform, stops) in &mut gates {
        let way = (gate.way + if gate.open { step } else { -step }).clamp(0.0, 1.0);
        if gate.way.to_bits() != way.to_bits() {
            gate.way = way;
        }
        let last = GATE_FRAMES - 1;
        let frame = usize::try_from((way * last as f32).round() as i64)
            .unwrap_or(0)
            .min(last);
        let left = frame as f32 * GATE_PX.x;
        let rect = Rect::new(left, 0.0, left + GATE_PX.x, GATE_PX.y);
        if sprite.rect != Some(rect) {
            sprite.rect = Some(rect);
        }
        if gate.open && frame >= GATE_CLEAR_FRAME && stops {
            commands.entity(entity).remove::<PlatformSurface>();
        } else if !gate.open && !stops {
            // Short of the room's side, where the hero may still stand as
            // the gate they left through shuts.
            let half = H_WORLD_UNITS / 2.0;
            let floor = transform.translation.y
                - (GATE_FLOOR_PX - GATE_PX.y / 2.0) / PX_PER_H * H_WORLD_UNITS;
            let x = transform.translation.x;
            commands.entity(entity).insert(solid(
                Vec2::new(x - half, floor),
                Vec2::new(x + half * 0.4, floor + 2.0 * H_WORLD_UNITS),
                &data,
            ));
        }
    }
}

/// The hero through the gate and past the wall: the run moves on to the next
/// room, which `GameScreen::Passage` stands up round them.
pub(super) fn step_out(
    (data, mut session, mut crossing): (Res<GameData>, ResMut<RunSession>, ResMut<Crossing>),
    gates: Query<&Gate, Without<LeftBehind>>,
    players: Query<&Transform, With<PlayerBody>>,
    camera: Query<&Transform, With<RoomCamera>>,
    mut passage: ResMut<Passage>,
    mut next_screen: ResMut<NextState<GameScreen>>,
) {
    let (Some(_), Some(room), Some(next), Ok(player)) = (
        way_out(&data, &session),
        data.rooms.get(&session.room_id),
        session.next_room(),
        players.single(),
    ) else {
        return;
    };
    let out = player.translation.x >= room.size.width_h * H_WORLD_UNITS;
    if !out || !gates.iter().any(|gate| gate.exit && gate.open) {
        return;
    }
    let (Some(exit), Some(entrance)) = (
        room.exit_h(),
        data.rooms
            .get(&next.room_id)
            .and_then(RoomConfig::entrance_h),
    ) else {
        return;
    };
    let length_h = data.gameplay.room_flow.gangway.length_h;
    *passage = Passage {
        moved: Vec2::new(-(room.size.width_h + length_h), entrance.y - exit.y) * H_WORLD_UNITS,
        camera_from: camera
            .single()
            .map_or(Vec2::ZERO, |camera| camera.translation.truncate()),
        camera_velocity: Vec2::ZERO,
        length: length_h * H_WORLD_UNITS,
        left_height: room.size.height_h * H_WORLD_UNITS,
    };
    crossing.leave_chapter(session.chapter_id);
    session.walked_in = true;
    session.move_on(next);
    next_screen.set(GameScreen::Passage);
}

/// What of the room being left is scenery: it stays in sight behind the hero.
type Scenery = (
    With<RoomEntity>,
    Or<(
        With<Sprite>,
        With<devices::Device>,
        With<lighting::Light>,
        With<PlatformSurface>,
    )>,
    Without<PlayerBody>,
    Without<EnemyBody>,
    Without<EnemyHealthBar>,
    Without<EnemyHealthBarBackground>,
    Without<EnemyShieldIcon>,
    Without<motes::Mote>,
    Without<MeshMaterial2d<CityLightsMaterial>>,
    Without<lighting::OfTheAir>,
);

/// What stands in the room as it is left.
#[derive(SystemParam)]
pub(super) struct RoomLeft<'w, 's> {
    standing: Query<'w, 's, (Entity, &'static mut Transform), With<RoomEntity>>,
    /// The colliders of the platforms carry no transform of their own.
    bare: Query<'w, 's, Entity, (With<RoomEntity>, Without<Transform>)>,
    scenery: Query<'w, 's, (), Scenery>,
    heroes: Query<'w, 's, (), With<PlayerBody>>,
    surfaces: Query<'w, 's, &'static mut PlatformSurface>,
    motes: Query<'w, 's, &'static mut motes::Mote>,
    sections: Query<'w, 's, &'static mut Section>,
    gates: Query<'w, 's, (Entity, &'static mut Gate)>,
}

/// Moves the hero, and the room they leave with them, to where they stand
/// from the next room's origin, and takes the rest of that room away.
pub(super) fn carry_the_room_over(
    mut commands: Commands,
    passage: Res<Passage>,
    mut left: RoomLeft,
) {
    for (entity, mut transform) in &mut left.standing {
        if left.motes.contains(entity) {
            continue;
        }
        let hero = left.heroes.contains(entity);
        if !hero && !left.scenery.contains(entity) {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation += passage.moved.extend(0.0);
        if !hero {
            commands.entity(entity).insert(LeftBehind).remove::<(
                devices::Ladder,
                Interactable,
                combat::Hurts,
            )>();
        }
    }
    for entity in &left.bare {
        if left.surfaces.contains(entity) {
            commands.entity(entity).insert(LeftBehind);
        } else {
            commands.entity(entity).despawn();
        }
    }
    for mut surface in &mut left.surfaces {
        surface.shift(passage.moved);
    }
    for mut mote in &mut left.motes {
        mote.shift(passage.moved);
    }
    for mut section in &mut left.sections {
        section.home += passage.moved;
    }
    for (entity, mut gate) in &mut left.gates {
        gate.open = false;
        // Its light goes out with it.
        commands.entity(entity).despawn_children();
    }
}

/// `world::spawn_room` has stood the next room up: puts the camera back where
/// it was over the hero, lays the skyline on from where it was, opens the
/// room's gate and stands the buildings' outsides round the gangway.
pub(super) fn lay_the_passage(
    mut commands: Commands,
    (data, passage, mut session): (Res<GameData>, Res<Passage>, ResMut<RunSession>),
    (asset_server, colorways): (Res<AssetServer>, Res<ColorwayImages>),
    mut camera: Query<&mut Transform, With<RoomCamera>>,
    mut backdrops: Query<&mut BackgroundParallax>,
    mut gates: Query<(Entity, &mut Gate), Without<LeftBehind>>,
    mut players: Query<&mut PlayerBody>,
) {
    let Some(room) = data.rooms.get(&session.room_id) else {
        return;
    };
    if let Ok(mut camera) = camera.single_mut() {
        let at = passage.camera_from + passage.moved;
        camera.translation = at.extend(camera.translation.z);
    }
    session.skyline_slide += passage.moved.x;
    for mut backdrop in &mut backdrops {
        // A plain sky fills the room as it is, and has nowhere to slide.
        if backdrop.factor < 1.0 {
            let turn = backdrop.tile.x * 2.0;
            let slid = (session.skyline_slide * backdrop.factor + backdrop.tile.x).rem_euclid(turn);
            backdrop.base_x += slid - backdrop.tile.x;
        }
    }
    for (entity, mut gate) in &mut gates {
        if !gate.exit {
            gate.open = true;
            gate.way = 1.0;
            commands.entity(entity).remove::<PlatformSurface>();
        }
    }
    for mut player in &mut players {
        player.strays_h = [passage.length / H_WORLD_UNITS + 1.0, 0.0];
    }

    let colorway = data.chapter(session.chapter_id).look.colorway.as_ref();
    let art = |path| colorways.texture(&asset_server, path, colorway);
    let old_floor = passage.moved.y;
    let left = -passage.length;
    // The outside of the two buildings: what stands under each room, and the
    // wall going on above it.
    let reach = FACADE_REACH_H * H_WORLD_UNITS;
    let broad = FACADE_WIDTH_H * H_WORLD_UNITS;
    let new_top = room.size.height_h * H_WORLD_UNITS;
    let wall = H_WORLD_UNITS;
    for rect in [
        Rect::new(left - broad, old_floor - reach, left, old_floor),
        Rect::new(0.0, -reach, broad, 0.0),
        Rect::new(0.0, new_top, wall, new_top + reach),
        Rect::new(
            left - wall,
            old_floor + passage.left_height,
            left,
            old_floor + passage.left_height + reach,
        ),
    ] {
        // The image repeats, so a wall shows the part of it that it covers.
        let to_px = PX_PER_H / H_WORLD_UNITS;
        commands.spawn((
            Sprite {
                image: art(FACADE_ART),
                rect: Some(Rect::new(
                    rect.min.x * to_px,
                    -rect.max.y * to_px,
                    rect.max.x * to_px,
                    -rect.min.y * to_px,
                )),
                custom_size: Some(rect.size()),
                ..default()
            },
            Transform::from_translation(rect.center().extend(FACADE_Z)),
            LeftBehind,
            RoomEntity,
        ));
    }
}

/// Raises the gangway's sections as the hero comes up to them, each from
/// under the deck and a little past its place before it settles.
pub(super) fn raise_the_gangway(
    (time, data): (Res<Time>, Res<GameData>),
    players: Query<&Transform, (With<PlayerBody>, Without<Section>)>,
    mut sections: Query<(&mut Section, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let config = &data.gameplay.room_flow.gangway;
    let Ok(player) = players.single() else {
        return;
    };
    let reached = player.translation.x + config.rise_ahead_h * H_WORLD_UNITS;
    for (mut section, mut transform, mut sprite, mut visibility) in &mut sections {
        if section.home.x < reached {
            // Its lamp with it.
            visibility.set_if_neq(Visibility::Inherited);
            section.up = (section.up + time.delta_secs() / config.rise_s).min(1.0);
        }
        let left = 1.0 - section.up;
        let over = (section.up * std::f32::consts::PI).sin() * section.up * 0.12;
        let sunk = left * left * config.rise_h - over;
        transform.translation.y = section.home.y - sunk * H_WORLD_UNITS;
        sprite.color = Color::WHITE.with_alpha((section.up * 2.0).min(1.0));
    }
}

/// Swings the camera off the room left and ahead of the hero at once, brings
/// it to rest over the next one as they come in, shuts the gate behind them, and lets the room open once the camera
/// stands in it.
pub(super) fn walk_the_passage(
    mut commands: Commands,
    (time, data, mut passage): (Res<Time>, Res<GameData>, ResMut<Passage>),
    mut players: Query<(&mut PlayerBody, &Transform), Without<RoomCamera>>,
    mut gates: Query<&mut Gate, Without<LeftBehind>>,
    mut camera: Query<(&mut Transform, &RoomCamera)>,
    left_behind: Query<Entity, With<LeftBehind>>,
    mut next_screen: ResMut<NextState<GameScreen>>,
) {
    let (Ok((mut player, at)), Ok((mut camera, rig))) = (players.single_mut(), camera.single_mut())
    else {
        return;
    };
    let inside = INSIDE_H * H_WORLD_UNITS;
    if at.translation.x > inside {
        player.strays_h = [0.0; 2];
        for mut gate in &mut gates {
            gate.open = false;
        }
    }
    let shut_behind = gates.iter().all(|gate| !gate.open);
    let from = passage.camera_from + passage.moved;
    let to = rig.clamp_center_h(at.translation.truncate() / H_WORLD_UNITS, &data.gameplay)
        * H_WORLD_UNITS;
    let gone = ((at.translation.x + passage.length) / (passage.length + inside)).clamp(0.0, 1.0);
    let eased = gone * gone * (3.0 - 2.0 * gone);
    let config = &data.gameplay.room_flow.gangway;
    let ahead = at.translation.x + config.camera_lead_h * H_WORLD_UNITS;
    let target = Vec2::new(
        ahead + (to.x - ahead) * gone * gone,
        from.y + (to.y - from.y) * eased,
    );
    // A spring that never overshoots: it sets off and settles smoothly.
    let dt = time.delta_secs().min(0.05);
    let pull = config.camera_per_s;
    let here = camera.translation.truncate();
    let velocity = passage.camera_velocity;
    let velocity = velocity + ((target - here) * pull - velocity * 2.0) * pull * dt;
    passage.camera_velocity = velocity;
    let center = here + velocity * dt;
    camera.translation = center.extend(camera.translation.z);
    if shut_behind && center.distance(to) < SETTLED_H * H_WORLD_UNITS {
        for entity in &left_behind {
            commands.entity(entity).despawn();
        }
        next_screen.set(GameScreen::RoomIntro);
    }
}

/// The mark on the edge of the screen pointing to the way out, while the open
/// gate stands out of view, and the arrowhead on its rim.
#[derive(Component)]
pub(super) struct GateMarker {
    pointer: Entity,
}

/// The marker's pixels and its pointer's, and how far out its rim the pointer
/// stands.
const MARKER_PX: Vec2 = Vec2::new(27.0, 27.0);
const POINTER_PX: Vec2 = Vec2::new(9.0, 13.0);
const POINTER_OUT_PX: f32 = 17.0;

/// What says where the open gate lies from the middle of the view.
#[derive(SystemParam)]
pub(super) struct GateInView<'w, 's> {
    gates: Query<'w, 's, (&'static Gate, &'static Transform), Without<LeftBehind>>,
    camera: Query<'w, 's, &'static Transform, With<RoomCamera>>,
    screen_camera: Query<'w, 's, &'static Camera, With<ScreenCamera>>,
    ui_scale: Res<'w, UiScale>,
    data: Res<'w, GameData>,
}

impl GateInView<'_, '_> {
    /// Which way the open gate lies and where on the edge of the screen that
    /// is, in UI pixels from its top left, while it is out of view.
    fn out_of_view(&self) -> Option<(Vec2, Vec2)> {
        let (_, gate) = self.gates.iter().find(|(gate, _)| gate.exit && gate.open)?;
        let offset = (gate.translation - self.camera.single().ok()?.translation).truncate();
        let gameplay = &self.data.gameplay;
        let world_view =
            Vec2::new(gameplay.viewport_width_h(), gameplay.viewport.height_h) * H_WORLD_UNITS;
        if offset.abs().cmple(world_view / 2.0).all() {
            return None;
        }
        let view = self
            .screen_camera
            .single()
            .ok()
            .and_then(Camera::logical_viewport_size)
            .map_or(world_view, |view| view / self.ui_scale.0.max(f32::EPSILON));
        let markers = &gameplay.enemy_markers;
        let reach = view / 2.0 - Vec2::splat(markers.edge_margin_px + markers.diameter_px);
        // UI y runs down.
        let toward = Vec2::new(offset.x, -offset.y) * view / world_view;
        let shrink = (reach / toward.abs().max(Vec2::splat(f32::EPSILON))).min_element();
        Some((
            toward.normalize_or(Vec2::X),
            view / 2.0 + toward * shrink.min(1.0),
        ))
    }
}

/// Points to the way out once it stands open, for as long as it is out of view.
pub(super) fn point_to_the_gate(
    mut commands: Commands,
    (screen, session): (Res<State<GameScreen>>, Res<RunSession>),
    in_view: GateInView,
    (asset_server, colorways): (Res<AssetServer>, Res<ColorwayImages>),
    mut markers: Query<(Entity, &GateMarker, &mut Node)>,
    mut pointers: Query<(&mut Node, &mut UiTransform), Without<GateMarker>>,
) {
    let seen = (*screen.get() == GameScreen::Playing)
        .then(|| in_view.out_of_view())
        .flatten();
    let Some((toward, spot)) = seen else {
        for (marker, _, _) in &markers {
            commands.entity(marker).despawn();
        }
        return;
    };
    let scale = in_view.data.gameplay.enemy_markers.diameter_px / MARKER_PX.x;
    let corner = spot - MARKER_PX * scale / 2.0;
    let place = |node: &mut Node, corner: Vec2| {
        node.left = px(corner.x);
        node.top = px(corner.y);
    };
    let rim = (MARKER_PX / 2.0 + toward * POINTER_OUT_PX - POINTER_PX / 2.0) * scale;
    if let Ok((_, marker, mut node)) = markers.single_mut() {
        place(&mut node, corner);
        if let Ok((mut node, mut turn)) = pointers.get_mut(marker.pointer) {
            place(&mut node, rim);
            turn.rotation = Rot2::radians(toward.to_angle());
        }
        return;
    }
    let colorway = in_view
        .data
        .chapter(session.chapter_id)
        .look
        .colorway
        .as_ref();
    let image = |path, size: Vec2, corner: Vec2| {
        let mut node = Node {
            position_type: PositionType::Absolute,
            width: px(size.x * scale),
            height: px(size.y * scale),
            ..default()
        };
        place(&mut node, corner);
        (
            node,
            ImageNode::new(colorways.texture(&asset_server, path, colorway)),
            Pickable::IGNORE,
        )
    };
    let pointer = commands
        .spawn((
            image(POINTER_ART, POINTER_PX, rim),
            UiTransform::from_rotation(Rot2::radians(toward.to_angle())),
        ))
        .id();
    commands
        .spawn((image(MARKER_ART, MARKER_PX, corner), GateMarker { pointer }))
        .add_child(pointer);
}
