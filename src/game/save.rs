//! The saved game: `save.yaml`, kept beside `settings.yaml` in the player's
//! preferences folder (`PreferencesDir`). Nothing leaves the machine.
//!
//! The file holds up to three slots, a game each, so several people can play
//! on one machine. The main menu's New starts a game in a free slot (or, all
//! three taken, in one the player gives up), and Continue picks a game up
//! again. A slot holds what a run
//! leaves behind: the shards and dust orbs its bosses dropped, what they
//! bought with them at the Hub's merchant, the weapon last picked, and how the
//! runs ended, which the Hub is laid out from (`hub.rs`). A run in progress is never
//! saved: a run is played in one sitting.
//!
//! It is written whole each time a run ends and each time something is
//! bought, to a temporary file then renamed over the old one, so a crash
//! never leaves half a file. A file that cannot be read, or that was written
//! in another version, is set aside as `save.bak.yaml` rather than
//! overwritten, and the game starts over.

use super::*;
use crate::data::WeaponId;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

const FILE: &str = "save.yaml";
const SET_ASIDE: &str = "save.bak.yaml";
/// The format the file is written in. One written in another is set aside.
const VERSION: u32 = 1;
/// How many games the file holds at most.
pub(crate) const SLOTS: usize = 3;

/// The save file: every game played on this machine.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct SaveFile {
    version: u32,
    /// A game each, or none where no game was started in that slot.
    slots: Vec<Option<Slot>>,
}

impl Default for SaveFile {
    fn default() -> Self {
        Self {
            version: VERSION,
            slots: Vec::new(),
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
    /// How many rooms each chapter, counted from 1, has seen cleared over
    /// every run.
    pub(crate) rooms_cleared: BTreeMap<u16, u32>,
    /// What was bought from the merchant: the ids of its bonuses.
    pub(crate) bought: BTreeSet<String>,
    /// The merchant's supplies bought, by id, and how many levels of each.
    pub(crate) supplies: BTreeMap<String, u8>,
    /// The weapons bought from the merchant, on top of those every game has
    /// (`unlocked` of `config/weapons.yaml`).
    pub(crate) weapons: BTreeSet<WeaponId>,
    /// The weapon last picked in the Hub, which every run from there holds;
    /// none picked yet, the first.
    pub(crate) weapon: Option<WeaponId>,
    /// Runs that ended in death: the Hub stands an echo of the hero for each.
    pub(crate) deaths: u32,
    /// How the last run that died ended, which the merchant may speak of.
    pub(crate) last_death: Option<Death>,
    /// No run of this game has led back to the Hub yet: a run skips it and
    /// opens in its first room. Set as New starts a game.
    pub(crate) hub_unmet: bool,
    /// The conversations heard, by id (`config/dialogue.yaml`): each is said
    /// once.
    pub(crate) heard: BTreeSet<String>,
    /// How many of the merchant's empty-handed conversations were said.
    pub(crate) empty_handed_said: u32,
    /// How many runs died in each chapter's boss room, and in its other
    /// rooms, by chapter: which of the merchant's lines on a loss is due.
    pub(crate) boss_losses: BTreeMap<u8, u32>,
    pub(crate) room_losses: BTreeMap<u8, u32>,
    /// When the game was last played, in seconds since the Unix epoch.
    pub(crate) last_played_s: Option<i64>,
    /// How long the game has been played in all, in seconds: everywhere but
    /// on the main menu and the screens standing over it.
    pub(crate) play_time_s: f64,
}

impl Slot {
    const EMPTY: Self = Self {
        shards: 0,
        chapters_cleared: BTreeSet::new(),
        rooms_cleared: BTreeMap::new(),
        bought: BTreeSet::new(),
        supplies: BTreeMap::new(),
        weapons: BTreeSet::new(),
        weapon: None,
        deaths: 0,
        last_death: None,
        hub_unmet: false,
        heard: BTreeSet::new(),
        empty_handed_said: 0,
        boss_losses: BTreeMap::new(),
        room_losses: BTreeMap::new(),
        last_played_s: None,
        play_time_s: 0.0,
    };

    /// Whether the hero has brought anything back from a run: a shard, or
    /// what was bought with one. The merchant trades with nobody else.
    pub(crate) fn brought_back(&self) -> bool {
        self.shards > 0 || self.bought_any()
    }

    /// Whether anything was bought from the merchant.
    pub(crate) fn bought_any(&self) -> bool {
        !self.bought.is_empty() || !self.supplies.is_empty() || !self.weapons.is_empty()
    }

    /// The weapons this game may hold: those every game has, and those
    /// bought, in the order the Hub turns through them.
    pub(crate) fn unlocked_weapons<'a>(
        &'a self,
        data: &'a GameData,
    ) -> impl DoubleEndedIterator<Item = &'a WeaponId> + Clone {
        data.weapons
            .weapons
            .keys()
            .filter(|id| data.weapons.unlocked.contains(*id) || self.weapons.contains(*id))
    }

    /// The weapon last picked, as long as it is still one this game may hold.
    pub(crate) fn picked_weapon(&self, data: &GameData) -> Option<WeaponId> {
        self.unlocked_weapons(data)
            .find(|id| self.weapon.as_ref() == Some(*id))
            .cloned()
    }

    /// How many levels of the supply `id` have been bought.
    pub(crate) fn supply_level(&self, id: &str) -> u8 {
        self.supplies.get(id).copied().unwrap_or(0)
    }

    /// What the levels of the supply `id` bought pay a run, `per_level` a
    /// level.
    pub(crate) fn supplied(&self, data: &GameData, id: &str) -> f32 {
        data.gameplay.shop.ware(id).map_or(0.0, |ware| {
            ware.per_level * f32::from(self.supply_level(id))
        })
    }

    /// What the levels of the supply `id` bought pay a run, as a count.
    pub(crate) fn supplied_count(&self, data: &GameData, id: &str) -> u8 {
        u8::try_from(self.supplied(data, id).max(0.0) as i64).unwrap_or(u8::MAX)
    }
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
    /// device (`device:reflection`), or `fall`.
    pub(crate) killer: String,
    /// The chapter the room was played in.
    #[serde(default)]
    pub(crate) chapter: u8,
    /// The merchant has yet to speak of it.
    #[serde(default)]
    pub(crate) untold: bool,
}

/// The save file as it stands, and which of its slots is being played.
#[derive(Resource, Default)]
pub(crate) struct PlayerSave {
    file: SaveFile,
    /// The slot being played, picked on the main menu.
    slot: usize,
    /// Time played since the file was last written, which leaving the game
    /// writes.
    unsaved_s: f64,
}

impl PlayerSave {
    /// The slot being played, empty while the file holds none.
    pub(crate) fn slot(&self) -> &Slot {
        self.saved(self.slot).unwrap_or(&EMPTY_SLOT)
    }

    /// The slot being played, made if the file holds none yet.
    pub(crate) fn slot_mut(&mut self) -> &mut Slot {
        self.entry(self.slot).get_or_insert_with(Slot::default)
    }

    /// Slot `index` of the file, made empty if the file does not reach it.
    fn entry(&mut self, index: usize) -> &mut Option<Slot> {
        if self.file.slots.len() <= index {
            self.file.slots.resize_with(index + 1, || None);
        }
        self.file
            .slots
            .get_mut(index)
            .expect("the slot was just made")
    }

    /// The game in slot `index`, if one was started there.
    pub(crate) fn saved(&self, index: usize) -> Option<&Slot> {
        self.file.slots.get(index).and_then(Option::as_ref)
    }

    /// The slots holding a game, in order.
    pub(crate) fn games(&self) -> Vec<usize> {
        (0..SLOTS)
            .filter(|index| self.saved(*index).is_some())
            .collect()
    }

    /// The first slot holding no game.
    pub(crate) fn free_slot(&self) -> Option<usize> {
        (0..SLOTS).find(|index| self.saved(*index).is_none())
    }

    /// Plays the game in slot `index` from now on.
    pub(crate) fn continue_in(&mut self, index: usize) {
        self.slot = index;
    }

    /// Starts a fresh game in slot `index`, giving up whatever it held, and
    /// plays it from now on.
    pub(crate) fn start_over_in(&mut self, index: usize) {
        self.slot = index;
        *self.entry(index) = Some(Slot {
            hub_unmet: true,
            ..Slot::default()
        });
    }

    /// Marks the game being played as having led back to the Hub, where
    /// every run opens from then on, and writes it.
    pub(crate) fn reach_the_hub(&mut self, preferences: &PreferencesDir) {
        if let Some(slot) = self.file.slots.get_mut(self.slot).and_then(Option::as_mut)
            && slot.hub_unmet
        {
            slot.hub_unmet = false;
            self.write(preferences);
        }
    }

    /// Throws the game in slot `index` away, leaving the slot empty. The
    /// slots around it keep their place, so no other game is renumbered.
    pub(crate) fn delete(&mut self, index: usize) {
        *self.entry(index) = None;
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
    /// leaves half of one, the game being played stamped as played now.
    pub(crate) fn write(&mut self, preferences: &PreferencesDir) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|since| i64::try_from(since.as_secs()).ok());
        if let Some(slot) = self.file.slots.get_mut(self.slot).and_then(Option::as_mut) {
            slot.last_played_s = now;
        }
        self.unsaved_s = 0.0;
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

/// Counts the time the game being played is played, in real time: not on
/// the main menu, nor on its saves and settings.
pub(super) fn count_play_time(
    time: Res<Time<Real>>,
    screen: Res<State<GameScreen>>,
    settings_return: Res<SettingsReturn>,
    mut save: ResMut<PlayerSave>,
) {
    if settings_return.over_the_title(*screen.get()) {
        return;
    }
    let played = f64::from(time.delta_secs());
    let index = save.slot;
    if let Some(slot) = save.file.slots.get_mut(index).and_then(Option::as_mut) {
        slot.play_time_s += played;
        save.unsaved_s += played;
    }
}

/// Writes the time played since the file was last written: back on the main
/// menu, or as the game closes.
pub(super) fn keep_the_time_played(preferences: Res<PreferencesDir>, mut save: ResMut<PlayerSave>) {
    if save.unsaved_s > 0.0 {
        save.write(&preferences);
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
        slot.weapons.insert("axe".parse().expect("a weapon"));
        slot.weapon = Some("axe".parse().expect("a weapon"));
        slot.deaths = 3;
        slot.last_death = Some(Death {
            room: 7,
            killer: String::from("blade_unit"),
            chapter: 1,
            untold: true,
        });
        save.write(&preferences);

        let loaded = PlayerSave {
            file: PlayerSave::read(&preferences),
            ..default()
        };
        assert!(loaded.slot().last_played_s.is_some(), "stamped as written");
        assert_eq!(loaded.slot().shards, 2);
        assert!(loaded.slot().bought.contains("grab"));
        assert_eq!(
            loaded.slot().weapon.as_ref().map(ToString::to_string),
            Some(String::from("axe")),
            "the weapon last picked"
        );
        assert_eq!(loaded.slot().weapons.len(), 1, "and the one bought");
        assert_eq!(loaded.slot().deaths, 3);
        assert_eq!(
            loaded.slot().last_death.as_ref().map(|death| death.room),
            Some(7)
        );

        // Games in other slots are kept beside it, and an empty slot between
        // them stays empty.
        let mut several = loaded;
        several.start_over_in(2);
        several.slot_mut().shards = 5;
        several.write(&preferences);
        let reread = PlayerSave {
            file: PlayerSave::read(&preferences),
            ..default()
        };
        assert_eq!(reread.games(), [0, 2]);
        assert_eq!(reread.free_slot(), Some(1));
        assert_eq!(reread.saved(2).map(|slot| slot.shards), Some(5));
        assert_eq!(reread.slot().shards, 2);

        // A game thrown away leaves its slot empty, and the games around it
        // keep their place.
        let mut several = reread;
        several.delete(0);
        several.write(&preferences);
        let reread = PlayerSave {
            file: PlayerSave::read(&preferences),
            ..default()
        };
        assert_eq!(reread.games(), [2], "only the one left");
        assert_eq!(reread.free_slot(), Some(0));
        assert_eq!(reread.saved(2).map(|slot| slot.shards), Some(5));
        several.start_over_in(0);
        several.slot_mut().shards = 2;
        several.write(&preferences);

        // A game saved before the shards were named so counted them as cells.
        let older = fs::read_to_string(folder.join(FILE))
            .expect("written")
            .replace("shards:", "cells:");
        fs::write(folder.join(FILE), older).expect("written");
        assert_eq!(
            PlayerSave::read(&preferences)
                .slots
                .first()
                .and_then(Option::as_ref)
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
