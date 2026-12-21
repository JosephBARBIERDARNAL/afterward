//! The current run: room, health, and the bonus build.

use super::*;
use crate::data::{RoomConfig, WeaponId};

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
    /// Every room of the pool is played in each chapter, by their ids, then
    /// its boss room, rather than in an order drawn for the run: what a
    /// walkthrough of a stretch of rooms needs.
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

/// One room of a run: which room, and the chapter it is played in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PlannedRoom {
    pub(crate) room_id: u16,
    pub(crate) chapter_id: u8,
}

/// How heavily a chapter's places are laid out, so that a run does not open
/// on the pool's largest room. Rooms are chapter-agnostic and differ widely
/// in how many bodies they hold — the playable pool runs from twenty spawns
/// to nearly forty — and a flat draw puts any of them anywhere, which leaves
/// a build with one bonus fighting a room meant for a build with eight.
///
/// A chapter's places run from the pool's lightest room to its heaviest, and
/// its first `ramped_places` are filled by weighing a few rooms of the bag
/// against what the place asks for (`config/gameplay.yaml`). The places
/// after them draw flat, so the back of a chapter is not simply its largest
/// rooms in order, and the draw leans on the shape rather than following it:
/// two runs of one chapter still play different rooms.
struct RoomRamp {
    /// The spawns of the pool's lightest and heaviest rooms, which the
    /// chapter's places run between.
    lightest: f32,
    heaviest: f32,
    /// How many rooms of the bag each weighed place takes out. One draws
    /// flat.
    candidates: usize,
    /// How many of a chapter's opening places are weighed at all: the rest
    /// draw flat, so the back of a chapter is not simply the pool's largest
    /// rooms in order.
    ramped: usize,
    /// How many bodies each room of the pool holds.
    spawns: BTreeMap<u16, f32>,
}

impl RoomRamp {
    /// The ramp `pool` lays out under this run's tuning.
    fn of(pool: &[u16], data: &GameData) -> Self {
        let spawns = pool
            .iter()
            .map(|id| {
                let spawns = data.rooms.get(id).map_or(0, |room| room.enemy_spawns.len());
                (*id, spawns as f32)
            })
            .collect::<BTreeMap<_, _>>();
        let bounds = |pick: fn(f32, f32) -> f32| spawns.values().copied().fold(f32::NAN, pick);
        Self {
            lightest: bounds(f32::min),
            heaviest: bounds(f32::max),
            candidates: usize::from(data.gameplay.room_flow.ramp_candidates).max(1),
            ramped: usize::from(data.gameplay.room_flow.ramped_places),
            spawns,
        }
    }

    /// How many bodies the `place`th of a chapter's `drawn` pool rooms asks
    /// for: the lightest room at the first place, the heaviest at the last.
    fn wanted(&self, place: usize, drawn: usize) -> f32 {
        let along = if drawn <= 1 {
            0.0
        } else {
            (place as f32 / (drawn - 1) as f32).clamp(0.0, 1.0)
        };
        self.lightest + (self.heaviest - self.lightest) * along
    }

    /// Takes the room for `place` out of `bag`: a few of them at random, the
    /// one nearest what the place asks for kept and the rest put back. None
    /// when the bag is empty.
    fn draw(
        &self,
        bag: &mut Vec<u16>,
        place: usize,
        drawn: usize,
        random: &mut RandomState,
    ) -> Option<u16> {
        let wanted = self.wanted(place, drawn);
        // Only the opening places are weighed; the rest draw flat, which
        // keeps the back of a chapter varied rather than its heaviest rooms
        // in order.
        let candidates = if place < self.ramped {
            self.candidates
        } else {
            1
        };
        let mut weighed = Vec::new();
        for _ in 0..candidates.min(bag.len()) {
            weighed.push(bag.swap_remove(random.index(bag.len())));
        }
        // Ties fall to whichever came out of the bag first, which is itself
        // drawn at random.
        let nearest = weighed
            .iter()
            .enumerate()
            .min_by(|(_, one), (_, other)| {
                self.apart(**one, wanted)
                    .total_cmp(&self.apart(**other, wanted))
            })
            .map(|(nearest, _)| nearest)?;
        let room = weighed.swap_remove(nearest);
        bag.append(&mut weighed);
        Some(room)
    }

    /// How far `room` stands from a place asking for `wanted` bodies.
    fn apart(&self, room: u16, wanted: f32) -> f32 {
        self.spawns
            .get(&room)
            .map_or(f32::INFINITY, |spawns| (spawns - wanted).abs())
    }
}

#[derive(Resource, Debug)]
pub(crate) struct RunSession {
    pub(crate) room_id: u16,
    /// The chapter the room is played in, which gives it its look, its mood
    /// and its enemies.
    pub(crate) chapter_id: u8,
    /// The run's rooms in the order they are played, the Hub first, drawn as
    /// the run starts (`draw_room_order`). Left empty, rooms follow their ids.
    pub(crate) room_order: Vec<PlannedRoom>,
    /// Where the room being played stands in `room_order`: a room the pool
    /// runs short of may be played twice.
    pub(crate) place: u16,
    pub(crate) playtest: Playtest,
    /// The run's weapon (`config/weapons.yaml`), the one last picked in the
    /// Hub (`hub.rs`); `None` holds the first weapon.
    pub(crate) weapon: Option<WeaponId>,
    /// The weapon asked for outside the Hub (`--weapon`, the test room's
    /// keys): every run holds it, whatever was picked, until the Hub picks
    /// another.
    pub(crate) weapon_asked: Option<WeaponId>,
    pub(crate) health: f32,
    pub(crate) max_health: f32,
    /// The dust the hero holds (`combat/dust.rs`): kept from room to
    /// room, and empty as a run starts.
    pub(crate) dust: f32,
    /// How many units of dust the hero holds this run: those bought at the
    /// merchant, and Deep Lungs' (`dust.units`).
    pub(crate) dust_units: u8,
    /// Rerolls of the offered bonuses left this run: those bought at the
    /// merchant, and what bonuses gave.
    pub(crate) rerolls: u8,
    /// Afterlives left this run, bought at the merchant: each brings the
    /// hero back from a blow that would end it (`combat/mod.rs`).
    pub(crate) afterlives: u8,
    /// Whether a hit may land as critical at all, bought at the merchant.
    pub(crate) critical_hits: bool,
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
    /// The enemies of the wave being sent in that have yet to arrive: each
    /// one's place in the room's `enemy_spawns`, and the seconds left before
    /// it does.
    pub(crate) arrivals: Vec<(usize, f32)>,
    /// Nothing has cost the player health since the room opened.
    pub(crate) untouched: bool,
    /// The room was cleared untouched: its bonus is drawn leaning toward
    /// the rarer ones, and its item says so.
    pub(crate) flawless: bool,
    /// Every enemy is down, so the room's bonus item may be laid out.
    pub(crate) room_cleared: bool,
    /// The room's boss has dropped what it held (`boss_drops.rs`), and how
    /// much of it is still lying there: the bonus waits for it.
    pub(crate) boss_dropped: bool,
    pub(crate) boss_drops_left: u8,
    /// The room is done with: its bonus taken, or none left to offer. The
    /// hero is carried on to the next room (`drift.rs`).
    pub(crate) way_open: bool,
    pub(crate) world_loaded: bool,
    /// The run was begun from the main menu, the hero leaping off its roof:
    /// they fall into its first room rather than forming in it.
    pub(crate) falling_in: bool,
    /// The room was walked into from the one before (`passage.rs`): the hero
    /// is there already, the player at the controls.
    pub(crate) walked_in: bool,
    /// How far the skyline has been carried along by the rooms walked through
    /// in a row, in world units.
    pub(crate) skyline_slide: f32,
    /// The blows the hero has thrown since the room opened, which the
    /// bodies that read their habits turn aside (`combat/habits.rs`).
    pub(crate) habits: combat::BlowHabits,
}

impl RunSession {
    /// Where the room being played stands in the run, room 0 being place 0.
    pub(crate) fn room_place(&self) -> u16 {
        if self.room_order.is_empty() {
            self.room_id
        } else {
            self.place
        }
    }

    /// The room the one being played leads into, if any: the last room of
    /// the run leads out of it. Rooms follow their ids, in the same chapter,
    /// when no order was drawn.
    pub(crate) fn next_room(&self) -> Option<PlannedRoom> {
        if self.room_order.is_empty() {
            return Some(PlannedRoom {
                room_id: self.room_id + 1,
                chapter_id: self.chapter_id,
            });
        }
        self.room_order.get(usize::from(self.place) + 1).copied()
    }

    pub(crate) fn next_room_id(&self) -> Option<u16> {
        self.next_room().map(|next| next.room_id)
    }

    /// Moves on into `next`, the room after the one being played.
    pub(crate) fn enter(&mut self, next: PlannedRoom) {
        self.room_id = next.room_id;
        self.chapter_id = next.chapter_id;
        self.place += 1;
    }

    /// Leaves the room being played for `next`, which is yet to be stood up.
    pub(crate) fn move_on(&mut self, next: PlannedRoom) {
        self.world_loaded = false;
        self.way_open = false;
        self.room_cleared = false;
        self.boss_dropped = false;
        self.boss_drops_left = 0;
        // What the Hub's targets gave stays in the Hub: a run starts empty.
        if self.room_id == RoomConfig::HUB_ID {
            self.dust = 0.0;
        }
        self.enter(next);
    }

    #[cfg(test)]
    /// How many rooms of the run (room 0 aside) are behind the player: those
    /// before the room being played, and that one once it is cleared.
    pub(crate) fn rooms_cleared(&self) -> u16 {
        let place = self.room_place();
        place.saturating_sub(1) + u16::from(self.room_cleared && place > 0)
    }

    /// Draws the rooms the run plays: the Hub, then in each chapter
    /// `chapter_rooms_played` rooms, its boss room last and the others drawn
    /// at random from the pool's playable rooms. No room is drawn twice
    /// until the pool has given every room; then it is drawn from again,
    /// leaving out the rooms the chapter already plays while it can. All ten
    /// chapters are played; unfinished boss rooms reuse an earlier playable
    /// boss arena, and unauthored chapters use the chapter data fallback.
    ///
    /// A run started further in (`--room 7 --chapter 2`, the editor's
    /// playtest) opens on its start room, first in its chapter, the chapters
    /// before it left out; started on a boss room, it opens on that boss.
    pub(crate) fn draw_room_order(&mut self, data: &GameData, random: &mut RandomState) {
        let start = self.room_id;
        let first_chapter = RoomConfig::boss_room_of(start)
            .unwrap_or(self.chapter_id)
            .clamp(1, RoomConfig::CHAPTERS);
        let playable = |id: u16| data.rooms.get(&id).is_some_and(|room| room.playable);
        let pool = data
            .pool()
            .map(|room| room.room_id)
            .filter(|id| self.playtest.authored_order || playable(*id))
            .collect::<Vec<_>>();
        let drawn = usize::from(data.gameplay.room_flow.chapter_rooms_played - 1);
        let ramp = RoomRamp::of(&pool, data);
        let mut bag = pool
            .iter()
            .copied()
            .filter(|id| *id != start)
            .collect::<Vec<_>>();
        let mut order = vec![PlannedRoom {
            room_id: RoomConfig::HUB_ID,
            chapter_id: first_chapter,
        }];
        for chapter_id in first_chapter..=RoomConfig::CHAPTERS {
            if self.playtest.authored_order && !data.chapters.contains_key(&chapter_id) {
                break;
            }
            let authored_boss = RoomConfig::boss_room_id(chapter_id);
            let boss = if self.playtest.authored_order
                || playable(authored_boss)
                || start == authored_boss
            {
                authored_boss
            } else {
                let earlier_bosses = (1..chapter_id)
                    .filter(|id| data.chapter(*id).blackout.is_none())
                    .map(RoomConfig::boss_room_id)
                    .filter(|id| playable(*id))
                    .collect::<Vec<_>>();
                earlier_bosses
                    .get(random.index(earlier_bosses.len().max(1)))
                    .copied()
                    .unwrap_or(authored_boss)
            };
            let opening = chapter_id == first_chapter;
            let mut rooms = Vec::new();
            if self.playtest.authored_order {
                rooms.clone_from(&pool);
            } else if !opening || start != authored_boss {
                if opening && RoomConfig::in_the_pool(start) {
                    rooms.push(start);
                }
                while rooms.len() < drawn && !pool.is_empty() {
                    if bag.is_empty() {
                        bag = pool
                            .iter()
                            .copied()
                            .filter(|id| !rooms.contains(id))
                            .collect();
                    }
                    if bag.is_empty() {
                        bag.clone_from(&pool);
                    }
                    let Some(room) = ramp.draw(&mut bag, rooms.len(), drawn, random) else {
                        break;
                    };
                    rooms.push(room);
                }
            }
            if self.playtest.authored_order || playable(boss) || start == boss {
                rooms.push(boss);
            }
            order.extend(rooms.into_iter().map(|room_id| PlannedRoom {
                room_id,
                chapter_id,
            }));
        }
        let place = order
            .iter()
            .position(|planned| planned.room_id == start)
            .unwrap_or_else(|| {
                // A room outside the run (the test room) is played alone.
                order.truncate(1);
                order.push(PlannedRoom {
                    room_id: start,
                    chapter_id: first_chapter,
                });
                1
            });
        self.place = u16::try_from(place).unwrap_or(u16::MAX);
        self.chapter_id = order
            .get(place)
            .map_or(first_chapter, |planned| planned.chapter_id);
        self.room_order = order;
    }

    #[cfg(test)]
    /// How many rooms of the run there are to clear, room 0 aside.
    pub(crate) fn rooms_in_the_run(&self) -> u16 {
        u16::try_from(self.room_order.len().saturating_sub(1)).unwrap_or(u16::MAX)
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

    /// The weapon the run holds: the one picked, else the first.
    pub(crate) fn held_weapon<'a>(&'a self, data: &'a GameData) -> &'a WeaponId {
        self.weapon.as_ref().unwrap_or(&data.weapons.first)
    }

    /// What the run's upgrades of the weapon it holds multiply `effect` by,
    /// each by the one before: 1 with none giving it.
    pub(crate) fn weapon_multiplier(&self, data: &GameData, effect: &str) -> f32 {
        let held = self.held_weapon(data);
        self.owned(data)
            .filter(
                |(bonus, _)| matches!(&bonus.family, BonusFamily::WeaponUpgrade(of) if of == held),
            )
            .filter_map(|(bonus, rarity)| bonus.effect(rarity, effect))
            .product()
    }

    /// The most dust the hero holds: a unit of `dust.unit` for each unit
    /// held.
    pub(crate) fn dust_capacity(&self, data: &GameData) -> f32 {
        data.gameplay.dust.unit * f32::from(self.dust_units)
    }

    /// How many whole units of dust are held: what a Release lets go.
    pub(crate) fn whole_units(&self, data: &GameData) -> u8 {
        u8::try_from((self.dust / data.gameplay.dust.unit + 0.001).floor() as i64)
            .unwrap_or(0)
            .min(self.dust_units)
    }

    /// Whether the hero holds all the dust they can.
    pub(crate) fn brimming(&self, data: &GameData) -> bool {
        self.dust >= self.dust_capacity(data) - 0.01
    }

    /// The kind of dust `slot` holds, and its level (a rarity: common is
    /// level 1), if any.
    pub(crate) fn infusion(
        &self,
        data: &GameData,
        slot: MoveSlot,
    ) -> Option<(DustKind, BonusRarity)> {
        self.owned(data).find_map(|(bonus, level)| {
            bonus
                .infusion()
                .filter(|(_, on)| *on == slot)
                .map(|(kind, _)| (kind, level))
        })
    }

    /// Whether any move of the run holds `kind`.
    pub(crate) fn holds_kind(&self, data: &GameData, kind: DustKind) -> bool {
        self.owned(data)
            .any(|(bonus, _)| bonus.infusion().is_some_and(|(held, _)| held == kind))
    }

    /// What taking the infusion `bonus` from a card of `rarity` would leave
    /// its move with: the level it holds now if it holds the same kind, the
    /// level it would be at, and the infusion of another kind it would
    /// replace. Taking the kind a move holds raises it a level, or to the
    /// card's if that is higher; another kind starts from the card's.
    pub(crate) fn infusing<'a>(
        &self,
        data: &'a GameData,
        (bonus, rarity): (&BonusConfig, BonusRarity),
    ) -> Option<(Option<BonusRarity>, BonusRarity, Option<&'a BonusConfig>)> {
        let (kind, slot) = bonus.infusion()?;
        Some(match self.infusion(data, slot) {
            Some((held, level)) if held == kind => (Some(level), level.raised().max(rarity), None),
            Some((held, _)) => (
                None,
                rarity,
                data.bonuses
                    .bonuses
                    .iter()
                    .find(|other| other.infusion() == Some((held, slot))),
            ),
            None => (None, rarity, None),
        })
    }

    /// The line over an offer's name: its rarity, and what it does with the
    /// dust or, for an infusion, the level it leaves its move at.
    pub(crate) fn offer_heading(
        &self,
        data: &GameData,
        (bonus, rarity): (&BonusConfig, BonusRarity),
    ) -> String {
        match self.infusing(data, (bonus, rarity)) {
            Some((Some(from), to, _)) => {
                format!("{rarity} - level {} to {}", from.level(), to.level()).to_uppercase()
            }
            Some((None, to, _)) => format!("{rarity} - level {}", to.level()).to_uppercase(),
            None => bonus.heading(rarity),
        }
    }

    /// What an offer does, as taking it would leave the run: an infusion
    /// written at the level it would be, and the one it would replace.
    pub(crate) fn offer_description(
        &self,
        data: &GameData,
        (bonus, rarity): (&BonusConfig, BonusRarity),
    ) -> String {
        match self.infusing(data, (bonus, rarity)) {
            Some((_, level, replaced)) => {
                let text = bonus.describe(level);
                match replaced {
                    Some(other) => format!("{text} Replaces {}.", other.name),
                    None => text,
                }
            }
            None => bonus.describe(rarity),
        }
    }

    /// Whether a bonus may be offered in a room: not a technique, which is
    /// the merchant's to sell; not one already owned (an infusion until its
    /// last level); an infusion on a move the run has; a kind's upgrade once
    /// the run holds its kind, a combo once it holds both its kinds, a
    /// weapon's upgrade only for the weapon held; and not one about critical
    /// hits before they are bought, nor a unit of dust with no room for it.
    pub(crate) fn may_be_offered(&self, data: &GameData, bonus: &BonusConfig) -> bool {
        let gives = |key: &str| {
            bonus.effects.contains_key(key)
                || bonus
                    .rarities
                    .values()
                    .any(|effects| effects.contains_key(key))
        };
        let owned = self.owned_bonuses.iter().find(|owned| owned.id == bonus.id);
        let fits = match &bonus.family {
            BonusFamily::Infusion(_, slot) => {
                let needs = &data.bonuses.infusions.slots[*slot].needs_one_of;
                owned.is_none_or(|owned| owned.rarity != BonusRarity::Legendary)
                    && (needs.is_empty() || needs.iter().any(|id| self.has_bonus(id)))
            }
            BonusFamily::KindUpgrade(kind) => self.holds_kind(data, *kind),
            BonusFamily::Combo(first, second) => {
                self.holds_kind(data, *first) && self.holds_kind(data, *second)
            }
            BonusFamily::WeaponUpgrade(weapon) => weapon == self.held_weapon(data),
            BonusFamily::Trait => true,
            BonusFamily::Technique => false,
        };
        fits && (bonus.infusion().is_some() || owned.is_none())
            && !(gives("extra_units") && self.dust_units >= data.gameplay.dust.units.most)
            && (self.critical_hits || !gives("crit_chance"))
    }

    /// Whether what a boss drops has yet to fall here, or still lies on the
    /// floor: the room's bonus waits for it to be picked up.
    pub(crate) fn awaits_boss_drops(&self) -> bool {
        self.boss_drops_left > 0
            || (self.in_a_boss_room() && self.playtest == Playtest::default() && !self.boss_dropped)
    }

    /// Whether the room being played is the last the run plays of its
    /// chapter: its boss room, whose fall clears the chapter.
    pub(crate) fn in_a_boss_room(&self) -> bool {
        self.room_place() > 0
            && !self.in_the_test_room()
            && self
                .next_room()
                .is_none_or(|next| next.chapter_id != self.chapter_id)
    }

    /// Whether the pool can still offer a choice: two bonuses. A run is
    /// longer than the bonuses are many: once it cannot, a cleared room lays
    /// no bonus and its door simply opens.
    pub(crate) fn has_offers(&self, data: &GameData) -> bool {
        data.bonuses
            .bonuses
            .iter()
            .filter(|bonus| self.may_be_offered(data, bonus))
            .count()
            >= 2
    }

    /// Takes a bonus at the rarity it was drawn at, and pays out what it
    /// gives once, the moment it is taken. An infusion raises the level of
    /// the same kind on its move, or replaces another kind there.
    pub(crate) fn take(&mut self, data: &GameData, pick: BonusPick) {
        let Some(bonus) = data.bonuses.bonus(&pick.id) else {
            self.owned_bonuses.push(pick);
            return;
        };
        if let Some((_, level, _)) = self.infusing(data, (bonus, pick.rarity)) {
            self.owned_bonuses.retain(|owned| {
                data.bonuses
                    .bonus(&owned.id)
                    .and_then(BonusConfig::infusion)
                    .is_none_or(|(_, slot)| Some(slot) != bonus.infusion().map(|(_, on)| on))
            });
            self.owned_bonuses.push(BonusPick::new(&pick.id, level));
            return;
        }
        self.owned_bonuses.push(pick.clone());
        let effect = |key| bonus.effect(pick.rarity, key).unwrap_or_default();
        self.dust_units = self
            .dust_units
            .saturating_add(u8::try_from(effect("extra_units") as i64).unwrap_or(0))
            .min(data.gameplay.dust.units.most);
        // Vigor: more health to the end of the run, filled as it is taken.
        self.max_health += effect("max_health");
        self.health += effect("max_health");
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
        self.dust_units = self
            .dust_units
            .saturating_sub(u8::try_from(effect("extra_units") as i64).unwrap_or(0))
            .max(1);
        self.dust = self.dust.min(self.dust_capacity(data));
        self.max_health -= effect("max_health");
        self.health = self.health.min(self.max_health);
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
            chapter_id: 1,
            room_order: Vec::new(),
            place: 0,
            playtest: Playtest::default(),
            weapon: None,
            weapon_asked: None,
            health: 50.0,
            max_health: 50.0,
            dust: 0.0,
            dust_units: 1,
            rerolls: 0,
            afterlives: 0,
            critical_hits: false,
            owned_bonuses: Vec::new(),
            offered_bonuses: Vec::new(),
            previous_offers: BTreeSet::new(),
            selected_choice: bonus_screen::BonusChoice::Offer(0),
            bonus_reroll_animation_remaining_s: 0.0,
            bonus_chosen_hold_remaining_s: 0.0,
            chosen_offers: Vec::new(),
            wave: 0,
            wave_wait_s: 0.0,
            arrivals: Vec::new(),
            untouched: true,
            flawless: false,
            room_cleared: false,
            boss_dropped: false,
            boss_drops_left: 0,
            way_open: false,
            world_loaded: false,
            falling_in: false,
            walked_in: false,
            skyline_slide: 0.0,
            habits: combat::BlowHabits::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn dust_is_held_in_units_and_deep_lungs_adds_one_up_to_the_most() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let unit = data.gameplay.dust.unit;
        let mut session = RunSession::default();
        assert_eq!(session.dust, 0.0, "a run starts with no dust");
        assert_eq!(
            session.dust_capacity(&data),
            unit,
            "and one unit to hold it in"
        );
        session.dust = unit * 0.9;
        assert_eq!(
            session.whole_units(&data),
            0,
            "a unit not yet full lets nothing go"
        );

        session.take(&data, BonusPick::new("deep_lungs", BonusRarity::Rare));
        assert_eq!(session.dust_capacity(&data), unit * 2.0);
        session.dust = unit * 2.0;
        assert!(session.brimming(&data));
        assert_eq!(session.whole_units(&data), 2);
        session.give_up(&data, "deep_lungs");
        assert_eq!(session.dust, unit, "what no longer fits is let go");

        // Held to the most units there are, Deep Lungs is no longer offered.
        session.dust_units = data.gameplay.dust.units.most;
        let deep_lungs = data.bonuses.bonus("deep_lungs").expect("in the pool");
        assert!(!session.may_be_offered(&data, deep_lungs));
    }

    #[test]
    fn the_dust_taken_from_the_hub_targets_stays_in_the_hub() {
        let mut session = RunSession {
            dust: 60.0,
            ..RunSession::default()
        };
        assert_eq!(session.room_id, RoomConfig::HUB_ID);
        session.move_on(PlannedRoom {
            room_id: 1,
            chapter_id: 1,
        });
        assert_eq!(session.dust, 0.0, "the run starts empty");
        session.dust = 60.0;
        session.move_on(PlannedRoom {
            room_id: 2,
            chapter_id: 1,
        });
        assert_eq!(session.dust, 60.0, "but keeps it from room to room");
    }

    #[test]
    fn an_infusion_rises_with_its_kind_and_starts_over_with_another() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let bonus = |id: &str| data.bonuses.bonus(id).expect("the bonus is in the pool");
        let mut session = RunSession::default();
        assert!(
            MoveSlot::ALL
                .iter()
                .all(|slot| session.infusion(&data, *slot).is_none()),
            "every move starts empty"
        );
        session.take(&data, BonusPick::new("fast_attack", BonusRarity::Uncommon));
        assert_eq!(
            session.infusion(&data, MoveSlot::Attack),
            Some((DustKind::Fast, BonusRarity::Uncommon)),
            "a card's rarity is the level it starts at"
        );
        assert_eq!(
            session.offer_heading(&data, (bonus("fast_attack"), BonusRarity::Common)),
            "COMMON - LEVEL 2 TO 3"
        );
        session.take(&data, BonusPick::new("fast_attack", BonusRarity::Common));
        assert_eq!(
            session.infusion(&data, MoveSlot::Attack),
            Some((DustKind::Fast, BonusRarity::Rare)),
            "the same kind again raises it a level"
        );
        session.take(&data, BonusPick::new("fast_attack", BonusRarity::Legendary));
        assert_eq!(
            session.infusion(&data, MoveSlot::Attack),
            Some((DustKind::Fast, BonusRarity::Legendary)),
            "or to the card's own, if higher"
        );
        assert!(
            !session.may_be_offered(&data, bonus("fast_attack")),
            "a move at its last level is offered no more of its kind"
        );
        assert!(session.may_be_offered(&data, bonus("quicksilver")));
        assert!(!session.may_be_offered(&data, bonus("bedrock")));

        let replacing = (bonus("heavy_attack"), BonusRarity::Uncommon);
        assert!(
            session
                .offer_description(&data, replacing)
                .ends_with("Replaces Fast Dust: Attack."),
            "{}",
            session.offer_description(&data, replacing)
        );
        session.take(&data, BonusPick::new("heavy_attack", BonusRarity::Uncommon));
        assert_eq!(
            session.infusion(&data, MoveSlot::Attack),
            Some((DustKind::Heavy, BonusRarity::Uncommon)),
            "another kind replaces it, from its own card's level"
        );
        assert!(!session.holds_kind(&data, DustKind::Fast));
        assert_eq!(
            session.owned_bonuses.len(),
            1,
            "{:?}",
            session.owned_bonuses
        );
        assert!(session.may_be_offered(&data, bonus("bedrock")));

        assert!(!session.may_be_offered(&data, bonus("crumble")));
        session.take(&data, BonusPick::new("eating_dash", BonusRarity::Common));
        assert!(
            session.may_be_offered(&data, bonus("crumble")),
            "a combo waits until both its kinds are held"
        );
        assert!(!session.may_be_offered(&data, bonus("contagion")));
    }

    #[test]
    fn a_weapon_upgrade_is_for_the_weapon_held_and_a_technique_move_for_a_technique() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let bonus = |id: &str| data.bonuses.bonus(id).expect("the bonus is in the pool");
        let mut session = RunSession::default();
        assert!(
            session.may_be_offered(&data, bonus("flurry")),
            "Hands first"
        );
        assert!(!session.may_be_offered(&data, bonus("riposte")));
        assert!(!session.may_be_offered(&data, bonus("sunder")));
        assert!(
            !session.may_be_offered(&data, bonus("grab")),
            "never a technique"
        );
        assert!(!session.may_be_offered(&data, bonus("fast_technique")));
        assert!(session.may_be_offered(&data, bonus("fast_dash")));

        session.weapon = Some("sword".parse().expect("a weapon"));
        assert!(!session.may_be_offered(&data, bonus("flurry")));
        assert!(session.may_be_offered(&data, bonus("riposte")));
        session.take(&data, BonusPick::new("riposte", BonusRarity::Rare));
        session.take(&data, BonusPick::new("flurry", BonusRarity::Legendary));
        assert!(
            (session.weapon_multiplier(&data, "parry_window_multiplier") - 1.4).abs() < 1e-5,
            "the sword's upgrade is at work"
        );
        assert_eq!(
            session.weapon_multiplier(&data, "attack_damage_multiplier"),
            1.0,
            "another weapon's is not"
        );

        session.take(&data, BonusPick::new("grab", BonusRarity::Epic));
        assert!(
            session.may_be_offered(&data, bonus("fast_technique")),
            "a technique that strikes opens its move"
        );
    }

    #[test]
    fn vigor_raises_max_health_and_fills_it() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let mut session = RunSession {
            health: 30.0,
            ..RunSession::default()
        };
        session.take(&data, BonusPick::new("vigor", BonusRarity::Rare));
        assert_eq!((session.health, session.max_health), (42.0, 62.0));
        session.give_up(&data, "vigor");
        assert_eq!((session.health, session.max_health), (42.0, 50.0));
    }

    #[test]
    fn a_run_draws_every_chapter_from_the_pool_without_repeats_and_ends_each_on_its_boss() {
        let mut data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let played = usize::from(data.gameplay.room_flow.chapter_rooms_played);
        // Every chapter's boss room playable, and a pool of twenty rooms.
        for room in data.rooms.values_mut() {
            room.playable = room.room_id <= 20 || RoomConfig::boss_room_of(room.room_id).is_some();
        }
        let mut random = RandomState(987);
        let mut drawn = BTreeSet::new();
        for _ in 0..4 {
            let mut session = RunSession::default();
            session.draw_room_order(&data, &mut random);
            let order = session.room_order.clone();
            assert_eq!(
                order.first().map(|planned| planned.room_id),
                Some(RoomConfig::HUB_ID),
                "the Hub opens the run"
            );
            assert_eq!(
                order.len(),
                usize::from(RoomConfig::CHAPTERS) * played + 1,
                "{order:?}"
            );
            let rooms = order.iter().skip(1).map(|planned| planned.room_id);
            assert_eq!(
                rooms
                    .clone()
                    .filter(|id| RoomConfig::in_the_pool(*id))
                    .take(20)
                    .collect::<BTreeSet<_>>()
                    .len(),
                20,
                "no room is played twice while the pool lasts: {order:?}"
            );
            assert!(
                rooms
                    .clone()
                    .all(|id| data.rooms.get(&id).is_some_and(|room| room.playable)),
                "only playable rooms are drawn: {order:?}"
            );
            for (place, planned) in order.iter().enumerate().skip(1) {
                let chapter_id = u8::try_from((place - 1) / played + 1).expect("a chapter");
                assert_eq!(planned.chapter_id, chapter_id, "{order:?}");
                let last = place.is_multiple_of(played);
                assert_eq!(
                    RoomConfig::boss_room_of(planned.room_id).is_some(),
                    last,
                    "each chapter ends on a boss room: {order:?}"
                );
                session.enter(*planned);
                assert_eq!(session.in_a_boss_room(), last);
            }
            assert_eq!(
                session.next_room(),
                None,
                "the last room leads out of the run"
            );
            drawn.extend(rooms);
        }
        assert!(
            drawn.len() > 2 * (played - 1),
            "the rooms drawn change from run to run"
        );
    }

    #[test]
    fn a_chapter_opens_on_its_lighter_rooms_and_draws_the_rest_flat() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let spawns = |room_id: u16| {
            data.rooms
                .get(&room_id)
                .map_or(0, |room| room.enemy_spawns.len())
        };
        let pool = data
            .pool()
            .filter(|room| room.playable)
            .map(|room| room.room_id)
            .collect::<Vec<_>>();
        let heaviest = pool.iter().copied().max_by_key(|id| spawns(*id));
        let ramped = usize::from(data.gameplay.room_flow.ramped_places);
        assert!(
            ramped > 0 && pool.len() > ramped,
            "the pool outgrows the ramp"
        );

        // The run's first pool room over many runs, against the rooms the
        // places past the ramp are given.
        let mut openings = Vec::new();
        let mut later = Vec::new();
        let mut random = RandomState(0x5241_4d50);
        for _ in 0..200 {
            let mut session = RunSession::default();
            session.draw_room_order(&data, &mut random);
            let chapter = session
                .room_order
                .iter()
                .skip(1)
                .take(usize::from(data.gameplay.room_flow.chapter_rooms_played) - 1)
                .map(|planned| planned.room_id)
                .collect::<Vec<_>>();
            let mut places = chapter.iter().map(|id| spawns(*id));
            openings.push(places.next().expect("a chapter plays rooms"));
            later.extend(places.skip(ramped - 1));
        }

        let mean =
            |counts: &[usize]| counts.iter().sum::<usize>() as f32 / counts.len().max(1) as f32;
        assert!(
            mean(&openings) < mean(&later),
            "a chapter opens lighter than it goes on: {} against {}",
            mean(&openings),
            mean(&later)
        );
        let heaviest_openings = openings
            .iter()
            .filter(|count| Some(**count) == heaviest.map(spawns))
            .count();
        assert!(
            heaviest_openings * 20 < openings.len(),
            "the pool's largest room rarely opens a chapter: {heaviest_openings} of {}",
            openings.len()
        );
    }

    #[test]
    fn a_short_pool_is_drawn_from_again_but_not_twice_in_one_chapter() {
        let mut data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let played = usize::from(data.gameplay.room_flow.chapter_rooms_played);
        // Twelve pool rooms for three chapters of nine.
        for room in data.rooms.values_mut() {
            room.playable = room.room_id <= 12 || RoomConfig::boss_room_of(room.room_id).is_some();
        }
        let mut session = RunSession::default();
        session.draw_room_order(&data, &mut RandomState(41));
        let order = &session.room_order;
        assert_eq!(order.len(), usize::from(RoomConfig::CHAPTERS) * played + 1);
        for chapter in order.iter().skip(1).collect::<Vec<_>>().chunks(played) {
            let rooms = chapter.iter().map(|planned| planned.room_id);
            assert_eq!(rooms.collect::<BTreeSet<_>>().len(), played, "{order:?}");
        }
        let all = order.iter().skip(1).map(|planned| planned.room_id);
        assert_eq!(
            all.collect::<BTreeSet<_>>().len(),
            12 + data
                .rooms
                .keys()
                .filter(|id| RoomConfig::boss_room_of(**id).is_some())
                .count(),
            "every pool room is played before one comes back: {order:?}"
        );
    }

    #[test]
    fn unfinished_chapters_reuse_playable_boss_rooms_to_reach_room_70() {
        let mut data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        data.rooms
            .get_mut(&RoomConfig::boss_room_id(3))
            .expect("chapter 3 boss room")
            .playable = false;
        let mut session = RunSession::default();
        session.draw_room_order(&data, &mut RandomState(3));
        assert_eq!(session.rooms_in_the_run(), 70);
        assert_eq!(
            session.room_order.last().map(|room| room.chapter_id),
            Some(10)
        );
        for chapter in session
            .room_order
            .iter()
            .skip(1)
            .collect::<Vec<_>>()
            .chunks(7)
        {
            let boss = chapter.last().expect("each chapter has a boss");
            // Chapters with their own playable boss always get that room.
            // Chapter 3 is disabled above, and blackout bosses are never
            // chosen as stand-ins for unfinished chapters.
            match boss.chapter_id {
                7 => assert_eq!(boss.room_id, 907),
                8 => assert_eq!(boss.room_id, 908),
                9 => assert_eq!(boss.room_id, 909),
                _ => assert!(matches!(boss.room_id, 901 | 902 | 904 | 905 | 908 | 909)),
            }
            assert!(chapter.iter().all(|room| {
                data.rooms
                    .get(&room.room_id)
                    .is_some_and(|room| room.playable)
            }));
        }
    }

    #[test]
    fn a_run_started_further_in_opens_there_in_its_chapter() {
        let mut data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        for room in data.rooms.values_mut() {
            room.playable = room.room_id != 13;
        }
        // An unplayable room, in chapter 2: chapter 1 is left out.
        let mut session = RunSession {
            room_id: 13,
            chapter_id: 2,
            ..default()
        };
        session.draw_room_order(&data, &mut RandomState(5));
        assert_eq!(session.room_place(), 1);
        assert_eq!(
            session.room_order.get(1),
            Some(&PlannedRoom {
                room_id: 13,
                chapter_id: 2
            })
        );
        assert!(
            session
                .room_order
                .iter()
                .skip(1)
                .all(|planned| planned.chapter_id >= 2)
        );
        // A boss room opens on that boss, whatever chapter was asked.
        let mut session = RunSession {
            room_id: RoomConfig::boss_room_id(1),
            chapter_id: 2,
            ..default()
        };
        session.draw_room_order(&data, &mut RandomState(5));
        assert_eq!(session.room_place(), 1);
        assert_eq!(session.chapter_id, 1);
        assert!(session.in_a_boss_room());
        assert_eq!(session.rooms_in_the_run(), 64);
        assert_eq!(
            session.next_room().map(|planned| planned.chapter_id),
            Some(2),
            "and goes on into the next chapter"
        );
        // The test room is played alone.
        let mut session = RunSession {
            room_id: RoomConfig::TEST_ROOM_ID,
            ..default()
        };
        session.draw_room_order(&data, &mut RandomState(5));
        assert_eq!(session.room_order.len(), 2);
        assert_eq!(session.next_room(), None);

        let mut session = RunSession {
            room_id: 1,
            chapter_id: 10,
            ..default()
        };
        session.draw_room_order(&data, &mut RandomState(5));
        assert_eq!(session.chapter_id, 10);
        assert_eq!(session.rooms_in_the_run(), 7);
    }
}
