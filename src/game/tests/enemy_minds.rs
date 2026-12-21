//! What an enemy keeps in mind beside its body: it takes turns with the
//! others to strike, a caster steps back from a player too near, a quick one
//! hops back from a blow it sees coming, a tough one goes berserk once badly
//! hurt, and an idle one walks its patrol.

use super::super::*;
use crate::game::{combat::EnemyMind, player::Strike, player::Thrown};
use std::{path::Path, time::Duration};

use bevy::{prelude::MinimalPlugins, state::app::StatesPlugin, time::TimeUpdateStrategy};

#[test]
fn only_two_strike_at_once_and_the_others_wait_their_turn_on_both_sides() {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("the data should load");
    data.enemies.idle_life.startle_hop_h = 0.0;
    data.enemies.tactics.max_attackers = 2;
    // A flat street, the player in the middle and two blade units to each
    // side of them, all in sight.
    *data.rooms.get_mut(&3).expect("room 3 should exist") = yaml_serde::from_str(
        "
room_id: 3
size: { width_h: 48, height_h: 27 }
player_spawn: { x_h: 23, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: blade_unit, position_h: { x: 15, y: 1 }, facing: right }
  - { type_id: blade_unit, position_h: { x: 17, y: 1 }, facing: right }
  - { type_id: blade_unit, position_h: { x: 29, y: 1 } }
  - { type_id: blade_unit, position_h: { x: 31, y: 1 } }
bonus: { x_h: 43, y_h: 1 }
",
    )
    .expect("the test layout should parse");
    let placeholder_sheet = SpriteSheet {
        image: Handle::default(),
        layout: Handle::default(),
        frame_size: Vec2::new(128.0, 128.0),
        frames: 1,
        fps: 1.0,
    };
    let mut sheets = BTreeMap::from([(String::from("player_idle"), placeholder_sheet.clone())]);
    for type_id in data.enemies.types.keys() {
        sheets.insert(type_id.idle_sheet().to_string(), placeholder_sheet.clone());
    }
    let tactics = (
        data.enemies.tactics.max_attackers,
        data.enemies.tactics.wait_distance_h,
        data.enemies.tactics.wait_spacing_h,
    );
    let mut session = RunSession {
        room_id: 3,
        ..default()
    };
    session.playtest.infinite_health = true;

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_state(GameScreen::Playing)
        .insert_resource(data)
        .insert_resource(SpriteSheets(sheets))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .insert_resource(session)
        .insert_resource(RandomState(0x7475_726e_7321_2121))
        .init_resource::<SoundQueue>()
        .add_message::<BonusTell>()
        .add_message::<Tally>()
        .add_message::<combat::DustMoment>()
        .add_systems(
            Startup,
            |mut commands: Commands, data: Res<GameData>, sheets: Res<SpriteSheets>| {
                let room = data.rooms.get(&3).expect("the room is in the data");
                world::spawn_room_platforms(&mut commands, room, &data);
                world::spawn_player(&mut commands, room, &data, &sheets);
                world::spawn_enemies(
                    &mut commands,
                    room,
                    data.chapter(1),
                    &data,
                    &sheets,
                    None,
                    None,
                );
            },
        )
        .add_systems(
            Update,
            (
                combat::deal_the_turns,
                combat::update_enemy_ai,
                combat::update_enemy_platform_physics,
            )
                .chain(),
        );

    let mut most_winding_up = 0;
    for _ in 0..120 {
        app.update();
        let world = app.world_mut();
        let winding_up = world
            .query::<&EnemyBody>()
            .iter(world)
            .filter(|enemy| enemy.windup_remaining > 0.0)
            .count();
        most_winding_up = most_winding_up.max(winding_up);
    }
    assert!(
        most_winding_up <= tactics.0,
        "no more than {} should wind up at once, but {most_winding_up} did",
        tactics.0
    );
    let world = app.world_mut();
    let player_x = world
        .query_filtered::<&Transform, With<PlayerBody>>()
        .single(world)
        .expect("one player")
        .translation
        .x;
    let waiting = world
        .query::<(&Transform, &EnemyMind)>()
        .iter(world)
        .filter(|(_, mind)| !mind.turn)
        .map(|(transform, _)| (transform.translation.x - player_x) / H_WORLD_UNITS)
        .collect::<Vec<_>>();
    assert_eq!(
        waiting.len(),
        2,
        "the two furthest should be waiting their turn"
    );
    assert!(
        waiting.iter().any(|x| *x < 0.0) && waiting.iter().any(|x| *x > 0.0),
        "those waiting should stand on both sides of the player, but stand at {waiting:?} H"
    );
    assert!(
        waiting
            .iter()
            .all(|x| (tactics.1 - 0.5..=tactics.1 + tactics.2 + 0.5).contains(&x.abs())),
        "those waiting should keep about {} H off, but stand at {waiting:?} H",
        tactics.1
    );
}

#[test]
fn a_hooded_warden_steps_back_from_a_player_too_near_while_its_spell_cools() {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("the data should load");
    data.enemies.idle_life.startle_hop_h = 0.0;
    // A flat street, the player 1.5 H from a hooded warden.
    *data.rooms.get_mut(&3).expect("room 3 should exist") = yaml_serde::from_str(
        "
room_id: 3
size: { width_h: 48, height_h: 27 }
player_spawn: { x_h: 18.5, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: hooded_warden, position_h: { x: 20, y: 1 } }
bonus: { x_h: 43, y_h: 1 }
",
    )
    .expect("the test layout should parse");
    let within_h = data
        .enemies
        .types
        .get("hooded_warden")
        .expect("the type is in the data")
        .backs_away_within_h
        .expect("the warden should mind its distance");
    let placeholder_sheet = SpriteSheet {
        image: Handle::default(),
        layout: Handle::default(),
        frame_size: Vec2::new(128.0, 128.0),
        frames: 1,
        fps: 1.0,
    };
    let mut sheets = BTreeMap::from([(String::from("player_idle"), placeholder_sheet.clone())]);
    for type_id in data.enemies.types.keys() {
        sheets.insert(type_id.idle_sheet().to_string(), placeholder_sheet.clone());
    }
    let mut session = RunSession {
        room_id: 3,
        ..default()
    };
    session.playtest.infinite_health = true;

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_state(GameScreen::Playing)
        .insert_resource(data)
        .insert_resource(SpriteSheets(sheets))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .insert_resource(session)
        .insert_resource(RandomState(0x6d61_6765_2121_2121))
        .init_resource::<SoundQueue>()
        .add_message::<BonusTell>()
        .add_message::<Tally>()
        .add_message::<combat::DustMoment>()
        .add_systems(
            Startup,
            |mut commands: Commands, data: Res<GameData>, sheets: Res<SpriteSheets>| {
                let room = data.rooms.get(&3).expect("the room is in the data");
                world::spawn_room_platforms(&mut commands, room, &data);
                world::spawn_player(&mut commands, room, &data, &sheets);
                world::spawn_enemies(
                    &mut commands,
                    room,
                    data.chapter(1),
                    &data,
                    &sheets,
                    None,
                    None,
                );
            },
        )
        .add_systems(
            Update,
            (
                combat::deal_the_turns,
                combat::update_enemy_ai,
                combat::update_enemy_platform_physics,
            )
                .chain(),
        );

    let mut furthest_h: f32 = 0.0;
    for _ in 0..80 {
        app.update();
        let world = app.world_mut();
        let (enemy, transform) = world
            .query::<(&EnemyBody, &Transform)>()
            .single(world)
            .expect("the warden should still be in the room");
        assert!(
            (enemy.home_y - enemy.feet_offset - H_WORLD_UNITS).abs() < 0.5,
            "stepping back keeps it on its floor"
        );
        furthest_h = furthest_h.max(transform.translation.x / H_WORLD_UNITS - 18.5);
    }
    assert!(
        furthest_h >= within_h - 0.3,
        "the warden should have stepped back to about {within_h} H off, but got {furthest_h} H"
    );
}

#[test]
fn a_cat_hops_back_from_a_blow_it_sees_coming_and_a_brute_goes_berserk() {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("the data should load");
    data.enemies.idle_life.startle_hop_h = 0.0;
    data.enemies
        .types
        .get_mut("catto")
        .and_then(|catto| catto.dodge.as_mut())
        .expect("the cat should dodge")
        .chance = 1.0;
    // Not pouncing yet: a cat winding up stands its ground.
    data.enemies
        .types
        .get_mut("catto")
        .and_then(|catto| catto.attack.as_mut())
        .expect("the cat pounces")
        .start_range_h = Some(0.1);
    // A flat street: a cat just ahead of the player, and an abomination far
    // off.
    *data.rooms.get_mut(&3).expect("room 3 should exist") = yaml_serde::from_str(
        "
room_id: 3
size: { width_h: 48, height_h: 27 }
player_spawn: { x_h: 19, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: catto, position_h: { x: 20.2, y: 1 } }
  - { type_id: abomination, position_h: { x: 40, y: 1 } }
bonus: { x_h: 43, y_h: 1 }
",
    )
    .expect("the test layout should parse");
    let berserk_at = data
        .enemies
        .types
        .get("abomination")
        .expect("the type is in the data")
        .berserk
        .as_ref()
        .expect("the abomination should go berserk")
        .health_fraction;
    let placeholder_sheet = SpriteSheet {
        image: Handle::default(),
        layout: Handle::default(),
        frame_size: Vec2::new(128.0, 128.0),
        frames: 1,
        fps: 1.0,
    };
    let mut sheets = BTreeMap::from([(String::from("player_idle"), placeholder_sheet.clone())]);
    for type_id in data.enemies.types.keys() {
        sheets.insert(type_id.idle_sheet().to_string(), placeholder_sheet.clone());
    }
    let mut session = RunSession {
        room_id: 3,
        ..default()
    };
    session.playtest.infinite_health = true;

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_state(GameScreen::Playing)
        .insert_resource(data)
        .insert_resource(SpriteSheets(sheets))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .insert_resource(session)
        .insert_resource(RandomState(0x646f_6467_6521_2121))
        .init_resource::<SoundQueue>()
        .add_message::<BonusTell>()
        .add_message::<Tally>()
        .add_message::<combat::DustMoment>()
        .add_systems(
            Startup,
            |mut commands: Commands, data: Res<GameData>, sheets: Res<SpriteSheets>| {
                let room = data.rooms.get(&3).expect("the room is in the data");
                world::spawn_room_platforms(&mut commands, room, &data);
                world::spawn_player(&mut commands, room, &data, &sheets);
                world::spawn_enemies(
                    &mut commands,
                    room,
                    data.chapter(1),
                    &data,
                    &sheets,
                    None,
                    None,
                );
            },
        )
        .add_systems(
            Update,
            (
                combat::deal_the_turns,
                combat::update_enemy_ai,
                combat::update_enemy_platform_physics,
            )
                .chain(),
        );
    app.update();

    // The player faces the cat and starts a blow at it.
    let world = app.world_mut();
    let mut player = world
        .query::<&mut PlayerBody>()
        .single_mut(world)
        .expect("one player");
    player.facing = 1.0;
    player.strike = Some(Strike {
        thrown: Thrown::Attack {
            air: false,
            step: 0,
        },
        contact_in_s: 0.2,
    });
    // And the abomination far off is badly hurt.
    let (abomination, speed) = {
        let mut enemies = world.query::<(Entity, &mut EnemyBody)>();
        let (entity, mut enemy) = enemies
            .iter_mut(world)
            .find(|(_, enemy)| enemy.type_id == "abomination")
            .expect("the abomination should be in the room");
        enemy.health = enemy.max_health * berserk_at * 0.5;
        (entity, enemy.movement_speed_h_s)
    };
    let mut furthest_x: f32 = 0.0;
    for _ in 0..20 {
        app.update();
        let world = app.world_mut();
        let (_, transform) = world
            .query::<(&EnemyBody, &Transform)>()
            .iter(world)
            .find(|(enemy, _)| enemy.type_id == "catto")
            .expect("the cat should be in the room");
        furthest_x = furthest_x.max(transform.translation.x / H_WORLD_UNITS);
    }
    assert!(
        furthest_x > 21.0,
        "the cat should have hopped back from the blow, but got no further than {furthest_x} H"
    );
    let mind = app
        .world()
        .get::<EnemyMind>(abomination)
        .expect("the abomination should have a mind");
    let body = app
        .world()
        .get::<EnemyBody>(abomination)
        .expect("the abomination should have a body");
    assert!(mind.berserk, "a badly hurt abomination goes berserk");
    assert!(body.movement_speed_h_s > speed, "and moves faster for it");
}

#[test]
fn an_idle_enemy_walks_its_patrol_and_looks_both_ways() {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("the data should load");
    // A flat street, the player far out of sight of a blade unit.
    *data.rooms.get_mut(&3).expect("room 3 should exist") = yaml_serde::from_str(
        "
room_id: 3
size: { width_h: 60, height_h: 27 }
player_spawn: { x_h: 2, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 60, height: 1 } }
enemy_spawns:
  - { type_id: blade_unit, position_h: { x: 40, y: 1 } }
bonus: { x_h: 55, y_h: 1 }
",
    )
    .expect("the test layout should parse");
    let patrol_h = data.enemies.idle_life.patrol_h;
    let placeholder_sheet = SpriteSheet {
        image: Handle::default(),
        layout: Handle::default(),
        frame_size: Vec2::new(128.0, 128.0),
        frames: 1,
        fps: 1.0,
    };
    let mut sheets = BTreeMap::from([(String::from("player_idle"), placeholder_sheet.clone())]);
    for type_id in data.enemies.types.keys() {
        sheets.insert(type_id.idle_sheet().to_string(), placeholder_sheet.clone());
    }

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_state(GameScreen::Playing)
        .insert_resource(data)
        .insert_resource(SpriteSheets(sheets))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .insert_resource(RunSession {
            room_id: 3,
            ..default()
        })
        .insert_resource(RandomState(0x7061_7472_6f6c_2121))
        .init_resource::<SoundQueue>()
        .add_message::<BonusTell>()
        .add_message::<Tally>()
        .add_message::<combat::DustMoment>()
        .add_systems(
            Startup,
            |mut commands: Commands, data: Res<GameData>, sheets: Res<SpriteSheets>| {
                let room = data.rooms.get(&3).expect("the room is in the data");
                world::spawn_room_platforms(&mut commands, room, &data);
                world::spawn_player(&mut commands, room, &data, &sheets);
                world::spawn_enemies(
                    &mut commands,
                    room,
                    data.chapter(1),
                    &data,
                    &sheets,
                    None,
                    None,
                );
            },
        )
        .add_systems(
            Update,
            (
                combat::deal_the_turns,
                combat::update_enemy_ai,
                combat::update_enemy_platform_physics,
            )
                .chain(),
        );

    let (mut least_x, mut most_x) = (f32::MAX, f32::MIN);
    let mut facings = Vec::new();
    for _ in 0..600 {
        app.update();
        let world = app.world_mut();
        let (enemy, transform) = world
            .query::<(&EnemyBody, &Transform)>()
            .single(world)
            .expect("the blade unit should be in the room");
        assert!(!enemy.engaged, "a player across the room goes unnoticed");
        let x = transform.translation.x / H_WORLD_UNITS;
        least_x = least_x.min(x);
        most_x = most_x.max(x);
        if !facings.contains(&enemy.facing) {
            facings.push(enemy.facing);
        }
    }
    assert!(
        most_x - least_x > 0.5,
        "an idle enemy should walk about, but kept between {least_x} and {most_x} H"
    );
    assert!(
        least_x >= 40.0 - patrol_h - 0.1 && most_x <= 40.0 + patrol_h + 0.1,
        "and keep within {patrol_h} H of its post, but went from {least_x} to {most_x} H"
    );
    assert_eq!(facings.len(), 2, "and look both ways");
}
