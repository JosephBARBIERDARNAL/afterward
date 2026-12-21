//! The hero carried from one room into the next as smoke, in place of a door
//! (`room_flow.drift` of `config/gameplay.yaml`). Once the way on is open —
//! the room's bonus taken, or none left to offer — they are let be for
//! `wait_s`, and out of the Hub they leave the moment a run is confirmed at
//! its rift (`hub.rs`); then they come apart where they stand
//! (`GameScreen::Transitioning`) while the dark closes in on them, the smoke
//! drifts over the dark to the next room's spawn (`crossing`), and the hero
//! forms out of it there (`room_intro`), the last of it gathering
//! into the body as the light opens out from them.

use super::*;
use crate::{data::DriftConfig, game::bonus_pickup::BonusPickup};

/// How long the way on has stood open in the room being played, and how many
/// specks have been shed, which gives each its own place and colour without
/// drawing on the run's random numbers.
#[derive(Resource, Default)]
pub(super) struct Drift {
    waited_s: f32,
    shed: u32,
    owed: f32,
}

impl Drift {
    /// The next of a spread of values in 0..1 that never bunch up (the golden
    /// ratio's sequence), counting the speck shed.
    fn spread(&mut self) -> f32 {
        self.shed = self.shed.wrapping_add(1);
        (self.shed as f32 * 0.618_034).fract()
    }

    /// How many specks are owed after `delta_s` at `per_s` a second.
    fn owed(&mut self, delta_s: f32, per_s: f32) -> u32 {
        self.owed += delta_s * per_s;
        let whole = self.owed.floor();
        self.owed -= whole;
        u32::try_from(whole as i64).unwrap_or(0)
    }

    /// A colour of the smoke, in turn.
    fn color(&self, config: &DriftConfig) -> Color {
        let colors = &config.colors;
        colors
            .get(self.shed as usize % colors.len().max(1))
            .map_or(Color::WHITE, |color| Color::from(*color))
    }
}

/// The smoke on its way to the next room: a point of light following a curve
/// from where the hero came apart to where they form, shedding specks.
#[derive(Component)]
pub(super) struct Smoke {
    from: Vec2,
    to: Vec2,
    bow: Vec2,
    travel_s: f32,
    elapsed_s: f32,
}

impl Smoke {
    /// Sends the smoke from `from` to `to` (world units) over `travel_s`,
    /// bowing `arc_h` over the straight line.
    pub(super) fn send(
        commands: &mut Commands,
        (from, to): (Vec2, Vec2),
        (travel_s, arc_h): (f32, f32),
        config: &DriftConfig,
    ) {
        // The curve rises on the way: its middle pulled `arc_h` above the
        // straight line, so the smoke lifts off and comes down onto the spawn.
        let bow = (from + to) / 2.0 + Vec2::Y * arc_h * H_WORLD_UNITS;
        let head = config
            .colors
            .get(1)
            .or(config.colors.first())
            .map_or(Color::WHITE, |color| Color::from(*color));
        commands.spawn((
            Transform::from_translation(from.extend(SMOKE_Z)),
            Visibility::default(),
            Glowing {
                color: head,
                radius_h: config.head_glow_h / 2.0,
                brightness: 1.0,
            },
            Smoke {
                from,
                to,
                bow,
                travel_s: travel_s.max(f32::EPSILON),
                elapsed_s: 0.0,
            },
            Unlit,
            RoomEntity,
        ));
    }

    /// Where the smoke is `t` (0 to 1) of the way along.
    fn at(&self, t: f32) -> Vec2 {
        let a = self.from.lerp(self.bow, t);
        let b = self.bow.lerp(self.to, t);
        a.lerp(b, t)
    }
}

#[derive(SystemParam)]
pub(super) struct SetOffResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    session: Res<'w, RunSession>,
    drift: ResMut<'w, Drift>,
    timer: ResMut<'w, PhaseTimer>,
    next_screen: ResMut<'w, NextState<GameScreen>>,
    sounds: ResMut<'w, SoundQueue>,
}

/// Carries the player on once a room not left on foot (`passage.rs`) is done with: its way on open, the
/// bonus item gone (opened, or never laid), and the player let be for
/// `wait_s` — any longer held by a moment, or falling, and the wait starts
/// over.
pub(super) fn set_off(
    resources: SetOffResources,
    pickups: Query<(), With<BonusPickup>>,
    players: Query<&PlayerBody>,
) {
    let SetOffResources {
        time,
        data,
        session,
        mut drift,
        mut timer,
        mut next_screen,
        mut sounds,
    } = resources;
    let busy = players
        .iter()
        .any(|player| player.held_still || player.dying_s.is_some());
    let on_foot = passage::way_out(&data, &session).is_some();
    if !session.way_open || !pickups.is_empty() || busy || on_foot {
        drift.waited_s = 0.0;
        return;
    }
    let config = &data.gameplay.room_flow.drift;
    drift.waited_s += time.delta_secs();
    if drift.waited_s < config.wait_s {
        return;
    }
    drift.waited_s = 0.0;
    leave_as_smoke(config, &mut timer, &mut sounds, &mut next_screen);
}

/// Has the hero come apart where they stand, on their way to the next room.
pub(super) fn leave_as_smoke(
    config: &DriftConfig,
    timer: &mut PhaseTimer,
    sounds: &mut SoundQueue,
    next_screen: &mut NextState<GameScreen>,
) {
    timer.0 = Timer::from_seconds(config.dissolve_s, TimerMode::Once);
    sounds.push(SoundCue::Drift);
    next_screen.set(GameScreen::Transitioning);
}

/// The hero comes apart where they stand: held there, the `dissolve` clip
/// spread over `dissolve_s`, specks peeling off the body and blown on towards
/// the right, the way the run goes.
pub(super) fn come_apart(
    mut commands: Commands,
    time: Res<Time>,
    data: Res<GameData>,
    sheets: Res<SpriteSheets>,
    mut drift: ResMut<Drift>,
    mut players: Query<(
        &mut PlayerBody,
        &Transform,
        &mut Sprite,
        &mut AnimatedSprite,
    )>,
) {
    let config = &data.gameplay.room_flow.drift;
    let Ok((mut body, transform, mut sprite, mut animation)) = players.single_mut() else {
        return;
    };
    body.velocity = Vec2::ZERO;
    sprite.color = Color::WHITE;
    if animation.sheet != "player_dissolve" {
        set_animation(
            &mut sprite,
            &mut animation,
            &sheets,
            "player_dissolve",
            false,
        );
        animation.timer = Timer::from_seconds(
            (config.dissolve_s / animation.frames.max(1) as f32).max(f32::EPSILON),
            TimerMode::Repeating,
        );
    }
    let middle = transform.translation.truncate();
    for _ in 0..drift.owed(time.delta_secs(), config.motes_per_s) {
        let (across, up, reach) = (drift.spread(), drift.spread(), drift.spread());
        let from = middle + Vec2::new((across - 0.5) * 0.6, (up - 0.5) * 0.9) * H_WORLD_UNITS;
        let to = from + Vec2::new(0.4 + reach * 0.8, 0.3 + up * 0.7) * H_WORLD_UNITS;
        let color = drift.color(config);
        motes::Mote::send(
            &mut commands,
            (from, to),
            0.0,
            false,
            (0.0, config.trail_s),
            color,
        );
    }
}

/// Carries the smoke along its curve, eased at both ends, shedding a trail of
/// specks behind it, and takes it away once it has landed.
pub(super) fn carry_the_smoke(
    mut commands: Commands,
    time: Res<Time>,
    data: Res<GameData>,
    mut drift: ResMut<Drift>,
    mut smokes: Query<(Entity, &mut Smoke, &mut Transform)>,
) {
    let config = &data.gameplay.room_flow.drift;
    for (entity, mut smoke, mut transform) in &mut smokes {
        smoke.elapsed_s += time.delta_secs();
        let t = (smoke.elapsed_s / smoke.travel_s).clamp(0.0, 1.0);
        let eased = t * t * (3.0 - 2.0 * t);
        let head = smoke.at(eased);
        let behind = (smoke.at((eased - 0.05).max(0.0)) - head).normalize_or_zero();
        transform.translation = head.extend(SMOKE_Z);
        for _ in 0..drift.owed(time.delta_secs(), config.motes_per_s) {
            let (side, reach) = (drift.spread(), drift.spread());
            let from = head + behind.perp() * (side - 0.5) * 0.4 * H_WORLD_UNITS;
            let to = from
                + (behind * (0.5 + reach) + behind.perp() * (side - 0.5)) * 0.6 * H_WORLD_UNITS;
            let color = drift.color(config);
            motes::Mote::send(
                &mut commands,
                (from, to),
                0.0,
                false,
                (0.0, config.trail_s),
                color,
            );
        }
        if t >= 1.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// While the hero forms on the spawn, the last of the smoke is drawn into the
/// body from all round it.
pub(super) fn gather_into_the_hero(
    mut commands: Commands,
    time: Res<Time>,
    data: Res<GameData>,
    screen: Res<State<GameScreen>>,
    timer: Res<PhaseTimer>,
    mut drift: ResMut<Drift>,
    (session, players): (Res<RunSession>, Query<&Transform, With<PlayerBody>>),
) {
    let config = &data.gameplay.room_flow.drift;
    let intro = &data.gameplay.room_flow.room_intro;
    let elapsed_s = room_intro::entrance_elapsed_s(*screen.get(), &timer);
    // A hero falling in has not formed out of the smoke.
    if session.falling_in || elapsed_s <= 0.0 || elapsed_s >= intro.player_form_s {
        return;
    }
    let Ok(transform) = players.single() else {
        return;
    };
    let middle = transform.translation.truncate();
    let life_s = intro.player_form_s * 0.6;
    for _ in 0..drift.owed(time.delta_secs(), config.motes_per_s) {
        let (turn, reach) = (drift.spread(), drift.spread());
        let from = middle
            + Vec2::from_angle(turn * std::f32::consts::TAU) * (0.6 + reach * 0.6) * H_WORLD_UNITS;
        let color = drift.color(config);
        motes::Mote::send(
            &mut commands,
            (from, middle),
            1.2,
            true,
            (0.0, life_s),
            color,
        );
    }
}

/// In front of the bodies and of the dark between two rooms
/// (`crossing::Iris`), with its pool of light.
const SMOKE_Z: f32 = 9.8;
