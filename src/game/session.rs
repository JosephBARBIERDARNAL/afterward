//! The current run: room, health, and the bonus build.

use super::*;
use crate::data::RoomConfig;

/// How hard a run was asked to be. Nothing reads it yet: the choice is made
/// before the run opens, remembered for the next one, and changes nothing.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Difficulty {
    Easy,
    #[default]
    Normal,
    Hard,
}

impl Difficulty {
    /// The choices, in the order the difficulty screen draws them.
    pub(crate) const ALL: [Self; 3] = [Self::Easy, Self::Normal, Self::Hard];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Easy => "Easy",
            Self::Normal => "Normal",
            Self::Hard => "Hard",
        }
    }

    /// The colour the choice's box is edged in, from `difficulty:` of
    /// `config/gameplay.yaml`.
    pub(crate) fn edge(self, colors: &DifficultyColors) -> HexColor {
        match self {
            Self::Easy => colors.easy,
            Self::Normal => colors.normal,
            Self::Hard => colors.hard,
        }
    }
}

/// What the debug editor's playtest asked of the runs that follow it. Like
/// `StartRoom`, it stays until the editor changes it, so a restart from the
/// pause menu replays the room the same way.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Playtest {
    /// A hit still lands and is still felt, but costs no health. A fall out
    /// of the room still ends the run: there is no floor to carry on from.
    pub(crate) infinite_health: bool,
    /// Rooms open empty, as one authored without enemies does.
    pub(crate) no_enemies: bool,
    /// How many bonuses, drawn at random, a run opens with: every one of
    /// them when there are no more than that.
    pub(crate) starting_bonuses: usize,
    /// The rooms follow one another by their ids rather than in an order
    /// shuffled for the run: what a walkthrough of a stretch of rooms needs.
    pub(crate) authored_order: bool,
}

/// A bonus at the rarity it was drawn at: one offered on the bonus screen,
/// or one the run owns.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) struct BonusPick {
    pub(crate) id: String,
    pub(crate) rarity: BonusRarity,
}

impl BonusPick {
    pub(crate) fn new(id: &str, rarity: BonusRarity) -> Self {
        Self {
            id: id.to_owned(),
            rarity,
        }
    }
}

#[derive(Resource, Debug)]
pub(crate) struct RunSession {
    pub(crate) room_id: u16,
    /// The run's rooms in the order they are played, room 0 first, drawn as
    /// the run starts (`draw_room_order`). Left empty, rooms follow their ids.
    pub(crate) room_order: Vec<u16>,
    pub(crate) playtest: Playtest,
    /// What the player asked for on the difficulty screen; it outlives a run,
    /// so the next one opens on the same choice.
    pub(crate) difficulty: Difficulty,
    pub(crate) health: f32,
    pub(crate) max_health: f32,
    pub(crate) rerolls: u8,
    pub(crate) owned_bonuses: Vec<BonusPick>,
    pub(crate) offered_bonuses: Vec<BonusPick>,
    pub(crate) previous_offers: BTreeSet<String>,
    pub(crate) selected_choice: bonus_screen::BonusChoice,
    pub(crate) bonus_reroll_animation_remaining_s: f32,
    /// What is left of the hold the bonus screen keeps after a bonus is
    /// chosen, so the box flares before the room comes back.
    pub(crate) bonus_chosen_hold_remaining_s: f32,
    /// The place of the offer taken on the bonus screen, which flares while
    /// it holds.
    pub(crate) chosen_offers: Vec<usize>,
    /// The last wave of the room's enemies to have arrived: `wave` of a room
    /// spawn, 0 as the room opens.
    pub(crate) wave: u8,
    /// How long the room has stood empty with a wave still to come.
    pub(crate) wave_wait_s: f32,
    /// Nothing has cost the player health since the room opened.
    pub(crate) untouched: bool,
    /// The room was cleared untouched: its bonus is drawn leaning toward
    /// the rarer ones, and its item says so.
    pub(crate) flawless: bool,
    /// Every enemy is down, so the room's bonus item may be laid out.
    pub(crate) room_cleared: bool,
    pub(crate) door_open: bool,
    /// The room's door has made the player hardier (`vigor.rs`).
    pub(crate) hardier: bool,
    pub(crate) world_loaded: bool,
}

impl RunSession {
    /// Where the room being played stands in the run, room 0 being place 0.
    pub(crate) fn room_place(&self) -> u16 {
        self.room_order
            .iter()
            .position(|id| *id == self.room_id)
            .map_or(self.room_id, |place| place as u16)
    }

    /// The room the door of the one being played leads into: one past the
    /// last room of the run leads out of it.
    pub(crate) fn next_room_id(&self) -> u16 {
        let next = self.room_place() + 1;
        self.room_order
            .get(usize::from(next))
            .copied()
            .unwrap_or(next)
    }

    /// How many rooms of the run (room 0 aside) are behind the player: those
    /// before the room being played, and that one once it is cleared.
    pub(crate) fn rooms_cleared(&self) -> u16 {
        let place = self.room_place();
        place.saturating_sub(1) + u16::from(self.room_cleared && place > 0)
    }

    /// Draws the order the run plays its rooms in: room 0, then each chapter
    /// with its rooms at `fixed_room_places` where they are and the others
    /// shuffled among themselves. A run started further in (`--room 7`, the
    /// editor's playtest) has its start room at that room's own place, so it
    /// goes on from there as a run reaching it would.
    pub(crate) fn draw_room_order(&mut self, data: &GameData, random: &mut RandomState) {
        let chapter_rooms = RoomConfig::CHAPTER_ROOMS;
        let fixed = |id: u16| {
            id == 0
                || self.playtest.authored_order
                || data
                    .gameplay
                    .room_flow
                    .fixed_room_places
                    .contains(&((id - 1) % chapter_rooms + 1))
        };
        let chapter = |id: u16| id.saturating_sub(1) / chapter_rooms;
        let ids = data
            .rooms
            .keys()
            .copied()
            .filter(|id| *id != RoomConfig::TEST_ROOM_ID)
            .collect::<Vec<_>>();
        let mut order = Vec::with_capacity(ids.len());
        for id in &ids {
            let next = if fixed(*id) {
                *id
            } else {
                let left = ids
                    .iter()
                    .copied()
                    .filter(|other| {
                        chapter(*other) == chapter(*id) && !fixed(*other) && !order.contains(other)
                    })
                    .collect::<Vec<_>>();
                // A chapter's free places are as many as its free rooms, so one
                // is always left; were none, the room would keep its own.
                left.get(random.index(left.len())).copied().unwrap_or(*id)
            };
            order.push(next);
        }
        if let (Some(at), Some(own)) = (
            order.iter().position(|id| *id == self.room_id),
            ids.iter().position(|id| *id == self.room_id),
        ) {
            order.swap(at, own);
        }
        self.room_order = order;
    }

    /// Whether the room being played is the test room, outside the run.
    pub(crate) fn in_the_test_room(&self) -> bool {
        self.room_id == RoomConfig::TEST_ROOM_ID
    }

    pub(crate) fn has_bonus(&self, id: &str) -> bool {
        self.owned_bonuses.iter().any(|owned| owned.id == id)
    }

    /// The owned bonuses, each with the rarity it was taken at.
    pub(crate) fn owned<'a>(
        &'a self,
        data: &'a GameData,
    ) -> impl Iterator<Item = (&'a BonusConfig, BonusRarity)> + 'a {
        self.owned_bonuses
            .iter()
            .filter_map(|owned| Some((data.bonuses.bonus(&owned.id)?, owned.rarity)))
    }

    /// An effect of an owned bonus, at the rarity it was taken at, or 0
    /// without the bonus.
    pub(crate) fn bonus_effect(&self, data: &GameData, id: &str, effect: &str) -> f32 {
        self.owned(data)
            .find(|(bonus, _)| bonus.id == id)
            .and_then(|(bonus, rarity)| bonus.effect(rarity, effect))
            .unwrap_or_default()
    }

    /// An owned bonus's multiplier effect, or 1 without the bonus.
    pub(crate) fn bonus_multiplier(&self, data: &GameData, id: &str, effect: &str) -> f32 {
        if self.has_bonus(id) {
            self.bonus_effect(data, id, effect)
        } else {
            1.0
        }
    }

    /// Whether the run holds a bonus of `path`.
    pub(crate) fn holds_path(&self, data: &GameData, path: BonusPath) -> bool {
        self.owned(data).any(|(bonus, _)| bonus.path == path)
    }

    /// Whether a bonus may still be offered: not one already owned, not one
    /// that builds on bonuses the run has yet to take, and not a duo before
    /// the run holds both its powers.
    pub(crate) fn may_be_offered(&self, data: &GameData, bonus: &BonusConfig) -> bool {
        !self.has_bonus(&bonus.id)
            && bonus.requires.iter().all(|id| self.has_bonus(id))
            && (bonus.requires_any.is_empty()
                || bonus.requires_any.iter().any(|id| self.has_bonus(id)))
            && bonus
                .requires_paths
                .iter()
                .all(|path| self.holds_path(data, *path))
    }

    /// Whether the room being played is a chapter's last, its boss's, whose
    /// item offers a technique.
    pub(crate) fn in_a_boss_room(&self) -> bool {
        let place = self.room_place();
        place > 0 && place.is_multiple_of(RoomConfig::CHAPTER_ROOMS)
    }

    /// Whether the room's item offers techniques rather than powers: a
    /// boss's room, while a technique (or the upgrade of one) is left.
    pub(crate) fn offers_techniques(&self, data: &GameData) -> bool {
        self.in_a_boss_room()
            && data
                .bonuses
                .bonuses
                .iter()
                .any(|bonus| bonus.path == BonusPath::Technique && self.may_be_offered(data, bonus))
    }

    /// Whether the offers on the bonus screen are techniques: a boss's
    /// gift, laid out apart from the bonuses and never drawn again.
    pub(crate) fn choosing_techniques(&self, data: &GameData) -> bool {
        self.offered_bonuses
            .first()
            .and_then(|offer| data.bonuses.bonus(&offer.id))
            .is_some_and(|bonus| bonus.path == BonusPath::Technique)
    }

    /// Whether a bonus is of the room's offer: a technique in a boss's room,
    /// else any bonus but a technique, every path mixed.
    pub(crate) fn offered_here(&self, data: &GameData, bonus: &BonusConfig) -> bool {
        (bonus.path == BonusPath::Technique) == self.offers_techniques(data)
    }

    /// Whether the pool can still offer a choice: a technique in a boss's
    /// room, else two bonuses. A run is longer than the bonuses are many:
    /// once it cannot, a cleared room lays no bonus and its door simply
    /// opens.
    pub(crate) fn has_offers(&self, data: &GameData) -> bool {
        self.offers_techniques(data)
            || data
                .bonuses
                .bonuses
                .iter()
                .filter(|bonus| bonus.path != BonusPath::Technique)
                .filter(|bonus| self.may_be_offered(data, bonus))
                .count()
                >= 2
    }

    /// Takes a bonus at the rarity it was drawn at, and pays out what it
    /// gives once, the moment it is taken.
    pub(crate) fn take(&mut self, data: &GameData, pick: BonusPick) {
        self.owned_bonuses.push(pick.clone());
        let Some(bonus) = data.bonuses.bonus(&pick.id) else {
            return;
        };
        let effect = |key| bonus.effect(pick.rarity, key).unwrap_or_default();
        // Health rises with the maximum it raises.
        self.max_health += effect("max_health_increase");
        self.health += effect("max_health_increase");
        self.rerolls = self.rerolls.saturating_add(
            u8::try_from(effect("extra_rerolls").clamp(0.0, 255.0) as i32).unwrap_or(0),
        );
    }

    /// Gives an owned bonus back, taking back what it gave once when it was
    /// taken: the test room's way to turn one off.
    pub(crate) fn give_up(&mut self, data: &GameData, id: &str) {
        let Some(at) = self.owned_bonuses.iter().position(|owned| owned.id == id) else {
            return;
        };
        let pick = self.owned_bonuses.remove(at);
        let Some(bonus) = data.bonuses.bonus(&pick.id) else {
            return;
        };
        let effect = |key| bonus.effect(pick.rarity, key).unwrap_or_default();
        self.max_health -= effect("max_health_increase");
        self.health = self.health.min(self.max_health);
        self.rerolls = self.rerolls.saturating_sub(
            u8::try_from(effect("extra_rerolls").clamp(0.0, 255.0) as i32).unwrap_or(0),
        );
    }

    /// Whether the room being played has anyone to fight. One that does not
    /// has nothing to clear: its bonus is there from the first frame.
    pub(crate) fn has_enemies(&self, data: &GameData) -> bool {
        !self.playtest.no_enemies
            && data
                .rooms
                .get(&self.room_id)
                .is_some_and(|room| !room.enemy_spawns.is_empty())
    }

    /// Whether the room's fight has been won, which powers its devices down
    /// and puts out what was still flying or burning. A room with no one to
    /// fight is cleared from its first frame, and keeps its devices running:
    /// they are what it is crossed against.
    pub(crate) fn fight_won(&self, data: &GameData) -> bool {
        self.room_cleared && self.has_enemies(data)
    }

    /// Whether a bonus works with the build already owned: a duo whose
    /// powers are held, an upgrade or a power on the techniques with what it
    /// builds on, or one of the owned bonuses it lists (or that list it) as
    /// `synergies`. Such a bonus weighs heavier in the draw; the bonus screen
    /// leaves the player to find out why.
    pub(crate) fn works_with_the_build(&self, data: &GameData, bonus: &BonusConfig) -> bool {
        !bonus.requires_paths.is_empty()
            || self.owned(data).any(|(owned, _)| {
                bonus.requires.contains(&owned.id)
                    || bonus.requires_any.contains(&owned.id)
                    || bonus.synergies.contains(&owned.id)
                    || owned.synergies.contains(&bonus.id)
            })
    }

    /// Pays out what a playtest (or `--bonuses`) asked the run to open with,
    /// each at one of its rarities drawn at random and as if chosen, and
    /// opens it whole.
    pub(crate) fn grant_starting_bonuses(&mut self, data: &GameData, random: &mut RandomState) {
        let mut pool = data
            .bonuses
            .bonuses
            .iter()
            .filter(|bonus| !self.has_bonus(&bonus.id))
            .collect::<Vec<_>>();
        let granted = self.playtest.starting_bonuses.min(pool.len());
        for _ in 0..granted {
            let bonus = pool.swap_remove(random.index(pool.len()));
            let rarities = bonus.rarities.keys().copied().collect::<Vec<_>>();
            let Some(&rarity) = rarities.get(random.index(rarities.len())) else {
                continue;
            };
            self.take(data, BonusPick::new(&bonus.id, rarity));
        }
        self.health = self.max_health;
    }
}

impl Default for RunSession {
    fn default() -> Self {
        Self {
            room_id: 0,
            room_order: Vec::new(),
            playtest: Playtest::default(),
            difficulty: Difficulty::default(),
            health: 100.0,
            max_health: 100.0,
            rerolls: 3,
            owned_bonuses: Vec::new(),
            offered_bonuses: Vec::new(),
            previous_offers: BTreeSet::new(),
            selected_choice: bonus_screen::BonusChoice::Offer(0),
            bonus_reroll_animation_remaining_s: 0.0,
            bonus_chosen_hold_remaining_s: 0.0,
            chosen_offers: Vec::new(),
            wave: 0,
            wave_wait_s: 0.0,
            untouched: true,
            flawless: false,
            room_cleared: false,
            door_open: false,
            hardier: false,
            world_loaded: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn duos_wait_for_both_powers_and_the_screen_says_what_a_bonus_works_with() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let bonus = |id: &str| data.bonuses.bonus(id).expect("the bonus is in the pool");
        let mut session = RunSession {
            owned_bonuses: vec![
                BonusPick::new("fire_fists", BonusRarity::Rare),
                BonusPick::new("slam", BonusRarity::Epic),
            ],
            ..default()
        };
        assert_eq!(
            session.bonus_effect(&data, "fire_fists", "burn_dps"),
            bonus("fire_fists")
                .effect(BonusRarity::Rare, "burn_dps")
                .expect("a rare Fire Fists"),
            "an owned bonus works at the rarity it was taken at"
        );
        assert!(
            !session.may_be_offered(&data, bonus("volatile_toxins")),
            "a duo waits until both its powers are held"
        );
        assert!(session.may_be_offered(&data, bonus("seismic_slam")));
        assert!(!session.may_be_offered(&data, bonus("ricochet")));
        assert!(session.works_with_the_build(&data, bonus("seismic_slam")));
        assert!(session.works_with_the_build(&data, bonus("fire_techniques")));
        assert!(!session.works_with_the_build(&data, bonus("kindling")));
        session.take(&data, BonusPick::new("venom_fists", BonusRarity::Common));
        assert!(session.may_be_offered(&data, bonus("volatile_toxins")));
        assert!(session.works_with_the_build(&data, bonus("volatile_toxins")));
    }

    #[test]
    fn a_run_shuffles_each_chapter_but_its_fixed_rooms() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let mut random = RandomState(987);
        let mut moved = false;
        for start in [0, 7] {
            let mut session = RunSession {
                room_id: start,
                ..default()
            };
            session.draw_room_order(&data, &mut random);
            let order = &session.room_order;
            let mut sorted = order.clone();
            sorted.sort_unstable();
            assert_eq!(
                sorted,
                (0..=RoomConfig::LAST_ID).collect::<Vec<_>>(),
                "every room of the run is played once, and the test room never"
            );
            assert_eq!(
                session.room_place(),
                start,
                "a run opens on its start room's own place"
            );
            for (place, id) in order.iter().enumerate() {
                let place = place as u16;
                let in_chapter = (place.max(1) - 1) % RoomConfig::CHAPTER_ROOMS + 1;
                if place == 0 || [1, 5, 10].contains(&in_chapter) {
                    assert_eq!(*id, place, "room {place} stays where it is");
                }
                assert_eq!(
                    id.max(&1).saturating_sub(1) / RoomConfig::CHAPTER_ROOMS,
                    place.max(1).saturating_sub(1) / RoomConfig::CHAPTER_ROOMS,
                    "a room is only shuffled within its chapter"
                );
                moved |= *id != place;
            }
        }
        assert!(moved, "some room is shuffled");
    }
}
