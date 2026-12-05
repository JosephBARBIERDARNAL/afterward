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
        (Visibility::Visible, Visibility::Visible),
        "the hero's scene stands behind the main menu, over the skyline"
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
        (Visibility::Visible, Visibility::Visible),
        "and comes back with the menu"
    );
}

#[test]
fn a_press_has_the_hero_put_his_mask_on_and_the_menu_eases_in() {
    let mut game = HeadlessGame::new();
    game.app.world_mut().resource_mut::<Title>().stage = TitleStage::Waiting;
    game.app.update();
    game.app.update();

    let prompt = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        *world
            .query_filtered::<&Visibility, With<TitlePrompt>>()
            .single(world)
            .expect("the prompt is laid at startup")
    };
    let buttons = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world.query::<&MenuButton>().iter(world).count()
    };
    assert_eq!(prompt(&mut game), Visibility::Visible);
    assert_eq!(buttons(&mut game), 0, "no buttons before a press");
    assert_eq!(backdrops(&mut game).0, Visibility::Visible);

    // The letter that would open the settings only wakes the screen: the
    // hero takes his mask up.
    game.tap(KeyCode::KeyS);
    assert_eq!(game.screen(), GameScreen::MainMenu);
    let title = |game: &HeadlessGame| {
        let title = game.app.world().resource::<Title>();
        (title.stage, title.mask_on)
    };
    assert_eq!(title(&game), (TitleStage::Waking, false));
    assert_eq!(prompt(&mut game), Visibility::Hidden);
    game.run_seconds(0.5);
    assert_eq!(
        title(&game),
        (TitleStage::Waking, false),
        "the mask is on its way to his face"
    );
    assert_eq!(buttons(&mut game), 0, "no buttons while he puts it on");

    game.run_seconds(0.6);
    assert_eq!(
        title(&game),
        (TitleStage::Waking, true),
        "the mask is on, with the Hub's sound of it"
    );
    assert!(
        game.layers(AudioClass::InterfaceEffect) >= 2,
        "the riser, the burst and the hum are heard over the menu"
    );

    // The menu eases in rather than appearing all at once.
    game.run_seconds(0.55);
    assert_eq!(title(&game).0, TitleStage::Awake);
    assert!(buttons(&mut game) > 0, "the menu is up");
    let heading = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<(&Text, &TextColor)>()
            .iter(world)
            .find(|(text, _)| text.0 == "AFTERWARD")
            .map(|(_, color)| color.0.alpha())
            .expect("the menu has its title")
    };
    assert!(heading(&mut game) < 1.0, "the title fades in");
    game.run_seconds(1.0);
    assert!(
        (heading(&mut game) - 1.0).abs() < f32::EPSILON,
        "and settles"
    );
    game.tap(KeyCode::KeyS);
    assert_eq!(game.screen(), GameScreen::Settings, "and takes input");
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
    assert_eq!(root.padding.right, Val::Vw(2.5));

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
