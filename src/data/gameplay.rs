//! Gameplay tuning from `config/gameplay.yaml`: viewport, player, melee, room flow, audio, and controls.

use serde::Deserialize;
use std::collections::BTreeMap;

use super::{BlowStep, HexColor, ImageSizeConfig, LedgeClimbKind};

/// Width of the player's (and every enemy's) collision box, in H. Its height
/// is 1 H by definition.
pub const PLAYER_COLLISION_WIDTH_H: f32 = 0.6;

#[derive(Debug, Deserialize)]
pub struct GameplayConfig {
    pub viewport: ViewportConfig,
    pub camera: CameraFollowConfig,
    pub player: PlayerConfig,
    pub dust_kinds: DustKindsLook,
    pub dust: DustConfig,
    pub room_flow: RoomFlowConfig,
    pub run_end: RunEndConfig,
    pub shop: ShopConfig,
    pub afterlife: AfterlifeConfig,
    pub effects: EffectsConfig,
    pub lighting: super::LightingConfig,
    pub moments: super::MomentsConfig,
    pub enemy_markers: EnemyMarkersConfig,
    pub fonts: FontsConfig,
    pub window: WindowConfig,
    pub audio: AudioConfig,
    pub controls: ControlsConfig,
}

impl GameplayConfig {
    pub(crate) fn viewport_width_h(&self) -> f32 {
        self.viewport.height_h * f32::from(self.viewport.aspect_ratio.width)
            / f32::from(self.viewport.aspect_ratio.height)
    }

    /// What the backdrops' sizes and motions are multiplied by, so they show
    /// on screen as a view `backdrop_height_h` tall would show them.
    pub(crate) fn backdrop_scale(&self) -> f32 {
        self.viewport.height_h / self.viewport.backdrop_height_h
    }
}

/// How the body gives under the player's weight, and the dust it kicks up
/// (`player/feel.rs`); the YAML says what each value does.
#[derive(Debug, Deserialize)]
pub struct PlayerFeelConfig {
    pub land_squash: f32,
    pub land_full_h_s: f32,
    pub jump_stretch: f32,
    pub spring_per_s: f32,
    pub dust_from_h_s: f32,
    pub land_dust_h: f32,
    pub jump_dust_h: f32,
    pub dash_dust_h: f32,
    pub dash_dust_every_h: f32,
    pub dash_dust_s: f32,
}

#[derive(Debug, Deserialize)]
pub struct AudioConfig {
    pub footstep_interval_s: f32,
    pub paused_music_volume_multiplier: f32,
    pub room_clear_music_volume_multiplier: f32,
    /// How fast the music plays once a room is cleared, as a fraction of its
    /// recorded speed: below 1 it drags, dropping in pitch as well as tempo.
    pub room_clear_music_speed: f32,
    /// How muffled the music sounds while paused: 0 leaves it untouched, 1 cuts
    /// the highs hardest.
    pub paused_music_muffle: f32,
    /// How muffled it sounds while a door is crossed, as if heard through the
    /// wall between two rooms.
    pub crossing_music_muffle: f32,
    /// Background music; one is picked at random when a run starts.
    pub music_tracks: Vec<AudioAsset>,
    /// The opening music, playing from launch until a run leaves room 0.
    pub intro_music: AudioAsset,
    /// How long the opening music takes to fade away once it is over.
    pub intro_music_fade_out_s: f32,
    /// How fast the run's music sinks away once the player falls, and how fast
    /// the opening music rises in its place.
    pub death_music_fade_s: f32,
    pub death_intro_rise_s: f32,
    /// The city heard under everything for the length of a run.
    pub ambience: AudioAsset,
    /// How long the city takes to rise to its gain when a run opens.
    pub ambience_fade_in_s: f32,
    /// How long the charge a turned boss wears takes to rise, and to die
    /// away once it is down.
    pub boss_charge_fade_s: f32,
    pub variety: SoundVariety,
    pub recorded_effects: RecordedEffects,
}

/// What keeps a sound heard over and over from sounding the same each time;
/// the YAML says what each value does.
#[derive(Debug, Deserialize)]
pub struct SoundVariety {
    pub stacked_s: f32,
    pub pan: f32,
    pub combo_pitch_step: f32,
    pub kill_pitch: f32,
    pub dust_streak: DustStreakPitch,
    pub cues: CueVariations,
}

#[derive(Debug, Deserialize)]
pub struct DustStreakPitch {
    pub step: f32,
    pub most: f32,
    pub reset_s: f32,
}

/// How far each kind of sound strays, at random, from its recording.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CueVariations {
    pub footstep: Variation,
    pub jump: Variation,
    pub landing: Variation,
    pub dash: Variation,
    pub melee_hit: Variation,
    pub melee_miss: Variation,
    pub damage: Variation,
    pub enemy_attack: Variation,
    pub enemy_gunshot: Variation,
    pub electricity: Variation,
    pub fire_burst: Variation,
    pub enemy_death: Variation,
    pub wreckage: Variation,
    pub shatter: Variation,
    pub pickup: Variation,
    pub dust_gained: Variation,
}

/// Up to `pitch` (a share of the recorded speed) higher or lower, and up to
/// `volume_db` louder or quieter.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Variation {
    pub pitch: f32,
    pub volume_db: f32,
}

/// The recording each sound cue plays. Cues missing from here have no sound
/// yet and stay silent.
#[derive(Debug, Deserialize)]
pub struct RecordedEffects {
    /// The menu focus moving to another button.
    pub ui_move: AudioAsset,
    /// A menu button pressed.
    pub ui_confirm: AudioAsset,
    /// Going back out of a menu.
    pub ui_cancel: AudioAsset,
    /// A press that cannot be carried out, such as a ware too dear.
    pub ui_invalid: AudioAsset,
    /// A menu opening over the game.
    pub ui_open: AudioAsset,
    /// That menu closing back onto the game.
    pub ui_close: AudioAsset,
    pub door_open: AudioAsset,
    /// A hit on the player, or on an enemy of polymer.
    pub damage_neutral: AudioAsset,
    /// A hit on the body of a metal enemy.
    pub damage_metal: AudioAsset,
    /// A hit on the body of a stone enemy: one of them at random each time.
    pub damage_stone: Vec<AudioAsset>,
    /// The hit that breaks a layer of an enemy's armor.
    pub damage_metal_armor: AudioAsset,
    /// Taking one of the two bonuses on offer.
    pub bonus_chosen: AudioAsset,
    /// Taking the bonus item: the air drawn in as it opens.
    pub bonus_taken: AudioAsset,
    /// The player taking in what the bonus item held, as it bursts.
    pub empowered: AudioAsset,
    /// The bonus item bursting.
    pub bonus_shatter: AudioAsset,
    /// The fallen body fading away.
    pub death_vanish: AudioAsset,
    /// The chain's blows landing on an enemy, in the chain's order. A blow
    /// past the end of the list plays the last.
    pub punch_hits: Vec<AudioAsset>,
    /// A blow that reached nobody.
    pub punch_missed: AudioAsset,
    /// The player jumping from the ground or a wall.
    pub jump: AudioAsset,
    /// The player touching down.
    pub land: AudioAsset,
    /// An enemy firing a gun.
    pub enemy_gunshot: AudioAsset,
    /// A body breaking into pieces as it dies (a type's `wreckage`): one of
    /// them at random each time.
    pub wreckage: Vec<AudioAsset>,
    /// A body of stone shattering as it dies (`death: shatter`): one of them
    /// at random each time.
    pub shatter: Vec<AudioAsset>,
    /// A dash setting off along the floor.
    pub dash: AudioAsset,
    /// One step of the player running on the ground, on any surface.
    pub footstep: AudioAsset,
    /// Enemies coming into a room by the `summoning` entrance.
    pub enemies_summoned: AudioAsset,
    /// Enemies coming into a room by the `glitch` entrance.
    pub enemies_materialized: AudioAsset,
    /// Enemies coming into a room by the `heave` entrance.
    pub enemies_heaved: AudioAsset,
    /// Enemies coming into a room by the `mirage` entrance.
    pub enemies_shimmered: AudioAsset,
    /// Electricity going off: one of them at random each time.
    pub electricity: Vec<AudioAsset>,
    /// A boss turning into its next phase, heard as it lets go.
    pub boss_phase: AudioAsset,
    /// A turning boss letting go, heard with the burst that ends its turn.
    pub boss_phase_burst: AudioAsset,
    /// A boss coming apart, which is the second time in a fight the same
    /// thing goes off and the louder of the two.
    pub boss_death: AudioAsset,
    /// A boss's heavy blow landing on the player (an attack with a `heavy`).
    pub boss_blow: AudioAsset,
    /// One step of a heavy type's walk, on the frames its `footsteps` names.
    pub boss_step: AudioAsset,
    /// The charge a boss wears once it has turned: a loop under the fight,
    /// rising as it turns and dying away as it falls.
    pub boss_charge: AudioAsset,
    /// The hero's dust: drawn in, a unit filled, let go (a whoosh over a low
    /// blow, and a heavier blow on top when it went brimming), and too little
    /// for what was asked.
    pub dust_gained: AudioAsset,
    pub dust_unit_filled: AudioAsset,
    pub dust_release: AudioAsset,
    pub dust_release_boom: AudioAsset,
    pub dust_release_full: AudioAsset,
    pub dust_refused: AudioAsset,
    /// Any other fire going off: one of them at random each time.
    pub fire_burst: Vec<AudioAsset>,
}

/// A sound file and how loud it plays relative to its volume setting.
#[derive(Debug, Deserialize)]
pub struct AudioAsset {
    /// Path under `src/assets/`.
    pub asset: String,
    /// Multiplies the volume setting of the channel the sound plays on.
    pub gain: f32,
}

#[derive(Debug, Deserialize)]
pub struct ControlsConfig {
    pub move_left: Vec<String>,
    pub move_right: Vec<String>,
    pub move_down: Vec<String>,
    pub navigate_up: Vec<String>,
    pub navigate_down: Vec<String>,
    pub jump: Vec<String>,
    pub attack: Vec<String>,
    pub dash: Vec<String>,
    pub grab: Vec<String>,
    pub pounce: Vec<String>,
    pub release: Vec<String>,
    /// Turns to the next weapon unlocked, in the Hub.
    pub switch_weapon: Vec<String>,
    pub interact: Vec<String>,
    pub pause: Vec<String>,
    pub toggle_fullscreen: Vec<String>,
    pub choose_first_bonus: Vec<String>,
    pub choose_second_bonus: Vec<String>,
    pub choose_third_bonus: Vec<String>,
    pub reroll_bonus: Vec<String>,
    pub show_build: Vec<String>,
    /// Presses the button a menu's focus stands on, beside `interact`.
    pub confirm: Vec<String>,
    /// Leaves a menu, beside `pause`.
    pub back: Vec<String>,
    pub gamepad: GamepadControlsConfig,
}

/// A gamepad's buttons, by action id (`jump`, `move_left`...), read beside the
/// keys. Gamepad buttons are not rebound from the controls screen.
#[derive(Debug, Deserialize)]
pub struct GamepadControlsConfig {
    /// How far the left stick leans (0 to 1) before it holds a direction.
    pub stick_threshold: f32,
    /// A stick leaning left or right less than this (0 to 1) walks the
    /// player, at `walk_pace` of their run, rather than running.
    pub walk_below: f32,
    pub walk_pace: f32,
    pub bindings: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct ViewportConfig {
    pub aspect_ratio: AspectRatio,
    pub height_h: f32,
    /// The view height the backdrops are drawn for.
    pub backdrop_height_h: f32,
}

/// The camera follows the player on both axes, clamped to the room. It only
/// moves once the player leaves a band around the screen center: sideways it
/// then eases toward a spot ahead of where they face, upward and downward it
/// keeps them at the band's edge.
#[derive(Debug, Deserialize)]
pub struct CameraFollowConfig {
    /// The share of the view's width the player moves in without the camera
    /// following, centered.
    pub dead_zone_width: f32,
    /// How far ahead of the player, the way they travel, the camera chases.
    pub look_ahead_h: f32,
    /// Distance travelled back from the furthest point before looking the other way.
    pub turn_distance_h: f32,
    /// How quickly the look-ahead eases toward its new direction.
    pub turn_per_s: f32,
    /// How much of the way to that spot the camera closes a second.
    pub follow_per_s: f32,
    pub vertical_dead_zone_h: f32,
    /// How fast the camera lets go of what it closed on (`CameraFocus`): the
    /// zoom and the pull both ease back by this much a second.
    pub focus_release_per_s: f32,
}

#[derive(Debug, Deserialize)]
pub struct AspectRatio {
    pub width: u16,
    pub height: u16,
}

#[derive(Debug, Deserialize)]
pub struct PlayerConfig {
    pub max_health: f32,
    pub feel: PlayerFeelConfig,
    pub outline: OutlineConfig,
    pub hurtbox_h: SizeH,
    pub max_speed_h_s: f32,
    pub air_max_speed_h_s: f32,
    pub acceleration_h_s2: f32,
    pub deceleration_h_s2: f32,
    pub jump_height_h: f32,
    pub gravity_h_s2: f32,
    pub jump_impulse_h_s: f32,
    pub jumps_per_takeoff: u8,
    pub jump_release_velocity_multiplier: f32,
    /// How long a Jump that cannot be obeyed yet is remembered.
    pub jump_buffer_s: f32,
    pub hurt: HurtConfig,
    pub melee: MeleeConfig,
    pub dash: DashConfig,
    pub techniques: TechniquesConfig,
    pub wall: WallConfig,
    pub ledge: LedgeConfig,
}

/// The rings round the hero's body (`shaders/outline.rs`): a light one, then
/// a dark one round it, each drawn at its alpha.
#[derive(Debug, Deserialize)]
pub struct OutlineConfig {
    pub light: HexColor,
    pub light_alpha: f32,
    pub dark: HexColor,
    pub dark_alpha: f32,
    /// How dark a pixel of the art must be (sRGB luminance) to count as body.
    pub body_luminance: f32,
}

/// What a wound taken does to the moment and to the hero as drawn.
#[derive(Debug, Deserialize)]
pub struct HurtConfig {
    /// How long nothing can hurt the player again.
    pub invulnerability_s: f32,
    /// How long the game holds still, and how far the camera is thrown, in H.
    pub freeze_s: f32,
    pub shake_h: f32,
    /// How long the hero flares, and how much brighter.
    pub flash_s: f32,
    pub flash_brightness: f32,
    /// How often the hero blinks while nothing can hurt them, and how faint.
    pub blink_hz: f32,
    pub blink_alpha: f32,
}

/// Climbing over the edge of a platform caught in mid-air.
#[derive(Debug, Deserialize)]
pub struct LedgeConfig {
    /// The step up onto a top nearly reached.
    pub step: LedgeClimbSpan,
    /// The haul over a top at the head.
    pub climb: LedgeClimbSpan,
    /// The pull up to a top from a hang. Its `up_to_h` is how far above the
    /// feet a platform's top may stand and still be climbed onto rather than
    /// clung to.
    pub pull: LedgeClimbSpan,
}

impl LedgeConfig {
    /// The climb onto a top `rise_h` above the feet, and how long it takes:
    /// the higher the body caught the ledge, within the climb's span, the
    /// sooner. None for a top out of reach.
    pub(crate) fn climb(&self, rise_h: f32) -> Option<(LedgeClimbKind, f32)> {
        let mut foot_h = 0.0;
        for (kind, span) in [
            (LedgeClimbKind::Step, &self.step),
            (LedgeClimbKind::Climb, &self.climb),
            (LedgeClimbKind::Pull, &self.pull),
        ] {
            if rise_h <= span.up_to_h {
                let along = ((rise_h - foot_h) / (span.up_to_h - foot_h)).clamp(0.0, 1.0);
                return Some((
                    kind,
                    span.fastest_s + (span.slowest_s - span.fastest_s) * along,
                ));
            }
            foot_h = span.up_to_h;
        }
        None
    }
}

/// The tops one climb is played for, and how long it takes over them.
#[derive(Debug, Deserialize)]
pub struct LedgeClimbSpan {
    /// The highest top above the feet it serves; the climb before it serves
    /// those below.
    pub up_to_h: f32,
    /// How long it takes for a top at the foot of its span.
    pub fastest_s: f32,
    /// How long it takes for a top at `up_to_h`.
    pub slowest_s: f32,
}

/// What every blow of the hero's lands with, whatever their weapon
/// (`config/weapons.yaml`).
#[derive(Debug, Deserialize)]
pub struct MeleeConfig {
    /// How long an Attack that cannot be thrown yet is remembered.
    pub buffer_s: f32,
    /// The shove a blow gives a body with no armor up.
    pub knockback_h_s: f32,
    pub impact: ImpactConfig,
    pub critical: CriticalConfig,
}

/// A critical hit: how often one of the player's blows lands as one, how
/// much harder, and how it is felt and written.
#[derive(Debug, Deserialize)]
pub struct CriticalConfig {
    pub chance: f32,
    pub damage_multiplier: f32,
    pub freeze_s: f32,
    pub shake_h: f32,
    /// How tall the flare bursting where it landed is drawn, in H.
    pub flare_size_h: f32,
}

/// What a landed blow does to the moment: the freeze, the shake and the flare
/// of `src/game/impact.rs`.
#[derive(Debug, Deserialize)]
pub struct ImpactConfig {
    /// How long the game holds still on a hit, and on one that kills.
    pub freeze_s: f32,
    pub kill_freeze_s: f32,
    /// How far the camera is thrown by an ordinary blow, and by a heavy one.
    pub shake_h: f32,
    pub heavy_shake_h: f32,
    /// How long the camera takes to settle.
    pub shake_s: f32,
    /// How long the body that was hit flares, and how much brighter.
    pub flash_s: f32,
    pub flash_brightness: f32,
    /// How far the body that was hit is squashed along the blow, and how
    /// fast it springs back.
    pub squash: f32,
    pub spring_per_s: f32,
    /// How far the body that was hit trembles while the moment holds, in H.
    pub tremble_h: f32,
    /// How long the player and the body they hit stay still after the room
    /// moves on.
    pub hold_s: f32,
}

/// The dash: a short burst on the ground or in mid-air, the roll clip fitted
/// to its length.
#[derive(Debug, Deserialize)]
pub struct DashConfig {
    pub speed_h_s: f32,
    pub duration_s: f32,
    /// The stretch of the dash nothing can hurt the player through.
    pub invulnerable_from_s: f32,
    pub invulnerable_to_s: f32,
    /// How long after one dash ends the next may begin.
    pub cooldown_s: f32,
    /// Dashes allowed in mid-air before landing.
    pub air_dashes: u8,
}

/// The techniques the Hub's merchant sells.
#[derive(Debug, Deserialize)]
pub struct TechniquesConfig {
    pub grab: GrabConfig,
    pub pounce: PounceConfig,
    pub dash_strike: DashStrikeConfig,
}

/// Grab: the nearest enemy in sight is hauled in front of the player.
#[derive(Debug, Deserialize)]
pub struct GrabConfig {
    pub range_h: f32,
    /// How long after the key the hook leaves the hand.
    pub throw_s: f32,
    /// How long the hook takes to fly out to its enemy (or the end of its
    /// reach), and to be reeled back empty.
    pub fly_s: f32,
    pub haul_s: f32,
    pub damage: f32,
    pub stun_s: f32,
    pub cooldown_s: f32,
    /// How soon a grab thrown at no one can be thrown again.
    pub whiff_cooldown_s: f32,
}

/// Pounce: the player leaps onto the nearest enemy in sight.
#[derive(Debug, Deserialize)]
pub struct PounceConfig {
    pub range_h: f32,
    pub leap_s: f32,
    pub cooldown_s: f32,
    /// How far a leap at no one carries the player, and how soon it can be
    /// used again.
    pub whiff_h: f32,
    pub whiff_cooldown_s: f32,
    pub blow: BlowStep,
}

/// Dash Strike: the dash hits every enemy it passes through.
#[derive(Debug, Deserialize)]
pub struct DashStrikeConfig {
    pub damage: f32,
}

/// How the kinds of dust are seen and timed (`combat/infusions.rs`); the
/// numbers of each level are in `infusions` of `config/bonuses.yaml`.
#[derive(Debug, Deserialize)]
pub struct DustKindsLook {
    /// How tall a kind's hit is drawn on the body it lands on.
    pub hit_h: f32,
    /// Grains a second an infused dash trails.
    pub trail_per_s: f32,
    pub fast: FastLook,
    pub heavy: HeavyLook,
    pub eating: EatingLook,
}

#[derive(Debug, Deserialize)]
pub struct FastLook {
    /// How long a body a jump reaches flinches.
    pub flinch_s: f32,
    /// How thick the streak of a jump is drawn.
    pub streak_h: f32,
    /// The other colour its grains are drawn in, beside the kind's own.
    pub shade: HexColor,
}

#[derive(Debug, Deserialize)]
pub struct HeavyLook {
    /// How wide the stars over a staggered body are drawn.
    pub stars_h: f32,
    /// The dark most of its grains are drawn in, beside the kind's own.
    pub shade: HexColor,
}

#[derive(Debug, Deserialize)]
pub struct EatingLook {
    /// How often erosion deals its damage and feeds the dust.
    pub tick_s: f32,
    /// The tint an eroding body wears.
    pub tint: HexColor,
    /// The dark of the bites its grains leave.
    pub shade: HexColor,
    /// How many grains a second are set crawling on an eroding body, a crumb
    /// of it falling for each.
    pub grains_per_s: f32,
}

/// The hero's dust (`combat/dust.rs`): what fighting fills it with, what a
/// wound knocks out of it, and what spends it.
#[derive(Debug, Deserialize)]
pub struct DustConfig {
    /// How much dust one unit holds, and how many units the hero holds.
    pub unit: f32,
    pub units: DustUnits,
    pub gain: DustGainConfig,
    /// The share of what is held a wound knocks out.
    pub lost_share: f32,
    pub wisps: WispConfig,
    pub release: ReleaseConfig,
    pub costs: TechniqueCosts,
    pub shed: DustShedConfig,
    pub charge: DustChargeConfig,
    pub sound: DustSoundConfig,
    /// The violets the dust's flecks are drawn in, picked among, and the
    /// bright one that shows the more the more is going on.
    pub colors: Vec<HexColor>,
    pub bright: HexColor,
}

/// The units of dust the hero holds: `start` before any is bought at the
/// merchant, and `most` there can ever be.
#[derive(Debug, Deserialize)]
pub struct DustUnits {
    pub start: u8,
    pub most: u8,
}

/// How the dust is heard.
#[derive(Debug, Deserialize)]
pub struct DustSoundConfig {
    /// The least time between two `dust_gained` sounds, so a flurry of
    /// blows is not drowned in them.
    pub gained_every_s: f32,
}

/// What fighting pays into the dust.
#[derive(Debug, Deserialize)]
pub struct DustGainConfig {
    pub kill: f32,
    /// A dash through an attack that would have landed, once a dash.
    pub dodge: f32,
}

/// The dust a wound knocks out, hanging where the hero was hurt.
#[derive(Debug, Deserialize)]
pub struct WispConfig {
    /// The most wisps one wound scatters; what was lost is shared among them.
    pub most: u8,
    pub life_s: f32,
    /// How long one is thrown before it can be taken back.
    pub grace_s: f32,
    /// How near the hero's middle a wisp must come to be taken back.
    pub reach_h: f32,
    /// How fast they are thrown out, before they slow to a hang.
    pub scatter_h_s: f32,
    /// How wide its swarm mills, and how many flecks it shows a second.
    pub size_h: f32,
    pub flecks_per_s: f32,
}

/// Release: every whole unit held let go at once around the hero.
#[derive(Debug, Deserialize)]
pub struct ReleaseConfig {
    /// How far it reaches, and what it deals, by the units let go: one, two,
    /// three (one entry for each of `units.most`).
    pub radius_h: Vec<f32>,
    pub damage: Vec<f32>,
    pub flinch_s: f32,
}

/// What each technique spends, on top of its cooldown.
#[derive(Debug, Deserialize)]
pub struct TechniqueCosts {
    pub grab: f32,
    pub pounce: f32,
}

/// The dust gathering on the hero as a Heavy charges.
#[derive(Debug, Deserialize)]
pub struct DustChargeConfig {
    /// How long Attack is held before any does: a tap gathers none.
    pub after_s: f32,
    /// Flecks a second once charged, fewer before.
    pub flecks_per_s: f32,
    pub reach_h: f32,
    pub gather_s: f32,
}

/// The dust the hero sheds, the more the more they hold.
#[derive(Debug, Deserialize)]
pub struct DustShedConfig {
    /// Flecks a second off a hero holding all they can (more brimming),
    /// fewer the less they hold.
    pub flecks_per_s: f32,
    /// How fast a fleck is blown off the body, and how long it lasts, the
    /// shortest and the longest.
    pub drift_h_s: f32,
    pub life_s: [f32; 2],
    /// How far the flecks are blown, a share of `drift_h_s`, holding hardly
    /// any dust and holding all they can.
    pub reach: [f32; 2],
    /// The faint light a brimming hero wears.
    pub glow_radius_h: f32,
    pub glow_brightness: f32,
}

/// Clinging to a platform's side and pushing off it.
#[derive(Debug, Deserialize)]
pub struct WallConfig {
    /// How fast the player slides down a wall they are pressed against.
    pub slide_speed_h_s: f32,
    /// Upward part of the push off a wall.
    pub jump_impulse_h_s: f32,
    /// Sideways part, away from the wall.
    pub jump_push_h_s: f32,
    /// Seconds after a wall jump during which movement input is ignored, so
    /// the player actually leaves the wall instead of sticking to it.
    pub control_lock_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct SizeH {
    pub width: f32,
    pub height: f32,
}

/// The screen a run ends on (`run_end.rs`): its numbers count up one after
/// the other, `count_s` each after `count_gap_s` of stillness, beside the
/// hero standing `hero_scale` times their size in a room.
#[derive(Debug, Deserialize)]
pub struct RunEndConfig {
    pub count_gap_s: f32,
    pub count_s: f32,
    pub hero_scale: f32,
}

/// The Hub's merchant and what they sell (`shop.rs`), for shards alone.
#[derive(Debug, Deserialize)]
pub struct ShopConfig {
    /// The wares in the order the merchant's list shows them, under the
    /// heading of each category.
    pub categories: Vec<ShopCategoryConfig>,
}

/// A heading of the merchant's list and the wares under it.
#[derive(Debug, Deserialize)]
pub struct ShopCategoryConfig {
    pub name: String,
    pub wares: Vec<WareConfig>,
}

/// Something the merchant sells, a level at a time, each level for its own
/// price until `prices` runs out. A technique (or its upgrade) is named by
/// its bonus's id, a weapon by its own, and either has one price; anything
/// else is read by its `id`:
/// `dust_unit` (units of dust), `max_health` (health), `reroll` (rerolls),
/// `afterlife` (afterlives) or `critical_hits` (critical hits at all),
/// and needs a `name` and a `description`. Each level pays `per_level` of it
/// to every run that follows. Its icon is `ui/shop/<id>.png`.
#[derive(Debug, Deserialize)]
pub struct WareConfig {
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    pub prices: Vec<u32>,
    #[serde(default = "one")]
    pub per_level: f32,
}

fn one() -> f32 {
    1.0
}

impl WareConfig {
    /// The ids of what is no technique and no weapon, which the game reads by name.
    pub const SUPPLIES: [&'static str; 5] = [
        "dust_unit",
        "max_health",
        "reroll",
        "afterlife",
        "critical_hits",
    ];

    /// The path of its icon under `src/assets/`.
    pub fn icon(&self) -> String {
        format!("ui/shop/{}.png", self.id)
    }
}

impl ShopConfig {
    /// Every ware, in the order the list shows them.
    pub fn wares(&self) -> impl Iterator<Item = &WareConfig> {
        self.categories
            .iter()
            .flat_map(|category| category.wares.iter())
    }

    /// The ware `id`, if the merchant sells it.
    pub fn ware(&self, id: &str) -> Option<&WareConfig> {
        self.wares().find(|ware| ware.id == id)
    }
}

/// An afterlife bought at the merchant (`combat/mod.rs`): a blow that would
/// take the last of the health instead brings the hero back with
/// `restore` of their maximum health, nothing able to hurt them for
/// `invulnerable_s`.
#[derive(Debug, Deserialize)]
pub struct AfterlifeConfig {
    pub restore: f32,
    pub invulnerable_s: f32,
}

/// The shard a boss drops as it goes down, and how its pickup text lifts from
/// the hero's head (`boss_drops.rs`).
#[derive(Debug, Deserialize)]
pub struct BossDropsConfig {
    /// How tall it is drawn, and how near the hero must come to pick it up.
    pub size_h: f32,
    pub reach_h: f32,
    /// How fast it is tossed sideways, drawn between the two, and upward.
    pub toss_h_s: TossConfig,
    pub toss_up_h_s: f32,
    pub shard: BossDropConfig,
    pub text_px: f32,
    pub text_rise_h: f32,
    pub text_s: f32,
}

/// The range a speed is drawn from.
#[derive(Debug, Deserialize)]
pub struct TossConfig {
    pub min: f32,
    pub max: f32,
}

/// What is said as the shard is picked up, and the colour it is said and
/// glows in.
#[derive(Debug, Deserialize)]
pub struct BossDropConfig {
    pub text: String,
    pub color: HexColor,
}

/// The room flow's timings and tuning; the YAML says what each value does.
#[derive(Debug, Deserialize)]
pub struct RoomFlowConfig {
    pub bonus_reroll_animation_s: f32,
    /// How long the bonus screen holds after a choice, for the box that was
    /// pressed to flare.
    pub bonus_chosen_hold_s: f32,
    /// How long the screen takes to go black as the run is left.
    pub run_end_fade_s: f32,
    pub room_intro: RoomIntroConfig,
    pub waves: WavesConfig,
    pub untouched: UntouchedConfig,
    pub hub: HubConfig,
    pub training: TrainingConfig,
    pub boss_drops: BossDropsConfig,
    pub drift: DriftConfig,
    pub gangway: GangwayConfig,
    pub chapter_crossing: ChapterCrossingConfig,
    pub bonus_pickup: BonusPickupConfig,
    pub interact: InteractConfig,
    /// How many rooms a run plays in each chapter: its boss room last, after
    /// the others drawn from the pool as the run starts.
    pub chapter_rooms_played: u16,
    /// How many of a chapter's opening places are drawn against the shape
    /// the chapter asks for rather than flat (`session.rs`, `RoomRamp`).
    pub ramped_places: u8,
    /// How many rooms of the bag one of those places weighs, keeping the one
    /// whose enemy count sits nearest what it asks for. 1 draws flat.
    pub ramp_candidates: u8,
    pub enemy_rolls: EnemyRollsConfig,
    /// What every blow, shot and patch an enemy lands is worth.
    pub enemy_damage: ChapterGrowthConfig,
    /// What an enemy's health is worth.
    pub enemy_health: ChapterGrowthConfig,
    pub stronger_enemies: StrongerEnemiesConfig,
}

/// How a number of the enemies' grows over a run: `first_chapter` times what
/// its type writes in chapter 1, and `per_chapter` times more in each chapter
/// after that.
#[derive(Debug, Deserialize)]
pub struct ChapterGrowthConfig {
    pub first_chapter: f32,
    pub per_chapter: f32,
}

impl ChapterGrowthConfig {
    /// What the number is multiplied by in `chapter_id`.
    pub(crate) fn multiplier(&self, chapter_id: u8) -> f32 {
        self.first_chapter
            * self
                .per_chapter
                .powi(i32::from(chapter_id.saturating_sub(1)))
    }
}

/// How many times its written health and damage a slot's stronger type has.
#[derive(Debug, Deserialize)]
pub struct StrongerEnemiesConfig {
    pub health: f32,
    pub damage: f32,
}

/// The two rolls a regular enemy makes as it comes into a room, apart from
/// each other: whether it is its slot's stronger type, and how many layers
/// of armor it walks in with.
#[derive(Debug, Deserialize)]
pub struct EnemyRollsConfig {
    /// The chance it is its slot's stronger type.
    pub stronger: f32,
    /// The chance it walks in with one layer of armor, then with two, and so
    /// on; none otherwise.
    pub armor: Vec<f32>,
}

impl EnemyRollsConfig {
    /// The layers of armor a draw `roll` of 0 to 1 gives: the most layers
    /// whose chance, with the chances of every count above it, it falls under.
    pub(crate) fn armor_for(&self, roll: f32) -> u8 {
        let mut above = 0.0;
        for (layers, chance) in self.armor.iter().enumerate().rev() {
            above += chance;
            if roll < above {
                return u8::try_from(layers + 1).unwrap_or(u8::MAX);
            }
        }
        0
    }
}

#[cfg(test)]
mod enemy_rolls_tests {
    #[test]
    fn armor_is_rolled_from_the_most_layers_down() {
        let rolls = super::EnemyRollsConfig {
            stronger: 0.02,
            armor: vec![0.05, 0.01, 0.002],
        };
        // Three layers under 0.2%, two under 1.2%, one under 6.2%.
        let layers =
            [0.0, 0.001, 0.005, 0.0119, 0.03, 0.0619, 0.07, 0.99].map(|roll| rolls.armor_for(roll));
        assert_eq!(layers, [3, 3, 2, 2, 1, 1, 0, 0]);
    }

    #[test]
    fn enemies_grow_by_chapter_from_the_first() {
        let growth = super::ChapterGrowthConfig {
            first_chapter: 0.5,
            per_chapter: 2.0,
        };
        assert_eq!(
            [1, 2, 4].map(|chapter| growth.multiplier(chapter)),
            [0.5, 1.0, 4.0]
        );
    }
}

/// The targets a room may place to try blows on (`training.rs`).
#[derive(Debug, Deserialize)]
pub struct TrainingConfig {
    pub hull: HangedHullTuning,
}

/// How the Hanged Hull swings on its chain. A blow sends it along the way
/// it went (sideways for most, down for the slam) at `push_h_s`, more
/// for each point of damage it dealt, times `heavy_multiplier` for a heavy
/// blow and `critical_multiplier` for a critical hit; the Grab's hook pulls
/// it toward the hero at `grab_pull_h_s` instead. It loses `drag` of its
/// speed a second, falls as the hero does, and comes off a floor with
/// `bounce` of its speed. A blow from the side turns it about its chain,
/// `spin_turns_per_push` turns a second for each H a second of push, losing
/// `spin_drag` of that a second. A jolt as fast as `rattle_h_s` (the chain
/// snapping taut, a floor met) jars its plates.
#[derive(Debug, Deserialize)]
pub struct HangedHullTuning {
    pub push_h_s: f32,
    pub push_per_damage_h_s: f32,
    pub heavy_multiplier: f32,
    pub critical_multiplier: f32,
    pub grab_pull_h_s: f32,
    pub drag: f32,
    pub bounce: f32,
    pub spin_turns_per_push: f32,
    pub spin_drag: f32,
    pub rattle_h_s: f32,
}

/// The Hub (room 0, where runs after the first begin).
#[derive(Debug, Deserialize)]
pub struct HubConfig {
    pub echoes: HubEchoesConfig,
    pub rift: RiftConfig,
    pub weapon_switch: WeaponSwitchConfig,
}

/// The glow of the rift the runs start through.
#[derive(Debug, Deserialize)]
pub struct RiftConfig {
    pub color: HexColor,
    pub radius_h: f32,
}

/// The dust drawn into the hero as they turn to another weapon: `flecks` of
/// it from as far as `reach_h`, over `gather_s`.
#[derive(Debug, Deserialize)]
pub struct WeaponSwitchConfig {
    pub flecks: u16,
    pub reach_h: f32,
    pub gather_s: f32,
}

/// The faint copies of the hero the Hub keeps, one per run that died.
#[derive(Debug, Deserialize)]
pub struct HubEchoesConfig {
    pub opacity: f32,
    pub breathe_s: f32,
    /// The shortest and longest an echo stands before it moves.
    pub linger_s: [f32; 2],
}

/// What the shaders in `src/game/shaders/`, the skyline behind the menus
/// (`src/game/skyline.rs`) are
/// tuned with.
#[derive(Debug, Deserialize)]
pub struct EffectsConfig {
    pub city_lights: CityLightsConfig,
    pub glow: GlowConfig,
    pub skyline: SkylineConfig,
    pub bonus_pick: BonusPickConfig,
    pub hazard: HazardLookConfig,
    pub bolt: BoltLookConfig,
    pub telegraph: TelegraphConfig,
    pub tells: TellsConfig,
}

/// How a bonus shows it is at work (`src/game/tells/`); the YAML says what
/// each value does.
#[derive(Debug, Deserialize)]
pub struct TellsConfig {
    pub dealt_px: f32,
    pub taken_px: f32,
    pub healed_px: f32,
    pub dust_px: f32,
    pub afterimage_s: f32,
    pub afterimage_every_s: f32,
    pub afterimage_alpha: f32,
    pub boosted_number_growth: f32,
    pub boosted_number_max: f32,
    pub boosted_color: HexColor,
    pub healed_color: HexColor,
    /// A critical hit's number: how tall it is written in pixels, and how
    /// many times that it lands from. Its colour is whatever dealt it.
    pub critical_px: f32,
    pub critical_slam: f32,
    /// How far a number may stand to either side of its spot, in H.
    pub number_scatter_h: f32,
    /// What the tells of speed and of a heavier blow are tinted.
    pub speed_color: HexColor,
    pub power_color: HexColor,
}

/// How an enemy's plain shot is drawn: a fireball, its frame `height` times
/// as tall as what hurts.
#[derive(Debug, Deserialize)]
pub struct BoltLookConfig {
    /// How many times the shot's height the fireball's frame is drawn.
    pub height: f32,
    /// How tall the flash at the muzzle and the burst where it lands are.
    pub flash_size_h: f32,
}

/// The warning every enemy wears while it winds up: its sprite warms toward
/// `color`, `brightness` times as bright by the moment it strikes.
#[derive(Debug, Deserialize)]
pub struct TelegraphConfig {
    pub color: HexColor,
    pub brightness: f32,
}

/// How fire is drawn (`shaders/fire.wgsl`): the colour of its warning embers
/// and of a flame's edge, the colour of a flame's core, and how many art
/// pixels it is drawn with to the H.
#[derive(Debug, Deserialize)]
pub struct HazardLookConfig {
    pub warning_color: HexColor,
    pub burn_color: HexColor,
    pub pixels_per_h: f32,
}

/// How the box of a chosen bonus flares while the bonus screen holds.
#[derive(Debug, Deserialize)]
pub struct BonusPickConfig {
    /// How far the ring spreads out from the chosen box's edge, in pixels.
    pub ring_px: f32,
    /// How much the chosen box swells at the height of its flare.
    pub pulse_scale: f32,
}

/// The breathing lit windows and stars of the background layers.
#[derive(Debug, Deserialize)]
pub struct CityLightsConfig {
    /// How far above the pixels around it a pixel's brightness must stand to
    /// count as a light, and the margin over which that judgement fades in.
    pub light_threshold: f32,
    pub light_softness: f32,
    /// How bright the pixels around a light may be for it to still count as
    /// one: a lit window sits on a dark facade, a dithered sky does not.
    pub surround_ceiling: f32,
    /// The widest a light's brightness swings, and how long one breath takes.
    pub swing: f32,
    pub period_s: f32,
}

/// The city the screens standing over no room are drawn over, and that a
/// crossing into a new chapter streaks across.
#[derive(Debug, Deserialize)]
pub struct SkylineConfig {
    /// The chapter whose backdrop it draws, in that chapter's mood: its
    /// profiles mixed as its look mixes them, without the layers it hides.
    pub chapter: u8,
    /// How fast it pans by, in H per second: each layer slides that times its
    /// own parallax.
    pub drift_h_s: f32,
    /// How opaque the dark veil drawn over it is.
    pub dim: f32,
}

/// The pool of light behind anything the player should walk towards.
#[derive(Debug, Deserialize)]
pub struct GlowConfig {
    /// How bright the core is, how far that swings, and how long one pulse takes.
    pub strength: f32,
    pub pulse: f32,
    pub pulse_period_s: f32,
    pub bonus_color: HexColor,
}

/// The bonus item lying on the room's `bonus` spot once it is cleared.
#[derive(Debug, Deserialize)]
pub struct BonusPickupConfig {
    /// Path under `src/assets/`.
    pub sheet: String,
    pub frame_size_px: ImageSizeConfig,
    pub frames: usize,
    pub fps: f32,
    /// Its taking (path under `src/assets/`, frames the size of the idle
    /// loop's), spread over `moments.bonus_opening`: the frames before
    /// `shatter_frame` over its `duration_s`, the rest over its `settle_s`.
    pub open_sheet: String,
    pub open_frames: usize,
    pub shatter_frame: usize,
    pub height_h: f32,
    /// How close the player must stand for Interact to take the item.
    pub reach_h: f32,
}

/// What Interact acts on, and the key badge standing over it.
#[derive(Debug, Deserialize)]
pub struct InteractConfig {
    /// The prompt naming the key, and what it does, at the bottom of the
    /// screen while something is in reach: its key badge's size, and how far
    /// it stands above the screen's bottom edge, in pixels.
    pub prompt_key_px: f32,
    pub prompt_margin_px: f32,
}

/// The smoke crossing the city into a new chapter (`crossing.rs`); the YAML
/// says what each value does.
#[derive(Debug, Deserialize)]
pub struct ChapterCrossingConfig {
    pub travel_s: f32,
    pub open_s: f32,
    pub close_s: f32,
    pub pull_back_from: f32,
    pub arc_h: f32,
    pub title_px: f32,
    pub title_fade_s: f32,
}

/// The gate out of a room and the gangway past it (`passage.rs`); the YAML
/// says what each value does.
#[derive(Debug, Deserialize)]
pub struct GangwayConfig {
    pub gate_s: f32,
    pub length_h: f32,
    pub rise_ahead_h: f32,
    pub rise_h: f32,
    pub rise_s: f32,
    pub camera_per_s: f32,
    pub camera_lead_h: f32,
}

/// The hero carried from one room to the next as smoke (`drift.rs`); the
/// YAML says what each value does.
#[derive(Debug, Deserialize)]
pub struct DriftConfig {
    pub wait_s: f32,
    pub dissolve_s: f32,
    pub hug_h: f32,
    pub dark_s: f32,
    pub reveal_s: f32,
    pub arc_h: f32,
    pub motes_per_s: f32,
    pub trail_s: f32,
    pub head_glow_h: f32,
    pub colors: Vec<HexColor>,
}

/// Room entrance timeline: the player forms on their spawn, holds idle while the enemies
/// materialize one after another, then the fight starts.
#[derive(Debug, Deserialize)]
pub struct RoomIntroConfig {
    pub player_form_s: f32,
    pub player_idle_hold_s: f32,
    pub enemy_appear_s: f32,
    pub enemy_appear_spread_s: f32,
    pub fight_start_delay_s: f32,
    pub fall_in_h: f32,
    pub fall_in_speed_h_s: f32,
    pub fall_in_veil_s: f32,
}

impl RoomIntroConfig {
    /// Seconds into the intro at which the first enemy starts to appear.
    pub(crate) fn enemies_start_s(&self) -> f32 {
        self.player_form_s + self.player_idle_hold_s
    }

    pub(crate) fn duration_s(&self) -> f32 {
        self.enemies_start_s()
            + self.enemy_appear_spread_s
            + self.enemy_appear_s
            + self.fight_start_delay_s
    }
}

/// What clearing a room without losing any health earns.
#[derive(Debug, Deserialize)]
pub struct UntouchedConfig {
    /// How many times heavier every rarity above common weighs in the draw
    /// of that room's bonuses.
    pub rarer_weight_multiplier: u32,
}

/// How a room's later waves of enemies arrive.
#[derive(Debug, Deserialize)]
pub struct WavesConfig {
    /// The breath between the last enemy of a wave going down and the next
    /// wave arriving.
    pub delay_s: f32,
    /// How long an arriving enemy takes to rise out of the floor, held where
    /// it stands.
    pub arrive_s: f32,
    /// How far apart the enemies of a later wave arrive: each comes in at a
    /// time drawn between these after the one before it.
    pub arrive_gap_min_s: f32,
    pub arrive_gap_max_s: f32,
}

/// The rings at the screen's edge that point at the enemies of the wave out
/// of view, each showing the head of the one it stands for. Sizes are in UI
/// pixels of the 16:9 viewport.
#[derive(Debug, Deserialize)]
pub struct EnemyMarkersConfig {
    /// Whether a player with no saved settings sees them.
    pub on_by_default: bool,
    /// How wide a marker is drawn, the ring art filling it. The art is 27
    /// pixels square, so a multiple of that keeps its pixels square.
    pub diameter_px: f32,
    /// How far a marker's ring stands in from the edge of the screen.
    pub edge_margin_px: f32,
    /// The arrowhead on the ring's rim, which turns toward the enemy.
    pub pointer_px: f32,
    /// The disc behind the head, filling the ring.
    pub fill_color: HexColor,
    /// What the ring and its arrowhead are tinted, before the chapter's
    /// colorway redraws them in its own colors.
    pub rim_color: HexColor,
    /// What they are tinted instead while the enemy still wears armor.
    pub armored_rim_color: HexColor,
    /// What a ring flashes to each time its enemy winds an attack up, how
    /// long the flash lasts, and how far the marker swells over it.
    pub telegraph_color: HexColor,
    pub telegraph_flash_s: f32,
    pub telegraph_swell: f32,
    /// A marker shrinks and fades the further past the edge of the view its
    /// enemy stands, reaching `far_scale` and `far_alpha` at `far_h` beyond
    /// it.
    pub far_h: f32,
    pub far_scale: f32,
    pub far_alpha: f32,
    /// How long a marker takes to pop up as it appears, and to shrink to
    /// `fade_scale` and fade away once its enemy is back in view or down.
    pub appear_s: f32,
    pub fade_s: f32,
    pub fade_scale: f32,
    /// How fast a marker slides to its spot and turns to its enemy, as the
    /// share of the way left it covers each second.
    pub follow_per_s: f32,
    /// How far the spot its enemy asks for may wander before the marker
    /// follows: an enemy pacing, bobbing or hopping, or the camera trailing
    /// the hero, moves it only once it has left this slack behind.
    pub hold_px: f32,
    /// How far one pass turns two markers whose rings lie on top of each
    /// other apart, in degrees.
    pub spread_deg: f32,
}

#[derive(Debug, Deserialize)]
pub struct WindowConfig {
    pub start_mode: WindowStartMode,
    /// How much of the screen's width and height a `fitted` window may take.
    pub screen_share: ScreenShare,
    pub resizable_windowed: bool,
    /// The most pixels tall the room is drawn in: a taller view draws it this
    /// tall and stretches it to fit (`interface::update_letterbox`), the
    /// interface still drawn at the window's own size.
    pub max_render_height_px: std::num::NonZeroU32,
    pub ui_scale: UiScaleConfig,
    pub music_volume_percent: u8,
    pub sfx_volume_percent: u8,
}

/// How large the interface stands against the window (`ui_style::fit_the_interface`).
#[derive(Debug, Deserialize)]
pub struct UiScaleConfig {
    /// The logical height of the view the interface is laid out for.
    pub reference_height_px: f32,
    /// How large it stands overall, at any height: 1 is as it is laid out.
    pub size: f32,
    /// How strongly it follows the view's height below the reference and
    /// above it: 1 in proportion, 0 not at all.
    pub shrink_exponent: f32,
    pub grow_exponent: f32,
    pub min: f32,
    pub max: f32,
}

impl UiScaleConfig {
    /// The scale for a view `height_px` logical pixels tall.
    pub fn for_height(&self, height_px: f32) -> f32 {
        let ratio = (height_px / self.reference_height_px.max(1.0)).max(f32::EPSILON);
        let exponent = if ratio < 1.0 {
            self.shrink_exponent
        } else {
            self.grow_exponent
        };
        (self.size * ratio.powf(exponent)).clamp(self.min, self.max)
    }
}

/// A share of the screen, above 0 and no more than all of it.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(try_from = "f32")]
pub struct ScreenShare(pub f32);

impl TryFrom<f32> for ScreenShare {
    type Error = String;

    fn try_from(share: f32) -> Result<Self, Self::Error> {
        if share > 0.0 && share <= 1.0 {
            Ok(Self(share))
        } else {
            Err(format!(
                "a screen share must be above 0 and at most 1, not {share}"
            ))
        }
    }
}

/// How the game window opens.
#[derive(Debug, Clone, Copy, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum WindowStartMode {
    /// A regular 16:9 window, as large as fits `screen_share` of the screen,
    /// in its middle.
    Fitted,
    /// A regular window filling the screen, keeping the menu bar or taskbar.
    Maximized,
    /// Covers the whole screen without a window frame.
    BorderlessFullscreen,
    /// A regular window at the platform's default size.
    Windowed,
}

/// The font files of the game, under the asset root: `default` writes every
/// text that names no `FontRole`, the others the texts that do.
#[derive(Debug, Deserialize)]
pub struct FontsConfig {
    pub default: String,
    pub regular: String,
    pub italic: String,
    pub bold_italic: String,
    pub display: String,
}

impl FontsConfig {
    /// Every file named, the default first.
    pub(crate) fn files(&self) -> [&String; 5] {
        [
            &self.default,
            &self.regular,
            &self.italic,
            &self.bold_italic,
            &self.display,
        ]
    }
}

#[cfg(test)]
mod ui_scale_tests {
    use super::UiScaleConfig;

    #[test]
    fn the_interface_follows_the_window_less_than_in_proportion_and_within_bounds() {
        let scale = UiScaleConfig {
            reference_height_px: 720.0,
            size: 1.0,
            shrink_exponent: 1.0,
            grow_exponent: 0.6,
            min: 0.45,
            max: 1.8,
        };
        assert!((scale.for_height(720.0) - 1.0).abs() < 1e-6);
        let half = scale.for_height(360.0);
        assert!(
            (half - 0.5).abs() < 1e-6,
            "a smaller view, in proportion: {half}"
        );
        let larger = scale.for_height(1080.0);
        assert!(
            larger > 1.0 && larger < 1.5,
            "a taller view grows it less: {larger}"
        );
        assert_eq!(scale.for_height(100.0), 0.45, "never below its minimum");
        assert_eq!(scale.for_height(10_000.0), 1.8, "nor above its maximum");
        let smaller = UiScaleConfig { size: 0.7, ..scale };
        assert!(
            (smaller.for_height(720.0) - 0.7).abs() < 1e-6,
            "smaller overall"
        );
    }
}
