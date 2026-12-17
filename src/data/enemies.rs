//! Enemy types from `enemies/enemy_types.yaml`.

use std::{
    borrow::Borrow,
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
    ops::Deref,
    str::FromStr,
};

use serde::{Deserialize, Deserializer, de::Error as DeserializeError};

use super::{HexColor, RectH, SizeH, SpawnPosition};

/// What becomes of a body once it is down. A type that breaks into
/// `wreckage` is carried off by its pieces whichever of these it names.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnemyDeath {
    /// It lies where it fell and fades out of the room.
    #[default]
    Lie,
    /// It is eaten away from the wound the killing blow left, the art pixels
    /// nearest the blow going first (`moments.enemy_exit.dissolve`).
    Dissolve,
    /// It cracks, then breaks into chunks of its own body that fall and
    /// crumble to dust where they land (`moments.enemy_exit.shatter`).
    Shatter,
    /// Its glowing core drinks the light out of the rest of it, overloads
    /// and bursts, and the dark husk left crumbles to ash
    /// (`moments.enemy_exit.drain`).
    Drain,
    /// The wind strips it away in streaks of sand along the blow, while its
    /// glowing glass drops and goes dark (`moments.enemy_exit.erode`).
    Erode,
    Paper,
}

#[derive(Debug, Deserialize)]
pub struct EnemyTypes {
    pub detection: EnemyDetectionConfig,
    pub damage_triggers_combat: bool,
    pub jumping: EnemyJumpingConfig,
    pub tactics: EnemyTacticsConfig,
    pub idle_life: IdleLifeConfig,
    /// How the types that do not walk get about: flying, climbing, walking
    /// walls.
    pub movement: EnemyMovementConfig,
    /// How the pieces a body comes apart into fly, land and go.
    pub wreckage: WreckageMotionConfig,
    /// How a body that ages (a type's `ages_into`) turns, and when.
    pub aging: AgingConfig,
    pub types: BTreeMap<EnemyTypeId, EnemyTypeConfig>,
}

impl EnemyTypes {
    /// The type IDs as the editor offers them: grouped by
    /// [`EnemyTypeConfig::category`], in that list's order, and by name
    /// within a group.
    pub(crate) fn by_category(&self) -> Vec<&EnemyTypeId> {
        // The training targets are placed as devices, never in a wave.
        let mut types = self
            .types
            .iter()
            .filter(|(_, enemy)| enemy.behavior != "training")
            .collect::<Vec<_>>();
        types.sort_by_key(|(_, enemy)| {
            let category = enemy.category();
            EnemyTypeConfig::CATEGORIES
                .iter()
                .position(|known| *known == category)
        });
        types.into_iter().map(|(id, _)| id).collect()
    }
}

/// How a body left alive ages (Chapter 8): `after_s` after it came into the
/// room it turns into its type's `ages_into`, keeping its share of health,
/// its armor and where it stands; once it is in the open, on its feet. Over
/// the last `warn_s` before it does, it pulses toward `tint`, faster as the
/// time runs out, with `sign` over its head running out with it; it turns in
/// `burst`.
#[derive(Debug, Clone, Deserialize)]
pub struct AgingConfig {
    pub after_s: f32,
    pub warn_s: f32,
    pub tint: HexColor,
    pub sign: EffectConfig,
    pub burst: EffectConfig,
}

/// What brings the player to an idle enemy's notice.
#[derive(Debug, Deserialize)]
pub struct EnemyDetectionConfig {
    /// How far the enemy sees on the side it faces, between the two hurtbox
    /// centers.
    pub range_h: f32,
    /// How far it sees at its back.
    pub behind_range_h: f32,
    /// How far from an enemy that was struck an idle one hears the blow.
    pub hearing_range_h: f32,
    /// How far above or below its own eyes it still sees the player.
    pub height_h: f32,
    /// Whether an enemy that has seen the player keeps chasing out of sight.
    pub retain_target: bool,
}

impl EnemyDetectionConfig {
    /// How far the enemy sees toward something `ahead_h` in front of it:
    /// less when that is negative, and so at its back.
    pub(crate) fn reach_h(&self, ahead_h: f32) -> f32 {
        if ahead_h >= 0.0 {
            self.range_h
        } else {
            self.behind_range_h
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct EnemyJumpingConfig {
    pub jump_height_h: f32,
    pub air_speed_h_s: f32,
    pub cooldown_s: f32,
    pub level_change_threshold_h: f32,
    /// The deepest drop an enemy steps off a ledge into, after a player
    /// standing below.
    pub max_drop_h: f32,
    /// How far short of a ledge's lip a walking enemy stops, so a blow from
    /// behind does not find it teetering there.
    pub ledge_margin_h: f32,
    /// What a leap costs an enemy weighing its ways to the player, on top of
    /// its time in the air: a walk as quick is taken over it.
    pub leap_cost_s: f32,
    /// The head start the way an enemy already set out on keeps over the
    /// others, so it never turns back and forth between two about as quick.
    pub route_commitment_s: f32,
}

/// How a type gets about a room. Every type walks its floor and steps off
/// ledges after the player, apart from the ones that cannot.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnemyMovement {
    /// It walks, and steps off ledges, but never leaves the floor.
    #[default]
    Walk,
    /// It walks, and leaps up onto ledges and across gaps.
    Jump,
    /// It stands where it was put, turning only to face the player.
    Stationary,
    /// It flies, around the platforms rather than through them.
    Fly,
    /// It walks, and climbs a ledge's side to its top rather than leaping.
    Climb,
    /// It walks platforms' whole outlines: floors, sides and undersides.
    WallWalk,
    /// It flies straight through the platforms, as nothing else does.
    Drift,
}

impl EnemyMovement {
    /// Whether it holds itself up in the air, through the platforms or round
    /// them.
    pub(crate) fn flies(self) -> bool {
        matches!(self, Self::Fly | Self::Drift)
    }
}

/// How the types that do not keep to the floor get about.
#[derive(Debug, Deserialize)]
pub struct EnemyMovementConfig {
    pub flight: EnemyFlightConfig,
    pub climb: EnemyClimbConfig,
    pub wall_walk: EnemyWallWalkConfig,
}

/// A flier holds `cruise_height_h` above the player's feet while it shoots
/// (one that strikes up close comes down level with them), and finds its way
/// there through a grid of cells `cell_h` across. Each attack spends it: it
/// sinks at `sink_speed_h_s` to `lull_height_h` over the floor under it and
/// hangs there, in reach, for `lull_s` before it rises again.
#[derive(Debug, Deserialize)]
pub struct EnemyFlightConfig {
    pub cruise_height_h: f32,
    pub cell_h: f32,
    pub lull_s: f32,
    pub lull_height_h: f32,
    pub sink_speed_h_s: f32,
}

/// A climber goes up a ledge's side at `speed_h_s`, onto a top no more than
/// `max_height_h` above its feet, and takes `pull_over_s` to haul itself over
/// the lip.
#[derive(Debug, Deserialize)]
pub struct EnemyClimbConfig {
    pub speed_h_s: f32,
    pub max_height_h: f32,
    pub pull_over_s: f32,
}

/// A wall walker turns onto a new face in `turn_s`, and lets go of a wall or
/// an underside to drop onto the floor below as a way to the player.
#[derive(Debug, Deserialize)]
pub struct EnemyWallWalkConfig {
    pub turn_s: f32,
}

/// How enemies share a fight: only `max_attackers` of those that strike up
/// close have their turn at once, and the others wait theirs
/// `wait_distance_h` from the player, spread to both sides of them, each
/// `wait_spacing_h` behind the last on its side.
#[derive(Debug, Deserialize)]
pub struct EnemyTacticsConfig {
    pub max_attackers: usize,
    pub wait_distance_h: f32,
    /// How much further out each one waiting behind another on its side
    /// stands.
    pub wait_spacing_h: f32,
    /// An enemy whose turn it is counts as this much nearer than it stands
    /// when the turns are dealt again, so they do not change hands every
    /// time two stand about as near.
    pub keep_turn_h: f32,
}

/// What an enemy does before it notices anyone: it walks up and down its
/// floor within `patrol_h` of where it stood, at `pace` of its speed,
/// stopping between `pause_s` apart and looking the other way now and then
/// (`look_back_chance`, after a stop). Noticing the player, it starts with a
/// hop of `startle_hop_h` and `alert_effect` over its head. One that hunts
/// by sound (a type's `hearing`) shows `lost_effect` over its head as it
/// loses the player, and `heard_effect` rings out where it heard them.
#[derive(Debug, Deserialize)]
pub struct IdleLifeConfig {
    pub patrol_h: f32,
    pub pace: f32,
    pub pause_s: [f32; 2],
    pub walk_s: [f32; 2],
    pub look_back_chance: f32,
    pub startle_hop_h: f32,
    pub alert_effect: EffectConfig,
    pub lost_effect: EffectConfig,
    pub heard_effect: EffectConfig,
}

#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct EnemyTypeId(String);

impl FromStr for EnemyTypeId {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let mut bytes = value.bytes();
        if !bytes.next().is_some_and(|first| first.is_ascii_lowercase())
            || !bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        {
            return Err("enemy type IDs must use lowercase letters, digits, and underscores");
        }
        Ok(Self(value.to_string()))
    }
}

impl<'de> Deserialize<'de> for EnemyTypeId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        String::deserialize(deserializer)?
            .parse()
            .map_err(D::Error::custom)
    }
}

impl Borrow<str> for EnemyTypeId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl Deref for EnemyTypeId {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Display for EnemyTypeId {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl PartialEq<&str> for EnemyTypeId {
    fn eq(&self, other: &&str) -> bool {
        &**self == *other
    }
}

/// What an enemy is made of: it picks the sound a hit on its body makes.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnemyMaterial {
    Polymer,
    Metal,
    Stone,
}

#[derive(Debug, Deserialize)]
pub struct EnemyTypeConfig {
    pub health: f32,
    /// The square of its first idle frame its marker at the screen's edge
    /// shows; left out, the marker shows the whole frame.
    pub head_px: Option<HeadPx>,
    pub material: EnemyMaterial,
    pub movement_speed_h_s: f32,
    /// How far a hovering body hangs above the floor it follows.
    #[serde(default)]
    pub hover_h: f32,
    pub jump_height_h: Option<f32>,
    /// How it gets about the room; left out, it walks.
    #[serde(default)]
    pub movement: EnemyMovement,
    pub behavior: String,
    /// Where bullets hit the enemy: centered on the body, from the feet up.
    pub hurtbox_h: SizeH,
    pub procedural_movement: Option<ProceduralMovementConfig>,
    pub preferred_distance_h: Option<f32>,
    pub attack: Option<EnemyAttackConfig>,
    #[serde(default)]
    pub attacks: Vec<EnemyAttackConfig>,
    pub roll: Option<EnemyRollConfig>,
    /// The phases it fights past its first, in the order it turns through
    /// them: each at `health_fraction_at_or_below` of its health, so they
    /// are written from the highest fraction down. Only a boss has any.
    #[serde(default)]
    pub phases: Vec<BossPhaseConfig>,
    /// The order it throws its attacks in, phase by phase, naming them by
    /// their `id`. A phase with no line here works through `attacks` in
    /// turn, as every other type does; a line may name an attack twice, to
    /// throw it twice a cycle.
    #[serde(default)]
    pub sequences: BTreeMap<BossPhase, Vec<String>>,
    /// What its steps do to the floor; left out, nothing.
    pub footsteps: Option<FootstepsConfig>,
    /// How the type's sheets are drawn; the older types have theirs in
    /// `world::spawn_enemies`.
    pub sprite: Option<EnemySpriteConfig>,
    /// The effect sheet played over it as it dies, `size_h` across.
    #[serde(default)]
    pub death_effect: Option<EffectConfig>,
    /// What it comes apart into as it falls; left out, it simply dies.
    pub split: Option<EnemySplitConfig>,
    /// The pieces its body breaks into as it dies; left out, it stays whole.
    pub wreckage: Option<WreckageConfig>,
    /// What becomes of the body itself once it is down.
    #[serde(default)]
    pub death: EnemyDeath,
    /// How far it walks up and down its floor before it notices anyone, in
    /// place of `idle_life.patrol_h`: 0 stands it still.
    pub patrol_h: Option<f32>,
    /// How it gets out of the way of a blow coming.
    pub dodge: Option<DodgeConfig>,
    /// How it fights on once badly wounded.
    pub berserk: Option<BerserkConfig>,
    /// A ranged type steps back from a player nearer than this, rather than
    /// holding its ground.
    pub backs_away_within_h: Option<f32>,
    /// Its reflection throws each of its blows again behind it (Chapter 9).
    pub echo: Option<EnemyEcho>,
    /// It waits clinging to a platform's underside and drops on whoever
    /// comes under it.
    pub ambush: Option<AmbushConfig>,
    /// Blows pass through it but while it attacks, from its wind-up to the
    /// end of its follow-through, or flinches from a blow that caught it so.
    #[serde(default)]
    pub intangible: bool,
    /// It hides where it stands and strikes out at whoever comes in reach.
    pub lurk: Option<LurkConfig>,
    /// It is shut in a shell blows glance off, but while it attacks.
    pub shell: Option<ShellConfig>,
    /// It goes off as it dies, and hurts whoever stays near.
    pub death_blast: Option<DeathBlastConfig>,
    /// Blows from the side it faces glance off it, and it is slow to turn.
    pub front_guard: Option<FrontGuardConfig>,
    /// It travels under the floor and comes up to throw its attack.
    pub burrow: Option<BurrowConfig>,
    /// It turns edge-on now and then, where nothing hits it.
    pub fold: Option<FoldConfig>,
    /// What it leaves on the floor as it dies, which a `redraw` brings it
    /// back from.
    pub remains: Option<RemainsConfig>,
    /// It brings back the fallen that left `remains`.
    pub redraw: Option<RedrawConfig>,
    /// It hunts by sound rather than by sight.
    pub hearing: Option<HearingConfig>,
    /// What it turns into once it has stood long enough (`aging`).
    pub ages_into: Option<EnemyTypeId>,
    /// It comes in with others and keeps with them.
    pub herd: Option<HerdConfig>,
    /// It walks where the hero walked, a while behind them.
    pub retrace: Option<RetraceConfig>,
    /// The blow the hero has thrown most in the room glances off it.
    pub habit_guard: Option<HabitGuardConfig>,
}

/// A body that retraces the hero's steps: it goes where they went
/// `delay_s` after them, jumps and dashes and all, held up by nothing but
/// their path. It joins that path once it has gone `delay_s` after them:
/// it sinks where it stands and comes up on it, `rise` showing at both
/// spots. Held up by a blow or its bite, it runs on along it `catch_up`
/// times as fast until it is `delay_s` behind them again, and stops short
/// of a hero in its reach. Every `drop_every_h` of the hero's path is
/// marked by `drop` until it has passed there.
#[derive(Debug, Clone, Deserialize)]
pub struct RetraceConfig {
    pub delay_s: f32,
    pub catch_up: f32,
    pub rise: EffectConfig,
    pub drop: EffectConfig,
    pub drop_every_h: f32,
}

/// A body that reads the hero's hands: the kind of blow they have thrown
/// most since the room opened (`combat::BlowKind`) glances off it, and
/// `sign` over its head shows which, a frame of its sheet a kind. Nothing
/// glances off it before the hero has thrown any.
#[derive(Debug, Clone, Deserialize)]
pub struct HabitGuardConfig {
    pub sign: EffectConfig,
}

/// A body that runs with a herd: one spawn of it comes in as `comes_in` of
/// them, `spacing_h` apart. When a body of any herd falls within `range_h`
/// of it, it scatters: it runs from the player at `scatter_speed` of its
/// speed for `scatter_s`, attacking no one, then makes back for the middle
/// of the others of its herd for `regroup_s` at most, until it stands within
/// `together_h` of it, and fights on.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct HerdConfig {
    pub comes_in: u8,
    pub spacing_h: f32,
    pub range_h: f32,
    pub scatter_s: f32,
    pub scatter_speed: f32,
    pub regroup_s: f32,
    pub together_h: f32,
}

/// How a type that hunts by sound finds the player: it sees nothing, and
/// hears their dashes, their blows and their landings, never their steps.
/// Waiting, it hears them within `range_h`; once it hunts, within
/// `hunting_range_h`. It makes for where it last heard them and throws its
/// attack there once, then not again before it hears them anew. With
/// `forget_s`, that long with nothing heard it loses them and goes back to
/// waiting where it stands; without, it keeps on to the last noise.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct HearingConfig {
    pub range_h: f32,
    pub hunting_range_h: f32,
    pub forget_s: Option<f32>,
}

/// A shot that bursts in a flare: where it bursts, in `burst`, a light
/// `radius_h` wide, `color`, burns down over `burn_s`, and while it burns
/// every type that hunts by sound knows where the player is, wherever both
/// are.
#[derive(Debug, Clone, Deserialize)]
pub struct FlareConfig {
    pub burn_s: f32,
    pub radius_h: f32,
    pub light: f32,
    pub color: HexColor,
    pub burst: EffectConfig,
}

/// A flat body turning edge-on: once in the fight, every `every_s` (the
/// shortest, then the longest) it stops, turns over `turn_s` (its `edge`
/// clip), stands edge-on for `hold_s`, where blows pass it by, and turns back
/// over `turn_s` more. It is hit as ever while it turns, and a blow that
/// catches it so stops it.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct FoldConfig {
    pub every_s: [f32; 2],
    pub turn_s: f32,
    pub hold_s: f32,
}

impl FoldConfig {
    /// How long the whole of it lasts, there and back.
    pub(crate) fn length_s(&self) -> f32 {
        2.0 * self.turn_s + self.hold_s
    }
}

/// What a body leaves where it falls: `pool`, spread over the floor for
/// `lasts_s`, or until no one is left in the room who could redraw it. It
/// hurts no one. `ink` is the colour the body is redrawn in.
#[derive(Debug, Clone, Deserialize)]
pub struct RemainsConfig {
    pub pool: EffectConfig,
    pub lasts_s: f32,
    pub ink: HexColor,
}

/// How the fallen are brought back: standing still over `channel_s` (its
/// `clip`), it draws the body up again out of any `remains` within `range_h`,
/// through platforms too, ink running from `brush_h` (from its feet, facing
/// right) to them. The body comes back with `health_fraction` of its health.
/// A blow that makes it flinch, or its death, undoes the drawing. It draws
/// again `cooldown_s` after it finished, or would have.
#[derive(Debug, Clone, Deserialize)]
pub struct RedrawConfig {
    pub range_h: f32,
    pub channel_s: f32,
    pub cooldown_s: f32,
    pub health_fraction: f32,
    pub clip: String,
    pub brush_h: SpawnPosition,
}

/// A front blows glance off: a blow struck from the side it faces glances
/// off, unless the blow reaches it from above (a slam, or a blow whose
/// middle is more than `above_h` over its feet; left out, nothing from in
/// front lands). With the player at its back it turns round only once they
/// have stayed there `turn_s`, and stands while it waits.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct FrontGuardConfig {
    pub turn_s: f32,
    pub above_h: Option<f32>,
}

/// How a burrower gets about: engaged and on its mark's floor, it digs in
/// (its `burrow` clip) and travels under the floor at `speed_h_s`, shown only
/// as the mound of its `emerge` clip's first frame, where nothing reaches
/// it. Under its mark it comes up with its attack, whose clip is `emerge`,
/// and stands in the open `surface_s` before it digs in again. With its mark
/// on another floor it comes up and goes after them on foot.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct BurrowConfig {
    pub speed_h_s: f32,
    pub surface_s: f32,
}

/// A shell it keeps shut but while it attacks: from its wind-up to the end
/// of its follow-through, and while it flinches from a blow that caught it
/// so. Shut, blows glance off it and it is drawn tinted `tint`.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct ShellConfig {
    pub tint: HexColor,
}

/// What a body that goes off as it dies does: where it fell a `ring` as
/// wide as the blast closes in on its edge over `fuse_s`, lit `light` and
/// pulsing faster, then it goes off in `blast` and wounds whoever is still
/// within `radius_h` of it for `damage`.
#[derive(Debug, Clone, Deserialize)]
pub struct DeathBlastConfig {
    pub fuse_s: f32,
    pub radius_h: f32,
    pub damage: f32,
    pub ring: String,
    pub blast: EffectConfig,
    pub light: HexColor,
}

/// How a lurker hides: until it strikes it stands still, drawn at `alpha`,
/// and throws its attack at whoever comes within its reach. Once it has
/// struck, or been struck, it fights in the open `hunt_s` before it hides
/// again where it stands.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct LurkConfig {
    pub alpha: f32,
    pub hunt_s: f32,
}

/// How an ambusher gets up to an underside and waits there. From a floor it
/// springs over `leap_s` onto the lowest underside `height_h` (the lowest,
/// then the highest) above it, within `search_h` to either side, the one
/// nearest the player first; once there it creeps along it toward them, and
/// lets go to drop on them with its attack once they come within
/// `drop_within_h` under it, across. With the player out from under it for
/// `wait_s` it comes down to hunt them on the floor, and only goes up again
/// `wait_s` later.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct AmbushConfig {
    pub height_h: [f32; 2],
    pub search_h: f32,
    pub leap_s: f32,
    pub drop_within_h: f32,
    pub wait_s: f32,
}

/// A blow struck in reach of the player is struck again `delay_s` later by
/// the enemy's reflection, from where it stood and the other way, for the
/// same damage: marked by a crack in the glass meanwhile (`mirror.rs`).
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct EnemyEcho {
    pub delay_s: f32,
}

impl EnemyTypeConfig {
    /// The groups the editor sorts types into, in the order it lists them.
    pub(crate) const CATEGORIES: [&str; 3] = ["melee", "ranged", "boss"];

    /// Which of [`Self::CATEGORIES`] the type falls in, from how it fights.
    pub(crate) fn category(&self) -> &'static str {
        match self.behavior.as_str() {
            "boss" => "boss",
            "ranged_keep_distance" => "ranged",
            _ => "melee",
        }
    }
}

/// A body breaking into pieces on the blow that kills it: one a frame of
/// `sheet`, thrown as its dead clip starts (which draws only a faint crackle)
/// from where each sat on the body. `pieces_px` is the middle of each piece's
/// frame there, in the body's source pixels: across from its middle the way
/// it faces, and up from its feet.
#[derive(Debug, Clone, Deserialize)]
pub struct WreckageConfig {
    pub sheet: String,
    pub pieces_px: Vec<[f32; 2]>,
}

/// How the pieces of a broken body fly, whatever body they came from: thrown
/// out from where they sat at up to `spread_h_s` and up at up to `lift_h_s`,
/// spinning up to `spin_turns_s` turns a second, falling under
/// `gravity_h_s2`. Landing keeps `bounce` of the speed it fell at and `slide`
/// of its speed along the floor and its spin; one that would bounce up slower
/// than `settle_h_s` lies where it landed. Each lies `last_s` after it was
/// thrown, fading over the last `fade_s`.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct WreckageMotionConfig {
    pub spread_h_s: f32,
    pub lift_h_s: f32,
    pub spin_turns_s: f32,
    pub gravity_h_s2: f32,
    pub bounce: f32,
    pub slide: f32,
    pub settle_h_s: f32,
    pub last_s: f32,
    pub fade_s: f32,
}

/// A player starting a blow within `within_h` of it is hopped away from,
/// `distance_h` back and `height_h` up, at `chance` odds, and not again for
/// `cooldown_s`.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct DodgeConfig {
    pub within_h: f32,
    pub chance: f32,
    pub distance_h: f32,
    pub height_h: f32,
    pub cooldown_s: f32,
}

/// At `health_fraction` of its health or less it moves `speed_multiplier`
/// faster, its attacks cool down in `cooldown_multiplier` of the time, and it
/// is tinted `tint`; it flares `effect` the moment it turns.
#[derive(Debug, Clone, Deserialize)]
pub struct BerserkConfig {
    pub health_fraction: f32,
    pub speed_multiplier: f32,
    pub cooldown_multiplier: f32,
    pub tint: HexColor,
    pub effect: EffectConfig,
}

/// Felled, an enemy comes apart into `count` more of its own type, each with
/// `health_fraction` of its health and standing `spread_h` further to one
/// side or the other of where it fell, and those do not split again.
#[derive(Debug, Deserialize)]
pub struct EnemySplitConfig {
    pub count: u8,
    pub health_fraction: f32,
    pub spread_h: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EffectConfig {
    pub sheet: String,
    pub size_h: f32,
    /// The frame of the sheet that lands with the blow it shows: it is
    /// started that many frames early, so a swing drawn in the sheet comes
    /// down as the blow does. Left out, it starts as the blow lands.
    #[serde(default)]
    pub lands_on_frame: usize,
}

/// A square of a sprite frame, in source pixels from the frame's top left.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct HeadPx {
    pub x: f32,
    pub y: f32,
    pub size: f32,
}

/// How a type's sheets are laid over its body, in source pixels.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct EnemySpriteConfig {
    /// World units a source pixel is drawn at: a whole number for pixel art.
    pub scale: f32,
    /// Empty rows above and below the figure in a frame.
    pub top_padding_px: f32,
    pub bottom_padding_px: f32,
    /// The height of the entity's origin above its feet. Combat and the AI
    /// measure from that origin, so it sits mid-body.
    pub origin_above_feet_px: f32,
}

/// The roll an enemy answers a beating with: wounded `after_wounds` times
/// with no armor up, it rolls through whoever is hitting it and comes up at
/// their back.
#[derive(Debug, Deserialize)]
pub struct EnemyRollConfig {
    /// Withdraw from the player instead of rolling through them.
    #[serde(default)]
    pub away: bool,
    pub after_wounds: u8,
    pub distance_h: f32,
    pub duration_s: f32,
    /// No blow reaches it between these two moments of the roll.
    pub invulnerable_from_s: f32,
    pub invulnerable_to_s: f32,
}

#[derive(Debug, Deserialize)]
pub struct ProceduralMovementConfig {
    pub bob_height_h: f32,
    pub cycles_per_h: f32,
    pub lean_degrees: f32,
}

#[derive(Debug, Deserialize)]
pub struct EnemyAttackConfig {
    /// What a `sequences` line calls this attack; two attacks of a type
    /// never share one.
    pub id: Option<String>,
    pub kind: String,
    pub damage: Option<f32>,
    pub damage_per_hit: Option<f32>,
    pub hits: Option<u8>,
    /// Where a strike (or a slam's landing) hurts the player, from the
    /// enemy's feet: `x` points the way it faces, `y` up. The enemy starts
    /// the attack once the player's hurtbox reaches its far edge.
    pub hitbox_h: Option<RectH>,
    pub projectile_speed_h_s: Option<f32>,
    pub projectile_size_h: Option<SizeH>,
    /// The cue played as this attack fires its projectile; left out, none.
    pub shot_sound: Option<ShotSound>,
    pub cooldown_s: f32,
    pub windup_s: f32,
    /// The clip the attack plays, named as the type's sheet is
    /// (`<type>_<clip>`); the type's ordinary attack clip when left out.
    pub clip: Option<String>,
    /// The frame of that clip the strike lands on: the frames before it are
    /// spread over `windup_s`, so the telegraph ends exactly as it hits.
    pub strike_frame: Option<usize>,
    /// Commits the attack to the direction faced when its wind-up began.
    #[serde(default)]
    pub lock_facing: bool,
    /// Its own animated charge supplies the warning, preserving the art's colors.
    #[serde(default)]
    pub animated_telegraph: bool,
    /// The frame on which a combo's second strike lands.
    pub second_strike_frame: Option<usize>,
    /// What a `parry` does once its guard is up.
    pub guard: Option<EnemyGuardConfig>,
    /// How far from its mark the enemy starts the attack, instead of once
    /// the mark reaches its hitbox's far edge: a pounce or a blink thrown
    /// from across the floor.
    pub start_range_h: Option<f32>,
    /// The attack is passed over while the mark stands nearer than this, for
    /// the next one of the type's `attacks`.
    #[serde(default)]
    pub min_range_h: f32,
    /// The wave a strike sends along the floor ahead of it.
    pub shockwave: Option<ShockwaveConfig>,
    /// The patch of floor a `hazard` sets alight under its mark, or that a
    /// `blink` bursts out of where it comes back.
    pub hazard: Option<HazardConfig>,
    /// What a `rain` brings down from the ceiling; on any other attack,
    /// what its blow shakes loose from it once it has landed.
    pub rain: Option<RainConfig>,
    /// A `blink` that comes back anywhere on the floor at least this far
    /// from its mark (and half that from where it left), rather than past
    /// them by its reach: it keeps its distance, and is run down.
    pub lands_apart_h: Option<f32>,
    /// A `blink` that comes back mirrored across the room's middle, on the
    /// floor there, a rift marking the spot as it winds up (Chapter 9's
    /// Sovereign stepping out of its reflection).
    #[serde(default)]
    pub lands_mirrored: bool,
    /// A `blink` that comes back on a perch: on any floor that sees its
    /// mark, between `apart_h` and `within_h` of them across.
    pub perch: Option<PerchConfig>,
    /// What this blow does beyond its damage when it lands.
    pub heavy: Option<HeavyBlowConfig>,
    /// A blow that lands on no one (jumped, dashed through, stepped away
    /// from) leaves the enemy open.
    pub open_on_miss: Option<OpeningConfig>,
    /// A blow or a shot that lands lights whoever took it up: their next
    /// wound is deeper.
    pub exposes: Option<ExposeConfig>,
    /// A blow that lands drags whoever took it to the enemy.
    pub pull: Option<PullConfig>,
    /// A shot that strikes a floor or a wall sticks in it, and hurts
    /// whoever touches it a while.
    pub sticks: Option<StickConfig>,
    /// A shot thrown in an arc, falling under this, and aimed to come down
    /// on its mark at its `projectile_speed_h_s` across.
    pub lob_gravity_h_s2: Option<f32>,
    /// The effect sheet played on the floor at the strike's far edge as it
    /// lands, `size_h` across.
    pub impact_effect: Option<EffectConfig>,
    /// The effect sheet played over the strike's hitbox as it lands, `size_h`
    /// tall, from the enemy's side of it, the way it faces.
    pub strike_effect: Option<EffectConfig>,
    /// The effect sheet played where a leap, a lunge or a blink sets off
    /// (and where a blink comes back), the way it goes.
    pub trail_effect: Option<EffectConfig>,
    /// What a shot is drawn as, in place of a plain bolt.
    pub shot: Option<ShotArt>,
    /// The one phase of its type it is thrown in; left out, every one.
    pub phase: Option<BossPhase>,
    /// What a `beam` throws: a ray swept across the room.
    pub beam: Option<BeamConfig>,
    /// What a `roll` does: shut into a ball, it rolls along the outlines.
    pub rolls: Option<RollingConfig>,
    /// What a `dive` does: a flier throws itself at its mark.
    pub dive: Option<DiveConfig>,
    /// How long the enemy stands in its follow-through once the blow has
    /// landed, in place of whatever its clip has left to play: the opening
    /// it leaves on purpose, rather than the one its art happens to leave.
    pub recovery_s: Option<f32>,
    /// The attack is heard this far off by every type that hunts by sound,
    /// which comes to where it was thrown from.
    pub noise_h: Option<f32>,
    /// The shot bursts in a flare.
    pub flare: Option<FlareConfig>,
    /// What the attack leaves where it was thrown from: a cloud the others
    /// hide in.
    pub smoke: Option<SmokeConfig>,
}

/// A cloud an attack leaves where the thrower stands as it is thrown:
/// `cloud`, `radius_h` across from its middle, `lift_h` over the feet, for
/// `lasts_s`, thinning over the last `fade_s`. Every body in it but the one
/// that made it is drawn at `alpha`, its health bar hidden, but from its
/// wind-up to the end of its follow-through: its attack is seen coming.
#[derive(Debug, Clone, Deserialize)]
pub struct SmokeConfig {
    pub radius_h: f32,
    pub lift_h: f32,
    pub lasts_s: f32,
    pub fade_s: f32,
    pub alpha: f32,
    pub cloud: EffectConfig,
}

/// A ray of light thrown from `muzzle_h` (from the feet, facing right) as
/// far as the first platform, swept from `from_deg` to `to_deg` (from
/// straight ahead, up positive) over `sweep_s`, and back again when
/// `returns`. Over the wind-up a faint `width_h` line shows where it starts;
/// once lit it wounds whoever it crosses, once a sweep. Drawn and lit
/// `color`.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct BeamConfig {
    pub muzzle_h: SpawnPosition,
    pub from_deg: f32,
    pub to_deg: f32,
    pub sweep_s: f32,
    #[serde(default)]
    pub returns: bool,
    pub width_h: f32,
    pub color: HexColor,
}

/// A wall walker shut into a ball (its `roll` clip) rolls along the
/// outlines at `speed_h_s`, toward its mark and on `past_h` beyond them, for
/// at most `last_s`, wounding whoever it rolls into, once a roll; then it
/// opens again (its `uncurl` clip).
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct RollingConfig {
    pub speed_h_s: f32,
    pub past_h: f32,
    pub last_s: f32,
}

/// A flier throws itself in a straight line (its `dive` clip, turned along
/// it) at where its mark stands as the wind-up ends, at `speed_h_s`, and on
/// `past_h` beyond or to the first platform, wounding whoever its
/// `hitbox_h` crosses, once a dive. Over the wind-up a line of `line` shows
/// the way it will go. Then it glides back up to its spot (its `glide` clip)
/// at `glide_h_s`, for at most `glide_s`, in reach and harmless.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct DiveConfig {
    pub speed_h_s: f32,
    pub past_h: f32,
    pub glide_h_s: f32,
    pub glide_s: f32,
    pub line: HexColor,
}

/// The opening a missed blow leaves: the enemy stands in its
/// follow-through `open_s`, neither moving nor attacking, its body pulsing
/// `tint`.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct OpeningConfig {
    pub open_s: f32,
    pub tint: HexColor,
}

/// The mark a landed blow leaves: for `last_s`, or until it is spent, the
/// next wound taken deals `damage_multiplier` its damage. Worn as a glow of
/// `color` on the hero.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct ExposeConfig {
    pub damage_multiplier: f32,
    pub last_s: f32,
    pub color: HexColor,
}

/// A shot stuck where it struck a floor or a wall: it stays `last_s`,
/// hurting whoever touches it, and blinks out over the last quarter of it.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct StickConfig {
    pub last_s: f32,
}

/// A hook's drag: whoever it caught is hauled over `duration_s`, out of
/// their own control, to `stops_h` in front of the enemy.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct PullConfig {
    pub duration_s: f32,
    pub stops_h: f32,
}

/// Where a blink to a perch may come back: between `apart_h` and
/// `within_h` of its mark, across.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct PerchConfig {
    pub apart_h: f32,
    pub within_h: f32,
}

/// What a shot sounds like as it leaves: a gun going off, or a discharge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShotSound {
    Gunshot,
    Electricity,
}

/// One of the phases a boss fights through. Every fight starts in `One`;
/// the rest are the `phases` its type lists, in the order it turns through
/// them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BossPhase {
    One,
    Two,
    Three,
}

impl BossPhase {
    /// Its place in the fight, counting the first as 0.
    pub(crate) fn index(self) -> usize {
        match self {
            Self::One => 0,
            Self::Two => 1,
            Self::Three => 2,
        }
    }

    /// The phase `index` turns into, the last one over that.
    pub(crate) fn at(index: usize) -> Self {
        match index {
            0 => Self::One,
            1 => Self::Two,
            _ => Self::Three,
        }
    }
}

/// A shot drawn as the looping `sheet`, `size_h` tall: `start` plays where it
/// is let go, and `burst` where it ends, on a body or a wall alike.
#[derive(Debug, Clone, Deserialize)]
pub struct ShotArt {
    pub sheet: String,
    pub size_h: f32,
    pub start: Option<String>,
    pub burst: Option<String>,
    /// What the muzzle flares and the shot carries along its way; left out,
    /// the warm `bolt` and `muzzle` every other shot lights by. A shot drawn
    /// as something of its own usually wants to be lit as something of its
    /// own too, or the light gives the lie to the sprite.
    pub light: Option<HexColor>,
    /// The emitter from the enemy's feet, facing right; omitted, the legacy muzzle.
    #[serde(default)]
    pub muzzle_h: Option<SpawnPosition>,
    /// Aims from that emitter at the player's body instead of firing level.
    #[serde(default)]
    pub aim_at_player: bool,
}

/// A low wave a strike sends along the floor the way the enemy faces, hurting
/// like a shot: it is jumped over, or rolled through.
#[derive(Debug, Clone, Deserialize)]
pub struct ShockwaveConfig {
    pub damage: f32,
    pub speed_h_s: f32,
    pub range_h: f32,
    pub size_h: SizeH,
    /// Drawn as this sheet rising out of the floor every `every_h` along its
    /// way, instead of as fire.
    pub art: Option<WaveArt>,
    /// What it leaves standing on the floor along its way.
    pub lingers: Option<LingerConfig>,
}

/// What a wave leaves standing on the floor along its way, every `every_h`
/// of its `art` where there is floor under it: a patch as wide as that and
/// as tall as the wave, rising over `arm_s`, then hurting whoever touches it
/// for `damage` over `last_s`, drawn as `art`.
#[derive(Debug, Clone, Deserialize)]
pub struct LingerConfig {
    pub damage: f32,
    pub arm_s: f32,
    pub last_s: f32,
    pub art: HazardArt,
}

/// What a wave leaves rising out of the floor along its way.
#[derive(Debug, Clone, Deserialize)]
pub struct WaveArt {
    pub sheet: String,
    pub size_h: f32,
    pub every_h: f32,
}

/// What a blow that lands heavily does on top of its damage: whoever it
/// catches is thrown `distance_h` back from it over `duration_s`, out of
/// their own control, and it is heard as `boss_blow` rather than as the
/// blow of a lesser thing.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct HeavyBlowConfig {
    pub distance_h: f32,
    pub duration_s: f32,
}

/// The patch a `hazard` attack lays under its mark's feet: it warns for
/// `arm_s`, then burns for `burn_s` and hurts whoever still stands in it.
#[derive(Debug, Clone, Deserialize)]
pub struct HazardConfig {
    pub size_h: SizeH,
    pub arm_s: f32,
    pub burn_s: f32,
    /// Drawn as this sheet rising out of the floor instead of as fire.
    pub art: Option<HazardArt>,
}

/// A sheet a hazard is drawn as, as wide as the patch: the frames before
/// `rise_frame` are spread over the warning and the rest over the burn.
#[derive(Debug, Clone, Deserialize)]
pub struct HazardArt {
    pub sheet: String,
    pub rise_frame: usize,
}

/// What a `rain` brings down from the ceiling: `drops` things `spacing_h`
/// apart, each marked on the floor for `warn_s` before it lands, and
/// hurting whoever it falls on (its `size_h` box) on its way down.
#[derive(Debug, Clone, Deserialize)]
pub struct RainConfig {
    pub pattern: RainPattern,
    /// How many come down; out from the thrower, how many turns of them
    /// (a pair a turn, after the one under it).
    pub drops: u8,
    pub spacing_h: f32,
    pub warn_s: f32,
    /// How long after the one before each drop is marked, in the order the
    /// pattern gives them.
    pub stagger_s: f32,
    pub fall_speed_h_s: f32,
    /// What each drop deals; left out, the attack's own damage.
    pub damage: Option<f32>,
    /// How hard the room shakes as a blow shakes it loose.
    #[serde(default)]
    pub shake_h: f32,
    pub size_h: SizeH,
    /// What falls, looping, `size_h` tall.
    pub drop: EffectConfig,
    /// What it breaks into on the floor, `size_h` tall, standing on it.
    pub burst: EffectConfig,
    /// The warning on the floor where it will land, `size_h` tall, standing
    /// on it: its frames are spread over `warn_s`.
    pub mark: EffectConfig,
}

/// Where a `rain`'s drops come down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RainPattern {
    /// One right over the mark first, then the rest on either side of it,
    /// nearest first: it is stepped out from under, into a gap.
    AroundMark,
    /// Across the whole floor, from under the thrower outward: outrun, or
    /// slipped through behind it.
    FromThrower,
}

/// The guard a `parry` holds once `windup_s` has raised it. An ordinary blow
/// landing on it is turned aside and answered with the attack's own damage
/// and hitbox, `counter_windup_s` later; a blow that goes through armor
/// breaks the guard instead.
#[derive(Debug, Clone, Deserialize)]
pub struct EnemyGuardConfig {
    pub hold_s: f32,
    pub counter_clip: String,
    pub counter_strike_frame: usize,
    pub counter_windup_s: f32,
}

#[derive(Debug, Deserialize)]
pub struct BossPhaseConfig {
    pub health_fraction_at_or_below: f32,
    pub cooldown_multiplier: f32,
    /// From this phase on, the player's blows glance off it: only a blow
    /// a reflection throws again reaches it (Chapter 9's rule, `mirror.rs`),
    /// `reflection_damage_multiplier` times as hard as usual.
    #[serde(default)]
    pub only_reflections_hurt: bool,
    #[serde(default = "BossPhaseConfig::plain")]
    pub reflection_damage_multiplier: f32,
    /// How the fight stops while it turns; left out, it turns where it
    /// stands, flaring its `buff` clip if it has one.
    pub transition: Option<PhaseTransitionConfig>,
}

impl BossPhaseConfig {
    fn plain() -> f32 {
        1.0
    }
}

/// The fight stopped while a boss turns into its second phase
/// (`combat/phase_shift.rs`): for `duration_s` neither it nor the player can
/// be hurt and the player is held still, while the camera closes on it by
/// `zoom`. Until `burst_at_s` it gathers itself: its `pose` clip runs up to
/// `burst_frame`, it reddens toward `tint`, the `gather` effect swells behind
/// it and `motes` are sucked in. At `burst_at_s` it lets go: the rest of the
/// pose plays out, the `burst` effects go off on the floor, the screen
/// flashes `flash` and shakes by `shake_h`, the motes are flung off, and the
/// player is shoved away at `shove_h_s` with a hop of `shove_hop_h_s`, out of
/// their own control for `shove_s`.
#[derive(Debug, Deserialize)]
pub struct PhaseTransitionConfig {
    pub duration_s: f32,
    pub burst_at_s: f32,
    pub zoom: f32,
    pub pose: PhasePose,
    pub tint: HexColor,
    /// Played behind the body, its `lands_on_frame` the one that bursts.
    pub gather: EffectConfig,
    pub motes: u16,
    pub mote_color: HexColor,
    /// Played on the floor under it as it bursts, the one after the other
    /// in front.
    pub burst: Vec<EffectConfig>,
    pub flash: HexColor,
    pub flash_opacity: f32,
    pub flash_s: f32,
    pub shake_h: f32,
    pub freeze_s: f32,
    pub shove_h_s: f32,
    pub shove_hop_h_s: f32,
    pub shove_s: f32,
    /// What it wears from the burst on: arcs struck at points of its body,
    /// now and then. Left out, it wears nothing.
    pub arcs: Option<PhaseArcsConfig>,
}

/// The charge a turned boss carries: `effect` struck somewhere on its body
/// between `apart_s` (the shortest, then the longest) apart, so the thing
/// reads as live rather than merely angrier. Each is turned up to `tilt_deg`
/// either way, since a row of level arcs reads as a pattern rather than as
/// electricity, and each is placed so that the whole of it lands inside the
/// body: an arc is as wide as its sheet, which is wider than it is tall.
#[derive(Debug, Clone, Deserialize)]
pub struct PhaseArcsConfig {
    pub effect: EffectConfig,
    pub apart_s: [f32; 2],
    pub tilt_deg: f32,
}

/// The clip a boss turning strikes its pose in, and the frame of it it
/// bursts on.
#[derive(Debug, Deserialize)]
pub struct PhasePose {
    pub clip: String,
    pub burst_frame: usize,
}

/// The floor shaken by a heavy type's walk: each time its walk clip comes
/// to one of `frames`, `effect` is played under its feet and the camera is
/// thrown by `shake_h`.
#[derive(Debug, Deserialize)]
pub struct FootstepsConfig {
    pub frames: Vec<usize>,
    pub effect: EffectConfig,
    pub shake_h: f32,
}
