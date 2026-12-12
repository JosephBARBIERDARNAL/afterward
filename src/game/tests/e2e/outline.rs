use super::*;
use crate::{data::RoomConfig, game::shaders::OutlineMaterial};

/// The hero wears a double outline that stays on the frame they show and
/// turns with them, so it rings the body as drawn whatever the move.
#[test]
fn the_hero_is_ringed_on_the_frame_they_show_and_facing_their_way() {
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
size: { width_h: 24, height_h: 11.25 }
player_spawn: { x_h: 12, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
",
    )
    .expect("the hall should parse");
    game.start_run();
    game.run_seconds(0.2);

    let outline = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        let (sprite, children) = world
            .query_filtered::<(&Sprite, &Children), With<PlayerBody>>()
            .single(world)
            .expect("one player");
        let (index, flipped, children) = (
            sprite.texture_atlas.as_ref().expect("an atlas").index,
            sprite.flip_x,
            children.to_vec(),
        );
        let handle = children
            .iter()
            .find_map(|&child| world.get::<MeshMaterial2d<OutlineMaterial>>(child))
            .expect("the hero wears an outline")
            .0
            .clone();
        let settings = world
            .resource::<Assets<OutlineMaterial>>()
            .get(&handle)
            .expect("the outline's material")
            .settings
            .clone();
        (index, flipped, settings.frame, settings.state.x)
    };

    let (index, flipped, frame, facing) = outline(&mut game);
    assert!(
        !flipped && facing > 0.0,
        "standing, it faces as the hero does"
    );
    assert!(frame.z > 0.0, "it is traced from the frame shown");
    let width = frame.z;
    assert_eq!(frame.x, index as f32 * width, "on the frame the hero shows");

    game.key(KeyCode::KeyA, ButtonState::Pressed);
    game.run_seconds(0.3);
    let (index, flipped, frame, facing) = outline(&mut game);
    game.key(KeyCode::KeyA, ButtonState::Released);
    assert!(
        flipped && facing < 0.0,
        "walking left, it turns with the hero"
    );
    assert_eq!(
        frame.x,
        index as f32 * width,
        "it follows the walk frame by frame"
    );
}
