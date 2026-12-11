use super::*;
use crate::data::RoomConfig;

/// The camera holds still while the player moves about the middle of the
/// view, chases a spot ahead of them once they step out of it, trailing a
/// little behind, and swings across when they turn and walk back.
#[test]
fn the_camera_holds_in_the_middle_and_leads_the_way_the_player_goes() {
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
size: { width_h: 80, height_h: 11.25 }
player_spawn: { x_h: 40, y_h: 1 }
platforms:
  - { material: sci_fi_riveted_wall, rect_h: { x: 0, y: 0, width: 80, height: 1 } }
enemy_spawns: []
bonus: { x_h: 76, y_h: 1 }
",
    )
    .expect("the long room should parse");
    game.start_run();
    let at_rest = game.camera_and_player_x_h();
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.run_seconds(0.2);
    let (camera_h, player_h) = game.camera_and_player_x_h();
    assert!(player_h > at_rest.1, "the player walked");
    assert_eq!(
        camera_h, at_rest.0,
        "inside the band the camera holds still"
    );

    game.run_seconds(1.5);
    let (camera_h, player_h) = game.camera_and_player_x_h();
    assert!(camera_h > at_rest.0, "out of the band it follows");
    assert!(camera_h > player_h, "and looks ahead, the way they face");
    let look_ahead_h = game
        .app
        .world()
        .resource::<GameData>()
        .gameplay
        .camera
        .look_ahead_h;
    assert!(
        camera_h < player_h + look_ahead_h - 0.5,
        "trailing behind the spot it chases: camera {camera_h}, player {player_h}"
    );

    game.key(KeyCode::KeyD, ButtonState::Released);
    game.run_seconds(2.0);
    let (camera_h, player_h) = game.camera_and_player_x_h();
    assert!(
        (camera_h - (player_h + look_ahead_h)).abs() < 0.1,
        "it glides on to the spot ahead once they stop: camera {camera_h}, player {player_h}"
    );
    game.run_seconds(0.5);
    assert_eq!(
        game.camera_and_player_x_h().0,
        camera_h,
        "and stands still there"
    );

    for _ in 0..4 {
        game.key(KeyCode::KeyA, ButtonState::Pressed);
        game.run_seconds(0.05);
        game.key(KeyCode::KeyA, ButtonState::Released);
        game.run_seconds(0.5);
        let (camera_h, player_h) = game.camera_and_player_x_h();
        assert!(
            camera_h > player_h + look_ahead_h - 0.5,
            "a brief backward step keeps the camera looking right"
        );
        game.key(KeyCode::KeyD, ButtonState::Pressed);
        game.run_seconds(0.05);
        game.key(KeyCode::KeyD, ButtonState::Released);
        game.run_seconds(0.5);
    }

    game.key(KeyCode::KeyA, ButtonState::Pressed);
    game.run_seconds(0.5);
    let (camera_h, player_h) = game.camera_and_player_x_h();
    assert!(
        camera_h > player_h,
        "after committing to the turn, the camera swings across gradually"
    );
    game.run_seconds(2.0);
    game.key(KeyCode::KeyA, ButtonState::Released);
    let (camera_h, player_h) = game.camera_and_player_x_h();
    assert!(
        camera_h < player_h,
        "walking back, it swings round to lead the other way: camera {camera_h}, player {player_h}"
    );
}

impl HeadlessGame {
    fn camera_and_player_x_h(&mut self) -> (f32, f32) {
        let world = self.app.world_mut();
        let camera = world
            .query_filtered::<&Transform, With<RoomCamera>>()
            .single(world)
            .expect("one camera")
            .translation
            .x;
        let player = world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .single(world)
            .expect("the player stands in the room")
            .translation
            .x;
        (camera / H_WORLD_UNITS, player / H_WORLD_UNITS)
    }
}
