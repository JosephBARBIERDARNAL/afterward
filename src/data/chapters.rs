//! Chapters from `chapters/chapter_NN.yaml`: what makes a room one of a
//! chapter's. Rooms are chapter-agnostic; a chapter gives the room it is
//! played in its backdrop, its colors, its mood, the way its enemies arrive,
//! and which enemy types stand on its enemy slots.

use std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
    path::{Path, PathBuf},
    str::FromStr,
};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as DeserializeError};

use super::{
    Backdrop, BackgroundLayerRef, ColorwayId, EnemyTypeId, EntranceStyle, MoodConfig, ProfileLayer,
};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ChapterConfig {
    pub chapter_id: u8,
    /// How its rooms are drawn: their backdrop and the colors of their art.
    pub look: Look,
    /// How dark its rooms stand, the grade over them, and what drifts in them.
    pub mood: MoodConfig,
    /// Hides scenery and draws its enemies as yellow silhouettes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blackout: Option<Blackout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bloom: Option<ChapterBloom>,
    /// The hero's reflection walks after them and throws their blows again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mirror: Option<ChapterMirror>,
    /// How its enemies come into a room.
    pub enemy_entrance: EntranceStyle,
    /// The enemy types standing on a room's slots, the first on slot 1.
    pub enemy_slots: [SlotEnemies; ChapterConfig::ENEMY_SLOTS],
    /// The enemy standing on its boss room's boss slot.
    pub boss: EnemyTypeId,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Blackout {
    /// A regular enemy's body, and the light it throws.
    pub silhouette: super::HexColor,
    /// A stronger one's, and the rim inside its edge.
    pub stronger_silhouette: super::HexColor,
    pub stronger_rim: super::HexColor,
    /// What a body heats to as it winds an attack up.
    pub warning: super::HexColor,
    /// The quiet color of what is far, fading or only hinted at; the glow's
    /// own when left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_color: Option<super::HexColor>,
    /// The line of light round the hero's body.
    pub hero_outline: super::HexColor,
    pub hero_glow: super::HexColor,
    pub hero_glow_radius_h: f32,
    /// How strong that aura is drawn, over the share every glow has.
    pub hero_glow_strength: f32,
    /// How far the hero lights the room round them, and how brightly.
    pub hero_light_radius_h: f32,
    pub hero_light: f32,
    /// The same for an enemy, and how bright it is as it strikes.
    pub enemy_light_radius_h: f32,
    pub enemy_light: f32,
    pub warning_light: f32,
    /// How deep light sinks into a platform before it dies.
    pub soak_h: f32,
    pub edge_hint: EdgeHint,
    /// From one spark to the next; how long one burns.
    pub pulse_interval_s: [f32; 2],
    pub pulse_duration_s: f32,
    /// Maximum distance a pulse sweeps along an edge, in H.
    #[serde(default = "Blackout::default_pulse_length_h")]
    pub pulse_length_h: f32,
    /// Optional minimum sweep length, in H.
    pub pulse_min_length_h: Option<f32>,
    pub arc: ArcConfig,
    pub glimpse: GlimpseConfig,
}

/// What of the platforms' edges never goes out, for jumps to be judged by.
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub struct EdgeHint {
    /// How brightly they show everywhere, and how much more beside the hero,
    /// fading out `near_radius_h` from them.
    pub level: f32,
    pub near_level: f32,
    pub near_radius_h: f32,
}

/// A spark: an arc running along a surface.
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub struct ArcConfig {
    /// How many may show at once, afterglow and all.
    pub at_once: usize,
    /// How far it strays from its surface.
    pub stray_h: f32,
    pub branches: usize,
    /// The light it throws on the surface as it runs.
    pub light_radius_h: f32,
    pub light: f32,
    /// What lingers once it has burnt out.
    pub afterglow_s: f32,
    pub afterglow_light: f32,
}

/// A swell of light passing far behind the room.
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub struct GlimpseConfig {
    pub interval_s: [f32; 2],
    pub duration_s: f32,
    pub radius_h: f32,
    pub light: f32,
    /// How bright the hall stands while the hero crosses into the chapter.
    pub crossing_light: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
pub struct ChapterBloom {
    pub trail_radius_h: f32,
    pub kill_radius_h: f32,
    pub growth_s: f32,
    pub clear_spread_s: f32,
}

/// The hero's reflection: it walks where they walked `delay_s` later, faced
/// the other way, and throws each of their blows again from where it was
/// thrown, aimed behind them. Its blows reach enemies and the hero alike.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
pub struct ChapterMirror {
    /// How far behind the hero it walks.
    pub delay_s: f32,
    /// The share of a blow's damage its repeat deals an enemy.
    pub enemy_damage_share: f32,
    /// What one of its blows costs the hero: not grown chapter by chapter.
    pub hero_damage: f32,
    /// Its body, and the line along its edge.
    pub body: super::HexColor,
    pub rim: super::HexColor,
    /// How opaque its body is drawn.
    pub opacity: f32,
    /// The crack marking where one of its blows will land, and the flash of
    /// its body as it lands it, for this long.
    pub warning: super::HexColor,
    pub flash_s: f32,
    /// How long it takes to rise out of the glass once it walks into the
    /// room, and to fade once the room is won.
    pub rise_s: f32,
    pub fade_s: f32,
}

impl ChapterMirror {
    /// What is wrong with it, if anything is.
    pub(crate) fn misfit(&self) -> Option<&'static str> {
        let finite = [
            self.delay_s,
            self.enemy_damage_share,
            self.hero_damage,
            self.opacity,
            self.flash_s,
            self.rise_s,
            self.fade_s,
        ]
        .iter()
        .all(|value| value.is_finite());
        if !finite {
            Some("its numbers must be finite")
        } else if !(0.1..=3.0).contains(&self.delay_s) {
            Some("delay_s must be within 0.1..=3")
        } else if !(0.0..=2.0).contains(&self.enemy_damage_share) || self.hero_damage < 0.0 {
            Some("enemy_damage_share must be within 0..=2 and hero_damage not negative")
        } else if !(0.1..=1.0).contains(&self.opacity) {
            Some("opacity must be within 0.1..=1")
        } else if [self.flash_s, self.rise_s, self.fade_s]
            .iter()
            .any(|seconds| *seconds <= 0.0)
        {
            Some("flash_s, rise_s and fade_s must be positive")
        } else {
            None
        }
    }
}

impl Blackout {
    /// The body of an enemy, and the rim inside its edge if it wears one.
    pub(crate) fn body(&self, stronger: bool) -> (super::HexColor, Option<super::HexColor>) {
        if stronger {
            (self.stronger_silhouette, Some(self.stronger_rim))
        } else {
            (self.silhouette, None)
        }
    }

    pub(crate) fn quiet_color(&self) -> super::HexColor {
        self.second_color.unwrap_or(self.hero_glow)
    }

    /// What is wrong with its lights, if anything is.
    pub(crate) fn misfit(&self) -> Option<&'static str> {
        let positive =
            |values: &[f32]| values.iter().all(|value| value.is_finite() && *value > 0.0);
        let share = |values: &[f32]| values.iter().all(|value| (0.0..=2.0).contains(value));
        let [soonest, latest] = self.glimpse.interval_s;
        if !positive(&[
            self.hero_light_radius_h,
            self.enemy_light_radius_h,
            self.soak_h,
            self.edge_hint.near_radius_h,
            self.arc.light_radius_h,
            self.arc.afterglow_s,
            self.glimpse.duration_s,
            self.glimpse.radius_h,
        ]) {
            Some("light radii, its soak depth and how long it lasts must be positive and finite")
        } else if !share(&[
            self.hero_glow_strength,
            self.hero_light,
            self.enemy_light,
            self.warning_light,
            self.edge_hint.level,
            self.edge_hint.near_level,
            self.arc.light,
            self.arc.afterglow_light,
            self.glimpse.light,
            self.glimpse.crossing_light,
        ]) {
            Some("light levels must be within 0..=2")
        } else if !(0.0..=0.5).contains(&self.arc.stray_h)
            || self.arc.at_once == 0
            || self.arc.at_once > 8
            || self.arc.branches > 12
        {
            Some("arcs need 1 to 8 at once, at most 12 branches and to stray at most half an H")
        } else if !positive(&[soonest, latest])
            || soonest > latest
            || soonest < self.glimpse.duration_s
        {
            Some("glimpses need an ordered interval no shorter than one of them lasts")
        } else {
            None
        }
    }

    fn default_pulse_length_h() -> f32 {
        2.7
    }
}

impl ChapterConfig {
    /// Whether its rooms are left through their gates: not where the rooms
    /// stand in the dark, nor where they come alive under the hero's steps,
    /// which nothing carries from one room to the next.
    pub(crate) fn has_gates(&self) -> bool {
        self.blackout.is_none() && self.bloom.is_none()
    }

    /// How many enemy slots every chapter fills.
    pub(crate) const ENEMY_SLOTS: usize = 4;

    /// The enemy type standing on `slot` in this chapter.
    pub(crate) fn enemy_on(&self, slot: EnemySlot) -> &EnemyTypeId {
        // A regular slot past the chapter's is never read from a file.
        match slot {
            EnemySlot::Regular(index) => self
                .enemy_slots
                .get(usize::from(index))
                .map_or(&self.boss, |slot| &slot.base),
            EnemySlot::Boss => &self.boss,
        }
    }

    /// The stronger type `slot` now and then holds in this chapter: none for
    /// the boss's.
    pub(crate) fn stronger_on(&self, slot: EnemySlot) -> Option<&EnemyTypeId> {
        match slot {
            EnemySlot::Regular(index) => self
                .enemy_slots
                .get(usize::from(index))
                .map(|slot| &slot.stronger),
            EnemySlot::Boss => None,
        }
    }

    /// Where chapter `chapter_id` is stored under the asset root.
    pub(crate) fn file_path(asset_root: &Path, chapter_id: u8) -> PathBuf {
        asset_root.join(format!("chapters/chapter_{chapter_id:02}.yaml"))
    }
}

/// The two enemy types a slot may hold: the one it usually holds, and the
/// stronger one it now and then holds instead.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct SlotEnemies {
    pub base: EnemyTypeId,
    pub stronger: EnemyTypeId,
}

/// Where a room's enemy stands for its chapter's enemies: one of the
/// chapter's regular slots (`1` to `4` in the file), or its boss (`boss`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EnemySlot {
    /// A regular slot, counted from 0.
    Regular(u8),
    Boss,
}

impl EnemySlot {
    /// Every slot, the regular ones first.
    pub(crate) fn all() -> impl Iterator<Item = Self> {
        (0..ChapterConfig::ENEMY_SLOTS as u8)
            .map(Self::Regular)
            .chain([Self::Boss])
    }
}

impl FromStr for EnemySlot {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        const FORMAT: &str = "an enemy slot is a number from 1 to 4, or boss";
        match value.trim() {
            "boss" => Ok(Self::Boss),
            number => match number.parse::<u8>() {
                Ok(number) if (1..=ChapterConfig::ENEMY_SLOTS as u8).contains(&number) => {
                    Ok(Self::Regular(number - 1))
                }
                _ => Err(FORMAT),
            },
        }
    }
}

impl<'de> Deserialize<'de> for EnemySlot {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        /// A slot as the file writes it: a bare number or a word.
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Written {
            Number(u64),
            Word(String),
        }
        match Written::deserialize(deserializer)? {
            Written::Number(number) => number.to_string(),
            Written::Word(word) => word,
        }
        .parse()
        .map_err(D::Error::custom)
    }
}

impl Display for EnemySlot {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Regular(index) => write!(formatter, "{}", index + 1),
            Self::Boss => formatter.write_str("boss"),
        }
    }
}

/// How a room is drawn: the background profiles mixed into its backdrop,
/// how each of their layers is shown, and the colorway its art is redrawn in.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Look {
    /// The background profiles mixed into the backdrop: their skies blended,
    /// their layers dealt together from the furthest to the nearest. An entry
    /// can also be a plain color, a sky with no layers.
    pub background_profiles: Vec<Backdrop>,
    /// Layers of those profiles left out; every layer is drawn when the list
    /// is left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_background_layers: Vec<BackgroundLayerRef>,
    /// How opaque layers of those profiles are drawn, from 0 to 1; a layer
    /// left out is drawn whole.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub layer_opacity: BTreeMap<BackgroundLayerRef, f32>,
    /// How fast layers of those profiles drift on their own, in H per
    /// second, rightwards (negative: leftwards), on top of their parallax;
    /// a layer left out stands still.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub layer_drift: BTreeMap<BackgroundLayerRef, f32>,
    /// The colorway of `surfaces/colorways.yaml` every platform, decoration,
    /// prop and device is redrawn in; left out, the art keeps its colors.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colorway: Option<ColorwayId>,
}

impl Look {
    /// Whether `layer` of the background profile `profile` is drawn.
    pub(crate) fn shows_layer(&self, profile: &str, layer: ProfileLayer) -> bool {
        !self
            .hidden_background_layers
            .iter()
            .any(|hidden| hidden.profile == profile && hidden.layer == layer)
    }

    /// How opaque `layer` of the background profile `profile` is drawn.
    pub(crate) fn layer_opacity(&self, profile: &str, layer: ProfileLayer) -> f32 {
        self.layer_opacity
            .iter()
            .find(|(faded, _)| faded.profile == profile && faded.layer == layer)
            .map_or(1.0, |(_, opacity)| *opacity)
    }

    /// How fast `layer` of the background profile `profile` drifts, in H per
    /// second, rightwards.
    pub(crate) fn layer_drift(&self, profile: &str, layer: ProfileLayer) -> f32 {
        self.layer_drift
            .iter()
            .find(|(drifting, _)| drifting.profile == profile && drifting.layer == layer)
            .map_or(0.0, |(_, drift)| *drift)
    }

    /// Speeds `layer`'s drift up rightwards (or leftwards, a negative `step`)
    /// by `step` H per second; one standing still is left out of the map.
    #[cfg(debug_assertions)]
    pub(crate) fn drift_layer(&mut self, layer: BackgroundLayerRef, step: f32) {
        let drift = self.layer_drift(&layer.profile, layer.layer);
        // Rounded to hundredths, so repeated presses don't drift.
        let hundredths = ((drift + step) * 100.0).round();
        if hundredths == 0.0 {
            self.layer_drift.remove(&layer);
        } else {
            self.layer_drift.insert(layer, hundredths / 100.0);
        }
    }

    /// Fades `layer` in or out by `step`, within 0..=1; one drawn whole is
    /// left out of the map.
    #[cfg(debug_assertions)]
    pub(crate) fn fade_layer(&mut self, layer: BackgroundLayerRef, step: f32) {
        let opacity = self.layer_opacity(&layer.profile, layer.layer);
        // Rounded to tenths, so repeated presses don't drift.
        let tenths = ((opacity + step) * 10.0).round().clamp(0.0, 10.0);
        if tenths >= 10.0 {
            self.layer_opacity.remove(&layer);
        } else {
            self.layer_opacity.insert(layer, tenths / 10.0);
        }
    }

    /// Hides a drawn layer of one of the profiles, or shows a hidden one again.
    #[cfg(debug_assertions)]
    pub(crate) fn toggle_layer(&mut self, layer: BackgroundLayerRef) {
        match self
            .hidden_background_layers
            .iter()
            .position(|hidden| *hidden == layer)
        {
            Some(index) => {
                self.hidden_background_layers.remove(index);
            }
            None => {
                self.hidden_background_layers.push(layer);
                self.hidden_background_layers.sort();
            }
        }
    }

    /// Forgets hidden, faded and drifting layers of profiles no longer drawn.
    #[cfg(debug_assertions)]
    pub(crate) fn forget_unused_layers(&mut self) {
        let profiles = &self.background_profiles;
        let drawn = |layer: &BackgroundLayerRef| {
            profiles
                .iter()
                .any(|backdrop| matches!(backdrop, Backdrop::Profile(profile) if *profile == layer.profile))
        };
        self.hidden_background_layers.retain(drawn);
        self.layer_opacity.retain(|layer, _| drawn(layer));
        self.layer_drift.retain(|layer, _| drawn(layer));
    }
}

/// Values the files write as text are written back the same way.
macro_rules! serialize_as_text {
    ($($kind:ty),*) => {$(
        impl Serialize for $kind {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.collect_str(self)
            }
        }
    )*};
}

serialize_as_text!(
    Backdrop,
    BackgroundLayerRef,
    ColorwayId,
    EnemyTypeId,
    super::HexColor
);
