//! `stats.yaml`, kept beside `settings.yaml` in the player's preferences
//! folder (`PreferencesDir`). Nothing leaves the machine.
//!
//! It is written whole each time, to a temporary file then renamed over the
//! old one, so a crash never leaves half a file. A file that cannot be read,
//! or was written in another version, is set aside as `stats.bak.yaml` rather
//! than overwritten, and the stats start over.

use bevy::log::warn;
use std::fs;

use super::record::{Stats, VERSION};
use crate::game::settings::PreferencesDir;

const FILE: &str = "stats.yaml";
const SET_ASIDE: &str = "stats.bak.yaml";

impl Stats {
    /// The stats saved in `preferences`, or none yet. A run the game closed
    /// in the middle of is settled as quit.
    pub(crate) fn load(preferences: &PreferencesDir) -> Self {
        let Some(path) = preferences.file(FILE) else {
            return Self::default();
        };
        let Ok(serialized) = fs::read_to_string(&path) else {
            return Self::default();
        };
        match yaml_serde::from_str::<Self>(&serialized) {
            Ok(mut stats) if stats.version == VERSION => {
                stats.settle_unfinished_runs();
                stats
            }
            _ => {
                if let Some(aside) = preferences.file(SET_ASIDE)
                    && let Err(error) = fs::rename(&path, &aside)
                {
                    warn!(
                        "the stats could not be set aside as {}: {error}",
                        aside.display()
                    );
                }
                Self::default()
            }
        }
    }

    pub(crate) fn save(&self, preferences: &PreferencesDir) {
        let (Some(path), Some(temporary)) =
            (preferences.file(FILE), preferences.file("stats.yaml.tmp"))
        else {
            return;
        };
        let Some(folder) = path.parent() else {
            return;
        };
        let Ok(serialized) = yaml_serde::to_string(self) else {
            return;
        };
        if fs::create_dir_all(folder).is_ok()
            && fs::write(&temporary, serialized).is_ok()
            && let Err(error) = fs::rename(temporary, &path)
        {
            warn!(
                "the stats could not be saved to {}: {error}",
                path.display()
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::stats::record::{Outcome, RunRecord};

    #[test]
    fn stats_are_kept_between_games_and_a_bad_file_is_set_aside() {
        let folder = std::env::temp_dir().join(format!(
            "afterward-stats-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        if folder.exists() {
            fs::remove_dir_all(&folder).expect("a folder left by an earlier run is removed");
        }
        let preferences = PreferencesDir(Some(folder.clone()));
        assert_eq!(Stats::load(&preferences), Stats::default(), "none yet");

        let mut stats = Stats::default();
        stats.lifetime.runs = 3;
        stats.runs.push(RunRecord::default());
        stats.save(&preferences);
        let loaded = Stats::load(&preferences);
        assert_eq!(loaded.lifetime.runs, 3);
        assert_eq!(
            loaded.runs.first().map(|run| run.outcome),
            Some(Outcome::Quit),
            "a run left unfinished was quit"
        );

        fs::write(folder.join(FILE), "version: [").expect("written");
        assert_eq!(Stats::load(&preferences), Stats::default());
        assert!(folder.join(SET_ASIDE).exists(), "the bad file is kept");
        assert!(!folder.join(FILE).exists());

        assert_eq!(
            Stats::load(&PreferencesDir(None)),
            Stats::default(),
            "tests keep away from the player's"
        );
        fs::remove_dir_all(&folder).expect("the test's folder is removed");
    }
}
