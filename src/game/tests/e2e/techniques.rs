use super::*;

/// A hall of its own with one enemy far ahead of the player, out of a hit's
/// reach but in sight.
const HALL: &str = "
room_id: 1
chapter_id: 1
size: { width_h: 24, height_h: 13.5 }
background_profiles: [city_teal_evening]
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: heavy_unit, position_h: { x: 9, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
exit: { x_h: 22, y_h: 1 }
";

#[test]
fn grab_hauls_the_nearest_enemy_in_sight_to_the_player_once_it_is_earned() {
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
    let distance = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        let player = world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .single(world)
            .expect("one player")
            .translation
            .x;
        let enemy = world
            .query_filtered::<&Transform, With<EnemyBody>>()
            .single(world)
            .expect("one enemy")
            .translation
            .x;
        (enemy - player).abs() / H_WORLD_UNITS
    };

    game.tap(KeyCode::KeyU);
    game.run_seconds(0.5);
    assert!(distance(&mut game) > 4.0, "no Grab before it is earned");

    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .owned_bonuses = vec![BonusPick::new("grab", BonusRarity::Epic)];
    let before = distance(&mut game);
    let hooks = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<&crate::game::combat::grab_hook::GrabHook>()
            .iter(world)
            .count()
    };
    game.tap(KeyCode::KeyU);
    game.run_seconds(0.12);
    assert_eq!(hooks(&mut game), 1, "a hook is thrown on its chain");
    assert!(
        (distance(&mut game) - before).abs() < 0.1,
        "and the enemy stays where it is until the hook bites"
    );
    game.run_seconds(0.5);
    assert_eq!(hooks(&mut game), 0, "the hook comes away once it is in");
    assert!(
        distance(&mut game) < 2.0,
        "the enemy is hauled in front of the player"
    );
    assert!(
        game.enemies()
            .iter()
            .all(|(health, max_health)| health < max_health),
        "and takes the Grab's blow"
    );
}

#[test]
fn pounce_leaps_onto_the_nearest_enemy_in_sight_and_lands_a_blow() {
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
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .owned_bonuses = vec![BonusPick::new("pounce", BonusRarity::Epic)];

    game.tap(KeyCode::KeyI);
    game.run_seconds(0.4);
    let world = game.app.world_mut();
    let player = world
        .query_filtered::<&Transform, With<PlayerBody>>()
        .single(world)
        .expect("one player")
        .translation
        / H_WORLD_UNITS;
    assert!(
        (7.5..9.0).contains(&player.x),
        "the player landed beside the enemy, on the near side, at {}",
        player.x
    );
    assert!(
        player.y < 2.0,
        "on the floor rather than on top of it, at {}",
        player.y
    );
    assert!(
        game.enemies()
            .iter()
            .all(|(health, max_health)| health < max_health),
        "and struck it"
    );
}

#[test]
fn a_parry_turns_a_shot_aside_while_the_guard_is_up() {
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
        .owned_bonuses = vec![BonusPick::new("parry", BonusRarity::Epic)];
    let health = game.session().health;

    game.tap(KeyCode::KeyK);
    game.hit_player(20.0);
    game.run_seconds(0.1);
    assert_eq!(game.session().health, health, "the parry turned it aside");

    // Once the guard is down, a shot lands.
    game.run_seconds(1.0);
    game.hit_player(20.0);
    game.run_seconds(0.1);
    assert!(game.session().health < health);
}

#[test]
fn the_slam_is_only_thrown_once_it_is_earned() {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") = yaml_serde::from_str(HALL).expect("the hall should parse");
    game.start_run();
    let slams = |game: &mut HeadlessGame| {
        game.tap(KeyCode::Space);
        game.run_seconds(0.2);
        game.key(KeyCode::KeyS, ButtonState::Pressed);
        game.tap(KeyCode::KeyJ);
        let world = game.app.world_mut();
        let slamming = world
            .query::<&PlayerBody>()
            .single(world)
            .expect("one player")
            .slamming;
        game.key(KeyCode::KeyS, ButtonState::Released);
        game.run_seconds(1.0);
        slamming
    };
    assert!(!slams(&mut game), "no Slam before it is earned");
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .owned_bonuses = vec![BonusPick::new("slam", BonusRarity::Epic)];
    assert!(slams(&mut game));
}

/// The hall with no one in it.
const EMPTY_HALL: &str = "
room_id: 1
chapter_id: 1
size: { width_h: 24, height_h: 13.5 }
background_profiles: [city_teal_evening]
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
exit: { x_h: 22, y_h: 1 }
";

#[test]
fn grab_and_pounce_are_thrown_even_with_no_one_to_reach() {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") =
        yaml_serde::from_str(EMPTY_HALL).expect("the hall should parse");
    game.start_run();
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .owned_bonuses = vec![
        BonusPick::new("grab", BonusRarity::Epic),
        BonusPick::new("pounce", BonusRarity::Epic),
    ];
    let player = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<(&PlayerBody, &Transform)>()
            .single(world)
            .map(|(player, transform)| (player.action, transform.translation.x))
            .expect("one player")
    };

    game.tap(KeyCode::KeyU);
    assert!(
        matches!(
            player(&mut game).0,
            Some(PlayerAction::Strike {
                strike: crate::data::MeleeStrike::GrabWhiff,
                ..
            })
        ),
        "the grab is thrown at the air"
    );
    game.run_seconds(1.0);

    let (_, from) = player(&mut game);
    game.tap(KeyCode::KeyI);
    game.run_seconds(0.5);
    let (_, to) = player(&mut game);
    assert!(
        (to - from).abs() > 1.5 * H_WORLD_UNITS,
        "the pounce leaps ahead all the same: {from} to {to}"
    );
}

#[test]
fn grab_strikes_an_armored_enemy_in_its_way_instead_of_flying_through_it() {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") = yaml_serde::from_str(&HALL.replace(
        "position_h: { x: 9, y: 1 } }",
        "position_h: { x: 9, y: 1 }, armor_layers: 2 }",
    ))
    .expect("the hall should parse");
    game.start_run();
    let session = &mut *game.app.world_mut().resource_mut::<RunSession>();
    session.playtest.infinite_health = true;
    session.owned_bonuses = vec![BonusPick::new("grab", BonusRarity::Epic)];
    let enemy = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<(&EnemyBody, &Transform)>()
            .single(world)
            .map(|(enemy, transform)| (enemy.armor, transform.translation.x))
            .expect("one enemy")
    };
    let (armor, x) = enemy(&mut game);

    game.tap(KeyCode::KeyU);
    game.run_seconds(0.5);
    let (struck_armor, struck_x) = enemy(&mut game);
    assert_eq!(struck_armor, armor - 1, "the hook breaks a layer of armor");
    assert!(
        (struck_x - x).abs() < 1.0 * H_WORLD_UNITS,
        "but cannot haul an armored body in"
    );
}

#[test]
fn grab_never_reaches_an_enemy_behind_the_player() {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") = yaml_serde::from_str(
        &HALL
            .replace(
                "player_spawn: { x_h: 3, y_h: 1 }",
                "player_spawn: { x_h: 12, y_h: 1 }",
            )
            .replace(
                "position_h: { x: 9, y: 1 } }",
                "position_h: { x: 8, y: 1 } }",
            ),
    )
    .expect("the hall should parse");
    game.start_run();
    let session = &mut *game.app.world_mut().resource_mut::<RunSession>();
    session.playtest.infinite_health = true;
    session.owned_bonuses = vec![BonusPick::new("grab", BonusRarity::Epic)];
    let world = game.app.world_mut();
    let behind = world
        .query_filtered::<&Transform, With<EnemyBody>>()
        .single(world)
        .expect("one enemy")
        .translation
        .x;
    let mut players = world.query::<(&mut PlayerBody, &Transform)>();
    let (mut player, transform) = players.single_mut(world).expect("one player");
    // Turned away from the enemy, which stands at the player's back.
    player.facing = (transform.translation.x - behind).signum();

    game.tap(KeyCode::KeyU);
    game.run_seconds(0.5);
    let world = game.app.world_mut();
    let enemy = world
        .query::<(&EnemyBody, &Transform)>()
        .single(world)
        .map(|(enemy, transform)| (enemy.health, enemy.max_health, transform.translation.x))
        .expect("one enemy");
    assert!(
        (enemy.2 - behind).abs() < 0.5 * H_WORLD_UNITS && (enemy.0 - enemy.1).abs() < f32::EPSILON,
        "the enemy behind is neither hauled nor struck"
    );
}
