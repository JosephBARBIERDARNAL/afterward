//! Devices: the working pieces of a room (`devices:` of a room file) — the
//! Hub's merchant and its training targets. A device is placed like a
//! prop, by the middle of its bottom edge, and carries the values that tune
//! it; what it looks like is the same for every device of a kind, in
//! `devices/devices.yaml`.
//!
//! Each kind lists its values once, in `DeviceKind::params`: the room file's
//! keys, the editor's inspector rows and how Left/Right step them all come
//! from that one list.

use std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
};

use bevy::math::{Rect, Vec2};
use serde::Deserialize;

use super::{Placement, SpawnPosition};

/// A device placed in a room.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DeviceConfig {
    /// The middle of the device's bottom edge.
    pub position_h: SpawnPosition,
    #[serde(flatten)]
    pub kind: DeviceKind,
    /// Mirrored, turned about its middle, and faded: what of it hurts and
    /// holds a body up turns and mirrors with it.
    #[serde(flatten)]
    pub placement: Placement,
}

/// What a device is, and the values that tune it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DeviceKind {
    /// The Hub's merchant, who sells what a run keeps (`shop.rs`).
    Merchant,
    /// A target to try blows on, bolted to the floor on a spring
    /// (`training.rs`).
    SparringPost,
    /// A target to try blows on, hung on a chain to swing (`training.rs`).
    HangedHull(HangedHullConfig),
}

/// A device's kind alone: what the editor adds, and what decides its rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceTag {
    Merchant,
    SparringPost,
    HangedHull,
}

impl DeviceTag {
    pub(crate) const ALL: [Self; 3] = [Self::Merchant, Self::SparringPost, Self::HangedHull];
}

/// The name a room file gives the kind.
impl Display for DeviceTag {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Merchant => "merchant",
            Self::SparringPost => "sparring_post",
            Self::HangedHull => "hanged_hull",
        })
    }
}

/// A new device of a kind: the values the editor gives one it adds.
impl From<DeviceTag> for DeviceKind {
    fn from(tag: DeviceTag) -> Self {
        match tag {
            DeviceTag::Merchant => Self::Merchant,
            DeviceTag::SparringPost => Self::SparringPost,
            DeviceTag::HangedHull => Self::HangedHull(HangedHullConfig::default()),
        }
    }
}

/// One tunable value of a device: its key in the room file, its row in the
/// editor's inspector, and the value itself.
pub(crate) struct Param<'a> {
    pub(crate) key: &'static str,
    #[cfg(debug_assertions)]
    pub(crate) name: &'static str,
    pub(crate) value: ParamValue<'a>,
}

/// A number stepped by `step`, never below `min` (stepping is the editor's
/// alone, so a release build leaves both out).
pub(crate) struct ParamValue<'a> {
    value: &'a mut f32,
    #[cfg(debug_assertions)]
    step: f32,
    #[cfg(debug_assertions)]
    min: f32,
}

#[cfg(debug_assertions)]
impl ParamValue<'_> {
    /// Steps the value `steps` times (negative to go back).
    pub(crate) fn step(&mut self, steps: f32) {
        // Rounded to the step, so repeated presses don't drift.
        let stepped = ((*self.value + steps * self.step) / self.step).round() * self.step;
        *self.value = stepped.max(self.min);
    }
}

/// The value as the room file and the inspector write it.
impl Display for ParamValue<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.value)
    }
}

/// A hull hung `chain_h` below the point its chain is fixed to, from the
/// shackle on its top: placed by where it hangs at rest.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct HangedHullConfig {
    pub chain_h: f32,
}

impl Default for HangedHullConfig {
    fn default() -> Self {
        Self { chain_h: 3.0 }
    }
}

/// Builds a `Param` of a number stepped by `step`, never below `min`; its
/// inspector row's name and stepping are the editor's alone, so a release
/// build leaves them out.
macro_rules! param {
    ($key:expr, $name:expr, $value:expr, $step:expr, $min:expr $(,)?) => {
        Param {
            key: $key,
            #[cfg(debug_assertions)]
            name: $name,
            value: ParamValue {
                value: $value,
                #[cfg(debug_assertions)]
                step: $step,
                #[cfg(debug_assertions)]
                min: $min,
            },
        }
    };
}

impl DeviceKind {
    pub(crate) fn tag(&self) -> DeviceTag {
        match self {
            Self::Merchant => DeviceTag::Merchant,
            Self::SparringPost => DeviceTag::SparringPost,
            Self::HangedHull(_) => DeviceTag::HangedHull,
        }
    }

    /// The device's tunable values, in the order the room file and the
    /// inspector list them.
    pub(crate) fn params(&mut self) -> Vec<Param<'_>> {
        match self {
            // The merchant is placed and nothing more: what they sell is the
            // saved game's business.
            Self::Merchant | Self::SparringPost => Vec::new(),
            Self::HangedHull(hull) => {
                vec![param!("chain_h", "Chain", &mut hull.chain_h, 0.25, 0.5)]
            }
        }
    }

    /// The width and height the device takes up, in H, standing on its spot.
    pub(crate) fn size_h(&self, art: &DeviceArt) -> Vec2 {
        let frame = art.frame_h(self.tag());
        match self {
            // The hull and its chain up to where it is fixed.
            Self::HangedHull(hull) => frame + Vec2::new(0.0, hull.chain_h),
            Self::Merchant | Self::SparringPost => frame,
        }
    }
}

impl DeviceConfig {
    /// The rectangle the device takes up in the room, in H.
    pub(crate) fn bounds_h(&self, art: &DeviceArt) -> Rect {
        let size = self.kind.size_h(art);
        let tag = self.kind.tag();
        let sink = art.kinds.get(&tag).map_or(0.0, |kind| kind.sink_px as f32) / art.px_per_h(tag);
        let feet = Vec2::new(self.position_h.x_h, self.position_h.y_h - sink);
        Rect::from_corners(
            feet - Vec2::new(size.x / 2.0, 0.0),
            feet + Vec2::new(size.x / 2.0, size.y),
        )
    }
}

/// How every device of a kind looks: `devices/devices.yaml`.
#[derive(Debug, Deserialize)]
pub struct DeviceArt {
    /// Pixels per H of every device's frames, unless its kind sets its own.
    pub px_per_h: f32,
    pub kinds: BTreeMap<DeviceTag, DeviceKindArt>,
}

/// A kind's sheet, its frame size and pace.
#[derive(Debug, Deserialize)]
pub struct DeviceKindArt {
    /// The sheet of each look the kind comes in (`default` for its one look).
    pub sheets: BTreeMap<String, DeviceSheet>,
    pub frame_px: [u32; 2],
    pub fps: f32,
    /// Its own pixels per H, drawn bigger or smaller than the others.
    #[serde(default)]
    pub px_per_h: Option<f32>,
    /// How many of its frame's bottom rows stand below its spot.
    #[serde(default)]
    pub sink_px: u32,
}

/// One look of a kind: a strip of `frames` frames laid left to right.
#[derive(Debug, Deserialize)]
pub struct DeviceSheet {
    pub sheet: String,
    pub frames: usize,
}

impl DeviceArt {
    /// Pixels per H of `tag`'s frames.
    pub(crate) fn px_per_h(&self, tag: DeviceTag) -> f32 {
        self.kinds
            .get(&tag)
            .and_then(|kind| kind.px_per_h)
            .unwrap_or(self.px_per_h)
    }

    /// The size of one of `tag`'s frames, in H.
    pub(crate) fn frame_h(&self, tag: DeviceTag) -> Vec2 {
        self.kinds.get(&tag).map_or(Vec2::ONE, |kind| {
            Vec2::new(kind.frame_px[0] as f32, kind.frame_px[1] as f32) / self.px_per_h(tag)
        })
    }
}
