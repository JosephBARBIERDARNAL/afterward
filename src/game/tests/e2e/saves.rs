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

    // A game saved, the next sitting offers to continue it first, and
    // continues it straight away, the only one there is.
    let mut game = HeadlessGame::new();
    with_games(&mut game, &[1]);
    assert!(offered(&mut game).starts_with(&[MenuAction::ContinueGame, MenuAction::NewGame]));
    game.tap(KeyCode::Enter);
    assert!(leaping(&game));
    assert_eq!(game.save().slot().shards, 2, "the game in the second slot");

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
fn with_several_games_saved_continue_asks_which() {
    let mut game = HeadlessGame::new();
    with_games(&mut game, &[0, 2]);
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::Saves);
    assert_eq!(
        offered(&mut game),
        [
            MenuAction::PickSlot(0),
            MenuAction::PickSlot(2),
            MenuAction::Back
        ],
        "only the saved games, and the way back"
    );

    // Back leaves it be.
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::MainMenu);
    assert!(!leaping(&game));

    game.tap(KeyCode::Enter);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::MainMenu);
    assert!(leaping(&game), "picked, he leaps into it");
    assert_eq!(game.save().slot().shards, 3, "the game in the third slot");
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
            MenuAction::PickSlot(1),
            MenuAction::PickSlot(2),
            MenuAction::Back
        ]
    );

    // Picking a saved game asks first, from the way back.
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    assert_eq!(
        offered(&mut game),
        [MenuAction::Back, MenuAction::Overwrite]
    );
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::Saves, "kept, back to the list");
    assert_eq!(offered(&mut game).len(), 4);
    assert_eq!(game.save().saved(1).map(|slot| slot.shards), Some(2));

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
