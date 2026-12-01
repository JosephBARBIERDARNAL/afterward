use super::*;
use crate::game::{
    bonus_screen::BonusChoice,
    combat::DeadEnemy,
    impact::Impact,
    room_won::Won,
    touch::{Spot, Touch},
};

pub(super) fn room_clear_check(
    mut commands: Commands,
    enemies: Query<(Entity, &EnemyBody, &Transform, Option<&DeadEnemy>)>,
    data: Res<GameData>,
    mut session: ResMut<RunSession>,
    mut sounds: ResMut<SoundQueue>,
    mut players: Query<(&mut PlayerBody, &Transform), Without<EnemyBody>>,
) {
    // The test room is never cleared: `combat::send_in_the_next_wave` starts
    // its waves over.
    if session.room_cleared || session.health <= 0.0 || session.in_the_test_room() {
        return;
    }
    if enemies.iter().any(|(_, enemy, _, _)| enemy.health > 0.0) {
        return;
    }
    // A wave still to come keeps the room open: `combat::send_in_the_next_wave`
    // brings it in.
    let Some(room) = data.rooms.get(&session.room_id) else {
        return;
    };
    if session.has_enemies(&data)
        && room
            .enemy_spawns
            .iter()
            .any(|spawn| spawn.wave > session.wave)
    {
        return;
    }
    session.room_cleared = true;
    // A fight won without a wound is paid for: see `draw_bonus_offers`.
    session.flawless = session.untouched && session.has_enemies(&data);
    session.offered_bonuses.clear();
    // A cleared room gives the player all their health back, under the
    // healing glow when there was any to give.
    let player_at = players
        .single()
        .ok()
        .map(|(_, transform)| transform.translation.truncate());
    if session.health < session.max_health {
        session.health = session.max_health;
        if let Ok((mut player, _)) = players.single_mut() {
            player.start_action(
                PlayerAction::Healing,
                data.player_animations.clips.healing.duration_s(),
            );
        }
    }
    // A room authored without enemies (the opening room 0) has nothing to
    // clear: its bonus item is simply there from the start.
    if !session.has_enemies(&data) {
        return;
    }
    // The win is played out in the room (`room_won`): the last body to fall,
    // the one whose corpse has the most of its time left, is where it starts,
    // and its light streams to where the item will stand, or into the player
    // when the room lays none: they are carried on from where they stand.
    let last = enemies
        .iter()
        .filter_map(|(entity, enemy, transform, dead)| {
            dead.map(|dead| (entity, enemy.hurtbox(transform).center(), dead))
        })
        .max_by(|(_, _, a), (_, _, b)| a.timer.remaining().cmp(&b.timer.remaining()));
    let from = last.map_or_else(|| player_at.unwrap_or_default(), |(_, middle, _)| middle);
    let to_h = if session.has_offers(&data) {
        let item = &data.gameplay.room_flow.bonus_pickup;
        Vec2::new(room.bonus.x_h, room.bonus.y_h + item.height_h / 2.0)
    } else {
        player_at.unwrap_or(from) / H_WORLD_UNITS
    };
    let won = &data.gameplay.moments.room_won;
    commands.spawn((
        Won::new(
            last.map(|(entity, _, _)| entity),
            from,
            to_h * H_WORLD_UNITS,
        ),
        RoomEntity,
    ));
    commands.spawn(Impact {
        freeze_s: won.freeze_s,
        shake_h: won.shake_h,
    });
    sounds.push(SoundCue::RoomClear);
}

#[derive(SystemParam)]
pub(super) struct BonusInputResources<'w> {
    time: Res<'w, Time>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    controls: Res<'w, ControlBindings>,
    data: Res<'w, GameData>,
    random: ResMut<'w, RandomState>,
    session: ResMut<'w, RunSession>,
    next_screen: ResMut<'w, NextState<GameScreen>>,
    sounds: ResMut<'w, SoundQueue>,
    tallies: MessageWriter<'w, Tally>,
}

pub(super) fn handle_bonus_input(
    resources: BonusInputResources,
    choices: Query<(Entity, &BonusChoice)>,
    mut pointer_overs: MessageReader<PointerOver>,
    mut pointer_clicks: MessageReader<PointerClick>,
    mut touches: MessageWriter<Touch>,
) {
    let BonusInputResources {
        time,
        keys,
        controls,
        data,
        mut random,
        mut session,
        mut next_screen,
        mut sounds,
        mut tallies,
    } = resources;
    let hovered = pointer_overs
        .read()
        .filter_map(|over| {
            choices
                .get(over.entity)
                .ok()
                .map(|(entity, choice)| (entity, *choice, over.pointer.position))
        })
        .last();
    let clicked = pointer_clicks
        .read()
        .filter(|click| click.button == PointerButton::Primary)
        .filter_map(|click| {
            choices
                .get(click.entity)
                .ok()
                .map(|(entity, choice)| (entity, *choice, click.pointer.position))
        })
        .last();
    // A bonus has been chosen and the screen is only still up for the spark
    // to land on the box that was pressed; nothing else is listened to.
    if session.bonus_chosen_hold_remaining_s > 0.0 {
        session.bonus_chosen_hold_remaining_s =
            (session.bonus_chosen_hold_remaining_s - time.delta_secs().min(0.05)).max(0.0);
        if session.bonus_chosen_hold_remaining_s <= 0.0 {
            next_screen.set(GameScreen::Playing);
        }
        return;
    }
    let was_animating = session.bonus_reroll_animation_remaining_s > 0.0;
    session.bonus_reroll_animation_remaining_s =
        (session.bonus_reroll_animation_remaining_s - time.delta_secs().min(0.05)).max(0.0);
    if was_animating && session.bonus_reroll_animation_remaining_s > 0.0 {
        return;
    }
    if was_animating {
        session.selected_choice = BonusChoice::Offer(0);
    }

    let can_reroll = reroll_available(&session, &data);
    let techniques = session.choosing_techniques(&data);
    let previous_choice = session.selected_choice;
    if let Some((_, choice, _)) =
        hovered.filter(|(_, choice, _)| *choice != BonusChoice::Reroll || can_reroll)
    {
        session.selected_choice = choice;
    } else if controls.just_pressed(GameAction::NavigateUp, &keys)
        // A choice of techniques stands in a row.
        || (techniques && controls.just_pressed(GameAction::MoveLeft, &keys))
    {
        session.selected_choice = previous_choice.previous();
    } else if controls.just_pressed(GameAction::NavigateDown, &keys)
        || (techniques && controls.just_pressed(GameAction::MoveRight, &keys))
    {
        session.selected_choice = previous_choice.next(can_reroll);
    }
    // Fewer than three left to offer: the focus stops at the last.
    if let BonusChoice::Offer(index) = session.selected_choice
        && index >= session.offered_bonuses.len()
    {
        session.selected_choice =
            BonusChoice::Offer(session.offered_bonuses.len().saturating_sub(1));
    }
    if session.selected_choice != previous_choice {
        sounds.push(SoundCue::UiMove);
    }
    // The brackets snap onto the box the focus reached.
    if session.selected_choice != previous_choice {
        touches.write_batch(
            choices
                .iter()
                .find(|(_, choice)| **choice == session.selected_choice)
                .map(|(entity, _)| Touch::Lock(entity)),
        );
    }

    // Pressing a box throws a spark on it: where the click landed, or in its
    // middle for a key.
    let mut strike = |choice: BonusChoice| {
        let spot = clicked.map(|(_, _, at)| Spot::Pointer(at)).or_else(|| {
            choices
                .iter()
                .find(|(_, pressed)| **pressed == choice)
                .map(|(entity, _)| Spot::Middle(entity))
        });
        touches.write_batch(spot.map(Touch::Strike));
    };

    let chosen = if let Some((_, choice, _)) = clicked {
        choice
    } else if controls.just_pressed(GameAction::RerollBonus, &keys) {
        BonusChoice::Reroll
    } else if let Some(index) = BonusChoice::KEYS
        .iter()
        .position(|action| controls.just_pressed(*action, &keys))
    {
        BonusChoice::Offer(index)
    } else if controls.just_pressed(GameAction::Interact, &keys)
        || controls.just_pressed(GameAction::Confirm, &keys)
    {
        session.selected_choice
    } else {
        return;
    };
    let BonusChoice::Offer(chosen_index) = chosen else {
        if !can_reroll {
            sounds.push(SoundCue::UiInvalid);
            return;
        }
        session.rerolls -= 1;
        strike(BonusChoice::Reroll);
        sounds.push(SoundCue::BonusRerolled);
        session.offered_bonuses =
            draw_bonus_offers(&data, &session, &mut random, &session.previous_offers);
        session.previous_offers = session
            .offered_bonuses
            .iter()
            .map(|offer| offer.id.clone())
            .collect();
        tallies.write(Tally::Offered(
            session.previous_offers.iter().cloned().collect(),
        ));
        session.bonus_reroll_animation_remaining_s =
            data.gameplay.room_flow.bonus_reroll_animation_s;
        return;
    };
    let Some(chosen_pick) = session.offered_bonuses.get(chosen_index).cloned() else {
        return;
    };
    session.chosen_offers = vec![chosen_index];
    tallies.write(Tally::Picked(chosen_pick.clone()));
    session.take(&data, chosen_pick);
    strike(chosen);
    sounds.push(SoundCue::BonusSelected);

    session.way_open = true;
    session.bonus_chosen_hold_remaining_s = data.gameplay.room_flow.bonus_chosen_hold_s;
    if session.bonus_chosen_hold_remaining_s <= 0.0 {
        next_screen.set(GameScreen::Playing);
    }
}

/// Whether the offers may be drawn again: never a choice of techniques,
/// which is the boss's to give.
pub(super) fn reroll_available(session: &RunSession, data: &GameData) -> bool {
    !session.choosing_techniques(data)
        && session.rerolls > 0
        && eligible_bonuses(data, session, &session.previous_offers).count() >= 2
}

/// The bonuses the player may still be offered in the room: not already
/// owned, of the room's offer, and not in `excluded`.
fn eligible_bonuses<'a>(
    data: &'a GameData,
    session: &'a RunSession,
    excluded: &'a BTreeSet<String>,
) -> impl Iterator<Item = &'a BonusConfig> {
    data.bonuses
        .bonuses
        .iter()
        .filter(|bonus| session.offered_here(data, bonus))
        .filter(|bonus| session.may_be_offered(data, bonus))
        .filter(|bonus| !excluded.contains(&bonus.id))
}

pub(super) fn start_boss_intro(data: Res<GameData>, mut timer: ResMut<PhaseTimer>) {
    timer.0 = Timer::from_seconds(
        data.gameplay.room_flow.boss_intro_duration_s,
        TimerMode::Once,
    );
}

pub(super) fn update_boss_intro(
    time: Res<Time>,
    mut timer: ResMut<PhaseTimer>,
    mut next_screen: ResMut<NextState<GameScreen>>,
) {
    timer.0.tick(time.delta());
    if timer.0.is_finished() {
        next_screen.set(GameScreen::Playing);
    }
}

pub(super) fn update_room_transition(
    time: Res<Time>,
    data: Res<GameData>,
    mut session: ResMut<RunSession>,
    mut crossing: ResMut<Crossing>,
    mut timer: ResMut<PhaseTimer>,
    mut next_screen: ResMut<NextState<GameScreen>>,
) {
    timer.0.tick(time.delta());
    if !timer.0.is_finished() {
        return;
    }
    if let Some(room) = data.rooms.get(&session.room_id) {
        crossing.leave_chapter(room.chapter_id);
    }
    let next_room_id = session.next_room_id();
    if !data.rooms.contains_key(&next_room_id) {
        timer.0 = Timer::from_seconds(data.gameplay.room_flow.run_end_fade_s, TimerMode::Once);
        next_screen.set(GameScreen::TransitioningOut);
        return;
    }
    session.world_loaded = false;
    session.way_open = false;
    session.hardier = false;
    session.room_cleared = false;
    session.room_id = next_room_id;
    next_screen.set(GameScreen::RoomLoading);
}

pub(super) fn update_room_transition_fade_out(
    time: Res<Time>,
    session: Res<RunSession>,
    mut timer: ResMut<PhaseTimer>,
    mut next_screen: ResMut<NextState<GameScreen>>,
) {
    timer.0.tick(time.delta());
    if !timer.0.is_finished() {
        return;
    }
    next_screen.set(if session.way_open {
        GameScreen::Complete
    } else {
        GameScreen::RoomIntro
    });
}

/// Draws the bonus screen's offers: three different bonuses, every path
/// mixed (but techniques, which only a boss's room offers), each at one of
/// its rarities. Every version of every eligible bonus is a ticket weighing
/// its rarity's weight, so commons come up often and legendaries rarely; a
/// room cleared untouched weighs every version above common heavier still,
/// and a bonus that works with the build owned weighs heavier whatever its
/// rarity.
pub(super) fn draw_bonus_offers(
    data: &GameData,
    session: &RunSession,
    random: &mut RandomState,
    excluded: &BTreeSet<String>,
) -> Vec<BonusPick> {
    let untouched = data.gameplay.room_flow.untouched.rarer_weight_multiplier;
    // The Threshold offers one bonus of each of its paths, all at its rarity:
    // the run's first choice is the direction its build takes.
    let threshold =
        (session.room_id == RoomConfig::THRESHOLD_ID).then_some(&data.gameplay.room_flow.threshold);
    let mut tickets = eligible_bonuses(data, session, excluded)
        .filter(|bonus| threshold.is_none_or(|threshold| threshold.paths.contains(&bonus.path)))
        .flat_map(|bonus| {
            // What works with the build weighs heavier, and so does a power
            // the run already holds, so a build can take shape.
            let synergy = if session.works_with_the_build(data, bonus) {
                data.bonuses.synergy.weight_multiplier
            } else {
                1
            } * if BonusPath::POWERS.contains(&bonus.path)
                && session.holds_path(data, bonus.path)
            {
                data.bonuses.paths.owned_weight
            } else {
                1
            };
            bonus
                .rarities
                .keys()
                .filter(move |rarity| {
                    threshold.is_none_or(|threshold| threshold.rarity == **rarity)
                })
                .map(move |rarity| {
                    let lean = if session.flawless && *rarity != BonusRarity::Common {
                        untouched
                    } else {
                        1
                    };
                    let weight = data.bonuses.rarities[*rarity].weight * lean * synergy;
                    (
                        (
                            BonusPick::new(&bonus.id, *rarity),
                            bonus.id.as_str(),
                            bonus.path,
                        ),
                        weight,
                    )
                })
        })
        .collect::<Vec<_>>();
    let mut offers = Vec::with_capacity(BonusChoice::KEYS.len());
    while offers.len() < BonusChoice::KEYS.len() && !tickets.is_empty() {
        let total = tickets.iter().map(|(_, weight)| weight).sum::<u32>() as usize;
        let mut drawn = random.index(total.max(1)) as u32;
        let index = tickets
            .iter()
            .position(|(_, weight)| {
                let landed = drawn < *weight;
                drawn -= if landed { 0 } else { *weight };
                landed
            })
            .unwrap_or(0);
        let ((pick, kind, path), _) = tickets.swap_remove(index);
        // A bonus is offered once, at the one rarity drawn, and at the
        // Threshold a path once.
        tickets.retain(|((_, other, other_path), _)| {
            *other != kind && (threshold.is_none() || *other_path != path)
        });
        offers.push(pick);
    }
    offers
}

#[derive(Resource)]
pub(crate) struct PhaseTimer(pub(crate) Timer);

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn a_room_mixes_every_path_and_only_a_boss_room_offers_techniques() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let mut session = RunSession {
            room_id: 3,
            owned_bonuses: vec![
                BonusPick::new("static_fists", BonusRarity::Common),
                BonusPick::new("kindling", BonusRarity::Rare),
            ],
            ..default()
        };
        let mut random = RandomState(7);
        let mut paths = BTreeSet::new();
        let mut seen = BTreeSet::new();
        for _ in 0..300 {
            for offer in draw_bonus_offers(&data, &session, &mut random, &BTreeSet::new()) {
                let bonus = data.bonuses.bonus(&offer.id).expect("in the pool");
                assert_ne!(bonus.path, BonusPath::Technique, "{}", bonus.id);
                paths.insert(bonus.path);
                seen.insert(offer.id);
            }
        }
        for path in BonusPath::POWERS.into_iter().chain([BonusPath::Body]) {
            assert!(paths.contains(&path), "{path:?} comes up");
        }
        assert!(
            seen.contains("plasma"),
            "a duo whose powers are both held comes up"
        );
        assert!(
            !seen.contains("fire_techniques"),
            "a power on the techniques waits for one"
        );
        session.room_id = 10;
        for offer in draw_bonus_offers(&data, &session, &mut random, &BTreeSet::new()) {
            let bonus = data.bonuses.bonus(&offer.id).expect("in the pool");
            assert_eq!(
                bonus.path,
                BonusPath::Technique,
                "a boss's room offers techniques"
            );
        }
    }

    #[test]
    fn the_threshold_offers_one_bonus_of_each_path_at_its_rarity() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let threshold = &data.gameplay.room_flow.threshold;
        let session = RunSession {
            room_id: RoomConfig::THRESHOLD_ID,
            ..default()
        };
        let mut random = RandomState(3);
        for _ in 0..100 {
            let offers = draw_bonus_offers(&data, &session, &mut random, &BTreeSet::new());
            let paths = offers
                .iter()
                .filter_map(|offer| data.bonuses.bonus(&offer.id))
                .map(|bonus| bonus.path)
                .collect::<BTreeSet<_>>();
            assert_eq!(paths, threshold.paths.iter().copied().collect());
            assert!(offers.iter().all(|offer| offer.rarity == threshold.rarity));
        }
    }

    #[test]
    fn the_draw_offers_three_different_bonuses_and_leans_on_the_common_ones() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let session = RunSession {
            room_id: 1,
            ..default()
        };
        let mut random = RandomState(12345);
        let mut drawn = BTreeMap::<BonusRarity, usize>::new();
        for _ in 0..500 {
            let offers = draw_bonus_offers(&data, &session, &mut random, &BTreeSet::new());
            assert_eq!(offers.len(), 3);
            assert_eq!(
                offers
                    .iter()
                    .map(|offer| &offer.id)
                    .collect::<BTreeSet<_>>()
                    .len(),
                3,
                "a draw never offers the same bonus twice"
            );
            for offer in offers {
                assert!(
                    data.bonuses
                        .bonus(&offer.id)
                        .is_some_and(|bonus| bonus.rarities.contains_key(&offer.rarity)),
                    "a bonus is offered at one of its own rarities"
                );
                *drawn.entry(offer.rarity).or_default() += 1;
            }
        }
        let count = |rarity: BonusRarity| drawn.get(&rarity).copied().unwrap_or(0);
        assert!(
            count(BonusRarity::Common) > count(BonusRarity::Rare),
            "commons come up more often than rares: {drawn:?}"
        );
        assert!(
            count(BonusRarity::Rare) > count(BonusRarity::Epic),
            "rares come up more often than epics: {drawn:?}"
        );
        assert!(
            count(BonusRarity::Epic) > count(BonusRarity::Legendary),
            "epics come up more often than legendaries: {drawn:?}"
        );
    }
}
