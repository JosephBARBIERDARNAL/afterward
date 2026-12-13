use super::*;

#[test]
fn chapter_seven_keeps_invisible_collision_and_needs_no_fight_to_take_a_bonus() {
    let mut game = HeadlessGame::new();
    let room = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 20, height_h: 11.25 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_dark_rivets, rect_h: { x: 0, y: 0, width: 20, height: 1 } }
  - { material: sci_fi_dark_rivets, rect_h: { x: 3.8, y: 1, width: 1, height: 4 } }
enemy_spawns:
  - { slot: 1, position_h: { x_h: 3, y_h: 1 } }
  - { slot: 2, position_h: { x_h: 15, y_h: 4 }, wave: 1 }
bonus: { x_h: 3, y_h: 1 }
",
    )
    .expect("blackout room");
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .insert(1, room);
    game.app.insert_resource(StartRoom {
        room_id: 0,
        chapter_id: 7,
    });
    game.start_run();
    assert_eq!(game.session().chapter_id, 7);
    game.app.update();
    assert!(game.session().room_cleared);

    let world = game.app.world_mut();
    assert_eq!(world.query::<&EnemyBody>().iter(world).count(), 0);
    assert_eq!(
        world
            .query::<(&shaders::FlatSilhouette, &Unlit)>()
            .iter(world)
            .count(),
        2
    );
    let (hero, _) = world
        .query_filtered::<(Entity, &Glowing), With<PlayerBody>>()
        .single(world)
        .expect("the hero carries a glow");
    assert_eq!(world.query::<&PlatformSurface>().iter(world).count(), 2);

    game.key(KeyCode::KeyD, ButtonState::Pressed);
    for _ in 0..30 {
        game.app.update();
    }
    game.key(KeyCode::KeyD, ButtonState::Released);
    let at = game.app.world().get::<Transform>(hero).expect("hero");
    assert!(at.translation.x > 3.0 * H_WORLD_UNITS);
    assert!(at.translation.x < 3.8 * H_WORLD_UNITS);

    let mut saw_pulse = false;
    let mut faded = false;
    for _ in 0..210 {
        game.app.update();
        let world = game.app.world_mut();
        let mut traces = world.query_filtered::<&Sprite, With<crate::game::blackout::EdgeTrace>>();
        if traces.iter(world).any(|sprite| sprite.color.alpha() > 0.1) {
            saw_pulse = true;
        }
        if saw_pulse && traces.iter(world).next().is_none() {
            faded = true;
            break;
        }
    }
    assert!(
        saw_pulse && faded,
        "a platform trace lights up and fades away"
    );

    game.tap(KeyCode::KeyE);
    game.wait_for_screen(GameScreen::Bonus, 3.0);
}
