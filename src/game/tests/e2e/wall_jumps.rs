use super::*;
use crate::data::RoomConfig;

/// Where the player stands and how fast they move, in H and H/s.
fn hero(game: &mut HeadlessGame) -> (Vec2, Vec2, Option<f32>) {
    let world = game.app.world_mut();
    let (body, transform) = world
        .query::<(&PlayerBody, &Transform)>()
        .single(world)
        .expect("the player stands in the room");
    (
        transform.translation.truncate() / H_WORLD_UNITS,
        body.velocity / H_WORLD_UNITS,
        body.wall_cling,
    )
}

/// In a narrow shaft, a jump off one wall reaches the other while still
/// rising: Jump pressed as it is reached pushes off it at once, rather than
/// being swallowed until the rise runs out and the wall is caught.
#[test]
fn a_wall_reached_on_the_way_up_is_jumped_off_at_once() {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") = yaml_serde::from_str::<RoomConfig>(
        "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 4.25, y_h: 1 }
platforms:
  - { material: sci_fi_riveted_wall, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
  - { material: sci_fi_riveted_wall, rect_h: { x: 0, y: 1, width: 3, height: 11 } }
  - { material: sci_fi_riveted_wall, rect_h: { x: 5.5, y: 1, width: 3, height: 11 } }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
",
    )
    .expect("the shaft should parse");
    game.start_run();

    // Up into the right wall, held until it is caught on the way down.
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.tap(KeyCode::Space);
    let mut caught = false;
    for _ in 0..120 {
        game.run_seconds(1.0 / 60.0);
        if hero(&mut game).2.is_some() {
            caught = true;
            break;
        }
    }
    assert!(caught, "the right wall is caught");

    // Off it, steering for the left wall, which is reached still rising.
    game.key(KeyCode::KeyD, ButtonState::Released);
    game.key(KeyCode::KeyA, ButtonState::Pressed);
    game.key(KeyCode::Space, ButtonState::Pressed);
    game.run_seconds(1.0 / 60.0);
    assert!(hero(&mut game).1.x < 0.0, "pushed off toward the left wall");
    let mut reached_rising = false;
    for _ in 0..60 {
        game.run_seconds(1.0 / 60.0);
        let (at, velocity, _) = hero(&mut game);
        if at.x < 3.4 && velocity.x == 0.0 {
            reached_rising = velocity.y > 0.0;
            break;
        }
    }
    assert!(reached_rising, "the left wall is reached on the way up");

    game.key(KeyCode::Space, ButtonState::Released);
    game.run_seconds(1.0 / 60.0);
    game.key(KeyCode::Space, ButtonState::Pressed);
    game.run_seconds(1.0 / 60.0);
    let (_, velocity, _) = hero(&mut game);
    game.key(KeyCode::KeyA, ButtonState::Released);
    assert!(
        velocity.x > 0.0 && velocity.y > 8.0,
        "Jump pushes off the left wall at once, up and away: {velocity:?} H/s"
    );
}
