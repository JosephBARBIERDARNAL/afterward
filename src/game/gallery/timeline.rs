//! The take laid out along a line: a colour for each thing its subject is at, a
//! bright cut where it strikes, a red one where the hero is hurt, and a mark
//! under it for each sound, hollow for a cue nothing was recorded for.

use super::*;
use crate::game::ui_style::{DANGER, TEXT, TEXT_DIM, TEXT_MUTED, label};
use bevy::ui::RelativeCursorPosition;
use orders::Press;
use track::Stretch;

/// How much of a fight the line holds, in frames: the last of it.
const FIGHT_SHOWN: usize = 10 * 60;
const BAND_PX: f32 = 24.0;
const SOUND_PX: f32 = 9.0;
/// The shortest stretch its length is written on, as a share of the line.
const WRITTEN_SHARE: f32 = 0.045;

/// The line itself, which its marks are drawn on.
#[derive(Component)]
pub(in crate::game) struct Line;

#[derive(Component)]
pub(super) struct Playhead;

/// What the subject is at, and when.
#[derive(Component)]
pub(super) struct Reading;

/// The address of the frame on show.
#[derive(Component)]
pub(super) struct AddressShown;

/// What the line was last drawn for.
#[derive(Default, PartialEq)]
pub(super) struct Laid {
    line: Option<Entity>,
    frames: usize,
}

type Words<'w, 's, T> = Query<'w, 's, (&'static mut Text, &'static mut TextColor), With<T>>;

pub(super) fn draw(
    mut commands: Commands,
    gallery: Res<Gallery>,
    lines: Query<Entity, With<Line>>,
    mut playheads: Query<&mut Node, With<Playhead>>,
    mut readings: Words<Reading>,
    mut addresses: Query<&mut Text, (With<AddressShown>, Without<Reading>)>,
    mut laid: Local<Laid>,
) {
    let Ok(line) = lines.single() else {
        return;
    };
    let track = &gallery.track;
    // Until it is measured, a take's line would only grow and jump.
    if track.length.is_none() && !gallery.live() {
        return;
    }
    let last = track.length().max(1);
    let first = if gallery.live() {
        last.saturating_sub(FIGHT_SHOWN)
    } else {
        0
    };
    let span = if gallery.live() { FIGHT_SHOWN } else { last };
    let share = |frame: usize| frame.saturating_sub(first) as f32 / span as f32;

    let wanted = Laid {
        line: Some(line),
        frames: track.moments.len(),
    };
    if *laid != wanted {
        *laid = wanted;
        commands
            .entity(line)
            .despawn_children()
            .with_children(|line| lay(line, track, first, &share));
    }
    for mut playhead in &mut playheads {
        playhead.left = percent(100.0 * share(track.at.min(last)));
    }
    if let (Ok((mut text, mut color)), Some(now)) = (readings.single_mut(), track.now()) {
        let words = format!("{:.2}  {}", track.at_s(), now.beat.name());
        if text.0 != words {
            text.0 = words;
            // A dark one is lifted until it reads on the panel.
            let lift = if now.beat.color().luminance() > 0.12 {
                0.3
            } else {
                0.75
            };
            color.0 = now.beat.color().mix(&TEXT, lift);
        }
    }
    for mut text in &mut addresses {
        let address = reference::address(&gallery);
        if text.0 != address {
            text.0 = address;
        }
    }
}

fn lay(
    line: &mut ChildSpawnerCommands,
    track: &Track,
    first: usize,
    share: &impl Fn(usize) -> f32,
) {
    let mark = |frame: usize, width: f32, height: f32, color: Color| {
        (
            Node {
                position_type: PositionType::Absolute,
                left: percent(100.0 * share(frame)),
                width: px(width),
                height: px(height),
                margin: UiRect::left(px(-width / 2.0)),
                ..default()
            },
            BackgroundColor(color),
            Pickable::IGNORE,
        )
    };
    for Stretch { beat, from, to } in track.stretches() {
        if to <= first {
            continue;
        }
        let width = share(to) - share(from);
        let mut band = line.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(100.0 * share(from)),
                width: percent(100.0 * width),
                height: px(BAND_PX),
                border: UiRect::right(px(1)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(beat.color()),
            BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.6)),
            Pickable::IGNORE,
        ));
        if width >= WRITTEN_SHARE {
            band.with_child(label(
                format!("{:.2}", (to - from) as f32 * FRAME_S),
                13.0,
                if beat.color().luminance() > 0.12 {
                    Color::srgba(0.0, 0.0, 0.0, 0.75)
                } else {
                    TEXT_DIM
                },
            ));
        }
    }
    let seen = |frame: &&usize| **frame >= first;
    for frame in track.strikes.iter().filter(seen) {
        line.spawn(mark(*frame, 3.0, BAND_PX, Color::WHITE));
    }
    for frame in track.wounds.iter().filter(seen) {
        line.spawn(mark(*frame, 5.0, 5.0, DANGER));
    }
    // Those heard at once stand side by side.
    let mut beside = (usize::MAX, 0.0);
    for heard in track.sounds.iter().filter(|heard| heard.frame >= first) {
        beside = if beside.0 == heard.frame {
            (heard.frame, beside.1 + SOUND_PX + 3.0)
        } else {
            (heard.frame, 0.0)
        };
        let recorded = heard.recording.is_some();
        line.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(100.0 * share(heard.frame)),
                top: px(BAND_PX + 5.0),
                margin: UiRect::left(px(beside.1)),
                width: px(SOUND_PX),
                height: px(SOUND_PX),
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BorderColor::all(if recorded { TEXT } else { TEXT_MUTED }),
            BackgroundColor(if recorded { TEXT } else { Color::NONE }),
            RelativeCursorPosition::default(),
            Press {
                order: Order::GoTo(heard.frame + 1),
                hint: match &heard.recording {
                    Some(file) => format!("{}  {}", heard.cue, reference::file_name(file)),
                    None => format!("{}  not recorded", heard.cue),
                },
            },
        ));
    }
    line.spawn(mark(first, 2.0, BAND_PX + 8.0, Color::WHITE))
        .insert(Playhead);
}
