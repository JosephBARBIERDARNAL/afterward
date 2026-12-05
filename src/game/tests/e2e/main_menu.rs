use super::*;

/// Whether the main menu's scene and the skyline are shown.
fn backdrops(game: &mut HeadlessGame) -> (Visibility, Visibility) {
    let world = game.app.world_mut();
    let title = *world
        .query_filtered::<&Visibility, With<TitleBackdrop>>()
        .single(world)
        .expect("the main menu's scene is laid at startup");
    let skyline = *world
        .query_filtered::<&Visibility, With<Skyline>>()
        .single(world)
        .expect("the skyline is laid at startup");
    (title, skyline)
}

#[test]
fn the_main_menus_scene_shows_only_while_the_main_menu_is_up() {
    let mut game = HeadlessGame::new();
    assert_eq!(game.screen(), GameScreen::MainMenu);
    game.app.update();
    assert_eq!(
        backdrops(&mut game),
        (Visibility::Visible, Visibility::Hidden),
        "the hero's scene stands behind the main menu, in place of the skyline"
    );

    game.start_run();
    assert_eq!(
        backdrops(&mut game).0,
        Visibility::Hidden,
        "the scene goes once the run starts"
    );

    game.tap(KeyCode::Escape);
    game.tap(KeyCode::KeyM);
    game.tap(KeyCode::KeyM);
    assert_eq!(game.screen(), GameScreen::MainMenu);
    game.app.update();
    assert_eq!(
        backdrops(&mut game),
        (Visibility::Visible, Visibility::Hidden),
        "and comes back with the menu"
    );
}

#[test]
fn the_main_menu_stands_in_the_bottom_right_corner() {
    let mut game = HeadlessGame::new();
    game.app.update();
    let world = game.app.world_mut();
    let root = world
        .query_filtered::<&Node, With<MenuRoot>>()
        .single(world)
        .expect("one menu root");
    assert_eq!(root.align_items, AlignItems::FlexEnd);
    assert_eq!(root.justify_content, JustifyContent::FlexEnd);
    assert_eq!(root.padding.bottom, Val::Vh(20.0));

    // The other menus stand in the middle again.
    game.tap(KeyCode::KeyS);
    assert_eq!(game.screen(), GameScreen::Settings);
    game.app.update();
    let world = game.app.world_mut();
    let root = world
        .query_filtered::<&Node, With<MenuRoot>>()
        .single(world)
        .expect("one menu root");
    assert_eq!(root.align_items, AlignItems::Center);
    assert_eq!(root.padding, UiRect::ZERO);
}

#[test]
fn the_main_menu_opens_the_settings_and_comes_back_over_its_scene() {
    let mut game = HeadlessGame::new();
    assert_eq!(game.screen(), GameScreen::MainMenu);

    game.tap(KeyCode::KeyS);
    assert_eq!(game.screen(), GameScreen::Settings);
    assert_eq!(
        backdrops(&mut game).0,
        Visibility::Visible,
        "the settings stand over the menu's scene"
    );

    // The same settings the pause menu opens: the sliders answer to the same
    // keys, and Interact opens the controls.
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
    game.tap(KeyCode::KeyC);
    assert_eq!(game.screen(), GameScreen::Controls);
    assert_eq!(backdrops(&mut game).0, Visibility::Visible);
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Settings);

    game.tap(KeyCode::Escape);
    assert_eq!(
        game.screen(),
        GameScreen::MainMenu,
        "settings opened from the main menu go back to it"
    );

    // Opened from a paused run, they go back to the pause menu instead.
    game.start_run();
    game.tap(KeyCode::Escape);
    game.tap(KeyCode::KeyS);
    assert_eq!(game.screen(), GameScreen::Settings);
    assert_eq!(
        backdrops(&mut game),
        (Visibility::Hidden, Visibility::Hidden),
        "over a run there is neither the menu's scene nor the skyline"
    );
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Paused);
}
