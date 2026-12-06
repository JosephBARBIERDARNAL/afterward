use super::*;
use crate::game::{audio::FireTrailSound, combat::DamageNumber};
use bevy::text::FontSize;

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
fn a_critical_hit_deals_twice_its_damage_and_is_written_large_in_its_own_colour() {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        *data.rooms.get_mut(&1).expect("room 1 should exist") =
            yaml_serde::from_str(HALL).expect("the hall should parse");
        // Every hit lands as a critical one.
        data.gameplay.player.melee.critical.chance = 1.0;
    }
    game.start_run();
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .playtest
        .infinite_health = true;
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
    // Its colour says what dealt it - the hero's own steel, not a power -
    // and only its size says it was critical.
    let tells = &game.data().gameplay.effects.tells;
    let (critical_px, critical_slam) = (tells.critical_px, tells.critical_slam);
    let world = game.app.world_mut();
    let (font, number) = world
        .query::<(&TextFont, &DamageNumber)>()
        .iter(world)
        .find(|(_, number)| number.slam > 1.0)
        .expect("the critical left its number");
    assert_eq!(number.color, Color::WHITE);
    assert!((number.slam - critical_slam).abs() < 0.01);
    let written = match font.font_size {
        FontSize::Px(size) => size / crate::game::fonts::FLOATING_TEXT_RESOLUTION,
        _ => 0.0,
    };
    assert!(
        (written - critical_px).abs() < 0.01,
        "written {critical_px} tall, not {written}"
    );
}
