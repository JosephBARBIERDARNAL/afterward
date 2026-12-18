use super::*;
use bevy::{
    camera::{RenderTarget, ScalingMode, visibility::RenderLayers},
    image::ImageSampler,
    render::render_resource::TextureFormat,
    ui::IsDefaultUiCamera,
};

/// The render layer only the screen camera sees: the room's picture.
const SCREEN_LAYER: usize = 2;

/// The picture the room cameras draw the room in, at most
/// `window.max_render_height_px` tall, which the screen camera stretches over
/// the letterboxed view (`interface::update_letterbox`).
#[derive(Resource)]
pub(crate) struct RoomPicture(pub(crate) Handle<Image>);

impl RoomPicture {
    /// A picture `size` pixels large, smoothed as it is stretched.
    pub(crate) fn image(size: UVec2) -> Image {
        let mut image =
            Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
        image.sampler = ImageSampler::linear();
        image
    }
}

/// The sprite the screen camera shows the room's picture on.
#[derive(Component)]
pub(crate) struct PictureShown;

/// The camera drawing into the window: the room's picture, stretched over
/// the letterboxed view, and the interface over it at the window's own size.
#[derive(Component)]
pub(crate) struct ScreenCamera;

pub(super) fn spawn_camera(
    mut commands: Commands,
    data: Res<GameData>,
    mut images: ResMut<Assets<Image>>,
) {
    let picture = images.add(RoomPicture::image(UVec2::ONE));
    commands.spawn((
        Camera2d,
        Camera {
            order: 2,
            ..default()
        },
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: 1.0,
                height: 1.0,
            },
            ..OrthographicProjection::default_2d()
        }),
        RenderLayers::layer(SCREEN_LAYER),
        IsDefaultUiCamera,
        // Nothing drawn has edges to smooth, and multisampling the window and
        // the room's HDR picture took most of a frame's GPU time.
        Msaa::Off,
        ScreenCamera,
    ));
    commands.spawn((
        Sprite {
            image: picture.clone(),
            custom_size: Some(Vec2::ONE),
            ..default()
        },
        RenderLayers::layer(SCREEN_LAYER),
        PictureShown,
    ));
    commands.insert_resource(RoomPicture(picture.clone()));

    let view_height = data.gameplay.viewport.height_h * H_WORLD_UNITS;
    // The first room's size, until a room is shown: a room never smaller
    // than the view, should room 1 be missing.
    let first_room_h = data.rooms.get(&1).map_or(
        Vec2::new(
            data.gameplay.viewport_width_h(),
            data.gameplay.viewport.height_h,
        ),
        |room| Vec2::new(room.size.width_h, room.size.height_h),
    );
    // The room camera draws the world, which `lighting` lights; the camera
    // riding it draws what stands over the light, and the interface.
    let (lit, unlit) = lighting::camera_bundles(&data);
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: view_height,
            },
            ..OrthographicProjection::default_2d()
        }),
        lit,
        Msaa::Off,
        RenderTarget::from(picture.clone()),
        // The camera riding it draws into the same picture from its first
        // frame: drawn into the window meanwhile, its passes would mix the
        // two sizes.
        children![(unlit, RenderTarget::from(picture))],
        impact::Shake::default(),
        CameraFollow::default(),
        RoomCamera {
            size_h: first_room_h,
        },
        Transform::from_xyz(
            data.gameplay.viewport_width_h() / 2.0 * H_WORLD_UNITS,
            view_height / 2.0,
            100.0,
        ),
    ));
}

/// What a staged moment closes the camera on: taking the bonus item, the
/// player's death. Whatever holds the camera writes it every frame it does;
/// once nothing has, `follow_camera` lets it go at
/// `camera.focus_release_per_s`.
#[derive(Resource)]
pub(crate) struct CameraFocus {
    /// How much nearer than its usual view the camera stands: 1 is the usual.
    pub(crate) zoom: f32,
    /// What it closes on, in H, and how far its middle is drawn there from
    /// where it would otherwise follow the player, 0 to 1.
    pub(crate) on_h: Vec2,
    pub(crate) pull: f32,
    /// Written by whatever holds the camera this frame.
    pub(crate) held: bool,
}

impl Default for CameraFocus {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            on_h: Vec2::ZERO,
            pull: 0.0,
            held: false,
        }
    }
}

impl CameraFocus {
    /// Holds the camera this frame, `zoom` times nearer and drawn `pull` of
    /// the way to `on_h`.
    pub(crate) fn hold(&mut self, on_h: Vec2, zoom: f32, pull: f32) {
        *self = Self {
            zoom,
            on_h,
            pull,
            held: true,
        };
    }
}

/// Where the camera rests as it follows the player, before a moment's pull
/// and a blow's tremble are laid over it, and whether it is chasing them.
#[derive(Component, Default)]
pub(crate) struct CameraFollow {
    rest_h: Vec2,
    chasing: bool,
    direction: f32,
    turn_from_h: f32,
    look_ahead_h: f32,
    /// Where `follow_camera` last stood the camera, in world units: anything
    /// else having moved it since (a room opening, a door crossed, the
    /// editor) makes the camera rest where it was put.
    placed: Option<Vec2>,
}

/// The room camera as `follow_camera` moves it.
type FollowingCamera = (
    &'static mut Transform,
    &'static mut Projection,
    &'static RoomCamera,
    &'static mut CameraFollow,
    Option<&'static impact::Shake>,
);

/// How near its spot the chase must come to stop, in H.
const CHASE_SETTLED_H: f32 = 0.05;

/// Follows the player once they leave the dead zones around the screen
/// center: sideways it eases toward a spot ahead of their travel, and
/// stops once there. Turning requires some distance travelled back and
/// eases the look-ahead across; upward and downward it keeps them at the band's edge.
/// The view never leaves the room, but for the tremble a landed blow gives it
/// (`impact::Shake`), and once the way out is open it may run on past the
/// room's right wall, over the gangway up to the next room. A staged moment
/// draws it nearer and onto what it is about (`CameraFocus`).
pub(super) fn follow_camera(
    time: Res<Time>,
    player: Query<(&Transform, &PlayerBody), Without<RoomCamera>>,
    mut camera: Query<FollowingCamera>,
    gates: Query<&passage::Gate>,
    mut focus: ResMut<CameraFocus>,
    data: Res<GameData>,
) {
    let Ok((player, body)) = player.single() else {
        return;
    };
    let Ok((mut transform, mut projection, room_camera, mut follow, shake)) = camera.single_mut()
    else {
        return;
    };
    let config = &data.gameplay.camera;
    // The gangway is laid as the hero steps out; its far end is where the
    // next room will stand, kept out of view until then.
    let room_camera = &RoomCamera {
        size_h: room_camera.size_h
            + Vec2::X
                * if gates.iter().any(|gate| gate.exit && gate.open) {
                    data.gameplay.room_flow.gangway.length_h
                } else {
                    0.0
                },
    };
    if !focus.held {
        let step = config.focus_release_per_s * time.delta_secs();
        focus.zoom = move_towards(focus.zoom, 1.0, step);
        focus.pull = move_towards(focus.pull, 0.0, step);
    }
    focus.held = false;
    let standing = transform.translation.truncate();
    let player_h = player.translation.truncate() / H_WORLD_UNITS;
    if follow.placed != Some(standing) {
        follow.rest_h = standing / H_WORLD_UNITS;
        follow.chasing = false;
        follow.direction = body.facing.signum();
        follow.turn_from_h = player_h.x;
        follow.look_ahead_h = follow.direction * config.look_ahead_h;
    }
    let travelled_h = (player_h.x - follow.turn_from_h) * follow.direction;
    if travelled_h > 0.0 {
        follow.turn_from_h = player_h.x;
    } else if travelled_h <= -config.turn_distance_h {
        follow.direction = -follow.direction;
        follow.turn_from_h = player_h.x;
        follow.chasing = true;
    }
    let target_ahead_h = follow.direction * config.look_ahead_h;
    let turn_closed = 1.0 - (-config.turn_per_s * time.delta_secs()).exp();
    follow.look_ahead_h += (target_ahead_h - follow.look_ahead_h) * turn_closed;
    let half_band_h = config.dead_zone_width * data.gameplay.viewport_width_h() / 2.0;
    if (player_h.x - follow.rest_h.x).abs() > half_band_h {
        follow.chasing = true;
    }
    if follow.chasing {
        let ahead_h = player_h.x + follow.look_ahead_h;
        let spot_h = room_camera
            .clamp_center_h(Vec2::new(ahead_h, follow.rest_h.y), &data.gameplay)
            .x;
        let closed = 1.0 - (-config.follow_per_s * time.delta_secs()).exp();
        follow.rest_h.x += (spot_h - follow.rest_h.x) * closed;
        if (spot_h - follow.rest_h.x).abs() < CHASE_SETTLED_H
            && (target_ahead_h - follow.look_ahead_h).abs() < CHASE_SETTLED_H
        {
            follow.chasing = false;
        }
    }
    let dead_zone_h = config.vertical_dead_zone_h;
    follow.rest_h.y = follow
        .rest_h
        .y
        .clamp(player_h.y - dead_zone_h, player_h.y + dead_zone_h);
    follow.rest_h = room_camera.clamp_center_h(follow.rest_h, &data.gameplay);
    let target_h = follow.rest_h.lerp(focus.on_h, focus.pull);
    let center_h = room_camera.clamp_center_h_at(target_h, &data.gameplay, focus.zoom)
        + shake.map_or(Vec2::ZERO, |shake| shake.offset_h);
    transform.translation.x = center_h.x * H_WORLD_UNITS;
    transform.translation.y = center_h.y * H_WORLD_UNITS;
    follow.placed = Some(transform.translation.truncate());
    if let Projection::Orthographic(orthographic) = &mut *projection {
        orthographic.scale = 1.0 / focus.zoom.max(f32::EPSILON);
    }
}

/// Puts the camera back to its usual view at once, for the screens that must
/// not inherit a moment's zoom: the screen a run ends on, the main menu, a
/// door being crossed.
pub(super) fn let_go_of_the_camera(
    mut focus: ResMut<CameraFocus>,
    mut projections: Query<&mut Projection, With<RoomCamera>>,
) {
    *focus = CameraFocus::default();
    for mut projection in &mut projections {
        if let Projection::Orthographic(orthographic) = &mut *projection {
            orthographic.scale = 1.0;
        }
    }
}

/// Background layers scroll horizontally at their parallax rate, drift on
/// their own as the room's `layer_drift` sets them (on the virtual clock, so a
/// freeze or a won room's drag holds them too), wrapping round a tile, and stay
/// centered on the camera vertically, behind the room's drawn platforms.
pub(super) fn update_background_parallax(
    time: Res<Time>,
    camera: Query<&Transform, With<RoomCamera>>,
    mut backgrounds: Query<(&mut Transform, &BackgroundParallax), Without<RoomCamera>>,
) {
    let Ok(camera) = camera.single() else {
        return;
    };
    let elapsed_s = time.elapsed_secs();
    for (mut transform, background) in &mut backgrounds {
        let drifted = (elapsed_s * background.drift).rem_euclid(background.tile.x);
        transform.translation.x =
            background.base_x + camera.translation.x * (1.0 - background.factor) + drifted;
        transform.translation.y = camera.translation.y;
        if let Some(sway) = background.sway {
            let phase = elapsed_s * std::f32::consts::TAU / sway.period_s;
            transform.translation.x += phase.sin() * sway.amplitude_h[0] * H_WORLD_UNITS;
            transform.translation.y += phase.sin() * sway.amplitude_h[1] * H_WORLD_UNITS;
        }
    }
}

#[derive(Component)]
pub(crate) struct BackgroundParallax {
    pub(crate) base_x: f32,
    pub(crate) factor: f32,
    /// The size one tile of the layer is drawn at, in world units.
    pub(crate) tile: Vec2,
    /// How fast the layer drifts on its own, rightwards, in world units per
    /// second.
    pub(crate) drift: f32,
    pub(crate) sway: Option<crate::data::BackgroundSway>,
}

/// The room the camera is confined to, in H.
#[derive(Component)]
pub(crate) struct RoomCamera {
    pub(crate) size_h: Vec2,
}

impl RoomCamera {
    /// `center_h` moved just enough to keep the viewport inside the room.
    pub(crate) fn clamp_center_h(
        &self,
        center_h: Vec2,
        gameplay: &crate::data::GameplayConfig,
    ) -> Vec2 {
        self.clamp_center_h_at(center_h, gameplay, 1.0)
    }

    /// The same for a view `zoom` times nearer, which shows less of the room
    /// and so may stand nearer its edges.
    pub(crate) fn clamp_center_h_at(
        &self,
        center_h: Vec2,
        gameplay: &crate::data::GameplayConfig,
        zoom: f32,
    ) -> Vec2 {
        let half_view_h = Vec2::new(gameplay.viewport_width_h(), gameplay.viewport.height_h)
            / (2.0 * zoom.max(f32::EPSILON));
        center_h.clamp(half_view_h, (self.size_h - half_view_h).max(half_view_h))
    }
}
