use super::*;
use crate::game::interface::RoomCounter;

#[test]
fn a_run_goes_from_the_menu_through_combat_the_bonus_and_the_door_to_room_two() {
    let mut game = HeadlessGame::new();
    // The top right counts the rooms of the run cleared so far.
    let counter = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Text, With<RoomCounter>>()
            .single(world)
            .map(|text| text.0.clone())
            .expect("one room counter")
    };
    game.start_run();
    assert_eq!(game.session().room_id, 1);
    assert_eq!(counter(&mut game), "0 / 100 rooms", "room 0 is not counted");
    let roster = game
        .data()
        .rooms
        .get(&1)
        .expect("the room is in the data")
        .enemy_spawns
        .iter()
        .filter(|spawn| spawn.wave == 0)
        .count();
    assert_eq!(
        game.enemies().len(),
        roster,
        "every spawn of the first wave materializes"
    );
    // The exit door's frame: 0 locked, 1 unlocked, 2 and up opening. While the
    // camera crosses into the next room, both rooms have one, so this reads the
    // one that has come furthest: the door just walked through.
    let door_frame = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Sprite, With<ExitDoor>>()
            .iter(world)
            .filter_map(|sprite| sprite.texture_atlas.as_ref())
            .map(|atlas| atlas.index)
            .max()
    };
    assert_eq!(door_frame(&mut game), Some(0), "the door starts locked");

    // Whether shots reach an enemy depends on the room's layout; the gun test
    // covers hitting. Here the fight is skipped to follow the room flow.
    game.defeat_enemies();
    game.wait_for_the_clear(1.0);
    assert_eq!(
        door_frame(&mut game),
        Some(0),
        "clearing the room alone leaves the door locked"
    );
    game.app.update();
    assert_eq!(
        counter(&mut game),
        "1 / 100 rooms",
        "clearing it bumps the count"
    );
    game.take_bonus();
    let offers = game.session().offered_bonuses.clone();
    assert_eq!(offers.len(), 3);
    assert_eq!(
        offers.iter().collect::<BTreeSet<_>>().len(),
        3,
        "the three offers differ"
    );

    let carried = game.session().owned_bonuses.clone();
    game.tap(KeyCode::Digit3);
    // The screen holds for the spark thrown on the box that was pressed
    // before it hands the room back.
    assert_eq!(game.screen(), GameScreen::Bonus);
    game.wait_for_screen(GameScreen::Playing, 2.0);
    assert_eq!(
        game.session().owned_bonuses,
        [
            carried.clone(),
            offers.get(2..).expect("three offers").to_vec()
        ]
        .concat()
    );
    assert!(game.session().door_open, "picking a bonus opens the door");
    assert_eq!(door_frame(&mut game), Some(1), "and unlocks its sprite");
    let health = game.session().health;

    game.leave_through_the_door();
    game.run_seconds(0.2);
    assert!(
        door_frame(&mut game) >= Some(2),
        "touching the unlocked door opens it"
    );
    game.wait_for_screen(GameScreen::RoomIntro, 5.0);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    // The rooms of a chapter after its first are played in an order drawn
    // for the run.
    let second = *game
        .session()
        .room_order
        .get(2)
        .expect("the run orders its rooms");
    assert_eq!(game.session().room_id, second);
    assert_eq!(counter(&mut game), "1 / 100 rooms");
    assert_eq!(
        game.session().owned_bonuses,
        [carried, offers.get(2..).expect("three offers").to_vec()].concat(),
        "the build carries over"
    );
    assert!(
        game.session().health >= health,
        "health carries over between rooms"
    );
    let roster = game
        .data()
        .rooms
        .get(&second)
        .expect("the room is in the data")
        .enemy_spawns
        .iter()
        .filter(|spawn| spawn.wave == 0)
        .count();
    assert_eq!(
        game.enemies().len(),
        roster,
        "the second room's first wave spawns"
    );
}

#[test]
fn clearing_a_room_gives_the_player_all_their_health_back() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.hit_player(30.0);
    let wounded = game.session().health;
    assert!(wounded < game.session().max_health, "the hit wounds");

    game.defeat_enemies();
    game.wait_for_the_clear(1.0);
    assert_eq!(game.session().health, game.session().max_health);
}

#[test]
fn a_hit_thrown_on_the_run_only_nudges_the_player_on() {
    let mut game = HeadlessGame::new();
    game.begin_run();
    let x = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .single(world)
            .expect("one player")
            .translation
            .x
    };
    // Running right at full speed, then a hit with nothing to reach.
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.run_seconds(0.5);
    game.key(KeyCode::KeyD, ButtonState::Released);
    let from = x(&mut game);
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.6);
    let moved_h = (x(&mut game) - from) / H_WORLD_UNITS;
    assert!(
        moved_h < 0.4,
        "the hit braked the run and carried the player only a little: {moved_h} H"
    );
}
