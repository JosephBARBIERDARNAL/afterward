use super::*;
use crate::game::blackout::EdgeTrace;

#[test]
fn chapter_seven_enemies_attack_and_platforms_flash_briefly() {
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
  - { slot: 3, position_h: { x_h: 1.8, y_h: 1 }, facing: right }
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
    assert!(!game.session().room_cleared);
    let health = game.session().health;

    let world = game.app.world_mut();
    assert_eq!(
        world
            .query::<(&EnemyBody, &shaders::FlatSilhouette)>()
            .iter(world)
            .count(),
        1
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

    let mut last_pulse = None;
    let mut pulse_count = 0;
    let world = game.app.world_mut();
    let mut tracing = world
        .query_filtered::<Entity, With<EdgeTrace>>()
        .iter(world)
        .next()
        .is_some();
    let mut reached_peak = false;
    for _ in 0..180 {
        game.app.update();
        let world = game.app.world_mut();
        let mut traces = world.query_filtered::<&Sprite, With<EdgeTrace>>();
        let is_tracing = traces.iter(world).next().is_some();
        reached_peak |= traces.iter(world).any(|sprite| sprite.color.alpha() > 0.1);
        if is_tracing && !tracing {
            let now = world.resource::<Time>().elapsed_secs();
            if let Some(previous) = last_pulse {
                let elapsed = now - previous;
                assert!((0.33 - FRAME_S..=0.55 + 2.0 * FRAME_S).contains(&elapsed));
            }
            last_pulse = Some(now);
            pulse_count += 1;
        }
        tracing = is_tracing;
    }
    assert!(pulse_count >= 3 && reached_peak, "brief traces recur");
    assert!(game.session().health < health, "the silhouette attacks");

    game.defeat_enemies();
    game.wait_for_the_clear(3.0);
    game.take_bonus();
}
