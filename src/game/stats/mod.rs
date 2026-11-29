//! The player's statistics, kept from one game to the next in `stats.yaml`
//! (`storage.rs`), and shown on the main menu's Stats screen and the screen a
//! run ends on (`view.rs`).
//!
//! The game says what happens as it happens, with a [`Tally`] message: a
//! blow landed or missed, a kill, a wound, a parry, the bonuses offered and
//! the one chosen. [`keep_the_stats`] adds them up room by room, and each
//! cleared room is added to the run and to the lifetime totals and saved.
//! Room 0 is not counted, nor is a run the editor's playtest or a debug flag
//! changed (`Playtest`), nor the test room.

use super::*;
use crate::game::session::Playtest;

mod record;
mod report;
mod storage;
mod view;

pub(crate) use record::Stats;
pub(crate) use record::{Best, Outcome};
use record::{Fight, Pick, RoomRecord, RunRecord};
pub use report::StatsReport;
pub(crate) use view::{GOLD, StatsPage, StatsTab, StatsTable};

/// Something that happened that the stats count, written where it happens.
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
    Blow {
        landed: bool,
        combo: bool,
    },
    /// An enemy of this type went down.
    Kill(String),
    /// Health the player lost, and to what.
    Taken {
        damage: f32,
        cause: Cause,
    },
    /// A raised guard turned a hit aside.
    Parried,
    /// The bonuses the bonus screen put on offer, drawn or drawn again.
    Offered(Vec<String>),
    Picked(BonusPick),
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

/// The stats as saved, and the run being added up.
#[derive(Resource, Default)]
pub(crate) struct PlayerStats {
    pub(crate) saved: Stats,
    /// The run being played, while it is counted. Its record is the last of
    /// `saved.runs`.
    tracking: Option<Tracker>,
    /// The run that last ended, and the records it set: what the screen it
    /// ends on sums up. `None` for a run that was not counted.
    pub(crate) ended: Option<(RunRecord, Vec<Best>)>,
}

/// What the run being played has added up since it was last saved.
#[derive(Default)]
struct Tracker {
    room_id: u16,
    /// The room's fighting, added to the run once it is cleared or the run
    /// ends in it.
    fight: Fight,
    /// Seconds played since the run was last saved.
    time_s: f32,
    /// Blows landed since the player was last hurt.
    streak: u32,
    /// The last thing that hurt the player, which is what killed them.
    last_cause: Option<String>,
    /// The bonuses the run holds. A run restarted from the pause menu ends
    /// once the session has already been reset for the next, so it keeps
    /// its own copy.
    build: Vec<Pick>,
    dashing: bool,
    /// The room was cleared a frame ago: what the blow that cleared it set
    /// off has been counted, so it can be added to the run.
    clear_seen: bool,
    committed: bool,
}

impl PlayerStats {
    /// Adds what the room being played has added up to the run and to the
    /// lifetime totals.
    fn commit(&mut self, cleared: Option<bool>) {
        let Some(tracker) = self.tracking.as_mut() else {
            return;
        };
        let fight = tracker.fight.clone();
        tracker.fight = Fight::default();
        let time_s = tracker.time_s;
        tracker.time_s = 0.0;
        let room_id = tracker.room_id;
        let saved = &mut self.saved;
        saved.lifetime.fight.add(&fight);
        saved.lifetime.time_s += time_s;
        let totals = saved.rooms.entry(room_id).or_default();
        totals.kills += fight.kill_count();
        totals.dealt += fight.dealt_total();
        totals.taken += fight.taken_total();
        if let Some(untouched) = cleared {
            totals.cleared += 1;
            totals.untouched += u32::from(untouched);
            saved.lifetime.rooms_cleared += 1;
            saved.lifetime.untouched_rooms += u32::from(untouched);
        }
        let Some(run) = saved.runs.last_mut() else {
            return;
        };
        run.time_s += time_s;
        if let Some(untouched) = cleared {
            run.rooms.push(RoomRecord {
                room: room_id,
                kills: fight.kill_count(),
                dealt: fight.dealt_total(),
                taken: fight.taken_total(),
                untouched,
                picked: None,
            });
        }
        run.fight.add(&fight);
    }

    /// Starts counting a run, ending the one before it if it was still on.
    fn begin(&mut self, session: &RunSession, start_room: StartRoom) {
        self.end(Outcome::GaveUp);
        self.ended = None;
        if session.playtest != Playtest::default() || session.in_the_test_room() {
            return;
        }
        self.saved.lifetime.runs += 1;
        self.saved.runs.push(RunRecord {
            started: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |since| since.as_secs()),
            difficulty: session.difficulty,
            from_room: start_room.0,
            ..default()
        });
        self.saved.trim();
        self.tracking = Some(Tracker {
            room_id: session.room_id,
            ..default()
        });
    }

    /// Ends the run being counted, as `outcome` says it ended.
    fn end(&mut self, outcome: Outcome) {
        let Some(room_id) = self.tracking.as_ref().map(|tracker| tracker.room_id) else {
            return;
        };
        if room_id != 0 {
            self.commit(None);
        }
        let Some(tracker) = self.tracking.take() else {
            return;
        };
        let killed_by = tracker.last_cause.filter(|_| outcome == Outcome::Died);
        let saved = &mut self.saved;
        match outcome {
            Outcome::Died => {
                saved.lifetime.deaths += 1;
                if room_id != 0 {
                    saved.rooms.entry(room_id).or_default().deaths += 1;
                }
                if let Some(cause) = &killed_by {
                    *saved.lifetime.killed_by.entry(cause.clone()).or_default() += 1;
                }
            }
            Outcome::Won => saved.lifetime.wins += 1,
            _ => {}
        }
        let Some(run) = saved.runs.last_mut() else {
            return;
        };
        run.outcome = outcome;
        if outcome == Outcome::Died {
            run.killed_by = killed_by;
            run.died_in = Some(room_id);
        }
        run.build = tracker.build;
        for pick in &run.build {
            let bonus = saved.bonuses.entry(pick.id.clone()).or_default();
            bonus.runs += 1;
            bonus.wins += u32::from(outcome == Outcome::Won);
        }
        let run = run.clone();
        let bests = saved.bests.beat_with(&run);
        self.ended = Some((run, bests));
    }

    /// Forgets every stat. A run being played is no longer counted.
    pub(crate) fn erase(&mut self, preferences: &PreferencesDir) {
        self.saved = Stats::default();
        self.tracking = None;
        self.ended = None;
        self.saved.save(preferences);
    }
}

pub(super) fn load_the_stats(preferences: Res<PreferencesDir>, mut stats: ResMut<PlayerStats>) {
    stats.saved = Stats::load(&preferences);
}

/// A run opens: from the difficulty screen, or restarted from the pause menu.
pub(super) fn begin_a_run(
    session: Res<RunSession>,
    start_room: Res<StartRoom>,
    preferences: Res<PreferencesDir>,
    mut stats: ResMut<PlayerStats>,
) {
    stats.begin(&session, *start_room);
    stats.saved.save(&preferences);
}

pub(super) fn end_in_death(
    preferences: Res<PreferencesDir>,
    players: Query<&PlayerBody>,
    mut stats: ResMut<PlayerStats>,
) {
    // No death scene plays for a fall: the room's edge took the player.
    let fell = players.iter().all(|player| player.dying_s.is_none());
    if fell && let Some(tracker) = stats.tracking.as_mut() {
        tracker.last_cause = Some(String::from("fall"));
    }
    stats.end(Outcome::Died);
    stats.saved.save(&preferences);
}

pub(super) fn end_in_victory(preferences: Res<PreferencesDir>, mut stats: ResMut<PlayerStats>) {
    stats.end(Outcome::Won);
    stats.saved.save(&preferences);
}

/// The run was left: for the main menu, or for the editor.
pub(super) fn end_given_up(preferences: Res<PreferencesDir>, mut stats: ResMut<PlayerStats>) {
    if stats.tracking.is_some() {
        stats.end(Outcome::GaveUp);
        stats.saved.save(&preferences);
    }
}

/// Adds up what the game said happened, clocks the run, and adds each room
/// to the run once it is cleared.
pub(super) fn keep_the_stats(
    (screen, session, time): (Res<State<GameScreen>>, Res<RunSession>, Res<Time<Real>>),
    preferences: Res<PreferencesDir>,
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
    if tracker.build.len() != session.owned_bonuses.len() {
        tracker.build = session
            .owned_bonuses
            .iter()
            .map(|pick| Pick {
                id: pick.id.clone(),
                rarity: pick.rarity,
            })
            .collect();
    }
    // Room 0 is the way into the run, not a room of it.
    if session.room_id == 0 {
        tallies.clear();
        return;
    }
    // The run's time runs on the screens it is played on: not the pauses,
    // the bonus screen or the build window, and not the prologue, which is
    // read.
    if matches!(
        screen.get(),
        GameScreen::RoomIntro
            | GameScreen::Playing
            | GameScreen::RoomClear
            | GameScreen::BossIntro
            | GameScreen::Transitioning
            | GameScreen::RoomLoading
            | GameScreen::Panning
            | GameScreen::TransitioningOut
    ) {
        tracker.time_s += time.delta_secs();
    }
    let dashing = players.iter().any(|player| player.dash_s.is_some());
    if dashing && !tracker.dashing {
        tracker.fight.dashes += 1;
    }
    tracker.dashing = dashing;
    let mut picked = None;
    let mut offered = Vec::new();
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
            Tally::Kill(kind) => *fight.kills.entry(kind.clone()).or_default() += 1,
            Tally::Taken { damage, cause } => {
                *fight.taken.entry(cause.0.clone()).or_default() += damage;
                tracker.streak = 0;
                tracker.last_cause = Some(cause.0.clone());
            }
            Tally::Parried => fight.parries += 1,
            Tally::Offered(ids) => offered.extend(ids.iter().cloned()),
            Tally::Picked(pick) => picked = Some(pick.clone()),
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
    }
    for id in offered {
        stats.saved.bonuses.entry(id).or_default().offered += 1;
    }
    if let Some(pick) = picked {
        stats
            .saved
            .bonuses
            .entry(pick.id.clone())
            .or_default()
            .picked += 1;
        if let Some(room) = stats
            .saved
            .runs
            .last_mut()
            .and_then(|run| run.rooms.last_mut())
            .filter(|room| room.room == session.room_id)
        {
            room.picked = Some(Pick {
                id: pick.id,
                rarity: pick.rarity,
            });
        }
        stats.saved.save(&preferences);
    }
    if clear {
        stats.commit(Some(session.flawless));
        stats.saved.save(&preferences);
    }
}
