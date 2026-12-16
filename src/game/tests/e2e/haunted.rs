//! Chapter 2's enemies, each getting about in a way of its own: the cat
//! clings under a platform and drops on whoever passes under it, the mage
//! blinks to a new perch after each shot, and the ghost drifts through the
//! platforms, solid only as it swipes.

use super::*;

/// Plays `room` in a run of its own, its enemies placed by type.
fn hall(room: &str) -> HeadlessGame {
    let mut game = HeadlessGame::new();
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .insert(
            1,
            yaml_serde::from_str(room).expect("the inline hall should parse"),
        );
    game.start_run();
    game
}

/// The one enemy of the room: its body and where its middle stands, in H.
fn the_enemy(game: &mut HeadlessGame) -> (Vec2, bool, f32) {
    let world = game.app.world_mut();
    let (enemy, transform) = world
        .query::<(&EnemyBody, &Transform)>()
        .single(world)
        .expect("one enemy in the hall");
    (
        transform.translation.truncate() / H_WORLD_UNITS,
        enemy.hanging(),
        enemy.health,
    )
}

fn player_x(game: &mut HeadlessGame) -> f32 {
    let world = game.app.world_mut();
    world
        .query_filtered::<&Transform, With<PlayerBody>>()
        .single(world)
        .expect("one player")
        .translation
        .x
        / H_WORLD_UNITS
}

#[test]
fn the_catto_waits_under_a_platform_and_drops_on_the_player_passing_under_it() {
    let mut game = hall(
        "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
  - { material: city_pavement, rect_h: { x: 9, y: 4, width: 6, height: 0.5 } }
enemy_spawns:
  - { type_id: catto, position_h: { x: 12, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
",
    );
    game.run_seconds(1.0);
    let (at, hanging, _) = the_enemy(&mut game);
    assert!(hanging, "it springs up onto the slab's underside");
    assert!(at.y > 3.0, "and hangs from it, at {at}");

    let health = game.session().health;
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    for _ in 0..240 {
        game.run_seconds(1.0 / 60.0);
        if player_x(&mut game) >= at.x {
            break;
        }
    }
    game.key(KeyCode::KeyD, ButtonState::Released);
    let mut dropped = false;
    for _ in 0..180 {
        game.run_seconds(1.0 / 60.0);
        dropped |= !the_enemy(&mut game).1;
        if game.session().health < health {
            break;
        }
    }
    assert!(dropped, "it lets go of the underside");
    assert!(
        game.session().health < health,
        "and comes down on the player standing under it"
    );
}

#[test]
fn the_mage_blinks_to_a_new_perch_after_its_shot() {
    let mut game = hall(
        "
room_id: 1
size: { width_h: 30, height_h: 13.5 }
player_spawn: { x_h: 9, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 30, height: 1 } }
  - { material: city_pavement, rect_h: { x: 20, y: 3, width: 6, height: 0.5 } }
enemy_spawns:
  - { type_id: mage, position_h: { x: 16, y: 1 } }
bonus: { x_h: 26, y_h: 1 }
",
    );
    let mut shot_from = None;
    for _ in 0..360 {
        game.run_seconds(1.0 / 60.0);
        let world = game.app.world_mut();
        if world
            .query::<&CombatProjectile>()
            .iter(world)
            .next()
            .is_some()
        {
            shot_from = Some(the_enemy(&mut game).0);
            break;
        }
    }
    let shot_from = shot_from.expect("the mage throws its wisp");
    let mut moved_to = None;
    for _ in 0..180 {
        game.run_seconds(1.0 / 60.0);
        let at = the_enemy(&mut game).0;
        if at.distance(shot_from) > 1.5 {
            moved_to = Some(at);
            break;
        }
    }
    let moved_to = moved_to.expect("it blinks away from where it threw");
    let across = (moved_to.x - player_x(&mut game)).abs();
    assert!(
        (3.5..=9.5).contains(&across),
        "onto a perch {across} H across from the player"
    );
}

#[test]
fn the_mad_ghost_drifts_through_a_platform_and_is_only_hit_while_it_swipes() {
    // Unseen and unheard, it never wakes: blows pass through it.
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.rooms.insert(
            1,
            yaml_serde::from_str(
                "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
  - { material: city_pavement, rect_h: { x: 8, y: 2.5, width: 8, height: 0.5 } }
enemy_spawns:
  - { type_id: mad_ghost, position_h: { x: 12, y: 3 } }
bonus: { x_h: 20, y_h: 1 }
",
            )
            .expect("the ghost hall should parse"),
        );
        let detection = &mut data.enemies.detection;
        detection.range_h = 0.0;
        detection.behind_range_h = 0.0;
        detection.hearing_range_h = 0.0;
        data.enemies.damage_triggers_combat = false;
        data.enemies
            .types
            .get_mut("mad_ghost")
            .expect("the ghost is in the data")
            .patrol_h = Some(0.0);
    }
    game.start_run();
    // Under the slab, by the ghost, striking at it.
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    for _ in 0..240 {
        game.run_seconds(1.0 / 60.0);
        if player_x(&mut game) >= 10.0 {
            break;
        }
    }
    game.key(KeyCode::KeyD, ButtonState::Released);
    game.run_seconds(0.5);
    let ghost_x = player_x(&mut game) + 0.8;
    let (_, _, full) = the_enemy(&mut game);
    let set_ghost = |game: &mut HeadlessGame, y_h: f32, engaged: bool| {
        let world = game.app.world_mut();
        let (mut enemy, mut transform) = world
            .query::<(&mut EnemyBody, &mut Transform)>()
            .single_mut(world)
            .expect("one ghost");
        transform.translation.x = ghost_x * H_WORLD_UNITS;
        transform.translation.y = y_h * H_WORLD_UNITS + enemy.feet_offset;
        enemy.home_y = transform.translation.y;
        enemy.engaged = engaged;
    };
    // Set on the player's floor, still idle.
    set_ghost(&mut game, 1.0, false);
    for _ in 0..4 {
        game.tap(KeyCode::KeyJ);
        game.run_seconds(0.3);
    }
    assert_eq!(the_enemy(&mut game).2, full, "blows pass through it");

    // Put back on the slab and woken, it comes down through it at the
    // player, and is solid as it swipes: struck then, it is hit.
    set_ghost(&mut game, 3.0, true);
    let mut through = false;
    for _ in 0..600 {
        let swiping = {
            let world = game.app.world_mut();
            world
                .query::<&EnemyBody>()
                .single(world)
                .is_ok_and(|enemy| !enemy.untouchable())
        };
        let state = if swiping {
            ButtonState::Pressed
        } else {
            ButtonState::Released
        };
        game.key(KeyCode::KeyJ, state);
        game.run_seconds(1.0 / 60.0);
        through |= the_enemy(&mut game).0.y < 2.5;
        if the_enemy(&mut game).2 < full {
            break;
        }
    }
    game.key(KeyCode::KeyJ, ButtonState::Released);
    assert!(through, "it drifts down through the slab");
    assert!(
        the_enemy(&mut game).2 < full,
        "and is hit once it comes out swiping"
    );
}
