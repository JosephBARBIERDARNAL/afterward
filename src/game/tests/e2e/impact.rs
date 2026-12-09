use super::*;
use crate::game::impact::{Held, Impact, Recoil, Shake};

/// A landed blow holds the whole game still for a moment, and the game always
/// comes back out of it — even when the player pauses in the middle of one.
#[test]
fn a_landed_blow_freezes_the_game_for_a_moment_and_then_lets_it_go() {
    let mut game = HeadlessGame::new();
    game.begin_run();
    let frozen = |game: &HeadlessGame| game.app.world().resource::<Time<Virtual>>().is_paused();
    assert!(!frozen(&game), "nothing holds the game still at first");

    game.app.world_mut().spawn(Impact {
        freeze_s: 0.2,
        shake_h: 0.1,
        along: Vec2::ZERO,
        hold_s: 0.0,
    });
    game.run_seconds(0.05);
    assert!(frozen(&game), "the blow holds the game still");
    game.run_seconds(0.5);
    assert!(!frozen(&game), "and lets it go once the moment has passed");

    game.app.world_mut().spawn(Impact {
        freeze_s: 0.2,
        shake_h: 0.1,
        along: Vec2::ZERO,
        hold_s: 0.0,
    });
    game.run_seconds(0.05);
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Paused);
    game.run_seconds(0.5);
    assert!(
        !frozen(&game),
        "a pause in the middle of it does not trap it"
    );
}

/// A hall of its own, a body standing within a punch's reach of the spawn.
const HALL: &str = "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: heavy_unit, position_h: { x: 3.9, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
";

/// A punch that lands squashes the body it hits along the blow, holds the
/// player and that body a beat; then the body springs back to its own shape.
#[test]
fn a_landed_punch_squashes_the_body_and_holds_the_fighters() {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") = yaml_serde::from_str(HALL).expect("the hall should parse");
    game.start_run();
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .playtest
        .infinite_health = true;
    game.run_seconds(1.5);
    let enemy_scale = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Transform, With<EnemyBody>>()
            .single(world)
            .expect("one enemy")
            .scale
    };
    let at_rest = enemy_scale(&mut game);

    game.key(KeyCode::KeyJ, ButtonState::Pressed);
    let (mut squashed, mut held) = (false, false);
    for _ in 0..30 {
        game.app.update();
        game.key(KeyCode::KeyJ, ButtonState::Released);
        let scale = enemy_scale(&mut game);
        let world = game.app.world_mut();
        squashed |= scale.x < at_rest.x * 0.99 && scale.y > at_rest.y * 1.01;
        held |= world
            .query_filtered::<(), (With<PlayerBody>, With<Held>)>()
            .iter(world)
            .next()
            .is_some();
    }
    assert!(squashed, "the body gives along the blow");
    assert!(held, "the player is held a beat");

    game.run_seconds(1.0);
    let world = game.app.world_mut();
    assert_eq!(
        world.query::<&Recoil>().iter(world).count(),
        0,
        "the body has sprung back"
    );
    assert_eq!(enemy_scale(&mut game), at_rest, "to its own shape");
}

/// A wound holds the game still, throws the camera and flares the hero, who
/// then blinks while nothing can hurt them and is drawn as ever after.
#[test]
fn a_wound_freezes_the_game_flares_the_hero_and_blinks_them() {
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
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
",
    )
    .expect("the hall should parse");
    game.start_run();
    game.run_seconds(1.0);
    let frozen = |game: &HeadlessGame| game.app.world().resource::<Time<Virtual>>().is_paused();
    let hero = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Sprite, With<PlayerBody>>()
            .single(world)
            .expect("one hero")
            .color
            .to_srgba()
    };
    let at_rest = hero(&mut game);
    assert_eq!(at_rest.alpha, 1.0, "the hero is drawn as ever");

    game.hit_player(1.0);
    game.app.update();
    assert!(frozen(&game), "the wound holds the game still");
    let world = game.app.world_mut();
    let thrown = world
        .query::<&Shake>()
        .iter(world)
        .any(|shake| shake.offset_h != Vec2::ZERO);
    assert!(thrown, "and throws the camera");
    assert!(hero(&mut game).red > 1.5, "the hero flares");

    let hurt_s = game.data().gameplay.player.hurt.invulnerability_s;
    let mut blinked = false;
    for _ in 0..usize::try_from((hurt_s / FRAME_S) as i64).unwrap_or(0) {
        game.app.update();
        blinked |= hero(&mut game).alpha < 1.0;
    }
    assert!(!frozen(&game), "the moment has passed");
    assert!(blinked, "the hero blinks while nothing can hurt them");
    game.run_seconds(0.3);
    let after = hero(&mut game);
    assert!(
        (after.alpha - 1.0).abs() < 1e-3 && (after.red - 1.0).abs() < 1e-3,
        "and is drawn as ever after: {after:?}"
    );
}
