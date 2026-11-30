//! How a room is lit: `lighting:` of `config/gameplay.yaml`. The YAML says
//! what each value does; `src/game/lighting/` is what reads it.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::{DeviceTag, HexColor, PropId};

#[derive(Debug, Deserialize)]
pub struct LightingConfig {
    /// The art pixels to the H the light is worked out on, so it falls in
    /// whole pixels as the art does.
    pub pixels_per_h: f32,
    /// How many steps a light's falloff is cut into.
    pub bands: f32,
    pub emissive: EmissiveConfig,
    pub backdrop_shade: BackdropShadeConfig,
    pub contact_shadow: ContactShadowConfig,
    pub bloom: BloomConfig,
    /// How much of the room's light dies with the player.
    pub death_dim: f32,
    pub lights: LightPresets,
    /// The light a device gives, by its kind and look.
    pub devices: BTreeMap<DeviceTag, BTreeMap<String, LightPreset>>,
    /// The light a prop gives, by its name, from the middle of its frame.
    pub props: BTreeMap<PropId, LightPreset>,
    /// The mood of every room, and of the chapters set apart from it.
    pub default_mood: MoodConfig,
    #[serde(default)]
    pub chapter_moods: BTreeMap<u8, MoodConfig>,
}

impl LightingConfig {
    /// The mood of the rooms of `chapter_id`.
    pub fn mood(&self, chapter_id: u8) -> &MoodConfig {
        self.chapter_moods
            .get(&chapter_id)
            .unwrap_or(&self.default_mood)
    }
}

/// Which pixels give their own light rather than take the room's.
#[derive(Debug, Deserialize)]
pub struct EmissiveConfig {
    pub brightness: f32,
    pub saturation: f32,
    pub softness: f32,
    pub gain: f32,
}

#[derive(Debug, Deserialize)]
pub struct BackdropShadeConfig {
    pub offset_h: [f32; 2],
    pub reach_h: f32,
    pub strength: f32,
}

#[derive(Debug, Deserialize)]
pub struct ContactShadowConfig {
    pub half_width_h: f32,
    pub depth_h: f32,
    pub strength: f32,
    pub fade_height_h: f32,
}

#[derive(Debug, Deserialize)]
pub struct BloomConfig {
    pub intensity: f32,
    pub threshold: f32,
    pub softness: f32,
}

/// One light: its colour, how far it reaches in H, how bright it is at its
/// heart, and whether the platforms cast its shadows.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct LightPreset {
    pub color: HexColor,
    pub radius_h: f32,
    pub intensity: f32,
    #[serde(default)]
    pub shadows: bool,
    /// How long a light that flares and dies lasts.
    #[serde(default)]
    pub duration_s: f32,
}

#[derive(Debug, Deserialize)]
pub struct LightPresets {
    pub player: LightPreset,
    pub door: LightPreset,
    pub bonus: LightPreset,
    pub health: LightPreset,
    pub hazard: LightPreset,
    pub bolt: LightPreset,
    pub muzzle: LightPreset,
    pub hit: LightPreset,
    pub critical: LightPreset,
    pub kill: LightPreset,
    pub telegraph: LightPreset,
    pub entrance: LightPreset,
    pub portal: LightPreset,
    pub power: LightPreset,
    /// How much brighter the bonus item burns at the height of its opening.
    pub bonus_opening_boost: f32,
}

/// A chapter's mood: how dark its rooms stand, the backdrop behind them, the
/// grade over all of it, and what drifts and shines in it.
#[derive(Debug, Deserialize)]
pub struct MoodConfig {
    pub ambient: HexColor,
    pub ambient_level: f32,
    pub backdrop: HexColor,
    pub backdrop_level: f32,
    pub backdrop_light: f32,
    pub haze: HexColor,
    pub haze_far: f32,
    pub haze_near: f32,
    pub backdrop_grade: BackdropGradeConfig,
    pub saturation: f32,
    pub contrast: f32,
    pub tint: HexColor,
    pub tint_strength: f32,
    pub vignette: f32,
    pub shafts: ShaftsConfig,
    #[serde(default)]
    pub particles: Vec<ParticlesConfig>,
    pub foreground: ForegroundConfig,
    pub sky: SkyConfig,
}

/// The grade laid over the backdrop alone, before it is lit: its colours
/// dulled to `saturation` and its tones drawn in to `contrast` of their spread
/// about `pivot` (a brightness of the drawn picture), so it sits in a narrow
/// band of value and the room keeps the full range.
#[derive(Debug, Deserialize)]
pub struct BackdropGradeConfig {
    pub saturation: f32,
    pub contrast: f32,
    pub pivot: f32,
}

/// Beams of light falling slantwise through the room from above.
#[derive(Debug, Deserialize)]
pub struct ShaftsConfig {
    /// How many to a stretch of 24 H.
    pub per_view: f32,
    pub color: HexColor,
    pub intensity: f32,
    pub width_h: [f32; 2],
    pub angle_deg: f32,
    pub length_h: f32,
}

/// Specks drifting through the air.
#[derive(Debug, Deserialize)]
pub struct ParticlesConfig {
    pub count: usize,
    pub color: HexColor,
    pub alpha: [f32; 2],
    pub size_px: [f32; 2],
    pub velocity_h_s: [f32; 2],
    pub wander_h_s: f32,
    /// How far in front of the room (above 1) or behind it they drift,
    /// as a parallax.
    pub depth: [f32; 2],
    /// Embers glow; dust only shows where a light falls on it.
    #[serde(default)]
    pub glows: bool,
    pub twinkle_s: f32,
}

/// The dark shapes passing in front of the room.
#[derive(Debug, Deserialize)]
pub struct ForegroundConfig {
    pub parallax: f32,
    pub spacing_h: [f32; 2],
    pub color: HexColor,
    pub opacity: f32,
    pub near_player: f32,
    pub pieces: Vec<ForegroundPiece>,
}

/// One shape of `foreground/`, standing on the bottom of the view or
/// hanging from its top.
#[derive(Debug, Deserialize)]
pub struct ForegroundPiece {
    pub art: String,
    #[serde(default)]
    pub hangs: bool,
}

/// What lives in the sky behind the city.
#[derive(Debug, Deserialize)]
pub struct SkyConfig {
    pub searchlights: usize,
    pub searchlight_color: HexColor,
    pub searchlight_alpha: f32,
    pub searchlight_sweep_s: f32,
    pub beacons: usize,
    pub beacon_color: HexColor,
    pub beacon_period_s: f32,
    pub flyers: usize,
    pub flyer_speed_h_s: f32,
}
