use super::*;
use crate::game::audio::{FireTrailSound, TickingSound};

/// A hall of its own, with a row of enemies ahead of the player: the first
/// within a hit's reach of the spawn, the others standing close together.
const HALL: &str = "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: heavy_unit, position_h: { x: 3.9, y: 1 } }
  - { type_id: heavy_unit, position_h: { x: 6.5, y: 1 } }
  - { type_id: heavy_unit, position_h: { x: 8, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
";

#[test]
fn fire_fists_set_an_enemy_burning_and_the_burn_ticks_on_after_the_hit() {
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
        .owned_bonuses = vec![BonusPick::new("fire_fists", BonusRarity::Legendary)];
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .playtest
        .infinite_health = true;

    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.4);
    let burning = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<&EnemyBody>()
            .iter(world)
            .filter(|enemy| enemy.statuses.burning())
            .map(|enemy| enemy.health)
            .next()
    };
    let lit_at = burning(&mut game).expect("the enemy hit is burning");
    game.run_seconds(1.5);
    let later = burning(&mut game).expect("it is still burning");
    assert!(
        later < lit_at,
        "the burn deals damage on its own: {lit_at} then {later}"
    );
}

#[test]
fn a_burn_waits_for_armor_to_go() {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") = yaml_serde::from_str(HALL).expect("the hall should parse");
    game.start_run();
    game.give_up_every_bonus();
    let world = game.app.world_mut();
    for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
        enemy.armor = 1;
        enemy.statuses.burn_dps = 10.0;
        enemy.statuses.burn_s = 10.0;
    }
    game.run_seconds(1.0);
    assert!(
        game.enemies()
            .iter()
            .all(|(health, max_health)| (health - max_health).abs() < f32::EPSILON),
        "no tick reaches a body behind its armor"
    );
    let world = game.app.world_mut();
    for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
        enemy.armor = 0;
    }
    game.run_seconds(1.0);
    assert!(
        game.enemies()
            .iter()
            .all(|(health, max_health)| health < max_health),
        "once the armor is gone, they tick"
    );
}

#[test]
fn blazing_dash_fire_is_heard_while_it_burns_and_dies_away_after() {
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
enemy_spawns:
  - { type_id: heavy_unit, position_h: { x: 22, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
",
    )
    .expect("the hall should parse");
    game.start_run();
    let mut session = game.app.world_mut().resource_mut::<RunSession>();
    session.owned_bonuses = vec![BonusPick::new("blazing_dash", BonusRarity::Common)];
    session.playtest.infinite_health = true;
    let heard = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world.query::<&FireTrailSound>().iter(world).count()
    };
    assert_eq!(heard(&mut game), 0, "no fire, nothing burning is heard");

    game.tap(KeyCode::KeyL);
    game.run_seconds(0.3);
    assert_eq!(heard(&mut game), 1, "the fire laid is heard burning, once");
    game.run_seconds(3.0);
    assert_eq!(heard(&mut game), 0, "once it is out, its sound dies away");
}

#[test]
fn spark_dash_wounds_the_enemies_near_where_a_dash_ends() {
    let mut game = HeadlessGame::new();
    // This scenario measures health damage, so armor must not absorb the arc.
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .gameplay
        .room_flow
        .enemy_rolls
        .armor
        .clear();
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
        .owned_bonuses = vec![BonusPick::new("spark_dash", BonusRarity::Rare)];

    game.tap(KeyCode::KeyL);
    game.run_seconds(1.0);
    let wounded = game
        .enemies()
        .into_iter()
        .filter(|(health, max_health)| health < max_health)
        .count();
    assert!(
        wounded >= 2,
        "the arc leaps from the first enemy to the next: {wounded} wounded"
    );
}

#[test]
fn an_uppercut_wounds_the_enemy_and_leaves_it_on_the_floor() {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") = yaml_serde::from_str(HALL).expect("the hall should parse");
    // Noticing the player, an enemy hops; only the uppercut is watched here.
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .enemies
        .idle_life
        .startle_hop_h = 0.0;
    game.start_run();
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .playtest
        .infinite_health = true;

    game.key(KeyCode::KeyW, ButtonState::Pressed);
    game.tap(KeyCode::KeyJ);
    game.key(KeyCode::KeyW, ButtonState::Released);
    let (mut wounded, mut thrown) = (false, false);
    for _ in 0..30 {
        game.app.update();
        let world = game.app.world_mut();
        for enemy in world.query::<&EnemyBody>().iter(world) {
            wounded |= enemy.health < enemy.max_health;
            thrown |= !enemy.grounded;
        }
    }
    assert!(wounded, "the uppercut lands");
    assert!(!thrown, "and throws no one off the floor");
}

#[test]
fn a_critical_hit_deals_twice_its_damage_and_deadeye_slows_time() {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        *data.rooms.get_mut(&1).expect("room 1 should exist") =
            yaml_serde::from_str(HALL).expect("the hall should parse");
        // Every hit lands as a critical one.
        data.gameplay.player.melee.critical.chance = 1.0;
    }
    game.start_run();
    {
        let mut session = game.app.world_mut().resource_mut::<RunSession>();
        session.owned_bonuses = vec![BonusPick::new("deadeye", BonusRarity::Legendary)];
        session.playtest.infinite_health = true;
    }
    let health_of_the_nearest = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<(&EnemyBody, &Transform)>()
            .iter(world)
            .min_by(|a, b| a.1.translation.x.total_cmp(&b.1.translation.x))
            .map(|(enemy, _)| enemy.health)
            .expect("an enemy stands ahead")
    };
    let before = health_of_the_nearest(&mut game);
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.3);
    let data = game.data();
    let first = data
        .gameplay
        .player
        .melee
        .steps
        .first()
        .expect("the combo has a first hit");
    let expected = first.damage * data.gameplay.player.melee.critical.damage_multiplier;
    let dealt = before - health_of_the_nearest(&mut game);
    assert!(
        (dealt - expected).abs() < 0.01,
        "a critical hit deals {expected}, dealt {dealt}"
    );
    let critical_color = Color::from(game.data().gameplay.effects.tells.critical_color);
    let world = game.app.world_mut();
    let critical = world
        .query::<&DamageNumber>()
        .iter(world)
        .any(|number| number.color == critical_color);
    assert!(critical, "its number is written in the critical colour");
    let slow = game.app.world().resource::<SlowTime>();
    let pace = slow.pace(&game.data().gameplay.moments.slow_time);
    assert!(pace < 1.0, "Deadeye slowed time: {pace}");
}

#[test]
fn adrenaline_slows_time_when_the_player_is_hurt_and_closes_the_camera_in() {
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
size: { width_h: 80, height_h: 13.5 }
player_spawn: { x_h: 40, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 80, height: 1 } }
enemy_spawns:
  - { type_id: heavy_unit, position_h: { x_h: 72, y_h: 1 } }
bonus: { x_h: 76, y_h: 1 }
",
    )
    .expect("the slow-time room should parse");
    game.start_run();
    {
        let mut session = game.app.world_mut().resource_mut::<RunSession>();
        session.owned_bonuses = vec![BonusPick::new("adrenaline", BonusRarity::Legendary)];
        session.playtest.infinite_health = true;
    }
    let slow = |game: &mut HeadlessGame| {
        game.app
            .world()
            .resource::<SlowTime>()
            .pace(&game.data().gameplay.moments.slow_time)
    };
    assert_eq!(slow(&mut game), 1.0, "nothing slows time before a wound");
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.run_seconds(0.2);
    game.key(KeyCode::KeyD, ButtonState::Released);
    game.hit_player(5.0);
    game.run_seconds(0.4);
    let pace = slow(&mut game);
    assert!(
        (pace - game.data().gameplay.moments.slow_time.pace).abs() < 0.01,
        "a wound slows the world to its slowest: {pace}"
    );
    let zoom = game.app.world().resource::<CameraFocus>().zoom;
    assert!(zoom > 1.0, "and closes the camera in: {zoom}");
    let centered_on_player = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        let player_h = world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .single(world)
            .expect("the player is in the room")
            .translation
            .truncate()
            / H_WORLD_UNITS;
        let (camera, room) = world
            .query::<(&Transform, &RoomCamera)>()
            .single(world)
            .expect("one room camera");
        let expected =
            room.clamp_center_h_at(player_h, &world.resource::<GameData>().gameplay, zoom);
        let actual = camera.translation.truncate() / H_WORLD_UNITS;
        assert!(
            actual.distance(expected) < 0.1,
            "the zoom follows the player within the room bounds: {actual} vs {expected}"
        );
    };
    centered_on_player(&mut game);
    assert_eq!(
        game.layers(AudioClass::MomentEffect),
        2,
        "a whoosh marks it, and a clock ticks under it"
    );
    assert_eq!(
        game.app
            .world_mut()
            .query::<&TickingSound>()
            .iter(game.app.world())
            .count(),
        1,
        "the clock is the one ticking"
    );
    let clock = game
        .app
        .world()
        .resource::<Time<Virtual>>()
        .relative_speed();
    assert!(
        (clock - pace).abs() < 0.01,
        "the game's clock runs that slow, the player's with it: {clock}"
    );
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.run_seconds(0.3);
    game.key(KeyCode::KeyD, ButtonState::Released);
    centered_on_player(&mut game);
    game.run_seconds(4.0);
    assert_eq!(slow(&mut game), 1.0, "then time runs on again");
    assert_eq!(
        game.app
            .world_mut()
            .query::<&TickingSound>()
            .iter(game.app.world())
            .count(),
        0,
        "and the clock has stopped ticking"
    );
    assert_eq!(
        game.app
            .world()
            .resource::<Time<Virtual>>()
            .relative_speed(),
        1.0
    );
}
