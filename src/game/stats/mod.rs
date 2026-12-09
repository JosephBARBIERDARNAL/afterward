//! What a run adds up to while it is played, and the table the screen it
//! ends on shows (`view.rs`). Nothing here is saved: what outlives a run is
//! kept in the saved game (`save.rs`).
//!
//! The game says what happens as it happens, with a [`Tally`] message: a
//! blow landed or missed, a kill, a wound. [`keep_the_stats`] adds them up
//! room by room and adds each cleared room to the run. Room 0 is not
//! counted, nor is a run the editor's playtest or a debug flag changed
//! (`Playtest`), nor the test room.

use super::*;
use crate::game::{save::Death, session::Playtest};

mod record;
mod view;

use record::Fight;
pub(crate) use record::{Named, RunSummary};
pub(crate) use view::StatsTable;

/// Something that happened that the run's numbers count, written where it
/// happens.
#[derive(Message, Clone, Debug)]
pub(crate) enum Tally {
    /// Health a blow took off an enemy, and what threw it
    /// (`BlowSource::stat_key`).
    Dealt {
        damage: f32,
        source: &'static str,
        critical: bool,
    },
    /// One of the player's own blows, reaching someone or not; `combo` for a
    /// hit of the combo, which accuracy counts.
    Blow { landed: bool, combo: bool },
    /// An enemy of this type went down, and what killing it was worth
    /// (`progression.rs`); the experience is rolled where the blow lands.
    Kill { kind: String, experience: u32 },
    /// Health the player lost, and to what.
    Taken { damage: f32, cause: Cause },
}

impl Tally {
    /// An enemy of `kind` going down in `chapter`, worth what its type is
    /// worth there once the roll is in (`progression.rs`).
    pub(crate) fn kill(
        data: &GameData,
        chapter: u8,
        kind: &EnemyTypeId,
        random: &mut RandomState,
    ) -> Self {
        let xp = data.enemies.types.get(kind).map_or(0, |profile| profile.xp);
        Self::Kill {
            kind: (**kind).to_owned(),
            experience: data
                .gameplay
                .progression
                .kill_experience(xp, chapter, random),
        }
    }
}

/// What hurt the player: an enemy's type (`blade_unit`), a device
/// (`device:laser`), or a fall.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Cause(pub(crate) String);

impl Cause {
    pub(crate) fn enemy(kind: &EnemyTypeId) -> Self {
        Self((**kind).to_owned())
    }

    pub(crate) fn device(name: &str) -> Self {
        Self(format!("device:{name}"))
    }
}

/// The run being added up, and the one that last ended.
#[derive(Resource, Default)]
pub(crate) struct PlayerStats {
    /// The run being played, while it is counted.
    tracking: Option<Tracker>,
    /// The run that last ended: what the screen it ends on sums up. `None`
    /// for a run that was not counted.
    pub(crate) ended: Option<RunSummary>,
}

/// What the run being played has added up.
#[derive(Default)]
struct Tracker {
    room_id: u16,
    /// The room's fighting, added to the run once it is cleared or the run
    /// ends in it.
    fight: Fight,
    /// The run so far.
    run: RunSummary,
    /// Blows landed since the player was last hurt.
    streak: u32,
    /// The last thing that hurt the player, which is what killed them.
    last_cause: Option<String>,
    dashing: bool,
    /// The room was cleared a frame ago: what the blow that cleared it set
    /// off has been counted, so it can be added to the run.
    clear_seen: bool,
    committed: bool,
}

impl PlayerStats {
    /// The run being played, as it has added up so far.
    #[cfg(test)]
    pub(crate) fn run(&self) -> Option<&RunSummary> {
        self.tracking.as_ref().map(|tracker| &tracker.run)
    }

    /// Stands the run being played at `experience` earned, for a scenario
    /// that needs a run worth more than its rooms hold enemies.
    #[cfg(test)]
    pub(crate) fn set_run_experience(&mut self, experience: u64) {
        if let Some(tracker) = self.tracking.as_mut() {
            tracker.run.fight.experience = experience;
            tracker.fight.experience = 0;
        }
    }

    /// Stands `run` as the run that just ended, for the walkthrough, which
    /// shows the screen a run ends on without playing a run out to reach it.
    #[cfg(debug_assertions)]
    pub(crate) fn stage_an_ended_run(&mut self, run: RunSummary) {
        self.tracking = None;
        self.ended = Some(run);
    }

    /// How long the run being played has been played, while it is counted.
    pub(crate) fn run_time_s(&self) -> Option<f32> {
        self.tracking.as_ref().map(|tracker| tracker.run.time_s)
    }

    /// Adds what the room being played has added up to the run.
    fn commit(&mut self, cleared: bool) {
        let Some(tracker) = self.tracking.as_mut() else {
            return;
        };
        let fight = tracker.fight.clone();
        tracker.fight = Fight::default();
        tracker.run.fight.add(&fight);
        tracker.run.rooms_cleared += u16::from(cleared);
    }

    /// Starts counting a run, ending the one before it if it was still on.
    fn begin(&mut self, session: &RunSession) {
        self.end(false);
        self.ended = None;
        if session.playtest != Playtest::default() || session.in_the_test_room() {
            return;
        }
        self.tracking = Some(Tracker {
            room_id: session.room_id,
            ..default()
        });
    }

    /// Ends the run being counted and sums it up. Nothing is summed up for
    /// a run that was not counted.
    fn end(&mut self, died: bool) -> bool {
        let Some(room_id) = self.tracking.as_ref().map(|tracker| tracker.room_id) else {
            return false;
        };
        if room_id != 0 {
            self.commit(false);
        }
        let Some(tracker) = self.tracking.take() else {
            return false;
        };
        let mut run = tracker.run;
        if died {
            run.died_in = Some(room_id);
            run.killed_by = tracker.last_cause;
        }
        self.ended = Some(run);
        true
    }
}

/// A run opens: from the main menu, or restarted from the pause menu.
pub(super) fn begin_a_run(session: Res<RunSession>, mut stats: ResMut<PlayerStats>) {
    stats.begin(&session);
}

pub(super) fn end_in_death(
    preferences: Res<PreferencesDir>,
    players: Query<&PlayerBody>,
    mut stats: ResMut<PlayerStats>,
    mut save: ResMut<PlayerSave>,
) {
    // No death scene plays for a fall: the room's edge took the player.
    let fell = players.iter().all(|player| player.dying_s.is_none());
    if fell && let Some(tracker) = stats.tracking.as_mut() {
        tracker.last_cause = Some(String::from("fall"));
    }
    if !stats.end(true) {
        return;
    }
    let Some(run) = stats.ended.as_ref() else {
        return;
    };
    let death = Death {
        room: run.died_in.unwrap_or_default(),
        killer: run
            .killed_by
            .clone()
            .unwrap_or_else(|| String::from("fall")),
    };
    let slot = save.slot_mut();
    slot.deaths += 1;
    slot.last_death = Some(death);
    save.write(&preferences);
}

pub(super) fn end_in_victory(mut stats: ResMut<PlayerStats>) {
    stats.end(false);
}

/// The run was left: for the main menu, or for the editor.
pub(super) fn end_given_up(mut stats: ResMut<PlayerStats>) {
    stats.end(false);
}

/// Adds up what the game said happened, clocks the run, and adds each room
/// to the run once it is cleared.
pub(super) fn keep_the_stats(
    (screen, session, time): (Res<State<GameScreen>>, Res<RunSession>, Res<Time<Real>>),
    mut tallies: MessageReader<Tally>,
    players: Query<&PlayerBody>,
    mut stats: ResMut<PlayerStats>,
) {
    let Some(tracker) = stats.tracking.as_mut() else {
        tallies.clear();
        return;
    };
    // Nothing is played over a paused run, and a restart confirmed there
    // resets the session before the run is ended (`begin_a_run`): it must
    // not be read as the run's own.
    if matches!(
        screen.get(),
        GameScreen::Paused | GameScreen::ConfirmLeave | GameScreen::Settings | GameScreen::Controls
    ) {
        return;
    }
    if tracker.room_id != session.room_id {
        tracker.room_id = session.room_id;
        tracker.clear_seen = false;
        tracker.committed = false;
    }
    // Room 0, the Hub, is where a run is waited for, not a room of it.
    if session.room_id == 0 {
        tallies.clear();
        return;
    }
    // The run's time runs on the screens it is played on: not the pauses,
    // the bonus screen or the build window.
    if matches!(
        screen.get(),
        GameScreen::RoomIntro
            | GameScreen::Playing
            | GameScreen::Transitioning
            | GameScreen::RoomLoading
            | GameScreen::Crossing
            | GameScreen::TransitioningOut
    ) {
        tracker.run.time_s += time.delta_secs();
    }
    let dashing = players.iter().any(|player| player.dash_s.is_some());
    if dashing && !tracker.dashing {
        tracker.fight.dashes += 1;
    }
    tracker.dashing = dashing;
    for tally in tallies.read() {
        let fight = &mut tracker.fight;
        match tally {
            Tally::Dealt {
                damage,
                source,
                critical,
            } => {
                *fight.dealt.entry((*source).to_owned()).or_default() += damage;
                fight.criticals += u32::from(*critical);
            }
            Tally::Blow { landed, combo } => {
                fight.swings += u32::from(*combo);
                if *landed {
                    fight.hits += 1;
                    tracker.streak += 1;
                    fight.best_streak = fight.best_streak.max(tracker.streak);
                } else if *combo {
                    fight.misses += 1;
                }
            }
            Tally::Kill { kind, experience } => {
                *fight.kills.entry(kind.clone()).or_default() += 1;
                fight.experience += u64::from(*experience);
            }
            Tally::Taken { damage, cause } => {
                *fight.taken.entry(cause.0.clone()).or_default() += damage;
                tracker.streak = 0;
                tracker.last_cause = Some(cause.0.clone());
            }
        }
    }
    // The blow that clears a room is counted the frame after it lands, so
    // the room is added to the run a frame after it is cleared.
    let clear = session.room_cleared && !tracker.committed && {
        let seen = tracker.clear_seen;
        tracker.clear_seen = true;
        seen
    };
    if clear {
        tracker.committed = true;
        stats.commit(true);
    }
}
