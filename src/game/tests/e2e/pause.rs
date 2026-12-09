use super::*;

#[test]
fn the_pause_menu_adjusts_settings_resumes_and_gives_the_run_up_for_the_hub() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.hit_player(10.0);
    let max_health = game.session().max_health;
    assert!(game.session().health < max_health);

    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Paused);
    let world = game.app.world_mut();
    assert!(
        world
            .query::<&Text>()
            .iter(world)
            .all(|text| text.0 != "PAUSED")
    );
    game.press_menu(MenuAction::OpenSettings);
    assert_eq!(game.screen(), GameScreen::Settings);
    let music = game
        .app
        .world()
        .resource::<PlayerSettings>()
        .music_volume_percent;
    game.tap(KeyCode::ArrowLeft);
    assert_eq!(
        game.app
            .world()
            .resource::<PlayerSettings>()
            .music_volume_percent,
        music.saturating_sub(5)
    );
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Paused);
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::Playing);

    // Mid-run the pause menu gives the run up rather than restarting it or
    // leaving for the main menu.
    game.tap(KeyCode::Escape);
    let offered = MenuAction::of(
        GameScreen::Paused,
        game.save(),
        game.app.world().resource::<SlotChoice>(),
        PausedIn::of(game.session(), *game.app.world().resource::<StartRoom>()),
    );
    assert!(offered.contains(&MenuAction::GiveUp));
    assert!(!offered.contains(&MenuAction::Restart));
    assert!(!offered.contains(&MenuAction::MainMenu));

    // Giving up asks first: Enter stands on the way back, and so does
    // Escape.
    game.press_menu(MenuAction::GiveUp);
    assert_eq!(game.screen(), GameScreen::ConfirmLeave);
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::Paused, "Enter keeps playing");
    game.press_menu(MenuAction::GiveUp);
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Paused);
    assert!(game.session().health < max_health, "the run goes on");

    // Confirmed, the run is given up for the Hub, where the hero forms out
    // of the smoke rather than falling in from the roof, at full health.
    game.press_menu(MenuAction::GiveUp);
    game.press_menu(MenuAction::ConfirmLeave);
    assert_eq!(game.screen(), GameScreen::RoomIntro);
    assert_eq!(
        game.session().room_id,
        RoomConfig::HUB_ID,
        "back in the Hub"
    );
    assert!(!game.session().falling_in, "formed in, not fallen into");
    assert!(game.enemies().is_empty(), "the room given up is taken down");
    game.wait_for_screen(GameScreen::Playing, 10.0);
    let starting = game.data().gameplay.player.max_health;
    assert_eq!(game.session().max_health, starting);
    assert_eq!(game.session().health, starting);
    assert!(
        game.session().owned_bonuses.is_empty(),
        "what the run held went with it"
    );
    assert_eq!(
        game.layers(AudioClass::Music),
        0,
        "the chapter track went with the run"
    );
    assert_eq!(
        game.layers(AudioClass::IntroMusic),
        1,
        "and the opening music carries the Hub again"
    );

    // In the Hub there is no run to give up: the pause menu leaves for the
    // main menu, without asking.
    game.tap(KeyCode::Escape);
    game.press_menu(MenuAction::MainMenu);
    assert_eq!(game.screen(), GameScreen::MainMenu);
}

// Quit is on the menus of debug builds only.
#[cfg(debug_assertions)]
#[test]
fn the_pause_menu_quits_the_game() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.tap(KeyCode::Escape);
    game.press_menu(MenuAction::Quit);
    assert_eq!(game.app.should_exit(), Some(AppExit::Success));
}
