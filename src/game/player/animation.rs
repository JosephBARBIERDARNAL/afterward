use super::*;
use crate::data::PlayerAnimations;

/// What the animation choice needs to know about the frame's movement.
pub(super) struct AnimationState {
    pub(super) moving: bool,
    /// Horizontal speed (world units/s) from which the jog cycle replaces the walk.
    pub(super) jog_speed: f32,
    /// How long a climb over a ledge takes, which its clip is fitted to.
    pub(super) ledge_climb_s: f32,
}

/// The player's sprite and the sheets its clips come from.
pub(super) struct PlayerSprite<'a> {
    pub(super) sprite: &'a mut Sprite,
    pub(super) animation: &'a mut AnimatedSprite,
    pub(super) sheets: &'a SpriteSheets,
}

impl PlayerSprite<'_> {
    /// Switches to `key`, keeping its progress when it already plays.
    pub(super) fn play(&mut self, key: &str, looping: bool) {
        set_animation(self.sprite, self.animation, self.sheets, key, looping);
    }

    /// Plays `key` from its first frame, even when it already plays.
    fn restart(&mut self, key: &str, looping: bool) {
        self.animation.sheet.clear();
        self.play(key, looping);
    }

    /// Plays the clip `key`, already on, at `speed` times its own pace.
    fn pace(&mut self, key: &str, speed: f32) {
        if let Some(sheet) = self.sheets.0.get(key) {
            self.animation.timer = Timer::from_seconds(
                (1.0 / (sheet.fps * speed)).max(f32::EPSILON),
                TimerMode::Repeating,
            );
        }
    }

    /// Whether `key` plays and has reached its last frame.
    fn finished(&self, key: &str) -> bool {
        self.animation.sheet == key && self.animation.frame + 1 >= self.animation.frames
    }

    /// Picks the clip for the player's current state. One-shot actions (blows
    /// of the melee chain, light and heavy, the slam, the dash, hits,
    /// landings, wall pushes) play over the movement clips until they end;
    /// dying overrides everything.
    pub(super) fn update(
        &mut self,
        player: &mut PlayerBody,
        animations: &PlayerAnimations,
        state: &AnimationState,
    ) {
        let restart = player.action_started;
        player.action_started = false;
        if player.dying_s.is_some() {
            self.play("player_death_dissolve", false);
            return;
        }
        if player.ledge_climb.is_some() {
            if self.animation.sheet != "player_ledge_climb" {
                self.restart("player_ledge_climb", false);
                self.pace(
                    "player_ledge_climb",
                    animations.clips.ledge_climb.duration_s() / state.ledge_climb_s,
                );
            }
            return;
        }
        if let Some(action) = player.action {
            let key = match action {
                PlayerAction::Strike { strike, .. } => strike.clip_key(),
                PlayerAction::Slam => "player_ground_slam",
                PlayerAction::Dash { .. } => "player_dash",
                PlayerAction::Empowered => "player_empowered",
                PlayerAction::Healing => "player_healing",
                PlayerAction::Hit => "player_hit",
                PlayerAction::Land => "player_land",
                PlayerAction::WallJump => "player_wall_jump",
                PlayerAction::Release => "player_release",
            };
            if restart {
                self.restart(key, false);
                // A chain sped up by a bonus plays its blow that much faster,
                // and the dash fits the roll to its own length.
                let speed = match action {
                    PlayerAction::Strike { speed, .. } | PlayerAction::Dash { speed } => speed,
                    _ => 1.0,
                };
                self.pace(key, speed);
            } else {
                self.play(key, false);
            }
            return;
        }
        if player.wall_cling.is_some() {
            self.play("player_wall_slide", true);
            return;
        }
        if player.climbing.is_some() {
            // Hanging still on the ladder holds the frame the climb is on.
            if self.animation.sheet != "player_climb" {
                self.play("player_climb", true);
                self.pace("player_climb", 1.0);
            }
            if player.velocity.y == 0.0 {
                self.animation.timer.reset();
            }
            return;
        }
        if !player.grounded {
            let sheet = self.animation.sheet.as_str();
            let key = if player.velocity.y > 0.0 {
                // Take-off, then the rising loop.
                if sheet == "player_ascend" || self.finished("player_jump") {
                    "player_ascend"
                } else {
                    "player_jump"
                }
            } else if matches!(sheet, "player_jump" | "player_ascend")
                || (sheet == "player_apex" && !self.finished("player_apex"))
            {
                // Over the top of a jump, the dust's trail swings from down to up.
                "player_apex"
            } else {
                "player_descend"
            };
            let looping = matches!(key, "player_ascend" | "player_descend");
            self.play(key, looping);
            return;
        }

        let speed = player.velocity.x.abs();
        if state.moving {
            let key = if speed >= state.jog_speed {
                "player_jog"
            } else {
                "player_walk"
            };
            let sheet = self.animation.sheet.as_str();
            // Setting off from standing still, the dust's trail grows out of
            // the body before the stride takes over from where it left off.
            if matches!(
                sheet,
                "player_idle"
                    | "player_land"
                    | "player_strike_1"
                    | "player_strike_2"
                    | "player_kick"
                    | "player_uppercut"
            ) || (sheet == "player_set_off" && !self.finished("player_set_off"))
            {
                self.play("player_set_off", false);
                return;
            }
            if sheet == "player_set_off" {
                let clips = &animations.clips;
                let stride = if key == "player_jog" {
                    &clips.jog
                } else {
                    &clips.walk
                };
                self.play(key, true);
                self.animation.hold_frame(
                    self.sprite,
                    clips.set_off.frames * stride.frames / clips.jog.frames,
                );
                return;
            }
            self.play(key, true);
            return;
        }

        self.play("player_idle", true);
    }
}
