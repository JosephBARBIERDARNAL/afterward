use super::*;
use crate::data::RoomConfig;

/// An enemy's body never stands in the player's way: walking carries them
/// through it to its far side, no dash needed.
#[test]
fn the_player_walks_through_enemies() {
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
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_riveted_wall, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: blade_unit, position_h: { x: 8, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
",
    )
    .expect("the test room should parse");
    game.start_run();
    game.give_up_every_bonus();
    // Bodies alone are tried here: a wound would cut the dash short.
    game.app
        .world_mut()
        .query::<&mut PlayerBody>()
        .single_mut(game.app.world_mut())
        .expect("the player stands in the room")
        .invulnerability_timer = 1000.0;
    let positions = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        let player = world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .single(world)
            .expect("the player stands in the room")
            .translation
            .x;
        let (enemy, transform) = world
            .query::<(&EnemyBody, &Transform)>()
            .single(world)
            .expect("the enemy stands in the room");
        (player, enemy.hurtbox(transform))
    };

    game.key(KeyCode::KeyD, ButtonState::Pressed);
    let mut through = false;
    for _ in 0..240 {
        game.run_seconds(FRAME_S);
        let (player, enemy) = positions(&mut game);
        if player - collision::HALF_BODY_WIDTH > enemy.max.x {
            through = true;
            break;
        }
    }
    game.key(KeyCode::KeyD, ButtonState::Released);
    assert!(through, "walking carries the player through the enemy");
}
