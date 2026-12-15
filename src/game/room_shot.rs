//! A picture of one room, whole, for looking at a layout without playing it:
//! `--room 3 --shot` builds the room as a run would, draws all of it into an
//! image rather than a window, writes `target/room-shots/room_003.png` and
//! quits; `--chapter 2` shows it in Chapter 2 (`room_003_ch2.png`). `--grid` rules it in H, so a spot in the picture can be read back
//! into the room's YAML. `scripts/room_shot.sh` (`just shot 3`) is the way in.
//!
//! The room is the real one — `world::spawn_room`, on the `Playing` screen —
//! held on its first frame: the clock is paused, so nobody moves. Three things
//! differ from what a player sees, since the player only ever sees a 16:9
//! window of it: the camera takes in the whole room, the backdrop is enlarged
//! to cover a room taller than it, and there is no HUD. The room's own
//! silhouettes stand where it places them, as in the editor.

use super::*;
use bevy::{
    app::AppExit,
    camera::{RenderTarget, ScalingMode},
    render::{
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    },
    sprite::Anchor,
    text::FontSize,
    time::TimeUpdateStrategy,
};
use std::{fs, path::PathBuf, str::FromStr, time::Duration};

/// The picture's longer side, at most. A room small enough is drawn at the
/// art's own size, `H_WORLD_UNITS` pixels per H, and no larger.
const LONG_SIDE_PX: f32 = 1920.0;
/// Frames the room is left to stand, once its images are in, before the
/// picture is taken: the textures still have to reach the GPU.
const SETTLE_FRAMES: u32 = 20;
/// Frames after which a room whose images never arrived is given up on.
const GIVE_UP_FRAMES: u32 = 1800;
/// The ruled lines stand this many H apart, and a number every few of them.
const GRID_LABEL_EVERY_H: usize = 5;
const GRID_LABEL_PX: f32 = 13.0;
const GRID_COLOR: Color = Color::srgb(0.75, 0.95, 1.0);
const GRID_Z: f32 = 50.0;

/// How long one frame lasts while the room plays out between two pictures.
const FRAME_S: f32 = 1.0 / 60.0;

/// What is taken of the room.
#[derive(Resource, Clone, Copy, Default)]
pub struct RoomShotPlugin {
    /// Rule the picture in H.
    pub grid: bool,
    /// Take several pictures as the room plays on, rather than its first frame.
    pub moments: Option<Moments>,
    /// Stand the hero here and frame the game's own view round them, rather
    /// than the whole room.
    pub hero: Option<HeroSpot>,
    /// In a Bloom chapter, wake the room first: as far as a clear spreading
    /// from the hero gets in this share of its time, 1 for all of it.
    pub bloom: Option<f32>,
}

/// How many pictures, and how many seconds of the game apart: `8`, or
/// `8:0.25`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moments {
    count: u32,
    every_s: f32,
}

impl FromStr for Moments {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (count, every_s) = value.split_once(':').unwrap_or((value, "0.1"));
        match (count.parse(), every_s.parse::<f32>()) {
            (Ok(count), Ok(every_s)) if count > 0 && every_s.is_finite() && every_s > 0.0 => {
                Ok(Self { count, every_s })
            }
            _ => Err(format!(
                "--moments expects how many pictures, and the seconds between them if not 0.1, \
                 such as 8 or 8:0.25, got {value:?}"
            )),
        }
    }
}

/// The middle of the hero's feet, in H: `12,4.5`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeroSpot(Vec2);

impl FromStr for HeroSpot {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value
            .split_once(',')
            .and_then(|(x, y)| Some(Vec2::new(x.parse().ok()?, y.parse().ok()?)))
            .filter(|spot| spot.is_finite())
            .map(Self)
            .ok_or_else(|| {
                format!("--hero expects where the feet stand, in H, such as 12,4.5, got {value:?}")
            })
    }
}

impl Plugin for RoomShotPlugin {
    fn build(&self, app: &mut App) {
        if self.moments.is_some() {
            // Even frames however slowly they are drawn, so the pictures fall
            // where they were asked for.
            app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
                FRAME_S,
            )));
        }
        if let Some(share) = self.bloom {
            app.insert_resource(bloom::BloomPreview { share, done: false });
        }
        app.insert_resource(RoomShot {
            asked: *self,
            target: Handle::default(),
            settled_frames: 0,
            waited_frames: 0,
            played_s: 0.0,
            requested: 0,
            saved: 0,
        })
        // After `Startup`, where the camera is spawned.
        .add_systems(PostStartup, (open_the_room, aim_the_camera))
        // Once the game's own camera systems have had their say, and before
        // the frame's transforms are worked out from what this leaves.
        .add_systems(
            PostUpdate,
            (stand_the_hero, frame_the_room, take_the_shot)
                .chain()
                .before(TransformSystems::Propagate),
        );
    }
}

#[derive(Resource)]
pub(super) struct RoomShot {
    asked: RoomShotPlugin,
    /// The image the camera draws the room into.
    target: Handle<Image>,
    settled_frames: u32,
    waited_frames: u32,
    /// How long the room has played on since its first picture.
    played_s: f32,
    /// How many pictures were asked for so far, and how many are written.
    requested: u32,
    saved: u32,
}

impl RoomShot {
    /// The size of what is framed: the game's view round the hero, or the room.
    fn framed_h(&self, room: &RoomConfig, data: &GameData) -> Vec2 {
        if self.asked.hero.is_some() {
            Vec2::new(
                data.gameplay.viewport_width_h(),
                data.gameplay.viewport.height_h,
            )
        } else {
            Vec2::new(room.size.width_h, room.size.height_h)
        }
    }
}

/// Opens the start room with the clock stopped, so it holds its first frame.
fn open_the_room(
    start_room: Res<StartRoom>,
    mut session: ResMut<RunSession>,
    mut next_screen: ResMut<NextState<GameScreen>>,
    mut clock: ResMut<Time<Virtual>>,
) {
    session.room_id = start_room.room_id;
    // A boss room stands in its own chapter.
    session.chapter_id =
        RoomConfig::boss_room_of(start_room.room_id).unwrap_or(start_room.chapter_id);
    next_screen.set(GameScreen::Playing);
    clock.pause();
}

/// Puts the hero down where they were asked for, once the room stands.
fn stand_the_hero(shot: Res<RoomShot>, mut heroes: Query<&mut Transform, Added<PlayerBody>>) {
    let Some(HeroSpot(feet)) = shot.asked.hero else {
        return;
    };
    for mut hero in &mut heroes {
        hero.translation.x = feet.x * H_WORLD_UNITS;
        hero.translation.y = (feet.y + 0.5) * H_WORLD_UNITS;
    }
}

/// Points the camera at an image of the room's own shape instead of a window,
/// and rules the room in H when a grid was asked for.
fn aim_the_camera(
    mut commands: Commands,
    data: Res<GameData>,
    start_room: Res<StartRoom>,
    mut shot: ResMut<RoomShot>,
    mut images: ResMut<Assets<Image>>,
    mut camera: Query<(Entity, &mut Projection), With<RoomCamera>>,
    screen: Query<Entity, With<ScreenCamera>>,
) {
    // The interface is left out of the picture: no camera draws it.
    for entity in &screen {
        commands
            .entity(entity)
            .remove::<bevy::ui::IsDefaultUiCamera>();
    }
    let Some(room) = data.rooms.get(&start_room.room_id) else {
        return;
    };
    let size_h = shot.framed_h(room, &data);
    let px_per_h = if shot.asked.hero.is_some() {
        LONG_SIDE_PX / size_h.x
    } else {
        (LONG_SIDE_PX / size_h.max_element()).min(H_WORLD_UNITS)
    };
    let size_px = (size_h * px_per_h).round().as_uvec2();

    shot.target = images.add(Image::new_target_texture(
        size_px.x,
        size_px.y,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    if let Ok((entity, mut projection)) = camera.single_mut() {
        *projection = Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: size_h.x * H_WORLD_UNITS,
                height: size_h.y * H_WORLD_UNITS,
            },
            ..OrthographicProjection::default_2d()
        });
        commands
            .entity(entity)
            .insert(RenderTarget::from(shot.target.clone()));
    }

    if !shot.asked.grid {
        return;
    }
    let size_h = Vec2::new(room.size.width_h, room.size.height_h);
    // One picture pixel, in world units: lines that thin stay crisp.
    let px = H_WORLD_UNITS / px_per_h;
    let font = TextFont {
        font_size: FontSize::Px(GRID_LABEL_PX * px),
        ..default()
    };
    // Vertical lines first, then horizontal ones: `along` is the axis a line
    // is counted on, `across` the one it runs the length of.
    for (along, across) in [(Vec2::X, Vec2::Y), (Vec2::Y, Vec2::X)] {
        for line in 0..=usize::try_from(size_h.dot(along).floor() as i64).unwrap_or(0) {
            let labelled = line % GRID_LABEL_EVERY_H == 0;
            let at = along * line as f32 * H_WORLD_UNITS;
            commands.spawn((
                Sprite::from_color(
                    GRID_COLOR.with_alpha(if labelled { 0.4 } else { 0.12 }),
                    along * px + across * size_h.dot(across) * H_WORLD_UNITS,
                ),
                Anchor::BOTTOM_LEFT,
                Transform::from_translation(at.extend(GRID_Z)),
            ));
            // The corner would carry both axes' zero: the vertical one has it.
            if labelled && (line > 0 || along == Vec2::X) {
                commands.spawn((
                    Text2d::new(line.to_string()),
                    font.clone(),
                    TextColor(GRID_COLOR),
                    Anchor::BOTTOM_LEFT,
                    Transform::from_translation((at + Vec2::splat(2.0 * px)).extend(GRID_Z)),
                ));
            }
        }
    }
}

/// What the picture waits on: the room's images, on its sprites and on the
/// layers of its backdrop.
#[derive(SystemParam)]
struct RoomImages<'w, 's> {
    images: Res<'w, Assets<Image>>,
    sprites: Query<'w, 's, &'static Sprite>,
    backdrops: Res<'w, Assets<CityLightsMaterial>>,
    bloom: Res<'w, Assets<bloom::BloomMaterial>>,
}

/// Frames the whole room every frame, or the view round the hero, over what
/// the game's own camera systems just did.
fn frame_the_room(
    data: Res<GameData>,
    session: Res<RunSession>,
    shot: Res<RoomShot>,
    mut camera: Query<(&mut Transform, &RoomCamera)>,
    mut backgrounds: Query<(&mut Transform, &BackgroundParallax), Without<RoomCamera>>,
) {
    let Some(room) = data.rooms.get(&session.room_id) else {
        return;
    };
    if let Some(HeroSpot(feet)) = shot.asked.hero {
        // The backdrop stands as the game's own parallax has it there.
        if let Ok((mut transform, rig)) = camera.single_mut() {
            let center = rig.clamp_center_h(feet + Vec2::Y * 0.5, &data.gameplay) * H_WORLD_UNITS;
            transform.translation.x = center.x;
            transform.translation.y = center.y;
            for (mut layer, background) in &mut backgrounds {
                layer.translation.x = background.base_x + center.x * (1.0 - background.factor);
                layer.translation.y = center.y;
            }
        }
        return;
    }
    let size = Vec2::new(room.size.width_h, room.size.height_h) * H_WORLD_UNITS;
    if let Ok((mut transform, _)) = camera.single_mut() {
        transform.translation.x = size.x / 2.0;
        transform.translation.y = size.y / 2.0;
    }
    // The backdrop is as tall as the player's view and follows it; here it is
    // laid flat over the room, enlarged until it covers the room's height.
    // Each layer stands where `update_background_parallax` puts it with the
    // camera against the room's left wall, so what a layer hangs in the
    // middle of the view (a moon) is in the middle of a one-view room here.
    let opening_x = data.gameplay.viewport_width_h() / 2.0 * H_WORLD_UNITS;
    for (mut transform, background) in &mut backgrounds {
        let enlarged = (size.y / background.tile.y).max(1.0);
        transform.translation.x =
            (background.base_x + opening_x * (1.0 - background.factor)) * enlarged;
        transform.translation.y = size.y / 2.0;
        let reflection = transform.scale.x.signum();
        transform.scale = (background.tile * enlarged).extend(1.0);
        transform.scale.x *= reflection;
    }
}

/// Takes the picture once everything the room shows has loaded, lets the room
/// play on from there when several were asked for, and quits with the last.
fn take_the_shot(
    mut commands: Commands,
    session: Res<RunSession>,
    mut shot: ResMut<RoomShot>,
    room_images: RoomImages,
    mut clock: ResMut<Time<Virtual>>,
    mut exit: MessageWriter<AppExit>,
) {
    let moments = shot.asked.moments;
    let count = moments.map_or(1, |moments| moments.count);
    if shot.saved == count {
        exit.write(AppExit::Success);
    }
    if shot.requested == count {
        return;
    }
    shot.waited_frames += 1;
    let RoomImages {
        images,
        sprites,
        backdrops,
        bloom,
    } = room_images;
    // What joins the room as it plays on is drawn as soon as the game has it.
    let loaded = shot.requested > 0
        || session.world_loaded
            && sprites
                .iter()
                .all(|sprite| images.contains(sprite.image.id()))
            && backdrops
                .iter()
                .all(|(_, backdrop)| images.contains(backdrop.layer.id()))
            && bloom
                .iter()
                .all(|(_, material)| material.images_loaded(&images));
    if !loaded {
        shot.settled_frames = 0;
        if shot.waited_frames > GIVE_UP_FRAMES {
            error!("Room {}: its images never loaded", session.room_id);
            exit.write(AppExit::error());
        }
        return;
    }
    shot.settled_frames += 1;
    if shot.settled_frames < SETTLE_FRAMES {
        return;
    }
    if let Some(moments) = moments {
        if shot.requested == 0 {
            clock.unpause();
        } else {
            shot.played_s += clock.delta_secs();
            if shot.played_s + FRAME_S / 2.0 < shot.requested as f32 * moments.every_s {
                return;
            }
        }
    }

    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/room-shots");
    if let Err(error) = fs::create_dir_all(&directory) {
        error!("Could not create {}: {error}", directory.display());
        exit.write(AppExit::error());
        return;
    }
    // A room shown in another chapter than the first says which.
    let path = directory.join(format!(
        "room_{:03}{}{}{}{}{}.png",
        session.room_id,
        if session.chapter_id == 1 {
            String::new()
        } else {
            format!("_ch{}", session.chapter_id)
        },
        if shot.asked.grid { "_grid" } else { "" },
        if shot.asked.hero.is_some() {
            "_view"
        } else {
            ""
        },
        shot.asked.bloom.map_or_else(String::new, |share| format!(
            "_bloom{:03}",
            u32::try_from((share * 100.0).round() as i32).unwrap_or(0)
        )),
        moments.map_or_else(String::new, |_| format!("_{:02}", shot.requested + 1))
    ));
    commands
        .spawn(Screenshot::image(shot.target.clone()))
        .observe(
            move |captured: On<ScreenshotCaptured>, mut shot: ResMut<RoomShot>| {
                save_to_disk(&path)(captured);
                println!("{}", path.display());
                shot.saved += 1;
            },
        );
    shot.requested += 1;
}
