//! The player body: movement, the weapon's moves, and the techniques' state.

use super::*;
use crate::data::{LedgeClimbKind, MeleeStrike, WeaponDraw};

#[derive(Component)]
pub(crate) struct PlayerBody {
    pub(crate) velocity: Vec2,
    /// How far past the room's left and right sides the hero may go, in H:
    /// nowhere, but through an open gate (`passage.rs`).
    pub(crate) strays_h: [f32; 2],
    pub(crate) facing: f32,
    pub(crate) grounded: bool,
    pub(crate) jumps_used: u8,
    /// Rising from a jump whose button is still held; releasing it cuts the rise.
    pub(crate) jump_held: bool,
    /// What is left of a Jump pressed before it could be obeyed.
    pub(crate) jump_buffer_s: f32,
    /// What is left of an Attack pressed before it could be thrown.
    pub(crate) attack_buffer_s: f32,
    /// The blow being thrown, if any.
    pub(crate) strike: Option<Strike>,
    /// Which hit of the combo the next press of Attack throws.
    pub(crate) combo_step: usize,
    /// Whether `combo_step` counts the mid-air combo's hits.
    pub(crate) combo_in_air: bool,
    /// What is left of the window to ask for the combo's next hit; at zero
    /// the combo drops back to its first hit.
    pub(crate) combo_window_s: f32,
    /// How long Attack has been held since it was pressed, while it is.
    pub(crate) attack_held_s: Option<f32>,
    /// What is left of a Heavy asked for before it could be thrown.
    pub(crate) heavy_buffer_s: f32,
    /// Driving at the floor after Attack with Down held in mid-air.
    pub(crate) slamming: bool,
    /// The slam reached the floor this frame and has yet to break it.
    pub(crate) slam_landed: bool,
    /// A dash came to its end this frame.
    pub(crate) dash_ended: bool,
    /// How far into the dash the player is, while one is under way.
    pub(crate) dash_s: Option<f32>,
    /// The way the dash under way carries the player (-1 for left).
    pub(crate) dash_direction: f32,
    /// What is left of the wait before the next dash.
    pub(crate) dash_cooldown_s: f32,
    /// Dashes taken in mid-air since the player last stood, clung or climbed.
    pub(crate) air_dashes_used: u8,
    /// The enemies the dash under way has passed through, each struck (Dash
    /// Strike) once.
    pub(crate) dashed_through: Vec<Entity>,
    /// The dash under way has passed through an attack and been paid its
    /// dust for it: one dash pays once.
    pub(crate) dodge_paid: bool,
    /// Clinging to a platform's side in mid-air, and which way that wall lies
    /// (-1 for a wall on the player's left).
    pub(crate) wall_cling: Option<f32>,
    /// Climbing over the edge of a platform, while it lasts.
    pub(crate) ledge_climb: Option<LedgeClimb>,
    /// Seconds left of the lock a wall jump puts on movement input, so the
    /// push actually carries the player off the wall.
    pub(crate) wall_control_lock_s: f32,
    /// Seconds since the player died, while the death scene plays
    /// (`death.rs`).
    pub(crate) dying_s: Option<f32>,
    /// Held by a staged moment (taking the bonus item): no control answers.
    pub(crate) held_still: bool,
    pub(crate) invulnerability_timer: f32,
    /// What is left of the last wound's flare and blink
    /// (`player::show_the_wound`).
    pub(crate) wound_s: f32,
    /// Lit up by a blow that exposes: the next wound goes deeper
    /// (`combat::exposure`).
    pub(crate) exposed: Option<crate::game::combat::Exposure>,
    /// The leap of a Pounce under way.
    pub(crate) pounce: Option<PounceLeap>,
    /// A Pounce reached the enemy it leapt at this frame:
    /// `combat::techniques` lands its blow.
    pub(crate) pounce_landed: Option<PounceLeap>,
    /// What is left of each technique's wait before it can be used again.
    pub(crate) grab_cooldown_s: f32,
    pub(crate) pounce_cooldown_s: f32,
    /// One-shot animation playing over the movement clips.
    pub(crate) action: Option<PlayerAction>,
    /// Seconds left on `action`; it only grows when an action (re)starts.
    pub(crate) action_animation_timer: f32,
    /// `action` (re)started since the animation last showed it.
    pub(crate) action_started: bool,
    /// The walk or jog clip and its frame as last shown, so a step is heard
    /// once as the clip comes to a footfall.
    pub(crate) stride_frame: Option<(&'static str, usize)>,
}

impl Default for PlayerBody {
    fn default() -> Self {
        Self {
            velocity: Vec2::ZERO,
            strays_h: [0.0; 2],
            facing: 1.0,
            grounded: true,
            jumps_used: 0,
            jump_held: false,
            jump_buffer_s: 0.0,
            attack_buffer_s: 0.0,
            strike: None,
            combo_step: 0,
            combo_in_air: false,
            combo_window_s: 0.0,
            attack_held_s: None,
            heavy_buffer_s: 0.0,
            slamming: false,
            slam_landed: false,
            dash_ended: false,
            dash_s: None,
            dash_direction: 1.0,
            dash_cooldown_s: 0.0,
            air_dashes_used: 0,
            dashed_through: Vec::new(),
            dodge_paid: false,
            wall_cling: None,
            ledge_climb: None,
            wall_control_lock_s: 0.0,
            dying_s: None,
            held_still: false,
            invulnerability_timer: 0.0,
            wound_s: 0.0,
            exposed: None,
            pounce: None,
            pounce_landed: None,
            grab_cooldown_s: 0.0,
            pounce_cooldown_s: 0.0,
            action: None,
            action_animation_timer: 0.0,
            action_started: false,
            stride_frame: None,
        }
    }
}

impl PlayerBody {
    /// Starts a one-shot animation lasting `duration_s`.
    pub(crate) fn start_action(&mut self, action: PlayerAction, duration_s: f32) {
        self.action = Some(action);
        self.action_animation_timer = duration_s;
        self.action_started = true;
    }
}

/// A blow in the air.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Strike {
    pub(crate) thrown: Thrown,
    /// Seconds until it connects; once past zero it already has.
    pub(crate) contact_in_s: f32,
}

/// Which of the weapon's blows is in the air (`config/weapons.yaml`): a hit
/// of the combo on the ground or in mid-air, or of the Heavy. The slam is not
/// here, because it lands when it reaches the floor rather than at a time of
/// its own (`slamming`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Thrown {
    Attack { air: bool, step: usize },
    Heavy(usize),
}

/// A Pounce's leap: from where the player's feet set off to where they land
/// beside the enemy leapt at, and how many more bodies Pounce+ carries it on to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PounceLeap {
    pub(crate) from: Vec2,
    pub(crate) to: Vec2,
    /// The enemy it leaps at; none for a leap with no one in sight.
    pub(crate) target: Option<Entity>,
    pub(crate) elapsed_s: f32,
    pub(crate) bounces_left: u8,
}

/// A climb over a platform's edge: the body is carried from where it caught
/// the edge, up beside it and then over onto the top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LedgeClimb {
    /// Where the feet were when the edge was caught.
    pub(crate) from: Vec2,
    /// Where the feet stand once on top.
    pub(crate) to: Vec2,
    /// Which climb it is, by how far the top stood above the feet.
    pub(crate) kind: LedgeClimbKind,
    /// How long it takes.
    pub(crate) duration_s: f32,
    pub(crate) elapsed_s: f32,
}

/// A one-shot player animation played over the movement clips.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum PlayerAction {
    /// A blow of the player's, played at `speed` times its clip's rate: a hit
    /// of the weapon's, or a technique's.
    Strike {
        strike: MeleeStrike,
        speed: f32,
    },
    /// Driving at the floor, and the floor breaking, playing `strike`'s
    /// clip.
    Slam {
        strike: MeleeStrike,
    },
    /// The dash, played at `speed` times the roll clip's rate.
    Dash {
        speed: f32,
    },
    /// Taking in a bonus as its bloom bursts: lifted off the floor, the
    /// chest thrown to the sky, in a rising glow.
    Empowered,
    /// Healing: a health drop off the floor, or a bonus paying out on a
    /// cleared room.
    Healing,
    Hit,
    Land,
    /// Pushing off a wall.
    WallJump,
    /// Attack held: the dust held let go at once (`combat/dust.rs`).
    Release,
    /// Turning to a weapon in the Hub: shaped out of the dust, and let fall
    /// back (`hub.rs`).
    DrawWeapon(WeaponDraw),
}
