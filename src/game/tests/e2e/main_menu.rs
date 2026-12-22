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
    game.press_menu(MenuAction::GiveUp);
    game.press_menu(MenuAction::ConfirmLeave);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    game.tap(KeyCode::Escape);
    game.press_menu(MenuAction::MainMenu);
    assert_eq!(game.screen(), GameScreen::MainMenu);
    game.app.update();
    assert_eq!(
        backdrops(&mut game),
        (Visibility::Visible, Visibility::Visible),
        "and comes back with the menu"
    );
}

#[test]
fn a_press_brings_up_the_menu_without_forcing_a_conversation() {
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

    // Another key leaves the screen waiting; Enter wakes it and begins the
    // menu transition.
    game.tap(KeyCode::KeyS);
    assert_eq!(
        game.app.world().resource::<Title>().stage,
        TitleStage::Waiting,
        "only Confirm wakes the screen"
    );
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::MainMenu);
    let title = |game: &HeadlessGame| game.app.world().resource::<Title>().stage;
    assert_eq!(title(&game), TitleStage::Waking);
    assert_eq!(prompt(&mut game), Visibility::Hidden);
    assert_eq!(buttons(&mut game), 0, "no buttons on the press itself");

    // The menu eases in rather than appearing all at once.
    game.run_seconds(0.5);
    assert_eq!(title(&game), TitleStage::Awake, "the menu comes up");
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
    game.press_menu(MenuAction::OpenSettings);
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
    game.press_menu(MenuAction::OpenSettings);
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

    game.press_menu(MenuAction::OpenSettings);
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
    game.press_menu(MenuAction::OpenControls);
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
    game.press_menu(MenuAction::OpenSettings);
    assert_eq!(game.screen(), GameScreen::Settings);
    assert_eq!(
        backdrops(&mut game),
        (Visibility::Hidden, Visibility::Hidden),
        "over a run there is neither the menu's scene nor the skyline"
    );
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Paused);
}

/// How dark the screen is after Begin.
fn darkness(game: &mut HeadlessGame) -> f32 {
    let world = game.app.world_mut();
    world
        .query_filtered::<&BackgroundColor, With<TitleDark>>()
        .single(world)
        .expect("the dark is laid at startup")
        .0
        .alpha()
}

#[test]
fn begin_has_the_hero_leap_off_the_roof_and_fall_into_the_hub() {
    let hub = yaml_serde::from_str::<RoomConfig>(
        "
room_id: 0
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_riveted_wall, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns: []
",
    )
    .expect("the Hub should parse");
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&RoomConfig::HUB_ID)
        .expect("the Hub should exist") = hub;

    // Begin has him leap: the menu stays on, fading, and takes no input. The
    // game has led back to the Hub before, so the run opens there.
    game.tap(KeyCode::Enter);
    game.app
        .world_mut()
        .resource_mut::<PlayerSave>()
        .slot_mut()
        .hub_unmet = false;
    assert_eq!(game.screen(), GameScreen::MainMenu);
    assert_eq!(
        game.app.world().resource::<Title>().stage,
        TitleStage::Leaping
    );
    game.run_seconds(0.5);
    assert!(darkness(&mut game) < 0.01, "in sight while he gets up");
    game.tap(KeyCode::Enter);
    assert_eq!(
        game.screen(),
        GameScreen::MainMenu,
        "no input while he leaps"
    );
    let world = game.app.world_mut();
    let faded = world
        .query::<(&Text, &TextColor)>()
        .iter(world)
        .find(|(text, _)| text.0 == "AFTERWARD")
        .map(|(_, color)| color.0.alpha())
        .expect("the menu still has its title");
    assert!(faded < 0.01, "the menu fades as he leaps");
    // Of the words faded out, none keeps its shadow.
    let shadows = world
        .query::<(&TextColor, &TextShadow)>()
        .iter(world)
        .filter(|(color, _)| color.0.alpha() < 0.01)
        .map(|(_, shadow)| shadow.color.alpha())
        .fold(0.0_f32, f32::max);
    assert!(
        shadows < 0.01,
        "and the words' shadows with it, leaving no dark words behind"
    );

    // Hopping off the edge, he falls out of the frame, the screen going dark
    // after him.
    game.run_seconds(1.35);
    assert_eq!(game.screen(), GameScreen::MainMenu, "still falling away");
    assert!(darkness(&mut game) > 0.2, "the screen going dark after him");
    let hero = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<(&Transform, &PlayerBody, &AnimatedSprite, &Sprite), Without<EnemyBody>>()
            .iter(world)
            .map(|(transform, body, animation, sprite)| {
                (
                    transform.translation.y / H_WORLD_UNITS,
                    body.velocity.y,
                    animation.sheet.clone(),
                    sprite.color.alpha(),
                )
            })
            .next()
            .expect("the hero is in the Hub")
    };
    // Once he has gone, the run opens with him still falling, in through the
    // top of the Hub's view, as the dark lifts off it.
    game.wait_for_screen(GameScreen::RoomIntro, 2.0);
    let dark = darkness(&mut game);
    assert!(dark > 0.5, "the Hub comes up out of the dark, at {dark}");
    let (high_h, speed, clip, alpha) = hero(&mut game);
    let intro = &game
        .app
        .world()
        .resource::<GameData>()
        .gameplay
        .room_flow
        .room_intro;
    let thrown = -intro.fall_in_speed_h_s * H_WORLD_UNITS;
    assert!(high_h > 13.5, "they come in from over the room's top");
    assert!(speed <= thrown, "already falling as they were");
    assert_eq!(clip, "player_descend", "falling");
    assert!((alpha - 1.0).abs() < f32::EPSILON, "drawn from the start");
    game.run_seconds(0.2);
    let (lower_h, falling, ..) = hero(&mut game);
    assert!(lower_h < high_h && falling < 0.0, "and they fall");

    game.wait_for_screen(GameScreen::Playing, 2.0);
    game.run_seconds(1.0);
    let (landed_h, ..) = hero(&mut game);
    assert!(
        (landed_h - 1.5).abs() < 0.05,
        "they land on their spawn, standing on the floor"
    );
    assert!(
        !game.session().falling_in,
        "the next room is formed in again"
    );
    assert!(darkness(&mut game) < 0.01, "and the dark has lifted");
}
