use super::*;

/// A hall of its own, with a row of enemies ahead of the player: the first
/// within a hit's reach of the spawn, the others standing close together.
const HALL: &str = "
room_id: 1
chapter_id: 1
size: { width_h: 24, height_h: 13.5 }
background_profiles: [city_teal_evening]
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: heavy_unit, position_h: { x: 3.9, y: 1 } }
  - { type_id: heavy_unit, position_h: { x: 6.5, y: 1 } }
  - { type_id: heavy_unit, position_h: { x: 8, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
exit: { x_h: 22, y_h: 1 }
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
fn burn_and_poison_wait_for_armor_to_go() {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") = yaml_serde::from_str(HALL).expect("the hall should parse");
    game.start_run();
    let world = game.app.world_mut();
    for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
        enemy.armor = 1;
        enemy.statuses.burn_dps = 10.0;
        enemy.statuses.burn_s = 10.0;
        enemy.statuses.poison = 3;
        enemy.statuses.poison_s = 10.0;
    }
    game.run_seconds(1.0);
    assert!(
        game.enemies()
            .iter()
            .all(|(health, max_health)| health == max_health),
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
fn poison_passes_on_to_the_nearest_enemy_when_its_body_dies() {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") = yaml_serde::from_str(HALL).expect("the hall should parse");
    game.start_run();
    // The middle one dies of its poison; the nearest of the others takes it.
    let world = game.app.world_mut();
    let mut enemies = world
        .query::<(&mut EnemyBody, &Transform)>()
        .iter_mut(world)
        .collect::<Vec<_>>();
    enemies.sort_by(|a, b| a.1.translation.x.total_cmp(&b.1.translation.x));
    enemies[1].0.health = 1.0;
    enemies[1].0.statuses.poison = 4;
    enemies[1].0.statuses.poison_s = 10.0;
    game.run_seconds(1.5);
    let world = game.app.world_mut();
    let poisoned = world
        .query::<&EnemyBody>()
        .iter(world)
        .filter(|enemy| enemy.health > 0.0 && enemy.statuses.poison > 0)
        .count();
    assert_eq!(poisoned, 1, "one enemy took the poison on");
}

#[test]
fn spark_dash_wounds_the_enemies_near_where_a_dash_ends() {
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
