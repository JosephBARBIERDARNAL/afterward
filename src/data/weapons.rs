//! The weapons the hero materializes out of their dust
//! (`config/weapons.yaml`): one a run, each filling the same moves its own
//! way.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    str::FromStr,
};

use serde::{Deserialize, Serialize};

use super::{MeleeStrike, PlayerAnimationClips, RectH, WeaponDraw};

/// What a weapon is known by in the data: lowercase words joined by `_`.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct WeaponId(String);

impl FromStr for WeaponId {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if !value.is_empty()
            && value
                .chars()
                .all(|letter| letter.is_ascii_lowercase() || letter == '_')
        {
            Ok(Self(value.to_owned()))
        } else {
            Err(format!(
                "a weapon is named in lowercase words joined by `_`, not {value:?}"
            ))
        }
    }
}

impl TryFrom<String> for WeaponId {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<WeaponId> for String {
    fn from(id: WeaponId) -> Self {
        id.0
    }
}

impl fmt::Display for WeaponId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// The hero's moves a kind of dust can be put on, whatever the weapon:
/// what a blow was thrown as.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum MoveSlot {
    /// The combo, on the ground or in mid-air.
    Attack,
    /// Attack held, then let go.
    Heavy,
    Dash,
    /// Down + Attack in mid-air.
    Slam,
    /// The techniques bought at the merchant.
    Technique,
}

impl MoveSlot {
    pub(crate) const ALL: [Self; 5] = [
        Self::Attack,
        Self::Heavy,
        Self::Dash,
        Self::Slam,
        Self::Technique,
    ];

    /// What it is written as in the data.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Attack => "attack",
            Self::Heavy => "heavy",
            Self::Dash => "dash",
            Self::Slam => "slam",
            Self::Technique => "technique",
        }
    }
}

impl FromStr for MoveSlot {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|slot| slot.key() == value)
            .ok_or_else(|| {
                format!("a move is attack, heavy, dash, slam or technique, not {value:?}")
            })
    }
}

/// Every weapon, the one a run holds when none was picked for it, and those
/// every saved game has from the start: the merchant sells the others.
#[derive(Debug, Deserialize)]
pub struct WeaponsConfig {
    pub first: WeaponId,
    pub unlocked: BTreeSet<WeaponId>,
    pub weapons: BTreeMap<WeaponId, WeaponConfig>,
}

/// One weapon: how it fills each move, and what it does with the dust.
#[derive(Debug, Deserialize)]
pub struct WeaponConfig {
    pub name: String,
    /// What it is good at, as the merchant tells it.
    pub description: String,
    /// The clip it is shown with as the hero turns to it in the Hub.
    pub draw: WeaponDraw,
    /// Attack on the ground.
    pub attack: ComboConfig,
    /// Attack in mid-air.
    pub air_attack: ComboConfig,
    pub heavy: HeavyConfig,
    pub slam: SlamConfig,
    /// A dash cuts a blow in hand short; without, a blow plays out first.
    pub dash_cancels: bool,
    /// The share of a blow's damage every body it reaches past the nearest
    /// takes: 1 lands it whole on all of them.
    #[serde(default = "one")]
    pub crowd_share: f32,
    /// A blow landing on a body near the end of its wind-up parries its
    /// attack and counters; a weapon without parries nothing.
    #[serde(default)]
    pub parry: Option<ParryConfig>,
    pub dust: WeaponDust,
}

impl WeaponConfig {
    /// How much further its blows reach holding `dust`, of units `unit`
    /// large.
    pub(crate) fn blade_reach_h(&self, dust: f32, unit: f32) -> f32 {
        self.dust.reach_per_unit_h * dust / unit.max(f32::EPSILON)
    }
}

/// A parry: a blow landing on a body with `window_s` or less left of the
/// wind-up of an attack's first hit calls that attack off, deals
/// `damage_multiplier` times its damage and holds the body in its flinch
/// `flinch_s`; it flares `flare_size_h` tall where it lands.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct ParryConfig {
    pub window_s: f32,
    pub damage_multiplier: f32,
    pub flinch_s: f32,
    pub flare_size_h: f32,
}

/// A combo: each press throws its next blow, and letting `combo_window_s`
/// lapse after one ends drops it back to its first.
#[derive(Debug, Deserialize)]
pub struct ComboConfig {
    pub combo_window_s: f32,
    pub steps: Vec<BlowStep>,
}

/// Heavy: Attack held `charge_s` and let go throws `blows` one after the
/// other.
#[derive(Debug, Deserialize)]
pub struct HeavyConfig {
    pub charge_s: f32,
    pub blows: Vec<BlowStep>,
    /// The last blow spends all the dust held as it connects, landing
    /// `damage_per_unit` harder for each unit of it.
    #[serde(default)]
    pub spends_dust: Option<DustSpend>,
}

/// A blow that pours all the dust held into itself.
#[derive(Debug, Deserialize)]
pub struct DustSpend {
    pub damage_per_unit: f32,
}

/// Slam: Attack with Down held in mid-air drives the hero at the floor, and
/// the landing hurts everything to both sides of them.
#[derive(Debug, Deserialize)]
pub struct SlamConfig {
    /// Which clip it plays: the drop, then the floor breaking.
    pub strike: MeleeStrike,
    pub damage: f32,
    /// Measured from the feet and mirrored around them, like a blow landing
    /// on both sides.
    pub hitbox_h: RectH,
    pub drop_speed_h_s: f32,
    /// How long the bodies it lands on are held in their flinch.
    pub flinch_s: f32,
    /// The blade drawn to both sides as it lands, if the weapon has one.
    #[serde(default)]
    pub blade: Option<BladeSweep>,
}

/// What a weapon does with the dust.
#[derive(Debug, Deserialize)]
pub struct WeaponDust {
    /// What any of the hero's own blows fills as it lands.
    pub per_hit: f32,
    /// How much further every blow reaches for each unit of dust held.
    #[serde(default)]
    pub reach_per_unit_h: f32,
}

/// The weapon's blade, drawn over a blow's hitbox as it connects, as long as
/// the hitbox reaches: a sweep coming down, one rising, or a thrust.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum BladeSweep {
    Down,
    Up,
    Thrust,
}

/// One blow the hero throws: a hit of a combo, of a Heavy, or a technique's.
#[derive(Debug, Deserialize)]
pub struct BlowStep {
    /// Which blow it is, and so which clip it plays.
    pub strike: MeleeStrike,
    /// How many times its clip's rate it plays at.
    #[serde(default = "one")]
    pub speed: f32,
    pub damage: f32,
    /// Where the blow lands, from the player's feet: `x` points the way they
    /// face (negative reaches behind), `y` up.
    pub hitbox_h: RectH,
    /// How far into the clip the blow connects, at the clip's own rate.
    pub contact_s: f32,
    /// The speed the blow carries the player forward at until it connects.
    pub lunge_h_s: f32,
    /// How long the bodies it hits are held in their flinch.
    pub flinch_s: f32,
    /// The blade drawn over it as it connects, if the weapon has one.
    #[serde(default)]
    pub blade: Option<BladeSweep>,
    /// How many armor layers it strips off a body wearing some.
    #[serde(default = "one_layer")]
    pub armor_break: u8,
}

fn one() -> f32 {
    1.0
}

fn one_layer() -> u8 {
    1
}

impl BlowStep {
    /// How long its clip plays, at its speed.
    pub(crate) fn duration_s(&self, clips: &PlayerAnimationClips) -> f32 {
        self.strike.clip(clips).duration_s() / self.speed
    }

    /// How long after it is thrown it connects.
    pub(crate) fn contact_in_s(&self) -> f32 {
        self.contact_s / self.speed
    }

    /// Whether it can be thrown as written: positive damage, speed and
    /// flinch, a hitbox of a positive size, a contact inside its clip, and
    /// at least one armor layer stripped.
    pub(crate) fn is_valid(&self, clips: &PlayerAnimationClips) -> bool {
        let hitbox = &self.hitbox_h;
        [self.damage, self.speed, self.flinch_s]
            .iter()
            .all(|value| value.is_finite() && *value > 0.0)
            && (0.0..=self.strike.clip(clips).duration_s()).contains(&self.contact_s)
            && self.lunge_h_s.is_finite()
            && self.armor_break > 0
            && hitbox.width > 0.0
            && hitbox.height > 0.0
            && hitbox.x.is_finite()
            && hitbox.y.is_finite()
    }
}
