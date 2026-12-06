use super::*;

/// What the menu on show offers, in order.
fn offered(game: &mut HeadlessGame) -> Vec<MenuAction> {
    game.app.update();
    let world = game.app.world_mut();
    let mut buttons: Vec<MenuButton> = world.query::<&MenuButton>().iter(world).copied().collect();
    buttons.sort_by_key(|button| button.index);
    buttons.into_iter().map(|button| button.action).collect()
}

/// Starts games in `slots`, each holding as many shards as its number, then
/// plays the first again, as a game picked up on an earlier sitting.
fn with_games(game: &mut HeadlessGame, slots: &[usize]) {
    let mut save = game.app.world_mut().resource_mut::<PlayerSave>();
    for slot in slots {
        save.start_over_in(*slot);
        save.slot_mut().shards = u32::try_from(*slot + 1).expect("a small slot");
    }
    save.continue_in(0);
}

fn leaping(game: &HeadlessGame) -> bool {
    game.app.world().resource::<Title>().stage == TitleStage::Leaping
}

#[test]
fn new_starts_a_game_in_a_free_slot_and_continue_is_offered_once_one_is_saved() {
    let mut game = HeadlessGame::new();
    assert_eq!(
        offered(&mut game).first(),
        Some(&MenuAction::NewGame),
        "nothing saved, nothing to continue"
    );

    game.tap(KeyCode::Enter);
    assert!(leaping(&game), "New has him leap into a fresh game");
    assert!(game.save().saved(0).is_some(), "started in the first slot");

    // A game saved, the next sitting offers to continue it first. Continue
    // always asks which game, listing the empty slots too.
    let mut game = HeadlessGame::new();
    with_games(&mut game, &[1]);
    assert!(offered(&mut game).starts_with(&[MenuAction::ContinueGame, MenuAction::NewGame]));
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::Saves);
    assert!(!leaping(&game));
    assert_eq!(
        offered(&mut game),
        [
            MenuAction::PickSlot(0),
            MenuAction::PickSlot(1),
            // Only a slot holding a game offers to throw it away.
            MenuAction::DeleteSlot(1),
            MenuAction::PickSlot(2)
        ]
    );
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    assert!(leaping(&game));
    assert_eq!(game.save().slot().shards, 2, "the game in the second slot");
    assert!(
        game.save().slot().last_played_s.is_some(),
        "stamped as played now"
    );

    // New starts in the first free slot, leaving the saved game be.
    let mut game = HeadlessGame::new();
    with_games(&mut game, &[0]);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    assert!(leaping(&game));
    assert_eq!(game.save().slot().shards, 0, "a fresh game");
    assert_eq!(game.save().saved(0).map(|slot| slot.shards), Some(1));
    assert!(game.save().saved(1).is_some());
}

#[test]
fn the_saves_screen_tells_each_game_and_an_empty_slot_starts_a_new_one() {
    let mut game = HeadlessGame::new();
    with_games(&mut game, &[0, 2]);
    game.app
        .world_mut()
        .resource_mut::<PlayerSave>()
        .slot_mut()
        .play_time_s = 3.0 * 3600.0 + 12.0 * 60.0;
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::Saves);
    game.app.update();
    let words: Vec<String> = {
        let world = game.app.world_mut();
        world
            .query::<&Text>()
            .iter(world)
            .map(|text| text.0.clone())
            .collect()
    };
    for expected in ["Save 1", "Save 2", "Save 3", "Empty: starts a new game"] {
        assert!(
            words.iter().any(|word| word == expected),
            "{expected} shown"
        );
    }
    assert!(
        words
            .iter()
            .any(|word| word.starts_with("3 h 12 min played")),
        "the time the first game was played, in {words:?}"
    );
    assert!(
        !words
            .iter()
            .any(|word| word == "Back" || word.contains("shards") || word.contains("chapters"))
    );
    game.tap(KeyCode::ArrowRight);
    assert_eq!(
        game.app.world().resource::<MenuFocus>().index,
        2,
        "right moves to the next card, past Delete"
    );
    game.tap(KeyCode::ArrowLeft);
    assert_eq!(game.app.world().resource::<MenuFocus>().index, 0);

    // Back leaves it be.
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::MainMenu);
    assert!(!leaping(&game));

    // The empty slot between the games starts a fresh one there: past the
    // first game and the way to throw it away.
    game.tap(KeyCode::Enter);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::MainMenu);
    assert!(leaping(&game));
    assert_eq!(game.save().games(), [0, 1, 2]);
    assert_eq!(
        game.save().slot().shards,
        0,
        "a fresh game in the second slot"
    );
}

#[test]
fn play_time_counts_while_playing_and_not_on_the_menu() {
    let mut game = HeadlessGame::new();
    with_games(&mut game, &[0]);
    game.run_seconds(1.0);
    assert!(
        game.save().slot().play_time_s.abs() < f64::EPSILON,
        "not on the main menu"
    );
    game.start_run();
    let played = game.save().slot().play_time_s;
    assert!(played > 0.5, "counted while playing, {played} s");
}

#[test]
fn new_with_every_slot_taken_asks_before_starting_one_over() {
    let mut game = HeadlessGame::new();
    with_games(&mut game, &[0, 1, 2]);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::Saves);
    assert_eq!(
        offered(&mut game),
        [
            MenuAction::PickSlot(0),
            MenuAction::DeleteSlot(0),
            MenuAction::PickSlot(1),
            MenuAction::DeleteSlot(1),
            MenuAction::PickSlot(2),
            MenuAction::DeleteSlot(2)
        ]
    );

    // Picking a saved game asks first, from the way back.
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    assert_eq!(
        offered(&mut game),
        [MenuAction::Back, MenuAction::Overwrite]
    );
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::Saves, "kept, back to the list");
    assert_eq!(offered(&mut game).len(), 6);
    assert_eq!(game.save().saved(1).map(|slot| slot.shards), Some(2));

    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::MainMenu);
    assert!(leaping(&game), "started over, he leaps into it");
    assert_eq!(game.save().slot().shards, 0, "the second slot starts over");
    assert_eq!(game.save().saved(0).map(|slot| slot.shards), Some(1));
    assert_eq!(game.save().saved(2).map(|slot| slot.shards), Some(3));
}

#[test]
fn a_save_is_thrown_away_only_once_it_has_been_asked_about() {
    let mut game = HeadlessGame::new();
    with_games(&mut game, &[0, 1]);
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::Saves);

    // The way to throw the second game away stands under it.
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    assert_eq!(
        offered(&mut game),
        [MenuAction::Back, MenuAction::ConfirmDelete],
        "the way back first, so a press made by mistake keeps the game"
    );
    let words: Vec<String> = {
        let world = game.app.world_mut();
        world
            .query::<&Text>()
            .iter(world)
            .map(|text| text.0.clone())
            .collect()
    };
    assert!(
        words.iter().any(|word| word == "DELETE SAVE 2?"),
        "it says which game, in {words:?}"
    );

    // Keeping it leaves every game where it was.
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::Saves, "kept, back to the list");
    assert_eq!(game.save().games(), [0, 1]);

    // Asked again and confirmed, the game is gone and its slot stands empty,
    // the game beside it untouched.
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::Saves, "back to the list");
    assert_eq!(game.save().games(), [0]);
    assert_eq!(game.save().saved(0).map(|slot| slot.shards), Some(1));
    assert_eq!(
        offered(&mut game),
        [
            MenuAction::PickSlot(0),
            MenuAction::DeleteSlot(0),
            MenuAction::PickSlot(1),
            MenuAction::PickSlot(2)
        ]
    );
    assert!(!leaping(&game), "throwing a game away starts no run");

    // The last game thrown away leaves nothing to continue.
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    assert!(game.save().games().is_empty());
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::MainMenu);
    assert_eq!(offered(&mut game).first(), Some(&MenuAction::NewGame));
}
