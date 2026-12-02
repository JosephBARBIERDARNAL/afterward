//! Slow time: for a moment the whole game crawls — the player, the enemies,
//! their shots, the traps. A bonus starts it by writing `SlowDown`; the
//! game's clock (`Time<Virtual>`) runs at `SlowTime::pace`, so everything
//! reading `Time` slows together; the camera closes in, the window's borders
//! blur (`interface::update_menu_modal`), the music drags and echoes and
//! everything heard is hushed (`audio/mixing.rs`), under a whoosh as it
//! starts and the same whoosh backwards as it ends, a clock ticking between
//! the two (`audio::sound_the_ticking`), and a dial snaps open
//! over the player's head, following them, and shatters as it does
//! (`vfx_time_stop`). Tuned from
//! `moments.slow_time` of `config/gameplay.yaml`.

use super::*;
use crate::{data::SlowTimeConfig, game::room_won::Won};

/// A bonus asks for time to slow, for this long.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct SlowDown(pub(crate) f32);

/// How far through a slowing the run is. Its clock is the real one, which
/// never slows, counted only while the run is played.
#[derive(Resource, Default)]
pub(crate) struct SlowTime {
    elapsed_s: f32,
    length_s: f32,
    /// How long until another can start, once this one is over.
    cooldown_s: f32,
    /// The whoosh back has been started: the ticking under it dies away.
    pub(crate) returning: bool,
}

impl SlowTime {
    /// How deep the slowing is, 0 (none) to 1 (at its slowest), easing in
    /// and back out at its ends.
    pub(crate) fn depth(&self, config: &SlowTimeConfig) -> f32 {
        if self.elapsed_s >= self.length_s {
            return 0.0;
        }
        let rising = self.elapsed_s / config.ease_in_s.max(f32::EPSILON);
        let falling = (self.length_s - self.elapsed_s) / config.ease_out_s.max(f32::EPSILON);
        rising.min(falling).clamp(0.0, 1.0)
    }

    /// The share of its speed the game runs at.
    pub(crate) fn pace(&self, config: &SlowTimeConfig) -> f32 {
        1.0 - self.depth(config) * (1.0 - config.pace)
    }
}

/// The dial over the player's head, kept there while it plays.
#[derive(Component)]
pub(crate) struct TimeDial;

/// Starts a slowing asked for (unless one is still cooling down), runs it on
/// the real clock, marks its start and its end with a whoosh, and holds the
/// camera closer while it lasts.
pub(super) fn slow_down_time(
    (time, data): (Res<Time<Real>>, Res<GameData>),
    mut slow: ResMut<SlowTime>,
    mut asked: MessageReader<SlowDown>,
    (mut focus, mut sounds): (ResMut<CameraFocus>, ResMut<SoundQueue>),
    (mut commands, sheets): (Commands, Res<SpriteSheets>),
    players: Query<&Transform, With<PlayerBody>>,
    mut dials: Query<&mut Transform, (With<TimeDial>, Without<PlayerBody>)>,
) {
    let config = &data.gameplay.moments.slow_time;
    let over_the_head = |player: &Transform| {
        (player.translation.truncate() + Vec2::Y * config.dial_above_h * H_WORLD_UNITS).extend(6.5)
    };
    if let Ok(player) = players.single() {
        for mut dial in &mut dials {
            dial.translation = over_the_head(player);
        }
    }
    let running = slow.elapsed_s < slow.length_s;
    if running {
        slow.elapsed_s += time.delta_secs();
        if slow.elapsed_s >= slow.length_s {
            slow.cooldown_s = config.cooldown_s;
        }
    } else {
        slow.cooldown_s = (slow.cooldown_s - time.delta_secs()).max(0.0);
    }
    if let Some(SlowDown(seconds)) = asked
        .read()
        .copied()
        .reduce(|a, b| if b.0 > a.0 { b } else { a })
    {
        if running {
            // A slowing already under way is drawn out, never cut short.
            slow.length_s = slow.length_s.max(slow.elapsed_s + seconds);
        } else if slow.cooldown_s <= 0.0 && seconds > 0.0 {
            *slow = SlowTime {
                elapsed_s: 0.0,
                length_s: seconds,
                cooldown_s: 0.0,
                returning: false,
            };
            sounds.push(SoundCue::SlowTimeIn);
            // A dial snaps open over the player's head, stops, and shatters as
            // time runs on. It is played on the game's clock, which the
            // slowing slows: over the slowing as that clock counts it, the
            // eased ends at half the way between the pace and full speed.
            if let Ok(player) = players.single() {
                let eased_s = (config.ease_in_s + config.ease_out_s).min(seconds);
                let over_s =
                    (seconds - eased_s) * config.pace + eased_s * (1.0 + config.pace) / 2.0;
                if let Some(dial) = combat::play_effect_over(
                    &mut commands,
                    &sheets,
                    "vfx_time_stop",
                    over_the_head(player),
                    config.dial_h,
                    over_s,
                    false,
                ) {
                    commands.entity(dial).insert(TimeDial);
                }
            }
        }
    }
    if slow.elapsed_s < slow.length_s
        && !slow.returning
        && slow.length_s - slow.elapsed_s <= config.return_sound_lead_s
    {
        slow.returning = true;
        sounds.push(SoundCue::SlowTimeOut);
    }
    let depth = slow.depth(config);
    if depth > 0.0
        && !focus.held
        && let Ok(player) = players.single()
    {
        focus.hold(
            player.translation.truncate() / H_WORLD_UNITS,
            1.0 + (config.zoom - 1.0) * depth,
            depth,
        );
    }
}

/// Ends a slowing at once: the fight is won, the room left, the run over.
/// One cut short is still heard coming back.
pub(super) fn end_the_slowing(mut slow: ResMut<SlowTime>, mut sounds: ResMut<SoundQueue>) {
    if slow.elapsed_s < slow.length_s && !slow.returning {
        sounds.push(SoundCue::SlowTimeOut);
    }
    *slow = SlowTime {
        cooldown_s: slow.cooldown_s,
        ..default()
    };
}

/// Runs the game's clock at the slowing's pace while the run is played, and
/// at its own speed on every other screen, so no menu is ever slowed.
/// A won room drags it too, for a moment (`room_won`).
pub(super) fn pace_the_clock(
    data: Res<GameData>,
    slow: Res<SlowTime>,
    won: Query<&Won>,
    screen: Res<State<GameScreen>>,
    mut clock: ResMut<Time<Virtual>>,
) {
    let pace = if *screen.get() == GameScreen::Playing {
        let moments = &data.gameplay.moments;
        won.iter()
            .map(|won| won.pace(&moments.room_won))
            .fold(slow.pace(&moments.slow_time), f32::min)
    } else {
        1.0
    };
    // Bit for bit: the clock is only set when its pace moved.
    if clock.relative_speed().to_bits() != pace.to_bits() {
        clock.set_relative_speed(pace);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slowing_eases_in_holds_and_eases_out() {
        let config = SlowTimeConfig {
            pace: 0.3,
            hush: 0.7,
            return_sound_lead_s: 0.6,
            ease_in_s: 0.1,
            ease_out_s: 0.2,
            zoom: 1.15,
            edge_blur_px: 7.0,
            music_speed: 0.8,
            echo: 0.7,
            cooldown_s: 1.0,
            dial_h: 1.82,
            dial_above_h: 1.2,
        };
        let at = |elapsed_s: f32| SlowTime {
            elapsed_s,
            length_s: 1.0,
            ..default()
        };
        assert_eq!(SlowTime::default().pace(&config), 1.0, "no slowing");
        assert!((at(0.05).depth(&config) - 0.5).abs() < 1e-4, "easing in");
        assert!((at(0.5).pace(&config) - 0.3).abs() < 1e-4, "at its slowest");
        assert!((at(0.9).depth(&config) - 0.5).abs() < 1e-4, "easing out");
        assert_eq!(at(1.0).pace(&config), 1.0, "over");
    }
}
