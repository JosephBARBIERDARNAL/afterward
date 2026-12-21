use super::*;
use crate::game::hub::{WeaponHint, WeaponWords};

/// The id of the weapon the session holds.
fn weapon(game: &HeadlessGame) -> String {
    game.session().held_weapon(game.data()).to_string()
}

/// The weapon named at the bottom left, while one is.
fn weapon_named(game: &mut HeadlessGame) -> Option<String> {
    let world = game.app.world_mut();
    let shown = world
        .query_filtered::<&Visibility, With<WeaponHint>>()
        .iter(world)
        .any(|visibility| *visibility == Visibility::Visible);
    world
        .query::<(&WeaponWords, &Text)>()
        .iter(world)
        .find(|(words, _)| shown && **words == WeaponWords::Name)
        .map(|(_, text)| text.0.clone())
}

/// Every word on screen.
fn words(game: &mut HeadlessGame) -> Vec<String> {
    let world = game.app.world_mut();
    world
        .query::<&Text>()
        .iter(world)
        .map(|text| text.0.clone())
        .collect()
}

fn clip(game: &mut HeadlessGame) -> String {
    let world = game.app.world_mut();
    world
        .query_filtered::<&AnimatedSprite, With<PlayerBody>>()
        .single(world)
        .expect("one hero")
        .sheet
        .clone()
}

#[test]
fn one_key_turns_through_the_unlocked_weapons_anywhere_in_the_hub() {
    let mut game = HeadlessGame::new();
    game.begin_run();
    assert_eq!(weapon(&game), "hands", "none picked yet");
    assert_eq!(weapon_named(&mut game).as_deref(), Some("HANDS"));

    game.tap(KeyCode::KeyO);
    assert_eq!(weapon(&game), "sword");
    assert_eq!(
        clip(&mut game),
        "player_draw_sword",
        "the sword is shaped out of the hero's dust"
    );
    assert_eq!(weapon_named(&mut game).as_deref(), Some("SWORD"));
    game.run_seconds(1.0);
    assert_ne!(clip(&mut game), "player_draw_sword", "and is let go");

    // The Axe is still the merchant's: it is not turned to.
    game.tap(KeyCode::KeyO);
    assert_eq!(weapon(&game), "hands");

    // In mid-air as on the ground.
    game.run_seconds(1.0);
    game.tap(KeyCode::Space);
    game.run_seconds(0.1);
    game.tap(KeyCode::KeyO);
    assert_eq!(weapon(&game), "sword");
    assert_eq!(
        game.save().slot().weapon.as_ref().map(ToString::to_string),
        Some(String::from("sword")),
        "the last pick is saved"
    );

    // The run holds it, and there it is not turned again.
    game.enter_the_rift();
    game.drift_on();
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(weapon(&game), "sword");
    assert_eq!(weapon_named(&mut game), None, "only the Hub names it");
    game.tap(KeyCode::KeyO);
    assert_eq!(weapon(&game), "sword", "a run keeps the weapon it holds");

    // Back in the Hub, the last pick is still in hand.
    game.tap(KeyCode::Escape);
    game.press_menu(MenuAction::GiveUp);
    game.press_menu(MenuAction::ConfirmLeave);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(weapon(&game), "sword");
}

#[test]
fn a_run_starts_through_the_rift_once_confirmed() {
    let mut game = HeadlessGame::new();
    game.begin_run();
    game.app
        .world_mut()
        .resource_scope(|world, mut session: Mut<RunSession>| {
            let data = world.resource::<GameData>();
            session.take(data, BonusPick::new("grab", BonusRarity::Epic));
            session.rerolls = 2;
        });
    let rift = game.rift_at();
    game.stand_at(rift.x_h, rift.y_h);
    game.app.update();
    game.tap(KeyCode::KeyE);
    game.wait_for_screen(GameScreen::ConfirmRun, 1.0);
    game.run_seconds(0.1);
    let shown = words(&mut game);
    for word in [
        "Weapon",
        "Hands",
        "Techniques",
        "Grab",
        "Rerolls",
        "2",
        "Afterlives",
        "0",
    ] {
        assert!(shown.iter().any(|text| text == word), "{word}: {shown:?}");
    }

    // Staying, by Escape or by its button, starts nothing.
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Playing);
    game.run_seconds(1.5);
    assert_eq!(game.screen(), GameScreen::Playing);
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
    game.tap(KeyCode::KeyE);
    game.press_menu(MenuAction::Back);
    assert_eq!(game.screen(), GameScreen::Playing);

    // Confirmed, the hero leaves as smoke for the run's first room.
    game.tap(KeyCode::KeyE);
    game.press_menu(MenuAction::StartRun);
    assert_eq!(game.screen(), GameScreen::Transitioning);
    game.wait_for_screen(GameScreen::Crossing, 3.0);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().room_place(), 1);
    assert!(game.session().has_bonus("grab"), "with what it was to take");
}

#[test]
fn walking_past_the_rift_never_starts_a_run() {
    let mut game = HeadlessGame::new();
    game.begin_run();
    // Nor does the Hub lay a bonus, or carry the hero on by itself.
    game.run_seconds(2.0);
    let world = game.app.world_mut();
    assert_eq!(world.query::<&BonusPickup>().iter(world).count(), 0);

    let rift = game.rift_at();
    game.stand_at(rift.x_h - 2.5, rift.y_h);
    let mut in_reach = false;
    let mut past = false;
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    for _ in 0..240 {
        game.app.update();
        assert_eq!(game.screen(), GameScreen::Playing);
        in_reach |= game.app.world().resource::<InReach>().0.is_some();
        past |= game.player_at().x > (rift.x_h + 1.2) * H_WORLD_UNITS;
    }
    game.key(KeyCode::KeyD, ButtonState::Released);
    assert!(in_reach && past, "the hero walked through it");
    game.run_seconds(2.0);
    assert_eq!(game.screen(), GameScreen::Playing);
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
}
