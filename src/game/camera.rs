use super::*;
use bevy::camera::ScalingMode;

pub(super) fn spawn_camera(mut commands: Commands, data: Res<GameData>) {
    let view_height = data.gameplay.viewport.height_h * H_WORLD_UNITS;
    let first_room = &data.rooms[&1];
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
        children![unlit],
        impact::Shake::default(),
        RoomCamera {
            size_h: Vec2::new(first_room.size.width_h, first_room.size.height_h),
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

/// Tracks the player horizontally, and vertically once they leave the dead
/// zone around the screen center; the view never leaves the room, but for the
/// tremble a landed blow gives it (`impact::Shake`). A staged moment draws it
/// nearer and onto what it is about (`CameraFocus`).
pub(super) fn follow_camera(
    time: Res<Time>,
    player: Query<&Transform, (With<PlayerBody>, Without<RoomCamera>)>,
    mut camera: Query<
        (
            &mut Transform,
            &mut Projection,
            &RoomCamera,
            Option<&impact::Shake>,
        ),
        With<RoomCamera>,
    >,
    mut focus: ResMut<CameraFocus>,
    data: Res<GameData>,
) {
    let Ok(player) = player.single() else {
        return;
    };
    let Ok((mut transform, mut projection, room_camera, shake)) = camera.single_mut() else {
        return;
    };
    if !focus.held {
        let step = data.gameplay.camera.focus_release_per_s * time.delta_secs();
        focus.zoom = move_towards(focus.zoom, 1.0, step);
        focus.pull = move_towards(focus.pull, 0.0, step);
    }
    focus.held = false;
    let player_h = player.translation.truncate() / H_WORLD_UNITS;
    let camera_y_h = transform.translation.y / H_WORLD_UNITS;
    let dead_zone_h = data.gameplay.camera.vertical_dead_zone_h;
    let target_h = Vec2::new(
        player_h.x,
        camera_y_h.clamp(player_h.y - dead_zone_h, player_h.y + dead_zone_h),
    )
    .lerp(focus.on_h, focus.pull);
    let center_h = room_camera.clamp_center_h_at(target_h, &data.gameplay, focus.zoom)
        + shake.map_or(Vec2::ZERO, |shake| shake.offset_h);
    transform.translation.x = center_h.x * H_WORLD_UNITS;
    transform.translation.y = center_h.y * H_WORLD_UNITS;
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

/// Background layers scroll horizontally at their parallax rate and stay
/// centered on the camera vertically, behind the room's drawn platforms.
pub(super) fn update_background_parallax(
    camera: Query<&Transform, With<RoomCamera>>,
    mut backgrounds: Query<(&mut Transform, &BackgroundParallax), Without<RoomCamera>>,
) {
    let Ok(camera) = camera.single() else {
        return;
    };
    for (mut transform, background) in &mut backgrounds {
        transform.translation.x =
            background.base_x + camera.translation.x * (1.0 - background.factor);
        transform.translation.y = camera.translation.y;
    }
}

#[derive(Component)]
pub(crate) struct BackgroundParallax {
    pub(crate) base_x: f32,
    pub(crate) factor: f32,
    /// The size one tile of the layer is drawn at, in world units.
    pub(crate) tile: Vec2,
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
