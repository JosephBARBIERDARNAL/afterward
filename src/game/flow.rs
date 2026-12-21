use super::*;
use crate::game::{bonus_screen::BonusChoice, combat::DeadEnemy, impact::Impact, room_won::Won};

pub(super) fn room_clear_check(
    mut commands: Commands,
    enemies: Query<(Entity, &EnemyBody, &Transform, Option<&DeadEnemy>)>,
    data: Res<GameData>,
    (mut save, preferences): (ResMut<PlayerSave>, Res<PreferencesDir>),
    mut session: ResMut<RunSession>,
    mut sounds: ResMut<SoundQueue>,
    mut players: Query<(&mut PlayerBody, &Transform), Without<EnemyBody>>,
) {
    // The test room is never cleared: `combat::send_in_the_next_wave` starts
    // its waves over.
    if session.room_cleared || session.health <= 0.0 || session.in_the_test_room() {
        return;
    }
    if enemies
        .iter()
        .any(|(_, enemy, _, _)| enemy.health > 0.0 && !enemy.training())
    {
        return;
    }
    // A wave still to come, or an enemy of one still on its way, keeps the
    // room open: `combat::send_in_the_next_wave` brings them in.
    let Some(room) = data.rooms.get(&session.room_id) else {
        return;
    };
    if session.has_enemies(&data)
        && (!session.arrivals.is_empty()
            || room
                .enemy_spawns
                .iter()
                .any(|spawn| spawn.wave > session.wave))
    {
        return;
    }
    session.room_cleared = true;
    // A room of a run cleared counts towards how far its chapter has been
    // played, which the menus' skyline reads.
    if session.has_enemies(&data) && session.playtest == session::Playtest::default() {
        *save
            .slot_mut()
            .rooms_cleared
            .entry(u16::from(session.chapter_id))
            .or_default() += 1;
        save.write(&preferences);
    }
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
        along: Vec2::ZERO,
        hold_s: 0.0,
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
}

pub(super) fn handle_bonus_input(
    mut commands: Commands,
    resources: BonusInputResources,
    choices: Query<(Entity, &BonusChoice)>,
    mut pointer_overs: MessageReader<PointerOver>,
    mut pointer_clicks: MessageReader<PointerClick>,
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
            next_screen.set(if session.starting_bonus {
                session.starting_bonus = false;
                GameScreen::RoomIntro
            } else {
                GameScreen::Playing
            });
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
    let previous_choice = session.selected_choice;
    if let Some((_, choice, _)) =
        hovered.filter(|(_, choice, _)| *choice != BonusChoice::Reroll || can_reroll)
    {
        session.selected_choice = choice;
    } else if controls.just_pressed(GameAction::NavigateUp, &keys) {
        session.selected_choice = previous_choice.previous();
    } else if controls.just_pressed(GameAction::NavigateDown, &keys) {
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
    let chosen = if let Some((_, choice, _)) = clicked {
        choice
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
            for (entity, _) in choices
                .iter()
                .filter(|(_, choice)| **choice == BonusChoice::Reroll)
            {
                commands.entity(entity).insert(ui_motion::Shake::default());
            }
            return;
        }
        session.rerolls -= 1;
        sounds.push(SoundCue::BonusRerolled);
        session.offered_bonuses =
            draw_bonus_offers(&data, &session, &mut random, &session.previous_offers);
        session.previous_offers = session
            .offered_bonuses
            .iter()
            .map(|offer| offer.id.clone())
            .collect();
        session.bonus_reroll_animation_remaining_s =
            data.gameplay.room_flow.bonus_reroll_animation_s;
        return;
    };
    let Some(chosen_pick) = session.offered_bonuses.get(chosen_index).cloned() else {
        return;
    };
    session.chosen_offers = vec![chosen_index];
    session.take(&data, chosen_pick);
    sounds.push(SoundCue::BonusSelected);

    // The opening bonus comes before the first room, which is still to play.
    session.way_open = !session.starting_bonus;
    session.bonus_chosen_hold_remaining_s = data.gameplay.room_flow.bonus_chosen_hold_s;
    if session.bonus_chosen_hold_remaining_s <= 0.0 {
        next_screen.set(GameScreen::Playing);
    }
}

/// Whether the offers may be drawn again.
pub(super) fn reroll_available(session: &RunSession, data: &GameData) -> bool {
    session.rerolls > 0 && eligible_bonuses(data, session, &session.previous_offers).count() >= 2
}

/// The bonuses the player may still be offered in the room
/// (`RunSession::may_be_offered`), but those in `excluded`.
fn eligible_bonuses<'a>(
    data: &'a GameData,
    session: &'a RunSession,
    excluded: &'a BTreeSet<String>,
) -> impl Iterator<Item = &'a BonusConfig> {
    data.bonuses
        .bonuses
        .iter()
        .filter(|bonus| session.may_be_offered(data, bonus))
        .filter(|bonus| !excluded.contains(&bonus.id))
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
    crossing.leave_chapter(session.chapter_id);
    let Some(next) = session
        .next_room()
        .filter(|next| data.rooms.contains_key(&next.room_id))
    else {
        timer.0 = Timer::from_seconds(data.gameplay.room_flow.run_end_fade_s, TimerMode::Once);
        next_screen.set(GameScreen::TransitioningOut);
        return;
    };
    session.move_on(next);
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

/// Draws the bonus screen's offers: three different bonuses, each at one
/// of its rarities, one of them always about a move (an infusion, new or
/// raising the level its move holds) and the others of any other family,
/// as long as there is enough of each left to take.
/// Every version of every eligible bonus is a ticket weighing its rarity's
/// weight, so commons come up often and legendaries rarely; a boss room, and
/// a room cleared untouched, weigh every version above common heavier still.
pub(super) fn draw_bonus_offers(
    data: &GameData,
    session: &RunSession,
    random: &mut RandomState,
    excluded: &BTreeSet<String>,
) -> Vec<BonusPick> {
    let untouched = data.gameplay.room_flow.untouched.rarer_weight_multiplier;
    let mut tickets = eligible_bonuses(data, session, excluded)
        .flat_map(|bonus| {
            let rarer = session.flawless || session.in_a_boss_room();
            bonus.rarities.keys().map(move |rarity| {
                let lean = if rarer && *rarity != BonusRarity::Common {
                    untouched
                } else {
                    1
                };
                let weight = data.bonuses.rarities[*rarity].weight * lean;
                (
                    (
                        BonusPick::new(&bonus.id, *rarity),
                        bonus.id.as_str(),
                        bonus.infusion().is_some(),
                    ),
                    weight,
                )
            })
        })
        .collect::<Vec<_>>();
    let mut offers = Vec::with_capacity(BonusChoice::OFFERS);
    while offers.len() < BonusChoice::OFFERS && !tickets.is_empty() {
        // The first is drawn among the infusions, so one offer is always
        // about a move, and the others among the rest, which the many
        // infusions would otherwise crowd out.
        let wanted = offers.is_empty();
        let either = !tickets
            .iter()
            .any(|((.., infusion), _)| *infusion == wanted);
        let open = |ticket: &((BonusPick, &str, bool), u32)| either || ticket.0.2 == wanted;
        let total = tickets
            .iter()
            .filter(|ticket| open(ticket))
            .map(|(_, weight)| weight)
            .sum::<u32>() as usize;
        let mut drawn = random.index(total.max(1)) as u32;
        let index = tickets
            .iter()
            .position(|ticket| {
                if !open(ticket) {
                    return false;
                }
                let landed = drawn < ticket.1;
                drawn -= if landed { 0 } else { ticket.1 };
                landed
            })
            .unwrap_or(0);
        let ((pick, id, _), _) = tickets.swap_remove(index);
        // A bonus is offered once, at the one rarity drawn.
        tickets.retain(|((_, other, _), _)| *other != id);
        offers.push(pick);
    }
    // The infusion stands in any of the three places.
    let turn = random.index(offers.len().max(1));
    offers.rotate_left(turn);
    offers
}

#[derive(Resource)]
pub(crate) struct PhaseTimer(pub(crate) Timer);

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// The family a bonus is of, without what it is about.
    fn family_of(data: &GameData, id: &str) -> &'static str {
        match data.bonuses.bonus(id).expect("in the pool").family {
            BonusFamily::Infusion(..) => "infusion",
            BonusFamily::KindUpgrade(_) => "kind upgrade",
            BonusFamily::Combo(..) => "combo",
            BonusFamily::WeaponUpgrade(_) => "weapon upgrade",
            BonusFamily::Trait => "trait",
            BonusFamily::Technique => "technique",
        }
    }

    #[test]
    fn a_room_offers_one_infusion_and_every_family_the_run_holds_the_way_to() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let mut session = RunSession {
            room_id: 3,
            critical_hits: true,
            ..default()
        };
        session.take(&data, BonusPick::new("fast_attack", BonusRarity::Common));
        session.take(&data, BonusPick::new("eating_slam", BonusRarity::Rare));
        let mut random = RandomState(7);
        let mut families = BTreeSet::new();
        let mut seen = BTreeSet::new();
        for _ in 0..300 {
            let offers = draw_bonus_offers(&data, &session, &mut random, &BTreeSet::new());
            assert_eq!(
                offers
                    .iter()
                    .filter(|offer| family_of(&data, &offer.id) == "infusion")
                    .count(),
                1,
                "one offer is an infusion, the others the rest: {offers:?}"
            );
            for offer in offers {
                families.insert(family_of(&data, &offer.id));
                seen.insert(offer.id);
            }
        }
        assert_eq!(
            families,
            BTreeSet::from([
                "infusion",
                "kind upgrade",
                "combo",
                "weapon upgrade",
                "trait"
            ]),
            "every family but the techniques comes up"
        );
        for (id, offered, why) in [
            (
                "contagion",
                true,
                "a combo whose kinds are both held comes up",
            ),
            ("crumble", false, "a combo waits for both its kinds"),
            ("gnawing", true, "a kind's upgrade comes up once it is held"),
            ("bedrock", false, "a kind's upgrade waits for the kind"),
            ("flurry", true, "the upgrades of the weapon held come up"),
            ("riposte", false, "another weapon's never do"),
            (
                "fast_technique",
                false,
                "a technique's move waits for a technique",
            ),
        ] {
            assert_eq!(seen.contains(id), offered, "{id}: {why}");
        }
    }

    #[test]
    fn a_boss_room_and_an_untouched_clear_lean_on_the_rarer_offers() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let mut random = RandomState(99);
        let mut rarer_share = |session: &RunSession| {
            let mut rarer = 0;
            for _ in 0..400 {
                rarer += draw_bonus_offers(&data, session, &mut random, &BTreeSet::new())
                    .iter()
                    .filter(|offer| offer.rarity >= BonusRarity::Rare)
                    .count();
            }
            rarer
        };
        let mut session = RunSession {
            room_id: 3,
            ..default()
        };
        let plain = rarer_share(&session);
        session.flawless = true;
        let untouched = rarer_share(&session);
        session.flawless = false;
        session.room_id = RoomConfig::boss_room_id(1);
        session.draw_room_order(&data, &mut RandomState(5));
        assert!(session.in_a_boss_room());
        let boss = rarer_share(&session);
        assert!(
            untouched > plain * 11 / 10 && boss > plain * 11 / 10,
            "rares and above: {plain} plain, {untouched} untouched, {boss} in a boss room"
        );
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
