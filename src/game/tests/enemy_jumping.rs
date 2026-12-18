use super::super::*;
use crate::data::RoomConfig;
use std::{path::Path, time::Duration};

use bevy::{prelude::MinimalPlugins, state::app::StatesPlugin, time::TimeUpdateStrategy};

#[test]
fn jumping_enemy_climbs_the_staircase_to_a_player_on_a_higher_platform() {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("Chapter 1 data should load");
    // A fixed layout, independent of the authored rooms: a floor, two plank
    // steps, and a walkway whose top is 7 H up, with one crimson duelist, which jumps.
    let room = data.rooms.get_mut(&3).expect("room 3 should exist");
    let layout: RoomConfig = yaml_serde::from_str(
        "
room_id: 3
size: { width_h: 48, height_h: 27 }
player_spawn: { x_h: 2.5, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
  - { material: city_pavement, rect_h: { x: 13, y: 6, width: 14, height: 1 } }
  - { material: city_plating, rect_h: { x: 6, y: 2.75, width: 3, height: 0.25 } }
  - { material: city_plating, rect_h: { x: 10, y: 4.75, width: 3, height: 0.25 } }
enemy_spawns:
  - { type_id: crimson_duelist, position_h: { x: 8, y: 1 } }
bonus: { x_h: 43, y_h: 1 }
",
    )
    .expect("the test layout should parse");
    *room = layout;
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
        .insert_resource(data)
        .insert_resource(SpriteSheets(sheets))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .init_state::<GameScreen>()
        .insert_resource(RunSession {
            room_id: 3,
            ..default()
        })
        .insert_resource(RandomState(0x6a75_6d70_2121_2121))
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
                combat::update_enemy_ai,
                combat::update_enemy_platform_physics,
            )
                .chain(),
        );
    app.update();

    // Stand the player on the walkway, at x = 18.
    let mut enemies = app.world_mut().query_filtered::<Entity, With<EnemyBody>>();
    let climber = enemies
        .single(app.world())
        .expect("the layout should spawn one blade unit");
    let player_feet_y = 7.0 * H_WORLD_UNITS;
    let mut players = app
        .world_mut()
        .query_filtered::<&mut Transform, With<PlayerBody>>();
    players
        .single_mut(app.world_mut())
        .expect("room should spawn one player")
        .translation = Vec3::new(
        18.0 * H_WORLD_UNITS,
        player_feet_y + 0.5 * H_WORLD_UNITS,
        4.0,
    );

    let mut jumped = false;
    let mut reached_player_level = false;
    for _ in 0..200 {
        app.update();
        let enemy = app
            .world()
            .get::<EnemyBody>(climber)
            .expect("the duelist should remain spawned");
        jumped |= enemy.jump.is_some();
        let feet_y = enemy.home_y - enemy.feet_offset;
        if enemy.grounded && (feet_y - player_feet_y).abs() <= 1.0 {
            reached_player_level = true;
            break;
        }
    }
    assert!(jumped, "the duelist should jump instead of waiting below");
    assert!(
        reached_player_level,
        "the duelist should climb onto the player's platform"
    );
}

/// The knight the game once fielded as a boss, kept for this test: a jump
/// slam among its attacks. It idles in the sheet every unknown type does.
const KNIGHT: &str = "
hurtbox_h: { width: 0.6, height: 0.9 }
health: 450
material: metal
head_px: { x: 68, y: 29, size: 16 }
movement_speed_h_s: 3.2
movement: jump
jump_height_h: 2.75
behavior: boss
sprite:
  scale: 1.8
  top_padding_px: 31
  bottom_padding_px: 0
  origin_above_feet_px: 16
attacks:
  - kind: two_hit_melee_combo
    clip: combo
    strike_frame: 9
    hits: 2
    damage_per_hit: 10
    hitbox_h: { x: -0.25, y: 0, width: 1.55, height: 1.45 }
    cooldown_s: 1.6
    windup_s: 0.5
  - kind: telegraphed_lunge
    clip: lunge
    strike_frame: 5
    damage: 16
    hitbox_h: { x: 0, y: 0, width: 1.55, height: 0.8 }
    trail_effect: { sheet: vfx_dark_streak, size_h: 0.8 }
    cooldown_s: 1.9
    windup_s: 0.55
  - kind: jump_slam
    clip: jump
    strike_frame: 2
    damage: 18
    hitbox_h: { x: -1.2, y: -0.6, width: 2.4, height: 1.8 }
    cooldown_s: 2.5
    windup_s: 0.6
  - kind: projectile
    clip: buff
    strike_frame: 8
    damage: 14
    projectile_size_h: { width: 0.6, height: 0.6 }
    projectile_speed_h_s: 4
    min_range_h: 4
    cooldown_s: 2.6
    windup_s: 0.7
    phase: two
    shot: { sheet: vfx_dark_orb, size_h: 0.9, burst: vfx_dark_orb_end }
phases:
  - health_fraction_at_or_below: 0.5
    cooldown_multiplier: 0.75
";

#[test]
fn a_knights_jump_slam_damages_the_player_on_landing() {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("Chapter 1 data should load");
    data.enemies.types.insert(
        "knight".parse().expect("a valid type ID"),
        yaml_serde::from_str(KNIGHT).expect("the knight should parse"),
    );
    // A flat hall, independent of the authored boss room.
    let room = data.rooms.get_mut(&10).expect("room 10 should exist");
    let layout: RoomConfig = yaml_serde::from_str(
        "
room_id: 10
size: { width_h: 48, height_h: 22.5 }
player_spawn: { x_h: 2.5, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: knight, position_h: { x: 18, y: 1 } }
bonus: { x_h: 44, y_h: 1 }
",
    )
    .expect("the test layout should parse");
    *room = layout;
    let slam_index = data
        .enemies
        .types
        .get("knight")
        .expect("the type is in the data")
        .attacks
        .iter()
        .position(|attack| attack.kind == "jump_slam")
        .expect("the knight should have a jump slam");
    let placeholder_sheet = SpriteSheet {
        image: Handle::default(),
        layout: Handle::default(),
        frame_size: Vec2::new(250.0, 250.0),
        frames: 1,
        fps: 1.0,
    };
    let sheets = SpriteSheets(BTreeMap::from([
        (String::from("player_idle"), placeholder_sheet.clone()),
        (String::from("blade_unit_idle"), placeholder_sheet),
    ]));

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_resource(data)
        .insert_resource(sheets)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .init_state::<GameScreen>()
        .insert_resource(RunSession {
            room_id: 10,
            ..default()
        })
        .insert_resource(RandomState(0x6a75_6d70_2121_2121))
        .init_resource::<SoundQueue>()
        .add_message::<BonusTell>()
        .add_message::<Tally>()
        .add_message::<combat::DustMoment>()
        .add_systems(
            Startup,
            |mut commands: Commands, data: Res<GameData>, sheets: Res<SpriteSheets>| {
                let room = data.rooms.get(&10).expect("the room is in the data");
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
                combat::update_enemy_ai,
                combat::update_enemy_platform_physics,
            )
                .chain(),
        );
    app.update();

    let mut bosses = app.world_mut().query::<&mut EnemyBody>();
    let mut boss = bosses
        .single_mut(app.world_mut())
        .expect("room 10 should spawn only the knight");
    boss.next_attack = slam_index;
    boss.engaged = true;

    let mut slammed = false;
    for _ in 0..500 {
        app.update();
        let mut bosses = app.world_mut().query::<&EnemyBody>();
        let boss = bosses
            .single(app.world())
            .expect("the knight should remain spawned");
        slammed |= boss.jump.is_some_and(|jump| jump.slam);
        if app.world().resource::<RunSession>().health < 50.0 {
            break;
        }
    }
    assert!(slammed, "the jump slam should launch the boss into the air");
    assert_eq!(
        app.world().resource::<RunSession>().health,
        50.0 - 18.0
            * app
                .world()
                .resource::<GameData>()
                .gameplay
                .room_flow
                .enemy_damage
                .multiplier(1),
        "the first hit should be the 18-damage slam landing, in chapter 1's measure"
    );
}

#[test]
fn a_monster_with_leap_art_plays_it_through_the_air() {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("Chapter 1 data should load");
    // A flat hall with the cat a pounce away from the player.
    *data.rooms.get_mut(&1).expect("room 1 should exist") = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 48, height_h: 13.5 }
player_spawn: { x_h: 10, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: catto, position_h: { x: 13, y: 1 } }
bonus: { x_h: 43, y_h: 1 }
",
    )
    .expect("the test layout should parse");
    let sheet = |frames, fps| SpriteSheet {
        image: Handle::default(),
        layout: Handle::default(),
        frame_size: Vec2::new(64.0, 64.0),
        frames,
        fps,
    };
    let mut sheets = BTreeMap::from([(String::from("player_idle"), sheet(1, 1.0))]);
    for type_id in data.enemies.types.keys() {
        sheets.insert(type_id.idle_sheet().to_string(), sheet(1, 1.0));
    }
    for (clip, frames, fps) in [
        ("walk", 12, 24.0),
        ("attack", 16, 24.0),
        ("pounce", 10, 24.0),
        ("jump", 8, 24.0),
        ("fall", 6, 18.0),
    ] {
        sheets.insert(format!("catto_{clip}"), sheet(frames, fps));
    }

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_resource(data)
        .insert_resource(SpriteSheets(sheets))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .init_state::<GameScreen>()
        .insert_resource(RunSession {
            room_id: 1,
            ..default()
        })
        .insert_resource(RandomState(0x6361_7474_6f21_2121))
        .init_resource::<SoundQueue>()
        .add_message::<BonusTell>()
        .add_message::<Tally>()
        .add_message::<combat::DustMoment>()
        .add_systems(
            Startup,
            |mut commands: Commands, data: Res<GameData>, sheets: Res<SpriteSheets>| {
                let room = data.rooms.get(&1).expect("the room is in the data");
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
                combat::update_enemy_ai,
                combat::update_enemy_platform_physics,
                assets::animate_sprites,
            )
                .chain(),
        );
    app.update();

    let mut airborne_frames = BTreeSet::new();
    let mut enemies = app.world_mut().query::<(&EnemyBody, &AnimatedSprite)>();
    for _ in 0..150 {
        app.update();
        let (enemy, animation) = enemies
            .single(app.world())
            .expect("the layout should spawn one cat");
        if !enemy.grounded && animation.sheet == "catto_jump" {
            airborne_frames.insert(animation.frame);
        }
    }
    assert!(
        !airborne_frames.is_empty(),
        "the cat should leap at a player a pounce away"
    );
    assert!(
        airborne_frames.len() > 1,
        "the cat's leap should play through its frames, not hold {airborne_frames:?}"
    );
}
