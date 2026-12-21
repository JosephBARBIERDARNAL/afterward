//! A room's devices at work (`devices:` of a room file; their data and
//! tuning in `src/data/devices.rs`, their art in `devices/devices.yaml`).
//!
//! Each device is one entity standing at the middle of its bounds, carrying
//! a `Device` (its room entry, its clock and the frame it shows) and drawn by
//! a child `DevicePiece` sprite showing that frame. The training targets are
//! bodies of their own (`training.rs`).

use super::*;
use crate::{
    data::{ColorwayId, DeviceConfig, DeviceKind, DeviceTag, RoomConfig},
    game::interact::Interactable,
};
use bevy::math::Rect;

/// Devices stand over the platforms and the background props, behind the
/// bodies.
const DEVICE_Z: f32 = 2.0;

pub(super) struct DevicesPlugin;

impl Plugin for DevicesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            // The merchant goes on idling, and watching the hero, behind
            // their own shelves, and the rift turning as the hero is drawn in.
            (loop_idles, face_the_player, show_frames)
                .chain()
                .after(player::update_player)
                .run_if(
                    in_state(GameScreen::Playing)
                        .or_else(in_state(GameScreen::Shop))
                        .or_else(in_state(GameScreen::Dialogue))
                        .or_else(in_state(GameScreen::ConfirmRun))
                        .or_else(in_state(GameScreen::Transitioning)),
                ),
        );
    }
}

/// A device of the room at work.
#[derive(Component)]
pub(crate) struct Device {
    pub(crate) config: DeviceConfig,
    /// Seconds into its idle loop.
    pub(crate) elapsed_s: f32,
    /// The frame of its sheet it shows.
    pub(crate) frame: usize,
    /// How many frames its look's sheet has, and how fast a loop of them plays.
    frames: usize,
    fps: f32,
    /// Its look's frame size, in pixels.
    frame_px: [u32; 2],
}

/// The sprite drawing its device's frame.
#[derive(Component)]
struct DevicePiece;

/// Builds every device of `room`, as it stands the moment the room opens.
pub(super) fn spawn_devices(
    commands: &mut Commands,
    room: &RoomConfig,
    data: &GameData,
    asset_server: &AssetServer,
    colorways: &ColorwayImages,
    colorway: Option<&ColorwayId>,
) {
    let art = &data.devices;
    for config in &room.devices {
        let tag = config.kind.tag();
        // A training target is a body of its own (`training.rs`).
        if matches!(tag, DeviceTag::SparringPost | DeviceTag::HangedHull) {
            continue;
        }
        let Some(kind_art) = art.kinds.get(&tag) else {
            continue;
        };
        let bounds = config.bounds_h(art);
        let center = bounds.center() * H_WORLD_UNITS;
        let frame_px = kind_art.frame_px;
        let placement = &config.placement;
        let mut device = commands.spawn((
            Device {
                config: config.clone(),
                elapsed_s: 0.0,
                frame: 0,
                frames: kind_art.frames,
                fps: kind_art.fps,
                frame_px,
            },
            // Mirrored in its own frame.
            Transform::from_translation(center.extend(DEVICE_Z)).with_scale(Vec3::new(
                if placement.mirrored { -1.0 } else { 1.0 },
                1.0,
                1.0,
            )),
            Visibility::default(),
            RoomEntity,
        ));
        match &config.kind {
            DeviceKind::Merchant => {
                device.insert(Interactable {
                    reach_h: Vec2::new(1.1, 1.2),
                    verb: "trade",
                });
            }
            DeviceKind::Rift => {
                let light = &data.gameplay.room_flow.hub.rift;
                device.insert((
                    Interactable {
                        reach_h: Vec2::new(1.1, 1.6),
                        verb: "enter",
                    },
                    Glowing {
                        color: light.color.into(),
                        radius_h: light.radius_h,
                        brightness: 1.0,
                    },
                ));
            }
            DeviceKind::SparringPost | DeviceKind::HangedHull(_) => {}
        }
        let image = colorways.texture(asset_server, &kind_art.sheet, colorway);
        let size = Vec2::new(frame_px[0] as f32, frame_px[1] as f32) / art.px_per_h;
        device.with_children(|parent| {
            parent.spawn((
                Sprite {
                    image,
                    rect: Some(frame_rect(0, frame_px)),
                    custom_size: Some(size * H_WORLD_UNITS),
                    color: Color::WHITE.with_alpha(placement.opacity),
                    ..default()
                },
                DevicePiece,
            ));
        });
    }
}

/// Where frame `frame` of a strip of `frame_px` frames lies on its sheet.
fn frame_rect(frame: usize, [width, height]: [u32; 2]) -> Rect {
    let x = (frame as u32 * width) as f32;
    Rect::new(x, 0.0, x + width as f32, height as f32)
}

/// Loops each device's idle.
fn loop_idles(time: Res<Time>, mut devices: Query<&mut Device>) {
    let dt = time.delta_secs().min(0.05);
    for mut device in &mut devices {
        let loop_s = device.frames.max(1) as f32 / device.fps.max(f32::EPSILON);
        device.elapsed_s = (device.elapsed_s + dt).rem_euclid(loop_s);
        device.frame = usize::try_from((device.elapsed_s * device.fps) as i64).unwrap_or(0)
            % device.frames.max(1);
    }
}

/// Turns the merchant to the hero: drawn looking left, they are mirrored
/// while the hero stands to their right.
fn face_the_player(
    players: Query<&Transform, With<PlayerBody>>,
    devices: Query<(&Device, &GlobalTransform, &Children)>,
    mut sprites: Query<&mut Sprite, With<DevicePiece>>,
) {
    let Ok(player) = players.single() else {
        return;
    };
    for (device, at, children) in &devices {
        if device.config.kind != DeviceKind::Merchant {
            continue;
        }
        let to_the_right = player.translation.x > at.translation().x;
        for child in children {
            if let Ok(mut sprite) = sprites.get_mut(*child)
                && sprite.flip_x != to_the_right
            {
                sprite.flip_x = to_the_right;
            }
        }
    }
}

/// Shows each device's frame on its sprite.
fn show_frames(
    devices: Query<(&Device, &Children)>,
    mut pieces: Query<&mut Sprite, With<DevicePiece>>,
) {
    for (device, children) in &devices {
        let rect = frame_rect(device.frame, device.frame_px);
        for child in children {
            if let Ok(mut sprite) = pieces.get_mut(*child)
                && sprite.rect != Some(rect)
            {
                sprite.rect = Some(rect);
            }
        }
    }
}
