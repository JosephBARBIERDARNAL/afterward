//! The moments the game stages rather than plays: taking the bonus item, the
//! player's death, and an enemy coming into a room. `moments:` of
//! `config/gameplay.yaml`.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::HexColor;

#[derive(Debug, Deserialize)]
pub struct MomentsConfig {
    pub bonus_opening: BonusOpeningConfig,
    pub death: DeathSceneConfig,
    pub slow_time: SlowTimeConfig,
    pub room_won: RoomWonConfig,
    pub enemy_entrance: EnemyEntranceConfig,
}

/// Slow time: everything but the player crawls for a moment.
#[derive(Debug, Deserialize)]
pub struct SlowTimeConfig {
    /// The share of its speed the game runs at, the player with it.
    pub pace: f32,
    /// The share of the music's and the effects' volume taken away at the
    /// slowest, so the whoosh that marks it stands out.
    pub hush: f32,
    /// How long before time runs on again the whoosh back is started, so it
    /// peaks as it does.
    pub return_sound_lead_s: f32,
    /// How long it takes to slow down, and to come back.
    pub ease_in_s: f32,
    pub ease_out_s: f32,
    /// How much nearer the camera stands.
    pub zoom: f32,
    /// How far the window's borders blur at the slowest, in pixels.
    pub edge_blur_px: f32,
    /// How fast the music plays, and how much it echoes (0 to 1).
    pub music_speed: f32,
    pub echo: f32,
    /// How long after one is over before another can start.
    pub cooldown_s: f32,
    /// How tall the dial snapping open and shattering over the player's
    /// head as it starts (`vfx_time_stop`) is drawn, and how high its middle
    /// stands over the player's.
    pub dial_h: f32,
    pub dial_above_h: f32,
}

/// A room's fight won, told without a word: the last blow holds, time drags
/// while the camera closes on the last body, the body comes apart into motes
/// that stream to where the bonus item will stand (or to the door), and the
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
    /// The gold light the player takes the bonus in (`vfx_level_up`), drawn
    /// this tall on their feet, and moved this far the way they face, to
    /// stand round the hero as drawn rather than the middle of its frame.
    pub level_up_h: f32,
    pub level_up_offset_h: f32,
}

/// The player's death, staged before the run ends.
#[derive(Debug, Deserialize)]
pub struct DeathSceneConfig {
    /// The enemies give up the fight and walk off the body at this share of
    /// their pace, fading out over `enemies_fade_s` from `enemies_fade_from_s`.
    pub enemies_leave_pace: f32,
    pub enemies_fade_from_s: f32,
    pub enemies_fade_s: f32,
    /// The camera closes on the body, `zoom` times nearer, over `zoom_s`.
    pub zoom: f32,
    pub zoom_s: f32,
    /// When the body starts fading where it lies, gone `vanish_s` later,
    /// with `motes` sparks rising off it in `mote_color`.
    pub vanish_at_s: f32,
    pub vanish_s: f32,
    pub motes: u16,
    pub mote_color: HexColor,
    /// How long the screen takes to go black once the body is gone, and how
    /// long the black then takes to lift off the screen the run ends on.
    pub black_s: f32,
    pub lift_s: f32,
}

impl DeathSceneConfig {
    /// When the screen is black and the run ends, from the fatal blow.
    pub fn ends_at_s(&self) -> f32 {
        self.vanish_at_s + self.vanish_s + self.black_s
    }
}

/// How an enemy comes into a room, by chapter: each chapter's enemies arrive
/// in a way that belongs to them. Chapters not listed take `default`.
#[derive(Debug, Deserialize)]
pub struct EnemyEntranceConfig {
    pub by_chapter: BTreeMap<u8, EntranceStyle>,
    pub default: EntranceStyle,
    pub glitch: GlitchEntranceConfig,
    pub summoning: SummoningEntranceConfig,
}

impl EnemyEntranceConfig {
    pub fn style_of(&self, chapter_id: u8) -> EntranceStyle {
        self.by_chapter
            .get(&chapter_id)
            .copied()
            .unwrap_or(self.default)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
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
