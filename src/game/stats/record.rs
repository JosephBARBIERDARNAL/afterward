//! What a run adds up to while it is played. Nothing here is saved: a run's
//! numbers are shown on the screen it ends on and then let go (the saved
//! game keeps only what the Hub is laid out from, in `save.rs`).

use std::collections::BTreeMap;

/// What a stretch of fighting adds up to: a room's, then a run's.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Fight {
    /// Enemies killed, by type.
    pub(crate) kills: BTreeMap<String, u32>,
    /// What those kills were worth (`progression.rs`). A run pays it out
    /// only on the screen it ends on.
    pub(crate) experience: u64,
    /// Health taken off enemies, by what took it (`BlowSource::stat_key`).
    pub(crate) dealt: BTreeMap<String, f32>,
    /// Health the player lost, by what took it (a [`Cause`](super::Cause)).
    pub(crate) taken: BTreeMap<String, f32>,
    /// The player's own blows that reached someone.
    pub(crate) hits: u32,
    /// The hits of the combo that reached nobody.
    pub(crate) misses: u32,
    /// Hits of the combo thrown, landed or not: what accuracy is out of.
    pub(crate) swings: u32,
    pub(crate) criticals: u32,
    pub(crate) dashes: u32,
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
        self.experience += other.experience;
        self.hits += other.hits;
        self.misses += other.misses;
        self.swings += other.swings;
        self.criticals += other.criticals;
        self.dashes += other.dashes;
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

/// A run as the screen it ends on sums it up.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct RunSummary {
    pub(crate) rooms_cleared: u16,
    /// Seconds played: neither the pauses nor the bonus screen count.
    pub(crate) time_s: f32,
    pub(crate) fight: Fight,
    /// What took the last of the player's health, and where.
    pub(crate) killed_by: Option<String>,
    pub(crate) died_in: Option<u16>,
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

/// A key of the run's numbers (`blade_unit`, `dash_strike`, `device:laser`)
/// as the player reads it: `Blade unit`, `Dash strike`, `Laser`.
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

    #[test]
    fn durations_and_names_read_as_the_player_reads_them() {
        assert_eq!(Duration(75.4).to_string(), "1:15");
        assert_eq!(Duration(3_725.0).to_string(), "1h 02m");
        assert_eq!(Named("blade_unit").to_string(), "Blade unit");
        assert_eq!(Named("device:fire_trap").to_string(), "Fire trap");
    }
}
