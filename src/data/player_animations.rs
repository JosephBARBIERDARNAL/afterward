use serde::Deserialize;

use super::ImageSizeConfig;

/// Player sprite sheets and how their frames map onto the collision box.
#[derive(Debug, Deserialize)]
pub struct PlayerAnimations {
    pub frame_size_px: ImageSizeConfig,
    pub body_height_px: f32,
    pub feet_row_px: f32,
    pub body_height_h: f32,
    pub jog_speed_fraction: f32,
    pub don_mask: DonMask,
    pub clips: PlayerAnimationClips,
}

/// Where the `don` clip has the mask: lying in front of the feet, then on
/// the face.
#[derive(Debug, Deserialize)]
pub struct DonMask {
    /// How far in front of the body's middle it lies, in pixels of a frame.
    pub in_front_px: f32,
    /// The frame it meets the face on.
    pub on_face_frame: usize,
}

impl PlayerAnimations {
    /// Every clip with the sprite-sheet key gameplay code refers to it by.
    pub(crate) fn keyed(&self) -> Vec<(String, &AnimationClip)> {
        let clips = &self.clips;
        [
            ("player_idle", &clips.idle),
            ("player_walk", &clips.walk),
            ("player_jog", &clips.jog),
            ("player_jump", &clips.jump),
            ("player_ascend", &clips.ascend),
            ("player_descend", &clips.descend),
            ("player_land", &clips.land),
            ("player_wall_slide", &clips.wall_slide),
            ("player_wall_jump", &clips.wall_jump),
            ("player_wall_run", &clips.wall_run),
            ("player_climb", &clips.climb),
            ("player_ledge_climb", &clips.ledge_climb),
            ("player_hit", &clips.hit),
            ("player_death", &clips.death),
            ("player_strike_1", &clips.strike_1),
            ("player_strike_2", &clips.strike_2),
            ("player_kick", &clips.kick),
            ("player_uppercut", &clips.uppercut),
            ("player_grab", &clips.grab),
            ("player_grab_whiff", &clips.grab_whiff),
            ("player_pounce", &clips.pounce),
            ("player_riposte", &clips.riposte),
            ("player_parry", &clips.parry),
            ("player_ground_slam", &clips.ground_slam),
            ("player_dash", &clips.dash),
            ("player_healing", &clips.healing),
            ("player_rise", &clips.rise),
            ("player_summon", &clips.summon),
            ("player_dissolve", &clips.dissolve),
            ("player_materialize", &clips.materialize),
            ("player_empowered", &clips.empowered),
            ("player_don", &clips.don),
            ("player_fizzle", &clips.fizzle),
            ("player_lying_mask", &clips.lying_mask),
        ]
        .into_iter()
        .map(|(key, clip)| (key.to_string(), clip))
        .collect()
    }
}

#[derive(Debug, Deserialize)]
pub struct PlayerAnimationClips {
    pub idle: AnimationClip,
    pub walk: AnimationClip,
    pub jog: AnimationClip,
    pub jump: AnimationClip,
    pub ascend: AnimationClip,
    pub descend: AnimationClip,
    pub land: AnimationClip,
    pub wall_slide: AnimationClip,
    pub wall_jump: AnimationClip,
    pub wall_run: AnimationClip,
    pub climb: AnimationClip,
    pub ledge_climb: AnimationClip,
    pub hit: AnimationClip,
    pub death: AnimationClip,
    pub strike_1: AnimationClip,
    pub strike_2: AnimationClip,
    pub kick: AnimationClip,
    pub uppercut: AnimationClip,
    pub grab: AnimationClip,
    pub grab_whiff: AnimationClip,
    pub pounce: AnimationClip,
    pub riposte: AnimationClip,
    pub parry: AnimationClip,
    pub ground_slam: AnimationClip,
    pub dash: AnimationClip,
    pub healing: AnimationClip,
    pub rise: AnimationClip,
    pub summon: AnimationClip,
    pub dissolve: AnimationClip,
    pub materialize: AnimationClip,
    pub empowered: AnimationClip,
    pub don: AnimationClip,
    pub fizzle: AnimationClip,
    pub lying_mask: AnimationClip,
}

/// Which blow the player lands, and so which clip it plays: a step of the
/// melee chain, the uppercut, or a technique's blow.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
pub enum MeleeStrike {
    #[serde(rename = "strike_1")]
    Strike1,
    #[serde(rename = "strike_2")]
    Strike2,
    #[serde(rename = "kick")]
    Kick,
    #[serde(rename = "uppercut")]
    Uppercut,
    #[serde(rename = "grab")]
    Grab,
    /// A Grab thrown with no one in sight: the hook reeled in empty.
    #[serde(rename = "grab_whiff")]
    GrabWhiff,
    #[serde(rename = "pounce")]
    Pounce,
    #[serde(rename = "riposte")]
    Riposte,
}

impl MeleeStrike {
    /// The sprite-sheet key the strike's clip is loaded under.
    pub(crate) fn clip_key(self) -> &'static str {
        match self {
            Self::Strike1 => "player_strike_1",
            Self::Strike2 => "player_strike_2",
            Self::Kick => "player_kick",
            Self::Uppercut => "player_uppercut",
            Self::Grab => "player_grab",
            Self::GrabWhiff => "player_grab_whiff",
            Self::Pounce => "player_pounce",
            Self::Riposte => "player_riposte",
        }
    }

    pub(crate) fn clip(self, clips: &PlayerAnimationClips) -> &AnimationClip {
        match self {
            Self::Strike1 => &clips.strike_1,
            Self::Strike2 => &clips.strike_2,
            Self::Kick => &clips.kick,
            Self::Uppercut => &clips.uppercut,
            Self::Grab => &clips.grab,
            Self::GrabWhiff => &clips.grab_whiff,
            Self::Pounce => &clips.pounce,
            Self::Riposte => &clips.riposte,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct AnimationClip {
    pub sheet: String,
    pub frames: usize,
    pub fps: f32,
    /// Grid row of the sheet the clip reads.
    #[serde(default)]
    pub row: u32,
    /// Grid column of the clip's first frame.
    #[serde(default)]
    pub first_frame: u32,
    /// Also drawn with the face bare, from `bare/` beside its sheet.
    #[serde(default)]
    pub bare: bool,
}

impl AnimationClip {
    /// The sheet drawn with the face bare, for a clip that has one.
    pub(crate) fn bare_sheet(&self) -> Option<String> {
        let (folder, file) = self.sheet.rsplit_once('/')?;
        self.bare.then(|| format!("{folder}/bare/{file}"))
    }

    pub(crate) fn duration_s(&self) -> f32 {
        self.frames as f32 / self.fps
    }
}
