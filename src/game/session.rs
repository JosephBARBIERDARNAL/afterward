//! The current run: room, health, and the bonus build.

use super::*;
use crate::data::RoomConfig;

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
    /// The rooms follow one another by their ids, every room of a chapter
    /// played, rather than in an order drawn for the run: what a walkthrough
    /// of a stretch of rooms needs.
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
    /// The room is done with: its bonus taken, or none left to offer. The
    /// hero is carried on to the next room (`drift.rs`).
    pub(crate) way_open: bool,
    /// The room's open door has been settled by `vigor.rs`, which makes the
    /// player hardier at a chapter's end.
    pub(crate) hardier: bool,
    pub(crate) world_loaded: bool,
    /// The run was begun from the main menu, the hero leaping off its roof:
    /// they fall into its first room rather than forming in it.
    pub(crate) falling_in: bool,
}

impl RunSession {
    /// Where the room being played stands in the run, room 0 being place 0.
    pub(crate) fn room_place(&self) -> u16 {
        self.room_order
            .iter()
            .position(|id| *id == self.room_id)
            .map_or(self.room_id, |place| place as u16)
    }

    /// The room the one being played leads into, if any: the last room of
    /// the run leads out of it. Rooms follow their ids when no order was drawn.
    pub(crate) fn next_room_id(&self) -> Option<u16> {
        let next = self.room_place() + 1;
        if self.room_order.is_empty() {
            return Some(next);
        }
        self.room_order.get(usize::from(next)).copied()
    }

    /// How many rooms of the run (room 0 aside) are behind the player: those
    /// before the room being played, and that one once it is cleared.
    pub(crate) fn rooms_cleared(&self) -> u16 {
        let place = self.room_place();
        place.saturating_sub(1) + u16::from(self.room_cleared && place > 0)
    }

    /// Draws the order the run plays its rooms in: room 0, then from each
    /// chapter up to `chapter_rooms_played` of its playable rooms, its boss
    /// room last and the others drawn at random and in a random order. A
    /// chapter without playable rooms is left out. A run started
    /// further in (`--room 7`, the editor's playtest) has its start room at
    /// that room's own place in its chapter (or the last before the boss's,
    /// for a room past it), so it goes on from there as a run reaching it
    /// would.
    pub(crate) fn draw_room_order(&mut self, data: &GameData, random: &mut RandomState) {
        let flow = &data.gameplay.room_flow;
        let mut order = vec![RoomConfig::HUB_ID];
        for first in (1..=RoomConfig::LAST_ID).step_by(usize::from(RoomConfig::CHAPTER_ROOMS)) {
            let chapter = first..first + RoomConfig::CHAPTER_ROOMS;
            if self.playtest.authored_order {
                order.extend(chapter);
                continue;
            }
            let boss = first + flow.chapter_boss_room - 1;
            let playable = |id: u16| data.rooms.get(&id).is_some_and(|room| room.playable);
            let mut rooms = chapter
                .filter(|id| *id != boss && playable(*id))
                .collect::<Vec<_>>();
            let drawn = usize::from(flow.chapter_rooms_played - 1).min(rooms.len());
            for place in 0..drawn {
                let pick = place + random.index(rooms.len() - place);
                rooms.swap(place, pick);
            }
            rooms.truncate(drawn);
            if RoomConfig::chapter_index(self.room_id) == RoomConfig::chapter_index(first)
                && ![RoomConfig::HUB_ID, boss].contains(&self.room_id)
            {
                let own = usize::from(self.room_id - first).min(rooms.len().saturating_sub(1));
                match rooms.iter().position(|id| *id == self.room_id) {
                    Some(at) => rooms.swap(at, own),
                    None => match rooms.get_mut(own) {
                        Some(room) => *room = self.room_id,
                        None => rooms.push(self.room_id),
                    },
                }
            }
            if playable(boss) || self.room_id == boss {
                rooms.push(boss);
            }
            order.extend(rooms);
        }
        self.room_order = order;
    }

    /// How many rooms of the run there are to clear, room 0 aside: every
    /// room when they follow their ids.
    pub(crate) fn rooms_in_the_run(&self) -> u16 {
        u16::try_from(self.room_order.len().saturating_sub(1))
            .ok()
            .filter(|rooms| *rooms > 0)
            .unwrap_or(RoomConfig::LAST_ID)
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

    /// The largest an effect reaches across every owned bonus that has it,
    /// or 0 where none does: what a bonus and its upgrade both set, the
    /// upgrade standing in place of the bonus rather than adding to it.
    pub(crate) fn best_effect(&self, data: &GameData, effect: &str) -> f32 {
        self.owned(data)
            .filter_map(|(bonus, rarity)| bonus.effect(rarity, effect))
            .fold(0.0, f32::max)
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

    /// Whether the room being played is the last the run plays of its
    /// chapter, its boss's (`chapter_boss_room`), whose item offers a
    /// technique.
    pub(crate) fn in_a_boss_room(&self) -> bool {
        self.room_place() > 0
            && !self.in_the_test_room()
            && self.next_room_id().is_none_or(|next| {
                RoomConfig::chapter_index(next) != RoomConfig::chapter_index(self.room_id)
            })
    }

    /// Whether a bonus is of a room's offer: any but a technique, which is
    /// the Hub merchant's to sell and is held from one run to the next.
    pub(crate) fn offered_here(bonus: &BonusConfig) -> bool {
        bonus.path != BonusPath::Technique
    }

    /// Whether the pool can still offer a choice: two bonuses. A run is
    /// longer than the bonuses are many: once it cannot, a cleared room lays
    /// no bonus and its door simply opens.
    pub(crate) fn has_offers(&self, data: &GameData) -> bool {
        data.bonuses
            .bonuses
            .iter()
            .filter(|bonus| Self::offered_here(bonus))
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
    /// Takes the techniques bought from the Hub's merchant, which every run
    /// that follows holds: each at its only rarity.
    pub(crate) fn grant_bought_bonuses(&mut self, data: &GameData, bought: &BTreeSet<String>) {
        for id in bought {
            let Some(bonus) = data.bonuses.bonus(id) else {
                continue;
            };
            let Some(&rarity) = bonus.rarities.keys().next() else {
                continue;
            };
            if !self.has_bonus(id) {
                self.take(data, BonusPick::new(id, rarity));
            }
        }
        self.health = self.max_health;
    }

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
            way_open: false,
            hardier: false,
            world_loaded: false,
            falling_in: false,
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
            !session.may_be_offered(&data, bonus("plasma")),
            "a duo waits until both its powers are held"
        );
        assert!(session.may_be_offered(&data, bonus("seismic_slam")));
        assert!(!session.may_be_offered(&data, bonus("ricochet")));
        assert!(session.works_with_the_build(&data, bonus("seismic_slam")));
        assert!(session.works_with_the_build(&data, bonus("fire_techniques")));
        assert!(!session.works_with_the_build(&data, bonus("kindling")));
        session.take(&data, BonusPick::new("static_fists", BonusRarity::Common));
        assert!(session.may_be_offered(&data, bonus("plasma")));
        assert!(session.works_with_the_build(&data, bonus("plasma")));
    }

    #[test]
    fn a_run_draws_only_playable_rooms_and_ends_each_chapter_on_its_boss_room() {
        let mut data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let played = data.gameplay.room_flow.chapter_rooms_played;
        let boss_place = data.gameplay.room_flow.chapter_boss_room;
        // Chapter 1 has ten playable rooms besides its boss's, more than a
        // run draws; Chapter 2 every room; the rest none.
        for room in data.rooms.values_mut() {
            room.playable = matches!(room.room_id, 1..=10 | 12 | 16..=30);
        }
        let boss_of = |chapter: u16| chapter * RoomConfig::CHAPTER_ROOMS + boss_place;
        let mut random = RandomState(987);
        let mut drawn = BTreeSet::new();
        for start in [0, 1, 7, 10] {
            let mut session = RunSession {
                room_id: start,
                ..default()
            };
            session.draw_room_order(&data, &mut random);
            let order = session.room_order.clone();
            assert_eq!(
                order.first(),
                Some(&RoomConfig::HUB_ID),
                "the Hub opens the run"
            );
            assert_eq!(
                order.len(),
                usize::from(2 * played) + 1,
                "a run plays {played} rooms of each chapter with playable rooms, and no others"
            );
            assert_eq!(
                order.iter().collect::<BTreeSet<_>>().len(),
                order.len(),
                "no room is played twice"
            );
            assert!(
                order
                    .iter()
                    .skip(1)
                    .all(|id| data.rooms.get(id).is_some_and(|room| room.playable)),
                "only playable rooms are drawn: {order:?}"
            );
            assert_eq!(
                session.room_place(),
                if start == boss_place {
                    played
                } else {
                    start.min(played - 1)
                },
                "a run opens on its start room's own place, before its boss's"
            );
            for (place, id) in order.iter().enumerate().skip(1) {
                let chapter = (place as u16 - 1) / played;
                assert_eq!(
                    RoomConfig::chapter_index(*id),
                    chapter,
                    "a chapter plays only its own rooms"
                );
                let last = (place as u16).is_multiple_of(played);
                assert_eq!(
                    *id == boss_of(chapter),
                    last,
                    "a chapter's boss room is played once, and last: {order:?}"
                );
                session.room_id = *id;
                assert_eq!(session.in_a_boss_room(), last);
            }
            assert_eq!(
                session.next_room_id(),
                None,
                "the last room leads out of the run"
            );
            drawn.extend(order);
        }
        assert!(
            drawn.contains(&12) && (1..=9).any(|id| !drawn.contains(&id))
                || drawn.len() > usize::from(2 * played) + 1,
            "the rooms drawn change from run to run"
        );
    }

    #[test]
    fn a_run_started_in_an_unplayable_room_still_opens_there() {
        let mut data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        for room in data.rooms.values_mut() {
            room.playable = false;
        }
        let mut session = RunSession {
            room_id: 13,
            ..default()
        };
        session.draw_room_order(&data, &mut RandomState(5));
        assert_eq!(session.room_order, [RoomConfig::HUB_ID, 13]);
        assert_eq!(session.room_place(), 1);
        assert_eq!(session.next_room_id(), None);
    }
}
