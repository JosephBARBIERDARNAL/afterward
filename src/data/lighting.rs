//! How a room is lit: `lighting:` of `config/gameplay.yaml`. The YAML says
//! what each value does; `src/game/lighting/` is what reads it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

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
}

/// Which pixels give their own light rather than take the room's.
#[derive(Debug, Deserialize)]
pub struct EmissiveConfig {
    pub brightness: f32,
    pub saturation: f32,
    pub softness: f32,
    pub gain: f32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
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
    /// Where it shines from, off the middle of what gives it.
    #[serde(default)]
    pub offset_h: [f32; 2],
    /// How long a tube it shines along, level and centred; a point at 0.
    #[serde(default)]
    pub tube_h: f32,
    /// A tube shining only downwards, as far as this to either side; all
    /// round it when left out.
    #[serde(default)]
    pub spread_deg: Option<f32>,
    /// The share of it the backdrop takes; the mood's when left out.
    #[serde(default)]
    pub backdrop_share: Option<f32>,
}

#[derive(Debug, Deserialize)]
pub struct LightPresets {
    pub hazard: LightPreset,
    pub bolt: LightPreset,
    pub muzzle: LightPreset,
    pub hit: LightPreset,
    pub critical: LightPreset,
    pub kill: LightPreset,
    pub telegraph: LightPreset,
    pub entrance: LightPreset,
    pub drift: LightPreset,
    pub power: LightPreset,
}

/// A chapter's mood (`mood:` of `chapters/chapter_NN.yaml`): how dark its
/// rooms stand, the backdrop behind them, the grade over all of it, and what
/// drifts and shines in it. `haze` is laid over the backdrop's layers,
/// `haze_far` over the furthest and `haze_near` over the nearest;
/// `saturation`, `contrast`, `tint` (by `tint_strength`) and `vignette` grade
/// the whole picture. `shafts` fall slantwise from above, `per_view` to a
/// stretch of 24 H, each `width_h` wide (at random between the two), leaning
/// `angle_deg` from the vertical; platforms cut them. `particles` are specks
/// in the air: `count` in view, `alpha` and `size_px` (art pixels) at random
/// between the two, drifting at `velocity_h_s`, wandering by `wander_h_s`, at
/// a depth (parallax) between the two of `depth`; one that `glows` is a light
/// of its own, the others only show in one; a `streak` above 0 draws each
/// that many times as long as wide along its drift, as wind-blown sand; a
/// `flake` is a six-armed snowflake that flutters down. The silhouette props
/// a room
/// places pass in front of it as `foreground` says, `parallax` times as fast,
/// tinted `color`, at `opacity`. `sky` is what lives behind the city:
/// searchlights sweeping it, `beacons` blinking on the tips of each skyline
/// layer's tallest spires, and lights crossing it far off (`sky/plane.png`),
/// their fin blinking in `beacon_color`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MoodConfig {
    pub ambient: HexColor,
    pub ambient_level: f32,
    pub backdrop: HexColor,
    pub backdrop_level: f32,
    pub backdrop_light: f32,
    /// The shade its platforms cast on the backdrop; every chapter's shared
    /// one when left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backdrop_shade: Option<BackdropShadeConfig>,
    pub haze: HexColor,
    pub haze_far: f32,
    pub haze_near: f32,
    /// Low mist over the room's floor; absent in chapters with clear air.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub floor_mist: Option<FloorMistConfig>,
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
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BackdropGradeConfig {
    pub saturation: f32,
    pub contrast: f32,
    pub pivot: f32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FloorMistConfig {
    pub height_h: f32,
    pub opacity: f32,
    pub drift_h: f32,
}

/// Beams of light falling slantwise through the room from above.
#[derive(Debug, Clone, Deserialize, Serialize)]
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
#[derive(Debug, Clone, Deserialize, Serialize)]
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
    /// Drawn this many times as long as wide, along its drift; round at 0.
    #[serde(default, skip_serializing_if = "is_round")]
    pub streak: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flake: Option<FlutterConfig>,
    /// A folded scrap of paper, using the same falling and turning motion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paper: Option<FlutterConfig>,
}

/// A snowflake: drawn as a six-armed crystal, it swings `sway_h` either way
/// and back once every `sway_s` (at random between the two), lifting a little
/// at each end of its swing as a falling leaf does, and turns at up to
/// `spin_deg_s` either way.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FlutterConfig {
    pub sway_h: f32,
    pub sway_s: [f32; 2],
    pub spin_deg_s: f32,
}

fn is_round(streak: &f32) -> bool {
    *streak <= 0.0
}

/// How the silhouette props a room places pass in front of it.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ForegroundConfig {
    pub parallax: f32,
    pub color: HexColor,
    pub opacity: f32,
}

/// What lives in the sky behind the city.
#[derive(Debug, Clone, Deserialize, Serialize)]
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

/// One value of a mood the debug editor steps or types.
#[cfg(debug_assertions)]
pub(crate) enum MoodValue<'a> {
    /// A number stepped by `step`, never below 0.
    Number(&'a mut f32, f32),
    /// A color, typed as a hex code.
    Color(&'a mut HexColor),
}

#[cfg(debug_assertions)]
impl MoodConfig {
    /// The values the editor shows, by their row's name, and whether each is
    /// a color: the light and haze over the room, its grade, and the shafts
    /// falling through it. Particles, the silhouettes and the sky are left
    /// to the file.
    pub(crate) const EDITED: [(&'static str, bool); 15] = [
        ("Ambient", true),
        ("Ambient level", false),
        ("Backdrop", true),
        ("Backdrop level", false),
        ("Backdrop light", false),
        ("Haze", true),
        ("Haze far", false),
        ("Haze near", false),
        ("Saturation", false),
        ("Contrast", false),
        ("Tint", true),
        ("Tint strength", false),
        ("Vignette", false),
        ("Shafts per view", false),
        ("Shaft intensity", false),
    ];

    /// The values `EDITED` names, in its order.
    pub(crate) fn values(&mut self) -> [MoodValue<'_>; Self::EDITED.len()] {
        use MoodValue::{Color, Number};
        [
            Color(&mut self.ambient),
            Number(&mut self.ambient_level, 0.02),
            Color(&mut self.backdrop),
            Number(&mut self.backdrop_level, 0.02),
            Number(&mut self.backdrop_light, 0.05),
            Color(&mut self.haze),
            Number(&mut self.haze_far, 0.02),
            Number(&mut self.haze_near, 0.02),
            Number(&mut self.saturation, 0.02),
            Number(&mut self.contrast, 0.02),
            Color(&mut self.tint),
            Number(&mut self.tint_strength, 0.02),
            Number(&mut self.vignette, 0.02),
            Number(&mut self.shafts.per_view, 0.2),
            Number(&mut self.shafts.intensity, 0.05),
        ]
    }
}

#[cfg(debug_assertions)]
impl MoodValue<'_> {
    /// Steps a number `steps` times, rounded to its step so repeated presses
    /// don't drift; a color is typed, not stepped.
    pub(crate) fn step(self, steps: f32) {
        if let Self::Number(value, step) = self {
            *value = (((*value + steps * step) / step).round() * step).max(0.0);
        }
    }
}

#[cfg(debug_assertions)]
impl std::fmt::Display for MoodValue<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Number(value, _) => write!(formatter, "{value}"),
            Self::Color(color) => write!(formatter, "{color}"),
        }
    }
}
