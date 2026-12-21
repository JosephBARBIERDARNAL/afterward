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
    pub clips: PlayerAnimationClips,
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
            ("player_ledge_step", &clips.ledge_step),
            ("player_ledge_climb", &clips.ledge_climb),
            ("player_ledge_pull", &clips.ledge_pull),
            ("player_hit", &clips.hit),
            ("player_strike_1", &clips.strike_1),
            ("player_strike_2", &clips.strike_2),
            ("player_kick", &clips.kick),
            ("player_sword_sweep", &clips.sword_sweep),
            ("player_sword_rise", &clips.sword_rise),
            ("player_sword_thrust", &clips.sword_thrust),
            ("player_axe_chop", &clips.axe_chop),
            ("player_axe_cleave", &clips.axe_cleave),
            ("player_axe_air", &clips.axe_air),
            ("player_axe_slam", &clips.axe_slam),
            ("player_grab", &clips.grab),
            ("player_grab_whiff", &clips.grab_whiff),
            ("player_pounce", &clips.pounce),
            ("player_ground_slam", &clips.ground_slam),
            ("player_dash", &clips.dash),
            ("player_healing", &clips.healing),
            ("player_rise", &clips.rise),
            ("player_summon", &clips.summon),
            ("player_dissolve", &clips.dissolve),
            ("player_materialize", &clips.materialize),
            ("player_death_dissolve", &clips.death_dissolve),
            ("player_empowered", &clips.empowered),
            ("player_release", &clips.release),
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
    pub ledge_step: AnimationClip,
    pub ledge_climb: AnimationClip,
    pub ledge_pull: AnimationClip,
    pub hit: AnimationClip,
    pub strike_1: AnimationClip,
    pub strike_2: AnimationClip,
    pub kick: AnimationClip,
    pub sword_sweep: AnimationClip,
    pub sword_rise: AnimationClip,
    pub sword_thrust: AnimationClip,
    pub axe_chop: AnimationClip,
    pub axe_cleave: AnimationClip,
    pub axe_air: AnimationClip,
    pub axe_slam: AnimationClip,
    pub grab: AnimationClip,
    pub grab_whiff: AnimationClip,
    pub pounce: AnimationClip,
    pub ground_slam: AnimationClip,
    pub dash: AnimationClip,
    pub healing: AnimationClip,
    pub rise: AnimationClip,
    pub summon: AnimationClip,
    pub dissolve: AnimationClip,
    pub materialize: AnimationClip,
    pub death_dissolve: AnimationClip,
    pub empowered: AnimationClip,
    pub release: AnimationClip,
}

/// Which climb takes the player over a ledge, by how far its top stands above
/// their feet (`player.ledge` of `config/gameplay.yaml`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LedgeClimbKind {
    /// A step up onto a top nearly reached.
    Step,
    /// A haul over a top at the head.
    Climb,
    /// A pull up to a top from a hang.
    Pull,
}

impl LedgeClimbKind {
    /// The sprite-sheet key the climb's clip is loaded under.
    pub(crate) fn clip_key(self) -> &'static str {
        match self {
            Self::Step => "player_ledge_step",
            Self::Climb => "player_ledge_climb",
            Self::Pull => "player_ledge_pull",
        }
    }

    pub(crate) fn clip(self, clips: &PlayerAnimationClips) -> &AnimationClip {
        match self {
            Self::Step => &clips.ledge_step,
            Self::Climb => &clips.ledge_climb,
            Self::Pull => &clips.ledge_pull,
        }
    }
}

/// Which blow the player lands, and so which clip it plays: a blow of the
/// weapon's (its slam's too), or a technique's.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
pub enum MeleeStrike {
    #[serde(rename = "strike_1")]
    Strike1,
    #[serde(rename = "strike_2")]
    Strike2,
    #[serde(rename = "kick")]
    Kick,
    /// The Sword's: an arc coming down, one rising, and a thrust.
    #[serde(rename = "sword_sweep")]
    SwordSweep,
    #[serde(rename = "sword_rise")]
    SwordRise,
    #[serde(rename = "sword_thrust")]
    SwordThrust,
    /// The Axe's: an overhead chop, the charged cleave, the chop in
    /// mid-air, and its slam.
    #[serde(rename = "axe_chop")]
    AxeChop,
    #[serde(rename = "axe_cleave")]
    AxeCleave,
    #[serde(rename = "axe_air")]
    AxeAir,
    #[serde(rename = "axe_slam")]
    AxeSlam,
    /// Hands' slam: both fists driven into the floor.
    #[serde(rename = "ground_slam")]
    GroundSlam,
    #[serde(rename = "grab")]
    Grab,
    /// A Grab thrown with no one in sight: the hook reeled in empty.
    #[serde(rename = "grab_whiff")]
    GrabWhiff,
    #[serde(rename = "pounce")]
    Pounce,
}

impl MeleeStrike {
    /// The sprite-sheet key the strike's clip is loaded under.
    pub(crate) fn clip_key(self) -> &'static str {
        match self {
            Self::Strike1 => "player_strike_1",
            Self::Strike2 => "player_strike_2",
            Self::Kick => "player_kick",
            Self::SwordSweep => "player_sword_sweep",
            Self::SwordRise => "player_sword_rise",
            Self::SwordThrust => "player_sword_thrust",
            Self::AxeChop => "player_axe_chop",
            Self::AxeCleave => "player_axe_cleave",
            Self::AxeAir => "player_axe_air",
            Self::AxeSlam => "player_axe_slam",
            Self::GroundSlam => "player_ground_slam",
            Self::Grab => "player_grab",
            Self::GrabWhiff => "player_grab_whiff",
            Self::Pounce => "player_pounce",
        }
    }

    pub(crate) fn clip(self, clips: &PlayerAnimationClips) -> &AnimationClip {
        match self {
            Self::Strike1 => &clips.strike_1,
            Self::Strike2 => &clips.strike_2,
            Self::Kick => &clips.kick,
            Self::SwordSweep => &clips.sword_sweep,
            Self::SwordRise => &clips.sword_rise,
            Self::SwordThrust => &clips.sword_thrust,
            Self::AxeChop => &clips.axe_chop,
            Self::AxeCleave => &clips.axe_cleave,
            Self::AxeAir => &clips.axe_air,
            Self::AxeSlam => &clips.axe_slam,
            Self::GroundSlam => &clips.ground_slam,
            Self::Grab => &clips.grab,
            Self::GrabWhiff => &clips.grab_whiff,
            Self::Pounce => &clips.pounce,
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
    /// The frames a foot comes down on, each heard as a step.
    #[serde(default)]
    pub footfalls: Vec<usize>,
}

impl AnimationClip {
    pub(crate) fn duration_s(&self) -> f32 {
        self.frames as f32 / self.fps
    }
}
