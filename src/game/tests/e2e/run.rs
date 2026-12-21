use super::*;
use crate::game::interface::RoomPip;

#[test]
fn a_run_reuses_rooms_and_finishes_only_after_all_70_rooms() {
    let mut game = HeadlessGame::new();
    let inline: RoomConfig = yaml_serde::from_str(
        "
room_id: 1
playable: true
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_green_edge, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
",
    )
    .expect("inline arena");
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        for room in data.rooms.values_mut() {
            if room.room_id != RoomConfig::HUB_ID {
                *room = RoomConfig {
                    room_id: room.room_id,
                    ..inline.clone()
                };
            }
        }
        // Exhausted bonus offers let rooms open their way automatically.
        data.bonuses.bonuses.clear();
    }
    game.begin_run();
    assert_eq!(game.session().rooms_in_the_run(), 70);
    game.enter_the_rift();
    game.drift_on();
    for place in 1..=70 {
        game.wait_for_screen(GameScreen::Playing, 10.0);
        assert_eq!(game.session().room_place(), place);
        assert_eq!(u16::from(game.session().chapter_id), (place - 1) / 7 + 1);
        game.wait_for_the_clear(2.0);
        assert_eq!(game.session().rooms_cleared(), place);
        if place < 70 {
            game.drift_on();
        }
    }
    // The last boss's drops are picked up before the run ends.
    game.pick_up_boss_drops();
    game.wait_for_screen(GameScreen::TransitioningOut, 8.0);
    assert_eq!(game.session().next_room(), None);
    assert_eq!(
        game.app
            .world()
            .resource::<PlayerSave>()
            .slot()
            .chapters_cleared
            .len(),
        10
    );
}

#[test]
fn a_run_goes_from_the_menu_through_combat_and_the_bonus_to_room_two() {
    let mut game = HeadlessGame::new();
    // The top right lays a pip for each room of the chapter, lit as the
    // rooms are cleared: how many are cleared, out of how many.
    let counter = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        let pips: Vec<RoomPip> = world.query::<&RoomPip>().iter(world).copied().collect();
        (
            pips.iter().filter(|pip| **pip == RoomPip::Cleared).count(),
            pips.len(),
        )
    };
    game.start_run();
    assert_eq!(game.session().room_id, 1);
    game.app.update();
    let played = usize::from(game.data().gameplay.room_flow.chapter_rooms_played);
    assert_eq!(counter(&mut game), (0, played), "room 0 is not counted");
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

    // Whether shots reach an enemy depends on the room's layout; the gun test
    // covers hitting. Here the fight is skipped to follow the room flow.
    game.defeat_enemies();
    game.wait_for_the_clear(1.0);
    assert!(
        !game.session().way_open,
        "clearing the room alone does not open the way on"
    );
    game.app.update();
    assert_eq!(
        counter(&mut game),
        (1, played),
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
    game.choose_bonus(2);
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
    assert!(game.session().way_open, "picking a bonus opens the way on");
    let health = game.session().health;

    game.drift_on();
    game.wait_for_screen(GameScreen::RoomIntro, 5.0);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    // The rooms of a chapter after its first are played in an order drawn
    // for the run.
    let second = game
        .session()
        .room_order
        .get(2)
        .expect("the run orders its rooms")
        .room_id;
    assert_eq!(game.session().room_id, second);
    assert_eq!(counter(&mut game), (1, played));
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
    // A bare floor to run on, with no ledge to catch on the way.
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_green_edge, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
",
    )
    .expect("the floor should parse");
    game.start_run();
    let body = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        let body = world
            .query::<&PlayerBody>()
            .single(world)
            .expect("one player");
        (body.grounded, body.velocity.x, body.strike.is_some())
    };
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
    let (grounded, speed, _) = body(&mut game);
    let full_speed = game.data().gameplay.player.max_speed_h_s * H_WORLD_UNITS;
    assert!(
        grounded && (speed - full_speed).abs() < 1.0,
        "the player runs at full speed"
    );
    game.key(KeyCode::KeyD, ButtonState::Released);
    let from = x(&mut game);
    game.tap(KeyCode::KeyJ);
    assert!(body(&mut game).2, "the hit is thrown");
    game.run_seconds(0.6);
    let moved_h = (x(&mut game) - from) / H_WORLD_UNITS;
    assert!(
        moved_h < 0.4,
        "the hit braked the run and carried the player only a little: {moved_h} H"
    );
}

#[test]
fn a_shard_earned_shows_under_the_pips_and_then_goes() {
    use crate::game::interface::EarnedShards;
    let mut game = HeadlessGame::new();
    game.start_run();
    let shown = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Visibility, With<EarnedShards>>()
            .single(world)
            .is_ok_and(|visibility| *visibility == Visibility::Visible)
    };
    game.run_seconds(0.1);
    assert!(!shown(&mut game), "nothing to show until one is earned");
    game.app
        .world_mut()
        .resource_mut::<PlayerSave>()
        .slot_mut()
        .shards += 1;
    game.run_seconds(0.1);
    assert!(shown(&mut game), "the shard earned shows");
    game.run_seconds(3.5);
    assert!(!shown(&mut game), "and goes after a while");
}
