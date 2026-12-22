//! Naming what is on show: its address, the few lines about it copied for a
//! prompt, and the pictures of a take `just gallery-shot` writes.

use super::*;
use bevy::{
    app::AppExit,
    camera::RenderTarget,
    clipboard::Clipboard,
    render::{
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    },
    window::PrimaryWindow,
};
use std::{fmt::Write, fs, path::PathBuf};
use track::{Beat, Track};

const SHOT_PX: UVec2 = UVec2::new(1280, 720);
/// Pictures drawn before one is kept: what is new in it has to reach the GPU.
const SETTLE: u32 = 4;
/// The same for the first, whose images are only just loaded.
const FIRST_SETTLE: u32 = 30;
/// Given up on after this many pictures without its images.
const GIVE_UP: u32 = 1800;
/// How long the copy button says it is done, in pictures.
const SAID: u16 = 70;
const TYPES: &str = "src/assets/enemies/enemy_types.yaml";

/// The pictures of a take being taken.
#[derive(Default)]
pub(super) struct Shots {
    /// The panels are in them.
    pub(super) panels: bool,
    /// The frames to take, once the take is measured.
    frames: Option<Vec<usize>>,
    /// How many were asked for, and how many are written.
    taken: usize,
    written: usize,
    drawn: u32,
}

impl Shots {
    pub(super) fn new(panels: bool) -> Self {
        Self {
            panels,
            ..default()
        }
    }
}

/// The image pictures are taken of, with no window to draw into.
#[derive(Resource)]
pub(super) struct Target(Handle<Image>);

/// `who/what` of `gallery`, without when.
fn subject(gallery: &Gallery) -> String {
    let armor = match gallery.armor {
        0 => String::new(),
        armor => format!("+{armor}"),
    };
    format!("{}{armor}/{}", gallery.subject, gallery.act_name())
}

pub(super) fn address(gallery: &Gallery) -> String {
    format!("{}@{:.2}", subject(gallery), gallery.track.at_s())
}

pub(super) fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Where in `file`, under the asset root, the last of `heads` is written: each
/// is the start of a line, looked for past the one before.
pub(super) fn place_in(data: &GameData, file: &str, heads: &[&str]) -> String {
    let line = fs::read_to_string(data.asset_root.join(file))
        .ok()
        .and_then(|yaml| line_past(&yaml, heads));
    line.map_or_else(
        || format!("src/assets/{file}"),
        |line| format!("src/assets/{file}:{line}"),
    )
}

fn line_past(yaml: &str, heads: &[&str]) -> Option<usize> {
    let mut lines = yaml.lines().enumerate();
    let mut found = None;
    for head in heads {
        // One with no margin of its own is found anywhere on its line.
        let is_it = |line: &str| {
            if head.starts_with("asset:") {
                line.contains(head)
            } else {
                line.starts_with(head)
            }
        };
        found = Some(lines.find(|(_, line)| is_it(line))?.0 + 1);
    }
    found
}

/// Where in the types' file `enemy` is written, or its attack `index`.
fn line_of(yaml: &str, enemy: &str, act: &Act, attack_key: Option<(&str, &str)>) -> Option<usize> {
    let head = format!("  {enemy}:");
    let start = yaml.lines().position(|line| line.trim_end() == head)?;
    if let (Act::Attack(_), Some((key, value))) = (act, attack_key) {
        let named = format!("{key}: {value}");
        let own = yaml
            .lines()
            .enumerate()
            .skip(start + 1)
            .take_while(|(_, line)| {
                line.is_empty()
                    || line.starts_with("   ")
                    || line.starts_with('#')
                    || line.starts_with("  #")
            })
            .find(|(_, line)| line.trim_start().trim_start_matches("- ").trim_end() == named)
            .map(|(line, _)| line + 1);
        if own.is_some() {
            return own;
        }
    }
    Some(start + 1)
}

/// Where in the data the act on show is written.
fn written_at(gallery: &Gallery, data: &GameData) -> String {
    let enemy = match &gallery.subject {
        Subject::Enemy(enemy) => enemy,
        Subject::Hero(weapon) => {
            let weapon = format!("  {}:", weapon.as_ref().unwrap_or(&data.weapons.first));
            let place = match &gallery.act {
                Act::Move(shown) => {
                    let (file, heads) = shown.written_at();
                    let of_the_weapon = [&*weapon];
                    let first: &[&str] = if file == hero::WEAPONS {
                        &of_the_weapon
                    } else {
                        &[]
                    };
                    place_in(data, file, &[first, &heads].concat())
                }
                Act::Clip(clip) => {
                    place_in(data, "player/animations.yaml", &[&format!("  {clip}:")])
                }
                Act::Die => place_in(data, "config/gameplay.yaml", &["moments:", "  death:"]),
                Act::Hurt => place_in(data, "config/gameplay.yaml", &["player:", "  hurt:"]),
                _ => place_in(data, hero::WEAPONS, &[&weapon]),
            };
            return format!("data: {place}");
        }
        Subject::Scenery(place) => {
            return match &gallery.act {
                Act::View(view) => scenery::describe(data, *place, view, gallery.track.at),
                _ => String::new(),
            };
        }
        Subject::Sounds => {
            let wave = gallery.wave.as_ref();
            return wave.map_or_else(String::new, |wave| wave.describe(data));
        }
    };
    let attack = match gallery.act {
        Act::Attack(index) => data
            .enemies
            .types
            .get(enemy)
            .and_then(|profile| acts::attacks(profile).get(index).copied()),
        _ => None,
    };
    let key = attack.map(|attack| {
        attack
            .id
            .as_deref()
            .map(|id| ("id", id))
            .or(attack.clip.as_deref().map(|clip| ("clip", clip)))
            .unwrap_or(("kind", attack.kind.as_str()))
    });
    let yaml = fs::read_to_string(data.asset_root.join("enemies/enemy_types.yaml"));
    let place = yaml
        .ok()
        .and_then(|yaml| line_of(&yaml, enemy, &gallery.act, key))
        .map_or_else(String::new, |line| format!(":{line}"));
    format!("data: {TYPES}{place}")
}

/// What a prompt needs to be about exactly the frame on show.
fn describe(gallery: &Gallery, data: &GameData) -> String {
    let track = &gallery.track;
    let mut words = address(gallery);
    let mut line = |text: String| {
        words.push('\n');
        words.push_str(&text);
    };
    if let Some(now) = track.now() {
        let frame = track.at.saturating_sub(1);
        let within = track
            .stretches()
            .into_iter()
            .find(|stretch| (stretch.from..stretch.to).contains(&frame));
        let beat = within.map_or_else(String::new, |stretch| {
            format!(
                "{}, {:.2} s into its {:.2} s; ",
                now.beat.name(),
                (track.at - stretch.from) as f32 * FRAME_S,
                (stretch.to - stretch.from) as f32 * FRAME_S
            )
        });
        if now.frames > 0 {
            line(format!(
                "{beat}frame {} of {} in {}",
                now.frame + 1,
                now.frames,
                now.sheet
            ));
        }
    }
    line(written_at(gallery, data));
    line(format!("see it: just gallery {}", address(gallery)));
    words
}

/// The take from end to end, for whoever cannot watch it.
fn summary(track: &Track) -> String {
    let at = |frame: usize| frame as f32 * FRAME_S;
    let mut events = track
        .stretches()
        .into_iter()
        .map(|stretch| {
            let length_s = at(stretch.to - stretch.from);
            (
                stretch.from,
                format!("{} ({length_s:.2} s)", stretch.beat.name()),
            )
        })
        .chain(
            track
                .strikes
                .iter()
                .map(|frame| (*frame, "> strikes".into())),
        )
        .chain(
            track
                .wounds
                .iter()
                .map(|frame| (*frame, "> hero hurt".into())),
        )
        .chain(track.sounds.iter().map(|heard| {
            let file = heard.recording.as_deref().map_or("not recorded", file_name);
            (heard.frame, format!("~ {}: {file}", heard.cue))
        }))
        .collect::<Vec<_>>();
    events.sort_by_key(|(frame, _)| *frame);
    let mut words = String::new();
    for (frame, event) in events {
        // Writing to a string never fails.
        if writeln!(words, "{:5.2}  {event}", at(frame)).is_err() {
            break;
        }
    }
    words
}

fn picture_path(gallery: &Gallery) -> PathBuf {
    let name = address(gallery).replace(['/', '@'], "-");
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target/gallery")
        .join(format!("{name}.png"))
}

/// Takes a picture of `image` at the frame on show, for `path`.
fn keep(commands: &mut Commands, image: Handle<Image>, path: PathBuf) {
    if let Some(Err(error)) = path.parent().map(fs::create_dir_all) {
        error!("Could not create the pictures' folder: {error}");
        return;
    }
    commands.spawn(Screenshot::image(image)).observe(
        move |captured: On<ScreenshotCaptured>, mut gallery: ResMut<Gallery>| {
            save_to_disk(&path)(captured);
            if let Some(shots) = &mut gallery.shots {
                println!("{}", path.display());
                shots.written += 1;
            }
        },
    );
}

/// Copies the frame on show for a prompt, with a picture of it beside.
pub(super) fn copy(
    mut commands: Commands,
    mut gallery: ResMut<Gallery>,
    data: Res<GameData>,
    picture: Res<RoomPicture>,
    clipboard: Option<ResMut<Clipboard>>,
) {
    match &mut gallery.copied {
        None => return,
        Some(0) => {}
        Some(SAID) => {
            gallery.copied = None;
            gallery.stale = true;
            return;
        }
        Some(shown) => {
            *shown += 1;
            return;
        }
    }
    gallery.copied = Some(1);
    let path = picture_path(&gallery);
    let shown = path
        .strip_prefix(env!("CARGO_MANIFEST_DIR"))
        .unwrap_or(&path);
    let words = format!(
        "{}\npicture: {}",
        describe(&gallery, &data),
        shown.display()
    );
    if let Some(mut clipboard) = clipboard
        && let Err(error) = clipboard.set_text(words)
    {
        error!("Could not copy: {error}");
    }
    keep(&mut commands, picture.0.clone(), path);
}

/// The two cameras a room is drawn by.
type RoomCameras = Or<(With<RoomCamera>, With<lighting::UnlitCamera>)>;

/// With no window, draws the room into an image instead.
pub(super) fn aim_at_a_picture(
    mut commands: Commands,
    gallery: Res<Gallery>,
    mut images: ResMut<Assets<Image>>,
    windows: Query<(), With<PrimaryWindow>>,
    cameras: Query<Entity, RoomCameras>,
    screens: Query<Entity, With<ScreenCamera>>,
    mut shown: Query<&mut Sprite, With<PictureShown>>,
) {
    let Some(shots) = gallery.shots.as_ref().filter(|_| windows.is_empty()) else {
        return;
    };
    let mut image = || {
        images.add(Image::new_target_texture(
            SHOT_PX.x,
            SHOT_PX.y,
            TextureFormat::Rgba8UnormSrgb,
            None,
        ))
    };
    let target = image();
    for camera in &cameras {
        commands
            .entity(camera)
            .insert(RenderTarget::from(target.clone()));
    }
    if !shots.panels {
        commands.insert_resource(Target(target));
        return;
    }
    // The room's picture is shown on the screen's, as in a window.
    for mut shown in &mut shown {
        shown.image = target.clone();
    }
    let screen_target = image();
    for screen in &screens {
        commands
            .entity(screen)
            .insert(RenderTarget::from(screen_target.clone()));
    }
    commands.insert_resource(Target(screen_target));
}

/// The frames that tell a take: the start and the middle of all it is at,
/// and every strike.
fn telling(gallery: &Gallery, data: &GameData) -> Vec<usize> {
    let track = &gallery.track;
    match &gallery.act {
        Act::View(view) => return scenery::telling(data, view, track.length()),
        // Its wave is drawn whole on any of them.
        Act::Sound(..) => return vec![track.length()],
        _ => {}
    }
    let mut frames = track
        .stretches()
        .into_iter()
        .filter(|stretch| stretch.to - stretch.from > 3 || stretch.beat == Beat::Strike)
        .flat_map(|stretch| {
            [
                stretch.from + 1,
                usize::midpoint(stretch.from, stretch.to) + 1,
            ]
        })
        .chain(track.strikes.iter().map(|frame| frame + 1))
        .map(|frame| frame.min(track.length()))
        .collect::<Vec<_>>();
    frames.sort_unstable();
    frames.dedup();
    frames
}

/// Takes the pictures asked for one after the other, says how the take goes,
/// and quits.
pub(super) fn take_the_pictures(
    mut commands: Commands,
    mut gallery: ResMut<Gallery>,
    data: Res<GameData>,
    target: Option<Res<Target>>,
    (images, sprites, backdrops): (
        Res<Assets<Image>>,
        Query<&Sprite>,
        Res<Assets<CityLightsMaterial>>,
    ),
    mut exit: MessageWriter<AppExit>,
) {
    let (Some(target), Some(mut shots)) = (target, gallery.shots.take()) else {
        return;
    };
    let length = gallery.track.length;
    let settled = gallery.seek.is_none() && !gallery.reset;
    'taking: {
        if length.is_none() || !settled {
            if gallery.live() {
                error!("a fight has no pictures: it goes as it is played");
                exit.write(AppExit::error());
            }
            break 'taking;
        }
        let frames = shots.frames.get_or_insert_with(|| {
            // Opened at one moment, only that one is wanted.
            if gallery.playing {
                telling(&gallery, &data)
            } else {
                vec![gallery.track.at]
            }
        });
        if shots.written == frames.len() {
            let named = if frames.len() == 1 {
                describe(&gallery, &data)
            } else {
                format!("{}\n{}", subject(&gallery), written_at(&gallery, &data))
            };
            println!("\n{named}\n\n{}", summary(&gallery.track));
            exit.write(AppExit::Success);
            break 'taking;
        }
        // The one before is still being written.
        if shots.written < shots.taken {
            break 'taking;
        }
        let Some(frame) = frames.get(shots.taken).copied() else {
            break 'taking;
        };
        if gallery.track.at != frame {
            gallery.go_to(frame);
            shots.drawn = 0;
            break 'taking;
        }
        gallery.playing = false;
        shots.drawn += 1;
        let loaded = sprites
            .iter()
            .all(|sprite| images.contains(sprite.image.id()))
            && backdrops
                .iter()
                .all(|(_, backdrop)| images.contains(backdrop.layer.id()));
        if !loaded {
            if shots.drawn > GIVE_UP {
                error!("the images of {} never loaded", gallery.subject);
                exit.write(AppExit::error());
            }
            break 'taking;
        }
        let wait = if shots.taken == 0 {
            FIRST_SETTLE
        } else {
            SETTLE
        };
        if shots.drawn >= wait {
            keep(&mut commands, target.0.clone(), picture_path(&gallery));
            shots.taken += 1;
        }
    }
    gallery.shots = Some(shots);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_found_key_by_key() {
        let yaml = "axe:\n  slam:\nsword:\n  slam:\n    asset: a.wav,\n";
        assert_eq!(line_past(yaml, &["sword:", "  slam:"]), Some(4));
        assert_eq!(line_past(yaml, &["axe:", "asset: a.wav,"]), Some(5));
        assert_eq!(line_past(yaml, &["sword:", "  dash:"]), None);
    }

    #[test]
    fn an_attack_is_found_in_its_own_enemy() {
        let yaml = "types:\n  mage:\n    attack:\n      id: slam\n  # The boss.\n  foreman:\n    # Its attacks.\n    attacks:\n      - id: ram\n      - id: slam\n";
        let line = |enemy, act: Act, key| line_of(yaml, enemy, &act, key);
        assert_eq!(line("foreman", Act::Appear, None), Some(6));
        assert_eq!(
            line("foreman", Act::Attack(1), Some(("id", "slam"))),
            Some(10)
        );
        assert_eq!(line("mage", Act::Attack(0), Some(("id", "ram"))), Some(2));
        assert_eq!(line("welder", Act::Appear, None), None);
    }
}
