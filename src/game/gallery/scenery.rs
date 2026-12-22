//! A chapter's scenery on show: its backdrop as it slides past, the rooms it
//! is laid over from end to end, the gate, and each prop close up. The hero
//! is left out, and the camera moves by itself.

use super::*;
use crate::data::{PropId, RoomConfig, RoomSizeConfig, SpawnPosition};
use stage::CUE;

/// What of a chapter's scenery is looked at.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::game) enum View {
    /// Its backdrop alone.
    Backdrop,
    /// A room seen from end to end.
    Room(u16),
    /// The way out of a room, opening.
    Gate,
    /// A prop, in the first room that has one.
    Prop(PropId),
}

/// A place no room is numbered.
const BARE_ROOM_ID: u16 = 998;
/// How much wider than the view the bare room is, for the layers to slide.
const SLIDE_H: f32 = 24.0;
/// How fast the camera goes over a room.
const PACE_H_S: f32 = 5.0;
/// How long a view with nothing to go over is looked at.
const LOOKED_AT: usize = 3 * 60;
/// How long the gate is looked at.
const GATE_LOOKED_AT: usize = 2 * 60;

/// The rooms a place plays: those of the pool and its boss's, or the Hub.
fn rooms_of(data: &GameData, place: u8) -> Vec<&RoomConfig> {
    let boss = RoomConfig::boss_room_id(place);
    data.rooms
        .values()
        .filter(|room| {
            if place == HUB {
                room.room_id == RoomConfig::HUB_ID
            } else {
                RoomConfig::in_the_pool(room.room_id) || room.room_id == boss
            }
        })
        .filter(|room| room.room_id != BARE_ROOM_ID)
        .collect()
}

/// Everything of `place` there is to look at.
pub(super) fn views(data: &GameData, place: u8) -> Vec<ActName> {
    let boss = RoomConfig::boss_room_id(place);
    let rooms = rooms_of(data, place);
    let mut views = vec![(View::Backdrop, String::from("backdrop"))];
    if place != HUB && data.chapter(place).has_gates() {
        views.push((View::Gate, "gate".into()));
    }
    for room in &rooms {
        let id = room.room_id;
        let name = match id {
            RoomConfig::HUB_ID => String::from("room"),
            _ if id == boss => "arena".into(),
            _ => format!("room_{id}"),
        };
        views.push((View::Room(id), name));
    }
    let props = rooms
        .iter()
        .flat_map(|room| &room.props)
        .map(|placed| &placed.prop)
        .collect::<BTreeSet<_>>();
    for prop in props {
        views.push((View::Prop(prop.clone()), format!("prop.{prop}")));
    }
    // What is looked at first comes first.
    views.sort_by_key(|(view, _)| match view {
        View::Backdrop => 0,
        View::Room(id) if *id == boss || *id == RoomConfig::HUB_ID => 1,
        View::Gate => 2,
        View::Prop(_) => 3,
        View::Room(_) => 4,
    });
    views
        .into_iter()
        .map(|(view, name)| ActName {
            act: Act::View(view),
            name,
        })
        .collect()
}

/// The room `view` of `place` is seen in, and where in it a prop stands.
fn seen_in<'a>(
    data: &'a GameData,
    place: u8,
    view: &View,
) -> Option<(&'a RoomConfig, Option<Vec2>)> {
    match view {
        View::Backdrop => data.rooms.get(&BARE_ROOM_ID).map(|room| (room, None)),
        View::Room(id) => data.rooms.get(id).map(|room| (room, None)),
        View::Gate => rooms_of(data, place)
            .into_iter()
            .find(|room| room.exit.is_some())
            .map(|room| (room, None)),
        View::Prop(prop) => rooms_of(data, place).into_iter().find_map(|room| {
            let placed = room.props.iter().find(|placed| placed.prop == *prop)?;
            let height_h = data.props.size_h(prop)?.y;
            let at = Vec2::new(placed.position_h.x_h, placed.position_h.y_h);
            Some((room, Some(at + Vec2::Y * height_h / 2.0)))
        }),
    }
}

/// Lays the room `view` is seen in, for the run to stand in.
pub(super) fn lay(data: &mut GameData, session: &mut RunSession, place: u8, view: &View) {
    if *view == View::Backdrop {
        let look = data
            .rooms
            .get(&RoomConfig::HUB_ID)
            .filter(|_| place == HUB)
            .and_then(|hub| hub.look.clone());
        let bare = RoomConfig {
            room_id: BARE_ROOM_ID,
            playable: false,
            size: RoomSizeConfig {
                width_h: data.gameplay.viewport_width_h() + SLIDE_H,
                height_h: data.gameplay.viewport.height_h,
            },
            look,
            player_spawn: Some(SpawnPosition { x_h: 2.0, y_h: 2.0 }),
            entrance: None,
            exit: None,
            platforms: Vec::new(),
            decorations: Vec::new(),
            props: Vec::new(),
            devices: Vec::new(),
            enemy_spawns: Vec::new(),
            bonus: None,
            echo_spots: Vec::new(),
        };
        data.rooms.insert(BARE_ROOM_ID, bare);
    }
    let Some(room_id) = seen_in(data, place, view).map(|(room, _)| room.room_id) else {
        error!("no room shows {view:?}");
        return;
    };
    // Empty, a room would lay its bonus at once.
    if let Some(room) = data.rooms.get_mut(&room_id) {
        room.bonus = None;
    }
    session.room_id = room_id;
}

/// The stops the camera goes over `view` by, in H: one for a view that
/// stands still.
fn stops(data: &GameData, place: u8, view: &View) -> Vec<Vec2> {
    let Some((room, at)) = seen_in(data, place, view) else {
        return vec![Vec2::ZERO];
    };
    if let Some(at) = at {
        return vec![at];
    }
    if *view == View::Gate
        && let Some(exit) = room.exit_h()
    {
        return vec![Vec2::new(exit.x + 1.0, exit.y + 1.5)];
    }
    let view_h = Vec2::new(
        data.gameplay.viewport_width_h(),
        data.gameplay.viewport.height_h,
    );
    let room_h = Vec2::new(room.size.width_h, room.size.height_h);
    let (low, high) = (view_h / 2.0, (room_h - view_h / 2.0).max(view_h / 2.0));
    // Row by row from the floor up, there and back.
    let rows = ((high.y - low.y) / view_h.y).ceil() as i32 + 1;
    (0..rows)
        .flat_map(|row| {
            let y = if rows == 1 {
                low.y
            } else {
                low.y + (high.y - low.y) * row as f32 / (rows - 1) as f32
            };
            let ends = if row % 2 == 0 {
                [low.x, high.x]
            } else {
                [high.x, low.x]
            };
            ends.map(|x| Vec2::new(x, y))
        })
        .collect()
}

/// How long the camera takes over `stops`, in frames.
fn way_frames(stops: &[Vec2]) -> usize {
    let way_h = stops
        .windows(2)
        .filter_map(|pair| Some(pair.first()?.distance(*pair.last()?)))
        .sum::<f32>();
    usize::try_from((way_h / PACE_H_S / FRAME_S).ceil() as i64).unwrap_or(0)
}

/// Whether the camera moves over `view`.
pub(super) fn goes_over(view: &View) -> bool {
    matches!(view, View::Backdrop | View::Room(_))
}

/// How long a take of `view` lasts, in frames.
pub(super) fn length(data: &GameData, place: u8, view: &View) -> usize {
    match view {
        View::Gate => GATE_LOOKED_AT,
        _ => way_frames(&stops(data, place, view)).max(LOOKED_AT),
    }
}

/// Where the camera looks `at` frames into `view`, in H.
pub(super) fn center_h(data: &GameData, place: u8, view: &View, at: usize) -> Vec2 {
    let stops = stops(data, place, view);
    let mut left_h = at.saturating_sub(1) as f32 * FRAME_S * PACE_H_S;
    let mut standing = stops.first().copied().unwrap_or_default();
    for stop in stops {
        let leg_h = standing.distance(stop);
        if left_h < leg_h {
            return standing.lerp(stop, left_h / leg_h);
        }
        left_h -= leg_h;
        standing = stop;
    }
    standing
}

/// Opens the gate, and ends the take.
pub(super) fn cue_the_view(
    mut gallery: ResMut<Gallery>,
    data: Res<GameData>,
    mut session: ResMut<RunSession>,
) {
    let (Subject::Scenery(place), Act::View(view)) = (&gallery.subject, &gallery.act) else {
        return;
    };
    let at = gallery.track.at;
    if *view == View::Gate && at == CUE {
        session.way_open = true;
    }
    let length = length(&data, *place, view);
    if gallery.track.length.is_none() && at >= length {
        gallery.track.length = Some(length);
    }
}

/// The frames that tell a take of `view`: one a view gone over, or how it
/// starts, turns and ends.
pub(super) fn telling(data: &GameData, view: &View, length: usize) -> Vec<usize> {
    match view {
        View::Prop(_) => vec![1],
        View::Gate => vec![1, CUE + 15, length],
        View::Backdrop | View::Room(_) => {
            let each = data.gameplay.viewport_width_h() * 0.75 / PACE_H_S / FRAME_S;
            let each = usize::try_from(each as i64).unwrap_or(length).max(1);
            (1..length).step_by(each).chain([length]).collect()
        }
    }
}

/// What the camera looks at, in words, and where that is written.
pub(super) fn describe(data: &GameData, place: u8, view: &View, at: usize) -> String {
    let Some((room, _)) = seen_in(data, place, view) else {
        return String::new();
    };
    let center = center_h(data, place, view, at);
    let mut files = Vec::new();
    if place != HUB {
        files.push(format!("src/assets/chapters/chapter_{place:02}.yaml"));
    }
    if room.room_id != BARE_ROOM_ID {
        let path = RoomConfig::file_path(std::path::Path::new("src/assets"), room.room_id);
        files.push(path.display().to_string());
    } else if place == HUB {
        files.push("src/assets/rooms/room_000.yaml".into());
    }
    let mut words = String::new();
    if room.room_id != BARE_ROOM_ID {
        words = format!(
            "room {}, looking at ({:.1}, {:.1}) H\n",
            room.room_id, center.x, center.y
        );
    }
    if let View::Prop(prop) = view {
        files.push(reference::place_in(
            data,
            "props/props.yaml",
            &[&format!("  {prop}:")],
        ));
    }
    format!("{words}data: {}", files.join(", "))
}
