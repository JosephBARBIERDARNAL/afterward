//! Room layouts from `rooms/room_NNN.yaml`.

use std::path::{Path, PathBuf};

use bevy::math::{Rect, Vec2};
use serde::Deserialize;

use super::{ChapterConfig, DeviceConfig, EnemySlot, EnemyTypeId, Fill, Look, PropCatalog, PropId};

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RoomConfig {
    pub room_id: u16,
    /// Whether runs may draw the room: one left out is never played, so a
    /// chapter's unfinished rooms stay out of the run.
    #[serde(default)]
    pub playable: bool,
    pub size: RoomSizeConfig,
    /// How the room is drawn whatever chapter it is played in: only the Hub,
    /// which stands in no chapter, has a look of its own. Every other room
    /// takes its chapter's (`ChapterConfig::look`).
    #[serde(default)]
    pub look: Option<Look>,
    /// Where the hero starts in a room with no entrance (the Hub, the test
    /// room): in any other, just inside it (`spawn`).
    #[serde(default)]
    pub player_spawn: Option<SpawnPosition>,
    /// The door in the room's left wall it is walked into through, which says
    /// where the hero starts. Every room of a run has one.
    #[serde(default)]
    pub entrance: Option<RoomEntrance>,
    /// The door in the room's right wall, which a gangway leads on from to the
    /// next room. Every playable room of the pool has one; the Hub, a
    /// boss room and the test room are left as smoke.
    #[serde(default)]
    pub exit: Option<RoomExit>,
    /// Solid platforms: bodies land on their top, are stopped by their sides,
    /// and bump their head on their underside. They stop shots too.
    pub platforms: Vec<PlatformConfig>,
    /// Non-solid panels behind the platforms or in front of the bodies.
    #[serde(default)]
    pub decorations: Vec<DecorationConfig>,
    /// Sprites standing at a spot: crates, lamps, lasers. Scenery only.
    #[serde(default)]
    pub props: Vec<PropConfig>,
    /// Traps, moving and folding platforms, buttons, doors and ladders.
    #[serde(default)]
    pub devices: Vec<DeviceConfig>,
    pub enemy_spawns: Vec<EnemySpawnConfig>,
    /// Where the room's bonus item lies once every enemy is down; in the
    /// Hub, where the next run's bonus choice is offered.
    pub bonus: SpawnPosition,
    /// Where an echo of the hero may stand (its feet), one for each run that
    /// died, each on a spot drawn at random. Only the Hub places any.
    #[serde(default)]
    pub echo_spots: Vec<SpawnPosition>,
}

impl RoomConfig {
    /// How many chapters a run crosses at most.
    pub(crate) const CHAPTERS: u8 = 10;
    /// Chapter `n`'s boss room is room `BOSS_ROOMS + n`.
    const BOSS_ROOMS: u16 = 900;
    /// The test room, outside the run: a sandbox the debug editor's playtest
    /// can open, where the build window toggles every bonus and the waves
    /// start over once they are down.
    pub(crate) const TEST_ROOM_ID: u16 = 999;
    /// The Hub: where death leads back to and the next run's bonus is chosen.
    pub(crate) const HUB_ID: u16 = 0;

    /// The room chapter `chapter_id`'s boss is fought in: its boss room,
    /// stored beside the chapter (`chapters/chapter_NN_boss.yaml`).
    pub(crate) fn boss_room_id(chapter_id: u8) -> u16 {
        Self::BOSS_ROOMS + u16::from(chapter_id)
    }

    /// The chapter whose boss room `room_id` is, if it is one.
    pub(crate) fn boss_room_of(room_id: u16) -> Option<u8> {
        room_id
            .checked_sub(Self::BOSS_ROOMS)
            .and_then(|chapter| u8::try_from(chapter).ok())
            .filter(|chapter| (1..=Self::CHAPTERS).contains(chapter))
    }

    /// Whether room `room_id` is one of the pool any chapter draws its rooms
    /// from: neither the Hub, a boss room, nor the test room.
    pub(crate) fn in_the_pool(room_id: u16) -> bool {
        room_id != Self::HUB_ID && room_id < Self::BOSS_ROOMS
    }

    /// How wide and tall a doorway is, in H: the room's outer wall is one H
    /// thick, and a doorway goes right through it.
    const DOORWAY_H: Vec2 = Vec2::new(1.0, 2.0);

    /// How far from the room's left side the hero starts: just inside its
    /// entrance.
    const SPAWN_INSIDE_H: f32 = 2.0;

    /// Where the hero starts: their feet.
    pub(crate) fn spawn(&self) -> SpawnPosition {
        self.player_spawn.unwrap_or_else(|| SpawnPosition {
            x_h: Self::SPAWN_INSIDE_H,
            y_h: self.entrance.map_or(0.0, |entrance| entrance.y_h),
        })
    }

    /// The doorway of the room's entrance, in its left wall.
    pub(crate) fn entrance_h(&self) -> Option<RectH> {
        let entrance = self.entrance?;
        Some(self.doorway(0.0, entrance.y_h))
    }

    /// The doorway of the room's exit, in its right wall.
    pub(crate) fn exit_h(&self) -> Option<RectH> {
        let exit = self.exit?;
        Some(self.doorway(self.size.width_h - Self::DOORWAY_H.x, exit.y_h))
    }

    fn doorway(&self, x: f32, y: f32) -> RectH {
        RectH {
            x,
            y,
            width: Self::DOORWAY_H.x,
            height: Self::DOORWAY_H.y,
        }
    }

    /// The room as it stands in play: its doorways cut through the platforms
    /// and cleared of the solid props that make up its walls.
    pub(crate) fn with_doorways(&self, props: &PropCatalog) -> Self {
        let mut room = self.clone();
        for doorway in self.entrance_h().into_iter().chain(self.exit_h()) {
            room.platforms = room
                .platforms
                .into_iter()
                .flat_map(|block| {
                    let pieces = if block.placement.rotation_deg == 0.0 {
                        block.rect_h.without(&doorway)
                    } else {
                        vec![block.rect_h]
                    };
                    pieces.into_iter().map(move |rect_h| PlatformConfig {
                        rect_h,
                        ..block.clone()
                    })
                })
                .collect();
            room.props.retain(|placed| {
                !props.solid_corners_h(placed).into_iter().any(|corners| {
                    let middle = corners.into_iter().sum::<Vec2>() / 4.0;
                    doorway.holds(middle)
                })
            });
        }
        room
    }

    /// What keeps `doorway` from being walked through, if anything: the floor
    /// has to run up to it from inside the room, with nothing standing on it.
    pub(crate) fn blocks_the_doorway(&self, doorway: &RectH) -> Option<&'static str> {
        let inside = RectH {
            x: if doorway.x > 0.0 {
                doorway.x - doorway.width
            } else {
                doorway.right()
            },
            ..*doorway
        };
        let level = |block: &&PlatformConfig| block.placement.rotation_deg == 0.0;
        let mut blocks = self
            .platforms
            .iter()
            .filter(level)
            .map(|block| block.rect_h);
        if doorway.y < 0.0 || doorway.top() > self.size.height_h {
            Some("stands outside the room")
        } else if !self
            .platforms
            .iter()
            .filter(level)
            .map(|block| block.rect_h)
            .any(|rect| {
                (rect.top() - doorway.y).abs() < 0.02
                    && rect.x <= inside.x + 0.01
                    && rect.right() >= inside.right() - 0.01
            })
        {
            Some("needs a floor running up to it, at its own height")
        } else if blocks.any(|rect| rect.overlaps(&inside)) {
            Some("has a platform standing in front of it")
        } else {
            None
        }
    }

    /// Where room `room_id` is stored under the asset root: a boss room
    /// beside its chapter, any other in `rooms/`.
    pub(crate) fn file_path(asset_root: &Path, room_id: u16) -> PathBuf {
        match Self::boss_room_of(room_id) {
            Some(chapter_id) => {
                asset_root.join(format!("chapters/chapter_{chapter_id:02}_boss.yaml"))
            }
            None => asset_root.join(format!("rooms/room_{room_id:03}.yaml")),
        }
    }
}

/// The door a room is walked into through.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct RoomEntrance {
    /// The floor it opens on, in H. It always stands in the room's left wall.
    pub y_h: f32,
}

/// The door a room is left through.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct RoomExit {
    /// The floor it opens on, in H. It always stands in the room's right
    /// wall, wherever that is.
    pub y_h: f32,
}

/// The gate, the gangway and the outside of the buildings, drawn by
/// `art/crossings/gangway.py` and redrawn in every colorway.
pub(crate) const CROSSING_ART: [&str; 5] =
    [GATE_ART, GANGWAY_ART, FACADE_ART, MARKER_ART, POINTER_ART];
pub(crate) const GATE_ART: &str = "props/crossings/gate.png";
pub(crate) const GANGWAY_ART: &str = "props/crossings/gangway.png";
pub(crate) const FACADE_ART: &str = "props/crossings/facade.png";
pub(crate) const MARKER_ART: &str = "props/crossings/marker.png";
pub(crate) const POINTER_ART: &str = "props/crossings/pointer.png";

/// The room's extent in H. Both sides are at least one viewport, so the view
/// never shows past the room.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RoomSizeConfig {
    pub width_h: f32,
    pub height_h: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct SpawnPosition {
    #[serde(alias = "x")]
    pub x_h: f32,
    #[serde(alias = "y")]
    pub y_h: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PlatformConfig {
    /// What it is painted with: a material or a plain color.
    #[serde(flatten)]
    pub fill: Fill,
    pub rect_h: RectH,
    /// Mirrored, turned about the middle of `rect_h`, and faded.
    #[serde(flatten)]
    pub placement: Placement,
}

impl PlatformConfig {
    /// The platform's corners in H once it is turned, counter-clockwise from
    /// the one that is its lower-left while it stands square.
    pub(crate) fn corners_h(&self) -> [Vec2; 4] {
        let rect = self.rect_h;
        self.placement
            .corners(Rect::new(rect.x, rect.y, rect.right(), rect.top()))
    }
}

/// How an item a room places is mirrored, turned and faded: every
/// platform, decoration, prop and device has one, left out of its room entry
/// while it stands as drawn.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct Placement {
    /// Flipped left to right about its middle, what holds a body up or hurts
    /// it included.
    pub mirrored: bool,
    /// How far it is turned about its middle, in degrees counter-clockwise.
    pub rotation_deg: f32,
    /// How opaque it is drawn, from 0 (unseen) to 1.
    pub opacity: f32,
}

impl Default for Placement {
    /// As drawn: neither mirrored nor turned, fully opaque.
    fn default() -> Self {
        Self {
            mirrored: false,
            rotation_deg: 0.0,
            opacity: 1.0,
        }
    }
}

impl Placement {
    /// Where `point` lands once mirrored and turned about `pivot`.
    pub(crate) fn place(&self, point: Vec2, pivot: Vec2) -> Vec2 {
        let mirrored = if self.mirrored {
            Vec2::new(2.0 * pivot.x - point.x, point.y)
        } else {
            point
        };
        // An item left square keeps the points it was given, exactly:
        // turning them by nothing would still round them.
        if self.rotation_deg == 0.0 {
            return mirrored;
        }
        pivot + Vec2::from_angle(self.rotation_deg.to_radians()).rotate(mirrored - pivot)
    }

    /// The corners of `rect`, a part of an item whose middle is the middle
    /// of `rect`, once placed: counter-clockwise from its lower-left.
    pub(crate) fn corners(&self, rect: Rect) -> [Vec2; 4] {
        self.corners_about(rect, rect.center())
    }

    /// The corners of `rect`, a part of an item whose middle is `pivot`, once
    /// placed: counter-clockwise from its lower-left, so a mirrored one is
    /// read the other way round.
    pub(crate) fn corners_about(&self, rect: Rect, pivot: Vec2) -> [Vec2; 4] {
        let corners = [
            rect.min,
            Vec2::new(rect.max.x, rect.min.y),
            rect.max,
            Vec2::new(rect.min.x, rect.max.y),
        ]
        .map(|corner| self.place(corner, pivot));
        if self.mirrored {
            [corners[1], corners[0], corners[3], corners[2]]
        } else {
            corners
        }
    }
}

/// An axis-aligned rectangle in H; `x`/`y` is its lower-left corner.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct RectH {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl RectH {
    pub(crate) fn right(&self) -> f32 {
        self.x + self.width
    }

    pub(crate) fn top(&self) -> f32 {
        self.y + self.height
    }

    /// Whether the two share more than an edge.
    fn overlaps(&self, other: &Self) -> bool {
        const SLACK_H: f32 = 0.02;
        self.x < other.right() - SLACK_H
            && self.right() > other.x + SLACK_H
            && self.y < other.top() - SLACK_H
            && self.top() > other.y + SLACK_H
    }

    fn holds(&self, point: Vec2) -> bool {
        (self.x..=self.right()).contains(&point.x) && (self.y..=self.top()).contains(&point.y)
    }

    /// What is left of the rectangle once `hole` is cut out of it: up to a
    /// piece below it, one above, and one on each side.
    fn without(&self, hole: &Self) -> Vec<Self> {
        if !self.overlaps(hole) {
            return vec![*self];
        }
        let between = |x: f32, right: f32, y: f32, top: f32| Self {
            x,
            y,
            width: right - x,
            height: top - y,
        };
        let (low, high) = (self.y.max(hole.y), self.top().min(hole.top()));
        [
            between(self.x, self.right(), self.y, low),
            between(self.x, self.right(), high, self.top()),
            between(self.x, hole.x, low, high),
            between(hole.right(), self.right(), low, high),
        ]
        .into_iter()
        .filter(|piece| piece.width > 0.01 && piece.height > 0.01)
        .collect()
    }
}

/// A non-solid panel, such as a back wall behind the action or a sign
/// hanging in front of it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DecorationConfig {
    #[serde(flatten)]
    pub fill: Fill,
    pub layer: DecorationLayer,
    pub rect_h: RectH,
    #[serde(flatten)]
    pub placement: Placement,
}

/// A prop placed in a room: `prop` of `props/props.yaml`, drawn once at its
/// own size, with the middle of its bottom edge on `position_h`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PropConfig {
    pub prop: PropId,
    pub position_h: SpawnPosition,
    /// Behind the bodies (over the platforms) when left out, or over them.
    #[serde(default)]
    pub layer: DecorationLayer,
    /// Whether bodies stand on it and bump into it, over what its sprite says
    /// (`PropCatalog::is_solid`): left out, it is as its sprite is.
    #[serde(default)]
    pub solid: Option<bool>,
    /// How its light differs from its kind's; nothing for a prop without one.
    #[serde(default)]
    pub light: LightScale,
    #[serde(flatten)]
    pub placement: Placement,
}

/// How many times as bright, and as far, as its preset a placed prop shines.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LightScale {
    pub brightness: f32,
    pub reach: f32,
}

impl Default for LightScale {
    fn default() -> Self {
        Self {
            brightness: 1.0,
            reach: 1.0,
        }
    }
}

/// Where a decoration panel is drawn: behind the platforms, or over the
/// bodies. A prop's background is behind the bodies but over the platforms.
#[derive(Debug, Clone, Copy, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum DecorationLayer {
    #[default]
    Background,
    Foreground,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct EnemySpawnConfig {
    /// Who stands there: `slot: 1` to `slot: 4` or `slot: boss`, filled by
    /// the chapter the room is played in.
    #[serde(flatten)]
    pub enemy: SpawnedEnemy,
    pub position_h: SpawnPosition,
    /// The way it looks, and so watches, until it spots the player.
    #[serde(default)]
    pub facing: Facing,
    /// Which wave it arrives with. Wave 0, left out of the file, stands in
    /// the room as it opens; each later wave arrives once every enemy of the
    /// waves before it is down, and arrives knowing where the player is.
    #[serde(default)]
    pub wave: u8,
}

/// Who a room's enemy spawn brings in: whoever its chapter puts on one of its
/// slots, or (in the test room and the tests' own rooms) a type named outright.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpawnedEnemy {
    Slot(EnemySlot),
    TypeId(EnemyTypeId),
}

impl SpawnedEnemy {
    /// The enemy type it brings in when its room is played in `chapter`.
    pub(crate) fn type_in<'a>(&'a self, chapter: &'a ChapterConfig) -> &'a EnemyTypeId {
        match self {
            Self::Slot(slot) => chapter.enemy_on(*slot),
            Self::TypeId(type_id) => type_id,
        }
    }
}

/// The way an enemy looks while it idles. It defaults to `Left`, the way the
/// player walks in from; a chasing enemy turns toward the player instead.
#[derive(Debug, Clone, Copy, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Facing {
    #[default]
    Left,
    Right,
}

/// The sign combat, sight, and sprite flipping work in: -1 left, 1 right.
impl From<Facing> for f32 {
    fn from(facing: Facing) -> Self {
        match facing {
            Facing::Left => -1.0,
            Facing::Right => 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_doorway_is_cut_out_of_the_wall_it_stands_in() {
        let wall = RectH {
            x: 23.0,
            y: 0.0,
            width: 1.0,
            height: 10.0,
        };
        let doorway = RectH {
            x: 23.0,
            y: 1.0,
            width: 1.0,
            height: 2.0,
        };
        let pieces = wall.without(&doorway);
        assert_eq!(pieces.len(), 2, "the wall under the doorway and over it");
        assert!(pieces.iter().all(|piece| !piece.overlaps(&doorway)));
        let area = pieces
            .iter()
            .map(|piece| piece.width * piece.height)
            .sum::<f32>();
        assert!((area - 8.0).abs() < 0.001, "and nothing else goes: {area}");

        let floor = RectH {
            x: 1.0,
            y: 0.0,
            width: 22.0,
            height: 1.0,
        };
        assert_eq!(floor.without(&doorway), [floor], "beside it, untouched");
    }
}
