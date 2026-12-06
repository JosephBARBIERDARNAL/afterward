//! A room's fight won, told without a word: the blow that downs the last
//! enemy holds the game still, then everything drags for a moment while the
//! camera closes on the last body; as time runs on again the body comes apart
//! into motes that stream to where the bonus item will stand (or into the
//! player, when no bonus is left to offer), which appears as the last of them lands.
//! The room's light settles meanwhile (`lighting`, from `RunSession::
//! room_cleared`). Tuned from `moments.room_won` of `config/gameplay.yaml`.

use super::*;
use crate::{data::RoomWonConfig, game::combat::DeadEnemy};

/// The win under way, on an entity of the room so that leaving it ends it.
/// While one stands, the bonus item is not laid (`bonus_pickup`).
#[derive(Component)]
pub(crate) struct Won {
    /// The last body, held where it fell until it comes apart.
    body: Option<Entity>,
    /// Where it fell (the middle of its hurtbox), and where its motes go, in
    /// world units.
    from: Vec2,
    to: Vec2,
    /// Real seconds since the fight was won, counted while the room is
    /// played: the freeze and the slowing are timed on it.
    real_s: f32,
    /// Seconds on the game's clock since the body came apart, which its
    /// motes travel on.
    since_release_s: Option<f32>,
}

impl Won {
    pub(crate) fn new(body: Option<Entity>, from: Vec2, to: Vec2) -> Self {
        Self {
            body,
            from,
            to,
            real_s: 0.0,
            since_release_s: None,
        }
    }

    /// The last body, which the fight's leftovers are cleared around.
    pub(crate) fn spares(&self, entity: Entity) -> bool {
        self.body == Some(entity)
    }

    /// How deep the drag is, 0 (none) to 1 (at its slowest): nothing through
    /// the freeze, then easing in and back out over `slow_s`.
    fn depth(&self, config: &RoomWonConfig) -> f32 {
        let t = self.real_s - config.freeze_s;
        if t <= 0.0 || t >= config.slow_s {
            return 0.0;
        }
        let rising = t / config.ease_in_s.max(f32::EPSILON);
        let falling = (config.slow_s - t) / config.ease_out_s.max(f32::EPSILON);
        rising.min(falling).clamp(0.0, 1.0)
    }

    /// The share of its speed the game runs at.
    pub(crate) fn pace(&self, config: &RoomWonConfig) -> f32 {
        1.0 - self.depth(config) * (1.0 - config.pace)
    }

    /// The body comes apart as time starts running on again.
    fn release_s(config: &RoomWonConfig) -> f32 {
        config.freeze_s + config.slow_s - config.ease_out_s
    }
}

/// Plays the win out: holds the last body still, closes the camera on it
/// while time drags, then breaks it into motes and lets the moment go once
/// they have landed.
pub(super) fn play_the_win(
    (mut commands, real, time, data): (Commands, Res<Time<Real>>, Res<Time>, Res<GameData>),
    mut moments: Query<(Entity, &mut Won)>,
    mut bodies: Query<&mut DeadEnemy>,
    mut focus: ResMut<CameraFocus>,
) {
    let config = &data.gameplay.moments.room_won;
    for (entity, mut won) in &mut moments {
        won.real_s += real.delta_secs();
        let depth = won.depth(config);
        if depth > 0.0 && !focus.held {
            focus.hold(
                won.from / H_WORLD_UNITS,
                1.0 + (config.zoom - 1.0) * depth,
                config.pull * depth,
            );
        }
        if let Some(since_s) = won.since_release_s.as_mut() {
            *since_s += time.delta_secs();
            if *since_s >= config.mote_spread_s + config.mote_travel_s {
                commands.entity(entity).despawn();
            }
            continue;
        }
        if won.real_s < Won::release_s(config) {
            // Held where it fell, whole, until it comes apart.
            if let Some(mut body) = won.body.and_then(|body| bodies.get_mut(body).ok()) {
                body.timer.reset();
            }
            continue;
        }
        won.since_release_s = Some(0.0);
        if let Some(body) = won.body.filter(|body| bodies.contains(*body)) {
            commands.entity(body).despawn();
        }
        let color = Color::from(config.mote_color);
        lighting::flare(
            &mut commands,
            won.from,
            &data.gameplay.lighting.lights.kill,
            Some(color),
        );
        // Scattered over the body, they set off one after another, turning
        // either way about where they go so the stream braids as it travels.
        let count = config.motes.max(1);
        for index in 0..count {
            let along = index as f32 / count as f32;
            let scatter = Vec2::new(
                ((index as f32 * 0.618_034).fract() - 0.5) * 0.7,
                ((index as f32 * 0.414_214).fract() - 0.5) * 1.0,
            ) * H_WORLD_UNITS;
            let turn = if index % 2 == 0 { 1.0 } else { -1.0 };
            motes::Mote::send(
                &mut commands,
                (won.from + scatter, won.to),
                config.mote_swirl * turn * (0.6 + 0.4 * along),
                true,
                (along * config.mote_spread_s, config.mote_travel_s),
                color,
            );
        }
    }
}

/// Whether a fight was won this frame, which clears what it left behind.
/// Runs the game's clock at the drag of whatever won room is playing out,
/// and at its own speed on every other screen, so no menu is ever slowed.
pub(super) fn pace_the_clock(
    data: Res<GameData>,
    won: Query<&Won>,
    screen: Res<State<GameScreen>>,
    mut clock: ResMut<Time<Virtual>>,
) {
    let pace = if *screen.get() == GameScreen::Playing {
        let room_won = &data.gameplay.moments.room_won;
        won.iter().map(|won| won.pace(room_won)).fold(1.0, f32::min)
    } else {
        1.0
    };
    // Bit for bit: the clock is only set when its pace moved.
    if clock.relative_speed().to_bits() != pace.to_bits() {
        clock.set_relative_speed(pace);
    }
}

pub(super) fn the_fight_is_won(won: Query<(), Added<Won>>) -> bool {
    !won.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_win_holds_then_drags_then_runs_on() {
        let config = RoomWonConfig {
            freeze_s: 0.1,
            shake_h: 0.1,
            pace: 0.2,
            ease_in_s: 0.1,
            slow_s: 0.6,
            ease_out_s: 0.2,
            zoom: 1.3,
            pull: 0.6,
            motes: 10,
            mote_color: "#FFFFFF".parse().expect("a colour"),
            mote_spread_s: 0.2,
            mote_travel_s: 0.5,
            mote_swirl: 1.0,
            calm_lift: 0.2,
            calm_ease_s: 1.0,
        };
        let at = |real_s: f32| Won {
            real_s,
            ..Won::new(None, Vec2::ZERO, Vec2::ZERO)
        };
        assert_eq!(
            at(0.05).pace(&config),
            1.0,
            "the freeze holds the clock itself"
        );
        assert!((at(0.15).depth(&config) - 0.5).abs() < 1e-4, "easing in");
        assert!((at(0.4).pace(&config) - 0.2).abs() < 1e-4, "at its slowest");
        assert!((at(0.6).depth(&config) - 0.5).abs() < 1e-4, "easing out");
        assert_eq!(at(0.75).pace(&config), 1.0, "over");
        assert!((Won::release_s(&config) - 0.5).abs() < 1e-4);
    }
}
