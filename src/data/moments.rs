//! The moments the game stages rather than plays: taking the bonus item, the
//! player's death, and an enemy coming into a room. `moments:` of
//! `config/gameplay.yaml`.

use serde::{Deserialize, Serialize};

use super::HexColor;

#[derive(Debug, Deserialize)]
pub struct MomentsConfig {
    pub bonus_opening: BonusOpeningConfig,
    pub death: DeathSceneConfig,
    pub room_won: RoomWonConfig,
    pub enemy_entrance: EnemyEntranceConfig,
    pub enemy_exit: EnemyExitConfig,
}

/// A room's fight won, told without a word: the last blow holds, time drags
/// while the camera closes on the last body, the body comes apart into motes
/// that stream to where the bonus item will stand (or into the player), and the
/// room's light settles.
#[derive(Debug, Deserialize)]
pub struct RoomWonConfig {
    /// How long the last blow holds the game still, and how far it throws the
    /// camera, in H.
    pub freeze_s: f32,
    pub shake_h: f32,
    /// The share of its speed the game runs at while it drags, and how long
    /// it eases into it, drags (counted from the freeze's end, easing in and
    /// out included) and eases back out, in real seconds.
    pub pace: f32,
    pub ease_in_s: f32,
    pub slow_s: f32,
    pub ease_out_s: f32,
    /// How much nearer the camera stands at the slowest, and how far its
    /// middle is drawn from the player to the last body (0 to 1).
    pub zoom: f32,
    pub pull: f32,
    /// The motes the last body comes apart into as time runs on again: how
    /// many, their colour, how long they take to set off (the last after the
    /// first), how long each travels, and how far each turns on the way, in
    /// radians.
    pub motes: u32,
    pub mote_color: HexColor,
    pub mote_spread_s: f32,
    pub mote_travel_s: f32,
    pub mote_swirl: f32,
    /// How much brighter the room's light stands once it has settled, and
    /// how long it takes to.
    pub calm_lift: f32,
    pub calm_ease_s: f32,
}

/// Taking the bonus item: the camera closes on it while it charges up and
/// draws the air in, it shatters, and the bonus screen opens once the pieces
/// have flown.
#[derive(Debug, Deserialize)]
pub struct BonusOpeningConfig {
    /// From Interact to the shatter: the peak of `bonus_taken`.
    pub duration_s: f32,
    /// From the shatter to the bonus screen, the pieces flying.
    pub settle_s: f32,
    /// How much nearer the camera stands at the end, and how far its middle
    /// is drawn from the player to the item (0 to 1).
    pub zoom: f32,
    pub pull: f32,
    /// How far it shudders, at the most.
    pub shudder_h: f32,
    /// The motes it draws in, from as far as `mote_reach_h`.
    pub motes_per_s: f32,
    pub mote_reach_h: f32,
    pub mote_color: HexColor,
    /// How hard the camera is thrown as it shatters.
    pub shake_h: f32,
}

/// The player's death, staged before the run ends.
#[derive(Debug, Deserialize)]
pub struct DeathSceneConfig {
    /// The fatal blow holds the game still this long, throwing the camera
    /// `shake_h`, in place of a wound's.
    pub freeze_s: f32,
    pub shake_h: f32,
    /// The enemies give up the fight and walk off the body at this share of
    /// their pace, fading out over `enemies_fade_s` from `enemies_fade_from_s`.
    pub enemies_leave_pace: f32,
    pub enemies_fade_from_s: f32,
    pub enemies_fade_s: f32,
    /// The camera closes on the mask, `zoom` times nearer, over `zoom_s`.
    pub zoom: f32,
    pub zoom_s: f32,
    /// When `audio.recorded_effects.death_vanish` is played, from the fatal
    /// blow: early enough for its peak to land on the clip's burst.
    pub vanish_sound_at_s: f32,
    /// The run's build burning off the body as it goes.
    pub embers: DeathEmbersConfig,
    /// Where the death clip leaves the mask lying, from the body's feet, in
    /// H: ahead of the body the way it faced, and up.
    pub mask_ahead_h: f32,
    pub mask_up_h: f32,
    /// When the dark starts closing in on the mask, and how long it takes to
    /// shut: down to a pool round it (`room_flow.drift.hug_h`), then shut.
    pub iris_from_s: f32,
    pub iris_s: f32,
    /// How long the dark stays shut before the Hub opens.
    pub black_s: f32,
    /// How long the Hub takes to open out from the mask lying there, the
    /// camera easing back from `zoom` to its usual view.
    pub open_s: f32,
}

impl DeathSceneConfig {
    /// When the dark is shut and the run ends, from the fatal blow.
    pub fn ends_at_s(&self) -> f32 {
        self.iris_from_s + self.iris_s + self.black_s
    }
}

/// Embers of the colours of the bonuses the run held (or of the mask's
/// light, with none), rising off the body as the death clip burns it away.
#[derive(Debug, Deserialize)]
pub struct DeathEmbersConfig {
    pub count: u32,
    /// From when, after the fatal blow, they are let go, and over how long.
    pub from_s: f32,
    pub over_s: f32,
    /// How high each rises, in H, and how long it lives: least and most.
    pub rise_h: [f32; 2],
    pub life_s: [f32; 2],
}

/// How the ways an enemy comes into a room are tuned; each chapter says
/// which way its enemies arrive (`ChapterConfig::enemy_entrance`).
#[derive(Debug, Deserialize)]
pub struct EnemyEntranceConfig {
    pub glitch: GlitchEntranceConfig,
    pub summoning: SummoningEntranceConfig,
    pub kindle: KindleEntranceConfig,
    pub heave: HeaveEntranceConfig,
    pub mirage: MirageEntranceConfig,
    pub paper: PaperTearConfig,
}

/// A tear through the paper world, and the body pulled through it.
#[derive(Debug, Deserialize)]
pub struct PaperTearConfig {
    pub length_h: f32,
    pub opening_h: f32,
    pub edge_h: f32,
    pub duration_s: f32,
    pub ink: HexColor,
    pub edge: HexColor,
    pub vermilion: HexColor,
}

/// Shimmering in as heat haze (`EntranceStyle::Mirage`): a faint silhouette
/// whose rows are pushed sideways by a wave running up it, stretched a
/// little, settles still and solid, and its glowing glass glints once as it
/// does.
#[derive(Debug, Deserialize)]
pub struct MirageEntranceConfig {
    /// How far the rows are pushed sideways at the start, how long a wave
    /// runs up the body, and how many waves run past a row a second.
    pub wave_h: f32,
    pub wavelength_h: f32,
    pub waves_per_s: f32,
    /// How see-through it is at the start: how much of it shows.
    pub start_alpha: f32,
    /// How much taller it is drawn at the start, as a share of its height.
    pub stretch: f32,
    /// The share of the entrance, at its end, that it stands solid while its
    /// glass glints, and how much brighter than its art the glint burns.
    pub glint_fraction: f32,
    pub glint: f32,
}

/// Heaved up out of the floor: the ground trembles and spits dust and
/// pebbles, then the body pushes up through it, cut off where the floor is,
/// shaking as it comes, rising a little past its height and dropping back.
#[derive(Debug, Deserialize)]
pub struct HeaveEntranceConfig {
    /// The share of the entrance the floor trembles before the body breaks
    /// through it.
    pub tremble_fraction: f32,
    /// How far the body shakes sideways as it comes up, at its start.
    pub shake_h: f32,
    /// How far past its height it is heaved before it drops back.
    pub overshoot_h: f32,
    /// How hard the camera trembles as the ground opens.
    pub camera_shake_h: f32,
    /// The dust puffed off the floor to either side, and its colour.
    pub dust: u16,
    pub dust_color: HexColor,
    /// The pebbles spat out of the ground, how big, and their colour.
    pub pebbles: u16,
    pub pebble_px: f32,
    pub pebble_color: HexColor,
}

/// Kindled by its glowing core (`EntranceStyle::Kindle`): the core comes
/// first, alone, then pours its light into a dark husk that lights up.
#[derive(Debug, Deserialize)]
pub struct KindleEntranceConfig {
    /// The share of the entrance the core shows alone, pulsing.
    pub core_fraction: f32,
    /// How far the core swells and shrinks as it pulses, as a share of its
    /// size.
    pub pulse: f32,
    /// The colour of the husk before the light reaches it.
    pub husk_color: HexColor,
    /// How many motes of light the core pours out into the husk.
    pub motes: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EntranceStyle {
    /// Rising out of the floor from a shadow, overshooting a little.
    Rise,
    /// Switched on like a screen: a line of light opening into the body,
    /// jittering and flickering, its colours split, a scan running up it.
    Glitch,
    /// Risen out of a pool of shadow among its tendrils: a silhouette that
    /// flares awake as they clench, smoke peeling off it.
    Summoning,
    /// Its glowing core comes first and pours its light into a dark husk.
    Kindle,
    /// Heaved up out of the floor through dust and pebbles.
    Heave,
    /// Shimmering in as heat haze, its glass glinting as it turns solid.
    Mirage,
    Paper,
}

/// How the dead leave a room, where they do not simply lie and fade: what a
/// type's `death` names is tuned here.
#[derive(Debug, Deserialize)]
pub struct EnemyExitConfig {
    pub dissolve: DissolveExitConfig,
    pub shatter: ShatterExitConfig,
    pub drain: DrainExitConfig,
    pub erode: ErodeExitConfig,
}

/// A body stripped away by the wind (`EnemyDeath::Erode`): seized in its
/// pose for a beat, then blown off in streaks of sand along the blow, the
/// far side last, while its glowing glass drops to the floor, glints there a
/// moment and goes dark.
#[derive(Debug, Deserialize)]
pub struct ErodeExitConfig {
    /// How long it stands seized, whole, before the wind takes it, and how
    /// long the wind takes to strip it across.
    pub hold_s: f32,
    pub sweep_s: f32,
    /// How unevenly the wind strips its rows, as a share of the sweep: the
    /// more, the longer the streaks.
    pub ragged: f32,
    /// How wide each grain of sand it is stripped into is, in its source
    /// pixels, and how much of `sand_color` a grain takes over its own.
    pub grain_px: u16,
    pub sand_color: HexColor,
    pub sand_tint: f32,
    /// How fast the sand is blown off downwind at most, how far it lifts or
    /// sinks as it drifts, and how long a grain lasts, fading.
    pub streak_h_s: f32,
    pub lift_h_s: f32,
    pub mote_life_s: f32,
    /// The glass shards: how much brighter than their art they glint, how
    /// fast they fall and how much of that speed they knock back up with,
    /// how long they lie glinting, and how long they take to go dark and
    /// fade.
    pub glint: f32,
    pub gravity_h_s2: f32,
    pub bounce: f32,
    pub shard_lie_s: f32,
    pub shard_fade_s: f32,
}

/// A body whose glowing core drinks its light (`EnemyDeath::Drain`): the
/// rest of it goes dark while motes of its light are drawn into the core,
/// which swells and flickers, then bursts into shards of itself; the husk
/// left crumbles to ash. The shards and the ash fall as rubble
/// (`moments.enemy_exit.shatter`).
#[derive(Debug, Deserialize)]
pub struct DrainExitConfig {
    /// How long the core drinks before it bursts.
    pub drain_s: f32,
    /// The colour the husk is drained to.
    pub husk_color: HexColor,
    /// How many motes of light are drawn into the core.
    pub motes: u16,
    /// How far the core has swelled when it bursts, as a share of its size.
    pub swell: f32,
    /// How long the moment holds as it bursts, and how far the camera is
    /// thrown, in H for each H the body stands.
    pub burst_freeze_s: f32,
    pub burst_shake_h: f32,
    /// How hard its shards are flung out of the core, and how far up.
    pub push_h_s: f32,
    pub lift_h_s: f32,
    /// How wide each speck of ash is, in the body's source pixels: the husk
    /// crumbles into one for every square of it this wide.
    pub ash_px: u16,
}

/// A body that cracks and breaks into chunks of itself (`EnemyDeath::
/// Shatter`): unlike the wreckage of a robot, which is thrown and bounces,
/// the chunks mostly drop where they were, nudged away from the blow, and
/// crumble to dust where they land.
#[derive(Debug, Deserialize)]
pub struct ShatterExitConfig {
    /// How long the body stands cracked and trembling, whole, before it
    /// breaks; the colour it flares as it cracks.
    pub crack_s: f32,
    pub crack_color: HexColor,
    /// How long the moment holds as it bursts, and how far the camera is
    /// thrown along the blow, in H for each H the body stands.
    pub burst_freeze_s: f32,
    pub burst_shake_h: f32,
    /// The wear a body shows before it breaks: how strongly its fault lines
    /// show once open, how long they flash as they open, and how many of
    /// them are open once it has lost all its health (past 1, they are all
    /// open before it is down; each blow opens at least two).
    pub wear_alpha: f32,
    pub wear_flash_s: f32,
    pub wear_spread: f32,
    /// How far it trembles while cracked.
    pub tremble_h: f32,
    /// About how wide the shards it breaks into are, in its source pixels:
    /// smaller about the wound, larger away from it.
    pub shard_px: f32,
    /// How hard the shards are flung out from the wound and along the blow,
    /// and up, at most.
    pub push_h_s: f32,
    pub lift_h_s: f32,
    /// How fast they turn at most, and fall, and how much of the speed they
    /// fall at they knock back up with.
    pub spin_turns_s: f32,
    pub gravity_h_s2: f32,
    pub bounce: f32,
    /// How long a chunk lies where it landed, then how long it takes to
    /// crumble away; one still in the air `last_s` after it broke off
    /// crumbles there.
    pub lies_s: f32,
    pub crumble_s: f32,
    pub last_s: f32,
    /// How tall the dust bursting off the floor as it breaks stands, in H,
    /// and the colour it is tinted; each shard puffs a little where it
    /// lands.
    pub dust_h: f32,
    pub dust_color: HexColor,
    /// The splinters of ice and the grit thrown out of the wound, and their
    /// colours.
    pub splinters: u16,
    pub splinter_color: HexColor,
    pub grit: u16,
    pub grit_color: HexColor,
}

/// A body eaten away from the wound the killing blow left (`EnemyDeath::
/// Dissolve`): it is redrawn on a quad of its own and taken a pixel at a
/// time, out from the blow, the edge burning as it goes.
#[derive(Debug, Deserialize)]
pub struct DissolveExitConfig {
    /// The share of a corpse's time the eating takes: the rest of it is the
    /// beat it is left lying before the body goes.
    pub eats_over: f32,
    /// How far from the middle of the body the wound is set, across the
    /// frame from 0 (its middle) to 0.5 (its edge), along the blow.
    pub wound_offset: f32,
    /// The colour the edge burns as it eats, and how much of the body's own
    /// colour it takes there.
    pub edge_color: HexColor,
    pub edge_strength: f32,
    /// How wide the burning edge runs, as a share of the body's reach from
    /// the wound.
    pub edge_width: f32,
}

#[derive(Debug, Deserialize)]
pub struct GlitchEntranceConfig {
    /// The two colours the image splits into and flickers between.
    pub cyan: HexColor,
    pub magenta: HexColor,
    /// How far the image jumps sideways, and how far its split copies stand
    /// off it, at the start.
    pub jitter_h: f32,
    pub split_h: f32,
    /// How many times a second the jitter and the flicker change.
    pub steps_per_s: f32,
    /// The share of the entrance spent opening from a line into the body.
    pub open_fraction: f32,
}

#[derive(Debug, Deserialize)]
pub struct SummoningEntranceConfig {
    /// The dark the body rises out of, and the colour it flares as it wakes.
    pub shadow: HexColor,
    pub flare: HexColor,
    /// The shadow pool and its tendrils under it (`vfx_shadow_tendrils`): how
    /// tall, and over how many times the entrance's length the clip plays, so
    /// the tendrils clench as the body wakes and sink back once it stands.
    pub tendrils_size_h: f32,
    pub tendrils_length: f32,
    /// The motes of smoke peeling off the body as it forms.
    pub smoke: u16,
    pub smoke_color: HexColor,
    /// How far it wavers from side to side as it forms, in degrees.
    pub sway_deg: f32,
}
