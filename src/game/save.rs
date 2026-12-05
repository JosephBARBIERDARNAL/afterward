//! The saved game: `save.yaml`, kept beside `settings.yaml` in the player's
//! preferences folder (`PreferencesDir`). Nothing leaves the machine.
//!
//! The file holds slots, a game each, so several people can play on one
//! machine; only the first is reachable for now. A slot holds what a run
//! leaves behind: the shards paid by a chapter's boss the first time it goes
//! down, what they bought with at the Hub's merchant, and how the runs ended,
//! which the Hub is laid out from (`hub.rs`). A run in progress is never
//! saved: a run is played in one sitting.
//!
//! It is written whole each time a run ends and each time something is
//! bought, to a temporary file then renamed over the old one, so a crash
//! never leaves half a file. A file that cannot be read, or that was written
//! in another version, is set aside as `save.bak.yaml` rather than
//! overwritten, and the game starts over.

use super::*;
use serde::{Deserialize, Serialize};
use std::fs;

const FILE: &str = "save.yaml";
const SET_ASIDE: &str = "save.bak.yaml";
/// The format the file is written in. One written in another is set aside.
const VERSION: u32 = 1;

/// The save file: every game played on this machine.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct SaveFile {
    version: u32,
    /// A game each. Only the first is reachable for now.
    slots: Vec<Slot>,
}

impl Default for SaveFile {
    fn default() -> Self {
        Self {
            version: VERSION,
            slots: vec![Slot::EMPTY],
        }
    }
}

/// One game, kept from one run to the next.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Slot {
    /// Shards in hand, to spend at the Hub's merchant (`cells` in a game
    /// saved before they were named so).
    #[serde(alias = "cells")]
    pub(crate) shards: u32,
    /// The chapters whose boss has gone down, counted from 1. Each pays a
    /// shard the first time, and how many there are is how far the game has
    /// been played, which the merchant's upgrades wait on.
    pub(crate) chapters_cleared: BTreeSet<u16>,
    /// What was bought from the merchant: the ids of its bonuses.
    pub(crate) bought: BTreeSet<String>,
    /// Runs that ended in death: the Hub stands an echo of the hero for each.
    pub(crate) deaths: u32,
    /// How the last run that died ended, which a Hub terminal tells.
    pub(crate) last_death: Option<Death>,
}

impl Slot {
    const EMPTY: Self = Self {
        shards: 0,
        chapters_cleared: BTreeSet::new(),
        bought: BTreeSet::new(),
        deaths: 0,
        last_death: None,
    };
}

impl Default for Slot {
    fn default() -> Self {
        Self::EMPTY
    }
}

/// What a game that holds no slot yet reads as.
static EMPTY_SLOT: Slot = Slot::EMPTY;

/// How the last run that died ended.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Death {
    pub(crate) room: u16,
    /// What took the last of the health: an enemy's type (`blade_unit`), a
    /// device (`device:laser`), or `fall`.
    pub(crate) killer: String,
}

/// The save file as it stands, and which of its slots is being played.
#[derive(Resource, Default)]
pub(crate) struct PlayerSave {
    file: SaveFile,
    /// The slot being played: 0 while only the first is reachable.
    slot: usize,
}

impl PlayerSave {
    /// The slot being played, empty while the file holds none.
    pub(crate) fn slot(&self) -> &Slot {
        self.file.slots.get(self.slot).unwrap_or(&EMPTY_SLOT)
    }

    /// The slot being played, made if the file holds none yet.
    pub(crate) fn slot_mut(&mut self) -> &mut Slot {
        if self.file.slots.len() <= self.slot {
            self.file.slots.resize_with(self.slot + 1, Slot::default);
        }
        self.file
            .slots
            .get_mut(self.slot)
            .expect("the slot was just made")
    }

    /// The file of `preferences`, or a fresh game.
    fn read(preferences: &PreferencesDir) -> SaveFile {
        let Some(path) = preferences.file(FILE) else {
            return SaveFile::default();
        };
        let Ok(serialized) = fs::read_to_string(&path) else {
            return SaveFile::default();
        };
        match yaml_serde::from_str::<SaveFile>(&serialized) {
            Ok(file) if file.version == VERSION => file,
            _ => {
                if let Some(aside) = preferences.file(SET_ASIDE) {
                    let moved = fs::rename(&path, &aside);
                    warn!(
                        "the saved game in {} could not be read: it was set aside as {} ({}), \
                         and this game starts over",
                        path.display(),
                        aside.display(),
                        match moved {
                            Ok(()) => String::from("moved"),
                            Err(error) => error.to_string(),
                        }
                    );
                }
                SaveFile::default()
            }
        }
    }

    /// Writes the file whole, through a temporary file so a crash never
    /// leaves half of one.
    pub(crate) fn write(&self, preferences: &PreferencesDir) {
        let (Some(path), Some(temporary)) =
            (preferences.file(FILE), preferences.file("save.yaml.tmp"))
        else {
            return;
        };
        let Some(folder) = path.parent() else {
            return;
        };
        let Ok(serialized) = yaml_serde::to_string(&self.file) else {
            return;
        };
        if fs::create_dir_all(folder).is_ok()
            && fs::write(&temporary, serialized).is_ok()
            && let Err(error) = fs::rename(temporary, &path)
        {
            warn!("the game could not be saved to {}: {error}", path.display());
        }
    }
}

pub(super) fn load_the_save(preferences: Res<PreferencesDir>, mut save: ResMut<PlayerSave>) {
    save.file = PlayerSave::read(&preferences);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_is_kept_between_sittings_and_a_bad_file_is_set_aside() {
        let folder = std::env::temp_dir().join(format!(
            "afterward-save-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        if folder.exists() {
            fs::remove_dir_all(&folder).expect("a folder left by an earlier run is removed");
        }
        let preferences = PreferencesDir(Some(folder.clone()));
        assert_eq!(
            PlayerSave::read(&preferences),
            SaveFile::default(),
            "none yet"
        );

        let mut save = PlayerSave::default();
        let slot = save.slot_mut();
        slot.shards = 2;
        slot.chapters_cleared.insert(1);
        slot.bought.insert(String::from("grab"));
        slot.deaths = 3;
        slot.last_death = Some(Death {
            room: 7,
            killer: String::from("blade_unit"),
        });
        save.write(&preferences);

        let loaded = PlayerSave {
            file: PlayerSave::read(&preferences),
            slot: 0,
        };
        assert_eq!(loaded.slot().shards, 2);
        assert!(loaded.slot().bought.contains("grab"));
        assert_eq!(loaded.slot().deaths, 3);
        assert_eq!(
            loaded.slot().last_death.as_ref().map(|death| death.room),
            Some(7)
        );

        // A game saved before the shards were named so counted them as cells.
        let older = fs::read_to_string(folder.join(FILE))
            .expect("written")
            .replace("shards:", "cells:");
        fs::write(folder.join(FILE), older).expect("written");
        assert_eq!(
            PlayerSave::read(&preferences)
                .slots
                .first()
                .map(|slot| slot.shards),
            Some(2)
        );

        fs::write(folder.join(FILE), "version: [").expect("written");
        assert_eq!(
            PlayerSave::read(&preferences),
            SaveFile::default(),
            "a file that cannot be read starts the game over"
        );
        assert!(folder.join(SET_ASIDE).exists(), "the bad file is kept");
        assert!(!folder.join(FILE).exists());

        assert_eq!(
            PlayerSave::read(&PreferencesDir(None)),
            SaveFile::default(),
            "tests keep away from the player's"
        );
        fs::remove_dir_all(&folder).expect("the test's folder is removed");
    }
}
