//! The stats as plain text, for tuning rooms from a terminal:
//! `cargo run -- --stats` (`just stats`) prints the player's own `stats.yaml`.

use super::record::{Damage, Duration, Share, Stats};
use crate::game::settings::PreferencesDir;

/// The saved stats, written out as a report.
pub struct StatsReport(Stats);

impl StatsReport {
    /// The stats of the player's preferences folder.
    pub fn load() -> Self {
        Self(Stats::load(&PreferencesDir::default()))
    }
}

impl std::fmt::Display for StatsReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self(stats) = self;
        let lifetime = &stats.lifetime;
        writeln!(
            f,
            "{} runs, {} won, {} died, {} played, {} rooms cleared ({} untouched)",
            lifetime.runs,
            lifetime.wins,
            lifetime.deaths,
            Duration(lifetime.time_s),
            lifetime.rooms_cleared,
            lifetime.untouched_rooms,
        )?;
        writeln!(f, "\nRooms: averages per try (cleared or died in)")?;
        writeln!(
            f,
            "{:>5} {:>8} {:>7} {:>6} {:>7} {:>7} {:>10}",
            "room", "cleared", "deaths", "kills", "dealt", "taken", "untouched"
        )?;
        for (room, totals) in &stats.rooms {
            let tries = (totals.cleared + totals.deaths).max(1) as f32;
            writeln!(
                f,
                "{room:>5} {:>8} {:>7} {:>6.1} {:>7} {:>7} {:>10}",
                totals.cleared,
                totals.deaths,
                totals.kills as f32 / tries,
                Damage(totals.dealt / tries).to_string(),
                Damage(totals.taken / tries).to_string(),
                Share(totals.untouched as f32, totals.cleared as f32).to_string(),
            )?;
        }
        writeln!(f, "\nBonuses")?;
        writeln!(
            f,
            "{:<28} {:>8} {:>7} {:>9} {:>5} {:>5}",
            "bonus", "offered", "chosen", "chosen %", "runs", "won"
        )?;
        for (id, totals) in &stats.bonuses {
            writeln!(
                f,
                "{id:<28} {:>8} {:>7} {:>9} {:>5} {:>5}",
                totals.offered,
                totals.picked,
                Share(totals.picked as f32, totals.offered as f32).to_string(),
                totals.runs,
                totals.wins,
            )?;
        }
        writeln!(f, "\nWhat hurt the player")?;
        let mut hurt = lifetime.fight.taken.iter().collect::<Vec<_>>();
        hurt.sort_by(|a, b| b.1.total_cmp(a.1));
        for (cause, damage) in hurt {
            writeln!(
                f,
                "{cause:<28} {:>7} damage, {} deaths",
                Damage(*damage).to_string(),
                lifetime.killed_by.get(cause).copied().unwrap_or(0)
            )?;
        }
        Ok(())
    }
}
