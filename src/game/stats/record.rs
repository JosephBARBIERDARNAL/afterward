//! What `stats.yaml` holds: the lifetime totals, never trimmed, and the last
//! runs in full. Every number a fight adds up is a [`Fight`], the same for a
//! room, a run and a lifetime, so they are added together one way.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{data::BonusRarity, game::session::Difficulty};

/// The format `stats.yaml` is written in. A file of another version is set
/// aside rather than read (`storage.rs`).
pub(crate) const VERSION: u32 = 1;

/// How many runs are kept in full. The totals keep counting past them.
pub(crate) const RUNS_KEPT: usize = 100;

/// What a stretch of fighting adds up to.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Fight {
    /// Enemies killed, by type.
    pub(crate) kills: BTreeMap<String, u32>,
    /// Health taken off enemies, by what took it (`BlowSource::stat_key`).
    pub(crate) dealt: BTreeMap<String, f32>,
    /// Health the player lost, by what took it (a [`Cause`]).
    pub(crate) taken: BTreeMap<String, f32>,
    /// The player's own blows that reached someone.
    pub(crate) hits: u32,
    /// The hits of the combo that reached nobody.
    pub(crate) misses: u32,
    /// Hits of the combo thrown, landed or not: what accuracy is out of.
    pub(crate) swings: u32,
    pub(crate) criticals: u32,
    pub(crate) dashes: u32,
    pub(crate) parries: u32,
    /// The most blows landed in a row without being hurt.
    pub(crate) best_streak: u32,
}

impl Fight {
    pub(crate) fn add(&mut self, other: &Self) {
        for (kind, count) in &other.kills {
            *self.kills.entry(kind.clone()).or_default() += count;
        }
        for (source, damage) in &other.dealt {
            *self.dealt.entry(source.clone()).or_default() += damage;
        }
        for (cause, damage) in &other.taken {
            *self.taken.entry(cause.clone()).or_default() += damage;
        }
        self.hits += other.hits;
        self.misses += other.misses;
        self.swings += other.swings;
        self.criticals += other.criticals;
        self.dashes += other.dashes;
        self.parries += other.parries;
        self.best_streak = self.best_streak.max(other.best_streak);
    }

    pub(crate) fn kill_count(&self) -> u32 {
        self.kills.values().sum()
    }

    pub(crate) fn dealt_total(&self) -> f32 {
        self.dealt.values().sum()
    }

    pub(crate) fn taken_total(&self) -> f32 {
        self.taken.values().sum()
    }
}

/// How a run ended.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Outcome {
    /// Still being played. One found so on startup was left by a game that
    /// closed mid-run, and is read as [`Outcome::Quit`].
    #[default]
    Unfinished,
    Died,
    Won,
    /// Restarted or left from the pause menu.
    GaveUp,
    Quit,
}

impl Outcome {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Unfinished => "Playing",
            Self::Died => "Died",
            Self::Won => "Won",
            Self::GaveUp => "Gave up",
            Self::Quit => "Quit",
        }
    }
}

/// A bonus as it was taken.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Pick {
    pub(crate) id: String,
    pub(crate) rarity: BonusRarity,
}

/// One room cleared in a run.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct RoomRecord {
    pub(crate) room: u16,
    pub(crate) kills: u32,
    pub(crate) dealt: f32,
    pub(crate) taken: f32,
    pub(crate) untouched: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) picked: Option<Pick>,
}

/// A run, as the Runs tab lists it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct RunRecord {
    /// When it began, in seconds since 1970 (`Stamp`).
    pub(crate) started: u64,
    pub(crate) difficulty: Difficulty,
    /// The room it was started in: 0 for a whole run, more for one begun
    /// further in (`--room`, the editor), which no record counts.
    pub(crate) from_room: u16,
    pub(crate) outcome: Outcome,
    /// Seconds played: neither the pauses nor the bonus screen count.
    pub(crate) time_s: f32,
    pub(crate) rooms: Vec<RoomRecord>,
    pub(crate) fight: Fight,
    /// What took the last of the player's health, and where.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) killed_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) died_in: Option<u16>,
    pub(crate) build: Vec<Pick>,
}

impl RunRecord {
    /// Whether it began where a run begins, so it may set a record.
    pub(crate) fn whole(&self) -> bool {
        self.from_room <= 1
    }

    pub(crate) fn rooms_cleared(&self) -> u16 {
        self.rooms.len() as u16
    }
}

/// Everything ever played, added up.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Lifetime {
    pub(crate) runs: u32,
    pub(crate) wins: u32,
    pub(crate) deaths: u32,
    /// Seconds played across every run, counted as a run's time is.
    pub(crate) time_s: f32,
    pub(crate) rooms_cleared: u32,
    pub(crate) untouched_rooms: u32,
    pub(crate) fight: Fight,
    /// What ended the runs that ended in death.
    pub(crate) killed_by: BTreeMap<String, u32>,
}

/// One room's totals, whichever run it was played in.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct RoomTotals {
    pub(crate) cleared: u32,
    pub(crate) deaths: u32,
    pub(crate) untouched: u32,
    pub(crate) kills: u32,
    pub(crate) dealt: f32,
    pub(crate) taken: f32,
}

/// One bonus's totals: how often it was offered and chosen, and how the
/// runs that held it ended.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct BonusTotals {
    pub(crate) offered: u32,
    pub(crate) picked: u32,
    pub(crate) runs: u32,
    pub(crate) wins: u32,
}

/// The best a whole run has done.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Bests {
    pub(crate) rooms: u16,
    pub(crate) kills: u32,
    pub(crate) streak: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) fastest_win_s: Option<f32>,
}

/// A record a run has just set.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Best {
    Rooms,
    Kills,
    Streak,
    FastestWin,
}

impl Best {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Rooms => "Most rooms cleared",
            Self::Kills => "Most enemies killed",
            Self::Streak => "Longest hit streak",
            Self::FastestWin => "Fastest win",
        }
    }
}

impl Bests {
    /// Raises every record `run` beats, and says which.
    pub(crate) fn beat_with(&mut self, run: &RunRecord) -> Vec<Best> {
        let mut beaten = Vec::new();
        if !run.whole() {
            return beaten;
        }
        if run.rooms_cleared() > self.rooms {
            self.rooms = run.rooms_cleared();
            beaten.push(Best::Rooms);
        }
        if run.fight.kill_count() > self.kills {
            self.kills = run.fight.kill_count();
            beaten.push(Best::Kills);
        }
        if run.fight.best_streak > self.streak {
            self.streak = run.fight.best_streak;
            beaten.push(Best::Streak);
        }
        if run.outcome == Outcome::Won && self.fastest_win_s.is_none_or(|best| run.time_s < best) {
            self.fastest_win_s = Some(run.time_s);
            beaten.push(Best::FastestWin);
        }
        beaten
    }
}

/// The whole of `stats.yaml`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Stats {
    pub(crate) version: u32,
    pub(crate) lifetime: Lifetime,
    pub(crate) bests: Bests,
    pub(crate) rooms: BTreeMap<u16, RoomTotals>,
    pub(crate) bonuses: BTreeMap<String, BonusTotals>,
    /// The last runs, oldest first. While a run is played it is the last of
    /// them, `Unfinished`.
    pub(crate) runs: Vec<RunRecord>,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            version: VERSION,
            lifetime: Lifetime::default(),
            bests: Bests::default(),
            rooms: BTreeMap::new(),
            bonuses: BTreeMap::new(),
            runs: Vec::new(),
        }
    }
}

impl Stats {
    /// Settles a run a game closed in the middle of: it ended there.
    pub(crate) fn settle_unfinished_runs(&mut self) {
        for run in &mut self.runs {
            if run.outcome == Outcome::Unfinished {
                run.outcome = Outcome::Quit;
            }
        }
    }

    /// Keeps the last [`RUNS_KEPT`] runs.
    pub(crate) fn trim(&mut self) {
        let over = self.runs.len().saturating_sub(RUNS_KEPT);
        self.runs.drain(..over);
    }
}

/// A moment, in seconds since 1970, written as the day it fell on (UTC).
pub(crate) struct Stamp(pub(crate) u64);

impl std::fmt::Display for Stamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Days to a civil date, after Howard Hinnant's `civil_from_days`.
        let days = (self.0 / 86_400) as i64 + 719_468;
        let era = days.div_euclid(146_097);
        let of_era = days.rem_euclid(146_097);
        let year_of_era = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted_month = (5 * of_year + 2) / 153;
        let day = of_year - (153 * shifted_month + 2) / 5 + 1;
        let month = if shifted_month < 10 {
            shifted_month + 3
        } else {
            shifted_month - 9
        };
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        write!(f, "{year:04}-{month:02}-{day:02}")
    }
}

/// A length of time, written as minutes and seconds, or hours and minutes.
pub(crate) struct Duration(pub(crate) f32);

impl std::fmt::Display for Duration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let seconds = u64::try_from(self.0 as i64).unwrap_or(0);
        let (hours, minutes, seconds) = (seconds / 3_600, seconds / 60 % 60, seconds % 60);
        if hours > 0 {
            write!(f, "{hours}h {minutes:02}m")
        } else {
            write!(f, "{minutes}:{seconds:02}")
        }
    }
}

/// An amount of health, written whole.
pub(crate) struct Damage(pub(crate) f32);

impl std::fmt::Display for Damage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0.round() as i64)
    }
}

/// A part of a whole, written as a percentage; `-` when there is no whole.
pub(crate) struct Share(pub(crate) f32, pub(crate) f32);

impl std::fmt::Display for Share {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.1 > 0.0 {
            write!(f, "{}%", (100.0 * self.0 / self.1).round() as i64)
        } else {
            f.write_str("-")
        }
    }
}

/// A key of the stats (`blade_unit`, `dash_strike`, `device:laser`) as the
/// player reads it: `Blade unit`, `Dash strike`, `Laser`.
pub(crate) struct Named<'a>(pub(crate) &'a str);

impl std::fmt::Display for Named<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = self
            .0
            .rsplit(':')
            .next()
            .unwrap_or(self.0)
            .replace('_', " ");
        let mut letters = name.chars();
        match letters.next() {
            Some(first) => write!(f, "{}{}", first.to_uppercase(), letters.as_str()),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::default;

    #[test]
    fn stamps_durations_and_names_read_as_the_player_reads_them() {
        assert_eq!(Stamp(0).to_string(), "1970-01-01");
        assert_eq!(Stamp(1_795_910_400).to_string(), "2026-11-29");
        assert_eq!(Stamp(951_782_400).to_string(), "2000-02-29");
        assert_eq!(Duration(75.4).to_string(), "1:15");
        assert_eq!(Duration(3_725.0).to_string(), "1h 02m");
        assert_eq!(Named("blade_unit").to_string(), "Blade unit");
        assert_eq!(Named("device:fire_trap").to_string(), "Fire trap");
    }

    #[test]
    fn a_record_is_only_set_by_a_whole_run_and_only_when_beaten() {
        let mut bests = Bests::default();
        let mut run = RunRecord {
            from_room: 7,
            rooms: vec![RoomRecord::default(); 3],
            ..default()
        };
        assert!(bests.beat_with(&run).is_empty(), "a run begun further in");
        run.from_room = 0;
        assert_eq!(bests.beat_with(&run), vec![Best::Rooms]);
        assert!(bests.beat_with(&run).is_empty(), "equalling is not beating");
        run.outcome = Outcome::Won;
        run.time_s = 600.0;
        assert_eq!(bests.beat_with(&run), vec![Best::FastestWin]);
        run.time_s = 700.0;
        assert!(bests.beat_with(&run).is_empty(), "a slower win");
    }

    #[test]
    fn the_file_reads_back_what_it_wrote_and_fills_in_what_it_lacks() {
        let mut stats = Stats::default();
        stats
            .lifetime
            .fight
            .kills
            .insert(String::from("blade_unit"), 4);
        stats
            .lifetime
            .fight
            .dealt
            .insert(String::from("combo"), 72.0);
        stats.runs.push(RunRecord {
            rooms: vec![RoomRecord {
                room: 3,
                kills: 4,
                picked: Some(Pick {
                    id: String::from("kindling"),
                    rarity: BonusRarity::Rare,
                }),
                ..default()
            }],
            killed_by: Some(String::from("device:laser")),
            ..default()
        });
        let written = yaml_serde::to_string(&stats).expect("written");
        assert_eq!(
            yaml_serde::from_str::<Stats>(&written).expect("read back"),
            stats
        );
        let sparse = yaml_serde::from_str::<Stats>("version: 1\nlifetime: { runs: 2 }\n")
            .expect("a file missing fields still reads");
        assert_eq!(sparse.lifetime.runs, 2);
    }
}
