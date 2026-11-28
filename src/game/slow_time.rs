//! Slow time: for a moment everything but the player crawls — the enemies,
//! their shots, the traps — while they keep their own speed. A bonus starts
//! it by writing `SlowDown`; the enemies, the shots and the traps read
//! `SlowTime::pace` into their clocks, the camera closes in, the screen is
//! washed blue and the music drags and echoes (`audio/mixing.rs`). Tuned from
//! `moments.slow_time` of `config/gameplay.yaml`.

use super::*;
use crate::data::SlowTimeConfig;

/// A bonus asks for time to slow, for this long.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct SlowDown(pub(crate) f32);

/// How far through a slowing the run is. Its clock is the player's, which
/// never slows.
#[derive(Resource, Default)]
pub(crate) struct SlowTime {
    elapsed_s: f32,
    length_s: f32,
    /// How long until another can start, once this one is over.
    cooldown_s: f32,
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

    /// The share of its speed everything but the player runs at.
    pub(crate) fn pace(&self, config: &SlowTimeConfig) -> f32 {
        1.0 - self.depth(config) * (1.0 - config.pace)
    }
}

/// The blue the screen is washed in while time is slow, under the HUD.
#[derive(Component)]
pub(super) struct SlowTimeTint;

pub(super) fn spawn_slow_time_tint(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            ..default()
        },
        BackgroundColor(Color::NONE),
        GlobalZIndex(-1),
        Pickable::IGNORE,
        SlowTimeTint,
    ));
}

/// Starts a slowing asked for (unless one is still cooling down), runs it on
/// the player's clock, and holds the camera closer while it lasts.
pub(super) fn slow_down_time(
    time: Res<Time>,
    data: Res<GameData>,
    mut slow: ResMut<SlowTime>,
    mut asked: MessageReader<SlowDown>,
    mut focus: ResMut<CameraFocus>,
    mut sounds: ResMut<SoundQueue>,
    players: Query<&Transform, With<PlayerBody>>,
) {
    let config = &data.gameplay.moments.slow_time;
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
            };
            sounds.push(SoundCue::SlowTime);
        }
    }
    let depth = slow.depth(config);
    if depth > 0.0
        && !focus.held
        && let Ok(player) = players.single()
    {
        focus.hold(
            player.translation.truncate() / H_WORLD_UNITS,
            1.0 + (config.zoom - 1.0) * depth,
            0.0,
        );
    }
}

/// Ends a slowing at once: the fight is won, the room left, the run over.
pub(super) fn end_the_slowing(mut slow: ResMut<SlowTime>) {
    *slow = SlowTime::default();
}

/// Washes the screen as deep as the slowing goes.
pub(super) fn tint_the_slowing(
    data: Res<GameData>,
    slow: Res<SlowTime>,
    mut tints: Query<&mut BackgroundColor, With<SlowTimeTint>>,
) {
    let config = &data.gameplay.moments.slow_time;
    let alpha = slow.depth(config) * config.wash_alpha;
    for mut tint in &mut tints {
        tint.0 = Color::from(config.wash_color).with_alpha(alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slowing_eases_in_holds_and_eases_out() {
        let config = SlowTimeConfig {
            pace: 0.3,
            ease_in_s: 0.1,
            ease_out_s: 0.2,
            zoom: 1.15,
            wash_color: "#5C7CFF".parse().expect("a colour"),
            wash_alpha: 0.1,
            music_speed: 0.8,
            echo: 0.7,
            cooldown_s: 1.0,
        };
        let at = |elapsed_s: f32| SlowTime {
            elapsed_s,
            length_s: 1.0,
            cooldown_s: 0.0,
        };
        assert_eq!(SlowTime::default().pace(&config), 1.0, "no slowing");
        assert!((at(0.05).depth(&config) - 0.5).abs() < 1e-4, "easing in");
        assert!((at(0.5).pace(&config) - 0.3).abs() < 1e-4, "at its slowest");
        assert!((at(0.9).depth(&config) - 0.5).abs() < 1e-4, "easing out");
        assert_eq!(at(1.0).pace(&config), 1.0, "over");
    }
}
