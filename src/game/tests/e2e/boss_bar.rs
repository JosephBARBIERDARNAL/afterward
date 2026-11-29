use super::*;

/// A boss's health is written across the top of the screen, not over its
/// head, while every other enemy keeps its own bar; the boss's goes with it.
#[test]
fn a_boss_shows_its_health_at_the_top_of_the_screen() {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") = yaml_serde::from_str(
        "
room_id: 1
chapter_id: 1
size: { width_h: 48, height_h: 13.5 }
background_profiles: [city_teal_evening]
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: heavy_unit, position_h: { x: 20, y: 1 } }
  - { type_id: black_knight, position_h: { x: 30, y: 1 } }
bonus: { x_h: 43, y_h: 1 }
exit: { x_h: 45, y_h: 1 }
",
    )
    .expect("the test room should parse");
    game.start_run();
    game.run_seconds(0.5);
    let count = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        let bars = world
            .query::<&crate::game::boss_bar::BossBar>()
            .iter(world)
            .count();
        let overhead = world.query::<&EnemyHealthBar>().iter(world).count();
        (bars, overhead)
    };
    assert_eq!(
        count(&mut game),
        (1, 1),
        "one bar at the top for the knight, one over the other enemy"
    );

    let world = game.app.world_mut();
    let knight = world
        .query::<(Entity, &EnemyBody)>()
        .iter(world)
        .find(|(_, enemy)| enemy.behavior == "boss")
        .map(|(entity, _)| entity)
        .expect("the knight stands in the room");
    world.despawn(knight);
    game.run_seconds(0.1);
    assert_eq!(count(&mut game).0, 0, "the bar goes with its boss");
}
