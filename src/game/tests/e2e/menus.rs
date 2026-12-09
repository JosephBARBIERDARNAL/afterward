//! Walking the menus and pressing their buttons, with the keyboard and with
//! the mouse.

use super::*;

#[test]
fn the_arrows_walk_a_menu_and_the_confirm_key_presses_the_button_reached() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Paused);

    // The menu opens on its first button, so Enter still resumes, as it did
    // before any of them could be walked to.
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::Playing);

    // Two buttons down from Continue is Give up; Enter presses that instead,
    // and once more on the button under it confirms it.
    game.tap(KeyCode::Escape);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::ConfirmLeave);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().room_id, 0, "back in the Hub");

    // The walk wraps, and each menu opens on its own first button again.
    game.tap(KeyCode::Escape);
    assert_eq!(game.app.world().resource::<MenuFocus>().index, 0);
    game.tap(KeyCode::ArrowUp);
    assert_eq!(
        game.app.world().resource::<MenuFocus>().index,
        MenuAction::of(
            GameScreen::Paused,
            game.save(),
            game.app.world().resource::<SlotChoice>(),
            PausedIn::of(game.session(), *game.app.world().resource::<StartRoom>())
        )
        .len()
            - 1,
        "one button up from the first is the last of the list"
    );
}

#[test]
fn the_mouse_points_at_a_button_and_a_click_presses_it() {
    let mut game = HeadlessGame::new();
    assert_eq!(game.screen(), GameScreen::MainMenu);

    // Clicking a button presses it wherever the focus happened to be.
    let settings = game.menu_button(MenuAction::OpenSettings);
    game.click_mouse_on(settings, Vec2::new(420.0, 300.0));
    assert_eq!(game.screen(), GameScreen::Settings);

    // Pointing at a button only walks the focus to it; the confirm key then
    // presses the one under the mouse rather than the one the menu opened on.
    let controls = game.menu_button(MenuAction::OpenControls);
    game.point_mouse_at(controls, Vec2::new(420.0, 360.0));
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::Controls);

    let back = game.menu_button(MenuAction::Back);
    game.click_mouse_on(back, Vec2::new(420.0, 520.0));
    assert_eq!(game.screen(), GameScreen::Settings);
    let back = game.menu_button(MenuAction::Back);
    game.click_mouse_on(back, Vec2::new(420.0, 520.0));
    assert_eq!(game.screen(), GameScreen::MainMenu);
}

#[test]
fn menu_letter_shortcuts_do_nothing_and_arrows_still_work() {
    let mut game = HeadlessGame::new();
    for key in [KeyCode::KeyS, KeyCode::KeyD, KeyCode::KeyQ] {
        game.tap(key);
        assert_eq!(game.screen(), GameScreen::MainMenu);
        assert!(game.app.should_exit().is_none());
    }
    game.press_menu(MenuAction::OpenSettings);
    assert_eq!(game.screen(), GameScreen::Settings);
    game.tap(KeyCode::KeyC);
    assert_eq!(game.screen(), GameScreen::Settings);
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::MainMenu);
}

#[test]
fn the_controls_screen_rebinds_from_a_click_and_restores_its_defaults() {
    let mut game = HeadlessGame::new();
    game.press_menu(MenuAction::OpenSettings);
    game.press_menu(MenuAction::OpenControls);
    assert_eq!(game.screen(), GameScreen::Controls);

    // Clicking a binding row listens for the key to put in its place.
    let jump = game.menu_button(MenuAction::Rebind(GameAction::Jump));
    game.click_mouse_on(jump, Vec2::new(300.0, 300.0));
    assert_eq!(
        game.app
            .world()
            .resource::<ControlBindings>()
            .rebinding
            .expect("the clicked row is listening"),
        GameAction::Jump
    );
    game.tap(KeyCode::KeyJ);
    assert_eq!(
        game.app
            .world()
            .resource::<ControlBindings>()
            .binding_label(GameAction::Jump),
        "J"
    );
    assert!(
        game.app
            .world()
            .resource::<ControlBindings>()
            .rebinding
            .is_none(),
        "and stops listening once it has one"
    );

    // Restoring the defaults is a button of its own now, and still the R key.
    let restore = game.menu_button(MenuAction::RestoreDefaultBindings);
    game.click_mouse_on(restore, Vec2::new(700.0, 520.0));
    assert_eq!(
        game.app
            .world()
            .resource::<ControlBindings>()
            .binding_label(GameAction::Jump),
        "Space"
    );
}

#[test]
fn a_page_given_up_for_another_goes_out_without_answering_the_menu() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.tap(KeyCode::Escape);
    game.press_menu(MenuAction::OpenSettings);
    assert_eq!(game.screen(), GameScreen::Settings);
    let world = game.app.world_mut();
    let leaving = world
        .query_filtered::<Entity, With<crate::game::menus::LeavingPage>>()
        .iter(world)
        .count();
    assert_eq!(leaving, 1, "the pause page goes out as settings comes in");
    let buttons: Vec<MenuAction> = world
        .query::<&MenuButton>()
        .iter(world)
        .map(|button| button.action)
        .collect();
    assert_eq!(
        buttons,
        MenuAction::of(
            GameScreen::Settings,
            game.save(),
            game.app.world().resource::<SlotChoice>(),
            PausedIn::of(game.session(), *game.app.world().resource::<StartRoom>())
        ),
        "only the settings' own buttons answer"
    );
    game.run_seconds(0.5);
    let world = game.app.world_mut();
    assert_eq!(
        world
            .query_filtered::<Entity, With<crate::game::menus::LeavingPage>>()
            .iter(world)
            .count(),
        0,
        "and is gone once it has faded"
    );
}
