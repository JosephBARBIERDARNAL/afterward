use super::*;

#[test]
fn bonus_shortcuts_do_nothing_and_confirm_still_selects() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.defeat_enemies();
    game.take_bonus();
    let offers = game.session().offered_bonuses.clone();
    let rerolls = game.session().rerolls;
    // What the opening bonus left behind.
    let chosen = game.session().chosen_offers.clone();
    let owned = game.session().owned_bonuses.clone();
    for key in [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::KeyR,
    ] {
        game.tap(key);
        assert_eq!(game.screen(), GameScreen::Bonus);
        assert_eq!(game.session().offered_bonuses, offers);
        assert_eq!(game.session().rerolls, rerolls);
        assert_eq!(game.session().chosen_offers, chosen);
        assert_eq!(game.session().owned_bonuses, owned);
    }
    game.choose_bonus(1);
    assert_eq!(game.session().chosen_offers, [1]);
}
use crate::game::bonus_screen::BonusChoice;

/// A cleared room's item stands with no aura round it, and standing on it
/// does not take it: the camera keeps its view and the prompt names the key.
#[test]
fn standing_by_the_item_shows_the_key_that_takes_it() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.defeat_enemies();
    game.wait_for_the_clear(3.0);
    let mut waited_s = 0.0;
    let items = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<(), With<BonusPickup>>()
            .iter(world)
            .count()
    };
    while items(&mut game) == 0 {
        assert!(waited_s < 5.0, "the item should stand");
        game.app.update();
        waited_s += FRAME_S;
    }
    let world = game.app.world_mut();
    assert_eq!(
        world
            .query_filtered::<(), (With<BonusPickup>, With<GlowAttached>)>()
            .iter(world)
            .count(),
        0,
        "with no aura round it"
    );
    let spot = game
        .data()
        .rooms
        .get(&game.session().room_id)
        .expect("the room is in the data")
        .bonus;
    let world = game.app.world_mut();
    for mut transform in world
        .query_filtered::<&mut Transform, With<PlayerBody>>()
        .iter_mut(world)
    {
        transform.translation.x = spot.x_h * H_WORLD_UNITS;
        transform.translation.y = (spot.y_h + 0.5) * H_WORLD_UNITS;
    }
    game.run_seconds(0.5);
    assert_eq!(
        game.screen(),
        GameScreen::Playing,
        "standing does not take it"
    );
    assert_eq!(
        game.app.world().resource::<CameraFocus>().zoom,
        1.0,
        "the camera keeps its view while something is in reach"
    );
    assert_eq!(
        prompt(&mut game),
        Some(String::from("take")),
        "the prompt at the bottom of the screen names the key that takes it"
    );
}

#[test]
fn the_item_opens_on_the_bonus_screen_and_shatters_once_a_bonus_is_chosen() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.defeat_enemies();
    game.take_bonus();
    // The screen opens at once, the item still standing idle behind it.
    let items = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<(), With<BonusPickup>>()
            .iter(world)
            .count()
    };
    assert_eq!(items(&mut game), 1, "the item waits behind the screen");
    assert_eq!(game.app.world().resource::<CameraFocus>().zoom, 1.0);

    // A bonus chosen, the room handed back, the item opens: the camera
    // closes on it as it charges up, and it is gone once it has shattered.
    game.choose_bonus(0);
    game.wait_for_screen(GameScreen::Playing, 2.0);
    let opening = &game.data().gameplay.moments.bonus_opening;
    let empowered_s = game.data().player_animations.clips.empowered.duration_s();
    let (charge_s, total_s) = (
        opening.duration_s,
        opening.duration_s + opening.settle_s.max(empowered_s),
    );
    game.run_seconds(charge_s * 0.9);
    let zoom = game.app.world().resource::<CameraFocus>().zoom;
    assert!(zoom > 1.2, "the camera closed on the item: {zoom}");
    assert_eq!(items(&mut game), 1, "still charging up");
    // It shatters, and the player takes in what it held.
    game.run_seconds(charge_s * 0.1 + 0.05);
    let world = game.app.world_mut();
    let action = world
        .query::<&PlayerBody>()
        .single(world)
        .expect("one player")
        .action;
    assert_eq!(action, Some(PlayerAction::Empowered));
    game.run_seconds(total_s - charge_s - 0.05 + 0.1);
    assert_eq!(items(&mut game), 0, "the item shattered");

    // The camera then lets go and stands at its usual view.
    game.run_seconds(1.5);
    assert_eq!(game.app.world().resource::<CameraFocus>().zoom, 1.0);
    let world = game.app.world_mut();
    let projection = world
        .query_filtered::<&Projection, With<RoomCamera>>()
        .single(world)
        .expect("one camera");
    assert!(
        matches!(projection, Projection::Orthographic(view) if (view.scale - 1.0).abs() < f32::EPSILON)
    );
}

#[test]
fn a_reroll_replaces_every_offer_and_the_keyboard_picks_the_second() {
    let mut game = HeadlessGame::new();
    game.start_run();
    // Rerolls are only bought at the merchant.
    game.app.world_mut().resource_mut::<RunSession>().rerolls = 3;
    game.defeat_enemies();
    game.take_bonus();
    let first_offers = game.session().offered_bonuses.clone();
    let rerolls = game.session().rerolls;

    for _ in 0..3 {
        game.tap(KeyCode::ArrowDown);
    }
    game.tap(KeyCode::Enter);
    let second_offers = game.session().offered_bonuses.clone();
    assert_eq!(game.session().rerolls, rerolls - 1);
    assert_eq!(first_offers.len(), 3, "a bonus item offers three bonuses");
    // A reroll draws from what the first three left, which is still a choice.
    assert!((2..=3).contains(&second_offers.len()));
    assert!(
        second_offers
            .iter()
            .all(|offer| first_offers.iter().all(|first| first.id != offer.id)),
        "a reroll offers new bonuses only: {first_offers:?} -> {second_offers:?}"
    );
    assert!(
        first_offers.iter().chain(&second_offers).all(|offer| game
            .data()
            .bonuses
            .bonus(&offer.id)
            .is_some_and(|bonus| bonus.rarities.contains_key(&offer.rarity))),
        "every offer is a bonus of the pool, at one of its rarities"
    );

    // Selection waits for the reroll animation, then Down + Enter picks the
    // second offer.
    let animation_s = game.data().gameplay.room_flow.bonus_reroll_animation_s;
    game.run_seconds(animation_s + 0.1);
    game.tap(KeyCode::ArrowDown);
    assert_eq!(game.session().selected_choice, BonusChoice::Offer(1));
    game.tap(KeyCode::Enter);
    // The choice holds the screen up for a moment, with a spark thrown on
    // the box that was pressed; it goes with the screen.
    assert_eq!(game.screen(), GameScreen::Bonus);

    game.wait_for_screen(GameScreen::Playing, 2.0);
    assert_eq!(
        game.session().owned_bonuses.last(),
        second_offers.get(1),
        "picking the second offer adds it to the build"
    );
}

/// The words the focused offer leans on are explained in boxes at the bottom
/// right, and they follow the focus to the next offer.
#[test]
fn the_focused_offer_is_explained_at_the_bottom_right() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.defeat_enemies();
    game.take_bonus();
    // The title of each box, in the order the column stands them: a box
    // is titled with what it explains, under the demo of a term that has one.
    let glossed = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        let column = world
            .query_filtered::<Entity, With<Glossary>>()
            .single(world)
            .expect("the glossary column is laid at startup");
        let children = |entity: Entity| {
            world
                .get::<Children>(entity)
                .map(|children| children.to_vec())
                .unwrap_or_default()
        };
        children(column)
            .into_iter()
            .map(|card| {
                // Under the demo a term may play above it.
                children(card)
                    .into_iter()
                    .find_map(|child| world.get::<Text>(child))
                    .expect("a box has a title")
                    .0
                    .trim()
                    .to_owned()
            })
            .collect::<Vec<_>>()
    };
    let expected = |game: &HeadlessGame, index: usize| {
        let data = game.data();
        let offer = game
            .session()
            .offered_bonuses
            .get(index)
            .expect("the offer is on show");
        let bonus = data
            .bonuses
            .bonus(&offer.id)
            .expect("every offer is a bonus of the pool");
        data.bonuses
            .explain(&bonus.describe(offer.rarity), &bonus.id)
            .into_iter()
            .take(4)
            .map(|explanation| match explanation {
                crate::data::Explanation::Term(term) => term.term.clone(),
                crate::data::Explanation::Bonus(named) => named.name.clone(),
            })
            .collect::<Vec<_>>()
    };

    let first = expected(&game, 0);
    assert_eq!(glossed(&mut game), first, "the first offer is explained");
    game.tap(KeyCode::ArrowDown);
    let second = expected(&game, 1);
    assert_eq!(glossed(&mut game), second, "the boxes follow the focus");

    game.choose_bonus(0);
    game.wait_for_screen(GameScreen::Playing, 3.0);
    assert!(
        glossed(&mut game).is_empty(),
        "and go with the bonus screen"
    );
}

/// Tab opens the build window over the paused room, listing every bonus the
/// run owns; the arrows walk it, and Tab or Escape goes back to the fight.
#[test]
fn the_build_window_lists_the_run_and_closes_with_its_key_or_escape() {
    let mut game = HeadlessGame::new();
    game.start_run();
    // The Hub pays out no bonus: the run is handed one to list.
    let first = game
        .data()
        .bonuses
        .bonuses
        .iter()
        .find_map(|bonus| Some(BonusPick::new(&bonus.id, *bonus.rarities.keys().next()?)))
        .expect("a bonus to hold");
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .owned_bonuses
        .push(first);
    let owned = game.session().owned_bonuses.len();

    game.tap(KeyCode::Tab);
    assert_eq!(game.screen(), GameScreen::Build);
    let chips = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world.query::<&BuildChip>().iter(world).count()
    };
    assert_eq!(chips(&mut game), owned, "one chip per owned bonus");
    let focus = |game: &HeadlessGame| game.app.world().resource::<BuildFocus>().index;
    assert_eq!(focus(&game), 0, "the window opens on its first bonus");

    game.tap(KeyCode::Tab);
    assert_eq!(game.screen(), GameScreen::Playing, "its own key closes it");

    // Holding more, the arrows walk the list and Escape closes it as well.
    let more = game
        .data()
        .bonuses
        .bonuses
        .iter()
        .filter(|bonus| !game.session().has_bonus(&bonus.id))
        .filter_map(|bonus| Some(BonusPick::new(&bonus.id, *bonus.rarities.keys().next()?)))
        .take(2)
        .collect::<Vec<_>>();
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .owned_bonuses
        .extend(more);
    game.tap(KeyCode::Tab);
    assert_eq!(chips(&mut game), owned + 2, "the chips are laid again");
    game.tap(KeyCode::ArrowDown);
    assert_eq!(focus(&game), 1);
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Playing, "Escape does not pause");
}

/// The build window opens from the bonus screen too, so the choice is made
/// knowing what the owned bonuses do: Tab opens it on the first, a click on an
/// owned bonus opens it on that one, and closing it goes back to the same
/// offers, which can still be chosen.
#[test]
fn the_build_window_opens_over_the_offers_and_closes_back_to_them() {
    let mut game = HeadlessGame::new();
    game.start_run();
    // The Hub pays out no bonus: the run is handed one to list.
    let first = game
        .data()
        .bonuses
        .bonuses
        .iter()
        .find_map(|bonus| Some(BonusPick::new(&bonus.id, *bonus.rarities.keys().next()?)))
        .expect("a bonus to hold");
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .owned_bonuses
        .push(first);
    game.defeat_enemies();
    game.take_bonus();
    assert_eq!(game.screen(), GameScreen::Bonus);
    let offers = game.session().offered_bonuses.clone();

    game.tap(KeyCode::Tab);
    assert_eq!(game.screen(), GameScreen::Build);
    let focus = |game: &HeadlessGame| game.app.world().resource::<BuildFocus>().index;
    assert_eq!(focus(&game), 0);
    game.tap(KeyCode::Escape);
    assert_eq!(
        game.screen(),
        GameScreen::Bonus,
        "Escape goes back to the choice"
    );
    assert_eq!(
        game.session().offered_bonuses,
        offers,
        "the offers are untouched"
    );

    let prompt = {
        let world = game.app.world_mut();
        world
            .query_filtered::<Entity, With<BuildPrompt>>()
            .single(world)
            .expect("the offers name the key that opens the build")
    };
    game.click_mouse_on(prompt, Vec2::new(640.0, 600.0));
    assert_eq!(game.screen(), GameScreen::Build);
    assert_eq!(focus(&game), 0, "the window opens on the first bonus");
    game.tap(KeyCode::Tab);
    assert_eq!(game.screen(), GameScreen::Bonus, "its key goes back too");

    game.choose_bonus(0);
    game.wait_for_screen(GameScreen::Playing, 2.0);
    assert_eq!(game.session().owned_bonuses.last(), offers.first());
}

/// A room's item never offers a technique, which only a chapter's boss
/// gives; the box chosen flares while the screen holds.
#[test]
fn the_item_offers_no_technique_and_the_box_chosen_flares() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.defeat_enemies();
    game.take_bonus();
    let offers = game.session().offered_bonuses.clone();
    for offer in &offers {
        let bonus = game.data().bonuses.bonus(&offer.id).expect("in the pool");
        assert_ne!(bonus.family, BonusFamily::Technique, "{}", bonus.id);
    }

    game.choose_bonus(1);
    assert_eq!(
        game.screen(),
        GameScreen::Bonus,
        "the screen holds a moment"
    );
    assert_eq!(game.session().chosen_offers, [1]);
    game.run_seconds(game.data().gameplay.room_flow.bonus_chosen_hold_s / 2.0);
    let swollen = {
        let world = game.app.world_mut();
        world
            .query::<(&BonusChoice, &UiTransform)>()
            .iter(world)
            .filter(|(_, transform)| transform.scale.x > 1.0)
            .count()
    };
    assert_eq!(swollen, 1, "the box taken swells");
    game.wait_for_screen(GameScreen::Playing, 2.0);
    assert!(
        game.session()
            .owned_bonuses
            .contains(offers.get(1).expect("three offers"))
    );
}

#[test]
fn a_legendary_offer_stays_still() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.defeat_enemies();
    game.take_bonus();
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .offered_bonuses = vec![
        BonusPick::new("vigor", BonusRarity::Common),
        BonusPick::new("deep_lungs", BonusRarity::Legendary),
        BonusPick::new("fleet", BonusRarity::Rare),
    ];
    let haloed = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<(&crate::game::bonus_screen::OfferHalo, &BorderColor)>()
            .iter(world)
            .filter(|(_, border)| !border.top.is_fully_transparent())
            .count()
    };
    game.run_seconds(0.3);
    assert_eq!(haloed(&mut game), 0, "no animated halo");
    let world = game.app.world_mut();
    let alphas = world
        .query::<(&crate::game::bonus_screen::OfferHalo, &BorderColor)>()
        .iter(world)
        .map(|(_, border)| border.top.alpha())
        .fold(0.0, f32::max);
    game.run_seconds(0.5);
    let world = game.app.world_mut();
    let later = world
        .query::<(&crate::game::bonus_screen::OfferHalo, &BorderColor)>()
        .iter(world)
        .map(|(_, border)| border.top.alpha())
        .fold(0.0, f32::max);
    assert!(
        (alphas - later).abs() < f32::EPSILON,
        "its halo stays still: {alphas} then {later}"
    );
}

#[test]
fn a_boss_room_drops_a_shard_every_time_and_offers_regular_bonuses() {
    let mut game = HeadlessGame::new();
    game.start_run();
    // Room 1 stands where the chapter's boss room does.
    let boss_place = usize::from(game.data().gameplay.room_flow.chapter_rooms_played);
    let mut session = game.app.world_mut().resource_mut::<RunSession>();
    session.room_order.swap(1, boss_place);
    session.place = u16::try_from(boss_place).expect("a place in the run");
    assert_eq!(game.save().slot().shards, 0, "nothing earned yet");

    // The chapter is cleared the moment its boss goes down; the shard it
    // drops is tossed off to one side, and paid as it is picked up.
    // The room played is room 1's, with no boss in it: its shard is
    // dropped from the room's bonus spot instead.
    let bonus = game
        .data()
        .rooms
        .get(&game.session().room_id)
        .expect("the room is in the data")
        .bonus;
    let boss_at = Vec2::new(bonus.x_h, bonus.y_h + 1.0) * H_WORLD_UNITS;
    game.defeat_enemies();
    game.run_seconds(1.5);
    assert!(game.save().slot().chapters_cleared.contains(&1));
    let world = game.app.world_mut();
    let shard_at = world
        .query_filtered::<&Transform, With<boss_drops::BossDrop>>()
        .single(world)
        .expect("the shard lies in the room")
        .translation;
    assert!(
        (shard_at.x - boss_at.x).abs() > 0.5 * H_WORLD_UNITS,
        "it lands off to the side of where the boss fell: {shard_at} from {boss_at}"
    );
    // Standing on it takes nothing: it is taken with Interact.
    for (mut transform, mut body) in world
        .query::<(&mut Transform, &mut PlayerBody)>()
        .iter_mut(world)
    {
        transform.translation = shard_at;
        body.velocity = Vec2::ZERO;
    }
    game.run_seconds(0.3);
    assert_eq!(game.save().slot().shards, 0, "not until it is picked up");
    assert_eq!(game.screen(), GameScreen::Playing);
    game.pick_up_boss_drops();
    assert_eq!(game.save().slot().shards, 1);

    // Its item offers bonuses like any other room's: three of them, and no
    // technique, which is the merchant's to sell.
    game.take_bonus();
    let offered = game.session().offered_bonuses.clone();
    assert_eq!(offered.len(), 3, "three offers, as in any room");
    for offer in &offered {
        let bonus = game.data().bonuses.bonus(&offer.id).expect("in the pool");
        assert_ne!(bonus.family, BonusFamily::Technique, "{}", bonus.id);
    }
}

#[test]
fn a_chapter_finished_leaves_max_health_alone_and_pays_its_shard() {
    let mut game = HeadlessGame::new();
    game.start_run();
    // What the bonuses taken give (Vigor's health) is given back before
    // health is read.
    game.give_up_every_bonus();
    let starting = game.data().gameplay.player.max_health;
    assert_eq!(game.session().max_health, starting, "the Hub adds nothing");
    // Room 1 stands where the chapter's boss room does.
    let boss_place = usize::from(game.data().gameplay.room_flow.chapter_rooms_played);
    let mut session = game.app.world_mut().resource_mut::<RunSession>();
    session.room_order.swap(1, boss_place);
    session.place = u16::try_from(boss_place).expect("a place in the run");
    game.defeat_enemies();
    game.take_bonus();
    game.choose_bonus(0);
    game.wait_for_screen(GameScreen::Playing, 2.0);
    game.run_seconds(1.0);
    game.give_up_every_bonus();
    assert_eq!(
        game.session().max_health,
        starting,
        "a chapter finished no longer makes the player hardier"
    );
    assert_eq!(game.save().slot().shards, 1, "it pays its shard");
}

#[test]
fn a_room_inside_a_chapter_leaves_max_health_alone() {
    let mut game = HeadlessGame::new();
    game.start_run();
    let starting = game.data().gameplay.player.max_health;
    game.defeat_enemies();
    game.take_bonus();
    game.choose_bonus(0);
    game.wait_for_screen(GameScreen::Playing, 2.0);
    game.run_seconds(1.0);
    assert!(game.session().way_open);
    game.give_up_every_bonus();
    assert_eq!(game.session().max_health, starting);
}

/// What the prompt at the bottom of the screen says Interact does, while it
/// is shown.
fn prompt(game: &mut HeadlessGame) -> Option<String> {
    let world = game.app.world_mut();
    let shown = world
        .query_filtered::<&Visibility, With<InteractPrompt>>()
        .iter(world)
        .any(|visibility| *visibility == Visibility::Visible);
    let verb = world
        .query_filtered::<&Text, With<InteractVerb>>()
        .iter(world)
        .next()
        .map(|text| text.0.clone());
    verb.filter(|_| shown)
}
