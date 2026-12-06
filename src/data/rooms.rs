//! Room layouts from `rooms/room_NNN.yaml`.

use std::path::{Path, PathBuf};

use bevy::math::{Rect, Vec2};
use serde::Deserialize;

use super::{ChapterConfig, DeviceConfig, EnemySlot, EnemyTypeId, Fill, Look, PropId};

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
    pub player_spawn: SpawnPosition,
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
    /// Hub, where the hero's mask lies.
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
    /// The Hub: the room a run is begun from and that death leads
    /// back to. It is not a room of the run, and offers no bonus: its
    /// `bonus` spot is where the hero's mask lies (`room_flow.hub`).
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
    /// What the block is ("floor", "upper walkway"), shown in the debug editor.
    #[serde(default)]
    pub label: Option<String>,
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
}

/// A non-solid panel, such as a back wall behind the action or a sign
/// hanging in front of it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DecorationConfig {
    /// What the panel is ("back wall"), shown in the debug editor.
    #[serde(default)]
    pub label: Option<String>,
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
    #[serde(default)]
    pub label: Option<String>,
    pub prop: PropId,
    pub position_h: SpawnPosition,
    /// Behind the bodies (over the platforms) when left out, or over them.
    #[serde(default)]
    pub layer: DecorationLayer,
    /// Whether bodies stand on it and bump into it, over what its sprite says
    /// (`PropCatalog::is_solid`): left out, it is as its sprite is.
    #[serde(default)]
    pub solid: Option<bool>,
    #[serde(flatten)]
    pub placement: Placement,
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
    /// What the enemy is there for ("sniper perch"), shown in the debug editor.
    #[serde(default)]
    pub label: Option<String>,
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
