use std::collections::HashSet;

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
    let [shortest, longest] = [0.2, 0.3];
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.rooms.insert(1, room);
        let blackout = data
            .chapters
            .get_mut(&7)
            .and_then(|chapter| chapter.blackout.as_mut())
            .expect("Chapter 7 blackout");
        blackout.pulse_interval_s = [shortest, longest];
        blackout.pulse_duration_s = 0.45;
    }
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
    let mut traces = world.query_filtered::<(Entity, &Sprite), With<EdgeTrace>>();
    let mut previous_traces = traces.iter(world).map(|(entity, _)| entity).collect();
    let mut reached_peak = false;
    let mut overlapped = false;
    for _ in 0..180 {
        game.app.update();
        let world = game.app.world_mut();
        let mut current_traces = HashSet::new();
        for (entity, sprite) in traces.iter(world) {
            current_traces.insert(entity);
            reached_peak |= sprite.color.alpha() > 0.1;
        }
        if !current_traces.is_subset(&previous_traces) {
            overlapped |= !current_traces.is_disjoint(&previous_traces);
            let now = world.resource::<Time>().elapsed_secs();
            if let Some(previous) = last_pulse {
                let elapsed = now - previous;
                assert!((shortest - FRAME_S..=longest + 2.0 * FRAME_S).contains(&elapsed));
            }
            last_pulse = Some(now);
            pulse_count += 1;
        }
        previous_traces = current_traces;
    }
    assert!(pulse_count >= 3 && reached_peak, "brief traces recur");
    assert!(
        overlapped,
        "a pulse starts while an earlier one is still visible"
    );
    assert!(game.session().health < health, "the silhouette attacks");

    game.defeat_enemies();
    game.wait_for_the_clear(3.0);
    game.take_bonus();
}

#[test]
fn chapter_seven_slots_play_their_own_attack_clips() {
    for (slot, actor, enemy_x, enemy_y, stronger) in [
        (1, "coilback", 5.2, 1.0, false),
        (2, "puffskull", 7.3, 3.8, true),
        (3, "splitjaw", 3.8, 1.0, true),
        (4, "bellows_snail", 6.0, 1.0, false),
    ] {
        let mut game = HeadlessGame::new();
        let room = yaml_serde::from_str(&format!(
            "
room_id: 1
size: {{ width_h: 20, height_h: 11.25 }}
player_spawn: {{ x_h: 3, y_h: 1 }}
platforms:
  - {{ material: sci_fi_dark_rivets, rect_h: {{ x: 0, y: 0, width: 20, height: 1 }} }}
enemy_spawns:
  - {{ slot: {slot}, position_h: {{ x_h: {enemy_x}, y_h: {enemy_y} }}, facing: left }}
bonus: {{ x_h: 12, y_h: 1 }}
",
        ))
        .expect("Chapter 7 test room");
        {
            let mut data = game.app.world_mut().resource_mut::<GameData>();
            data.rooms.insert(1, room);
            data.gameplay.room_flow.enemy_rolls.stronger = if stronger { 1.0 } else { 0.0 };
        }
        game.app.insert_resource(StartRoom {
            room_id: 0,
            chapter_id: 7,
        });
        game.start_run();
        let health = game.session().health;
        let attack_clip = if stronger {
            format!("greater_{actor}_attack")
        } else {
            format!("{actor}_attack")
        };
        let mut attacked = false;
        for _ in 0..600 {
            game.app.update();
            let world = game.app.world_mut();
            attacked |= world
                .query::<(&EnemyBody, &AnimatedSprite)>()
                .iter(world)
                .any(|(_, animation)| animation.sheet == attack_clip && animation.frame >= 12);
            if attacked && game.session().health < health {
                break;
            }
        }
        assert!(attacked, "{actor} should play its attack through contact");
        assert!(game.session().health < health, "{actor} should deal damage");
    }
}
