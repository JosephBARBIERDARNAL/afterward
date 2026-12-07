use super::*;

#[test]
fn the_pause_menu_adjusts_settings_resumes_restarts_and_leaves() {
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

    // Restart asks first, and Escape keeps the run.
    game.tap(KeyCode::Escape);
    game.press_menu(MenuAction::Restart);
    assert_eq!(game.screen(), GameScreen::ConfirmLeave);
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Paused);
    assert!(game.session().health < max_health, "the run goes on");

    // Its own letter again restarts the run in the start room, at full health.
    game.press_menu(MenuAction::Restart);
    game.press_menu(MenuAction::ConfirmLeave);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().room_id, 0, "back in the opening room");
    // The new run starts over at the starting max health.
    let starting = game.data().gameplay.player.max_health;
    assert_eq!(game.session().max_health, starting);
    assert_eq!(game.session().health, starting);
    assert!(
        game.session().owned_bonuses.is_empty(),
        "the bonus taken in room 0 went with the run"
    );
    assert_eq!(
        game.layers(AudioClass::Music),
        0,
        "the chapter track went with the run"
    );
    assert_eq!(
        game.layers(AudioClass::IntroMusic),
        1,
        "and the opening music carries the opening room again"
    );

    // Leaving asks too: Enter stands on the way back, and the second
    // button gives the run up.
    game.tap(KeyCode::Escape);
    game.press_menu(MenuAction::LeaveRun);
    assert_eq!(game.screen(), GameScreen::ConfirmLeave);
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::Paused, "Enter keeps playing");
    game.press_menu(MenuAction::LeaveRun);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::MainMenu);
    assert!(game.enemies().is_empty(), "leaving the run clears the room");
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
