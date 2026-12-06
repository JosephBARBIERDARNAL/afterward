use super::super::*;
use std::{path::Path, time::Duration};

use bevy::{prelude::MinimalPlugins, state::app::StatesPlugin, time::TimeUpdateStrategy};

#[test]
fn blade_unit_bobs_while_walking_and_returns_to_idle_pose() {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("Chapter 1 data should load");
    // Enemies stand where they were put and start without a hop, as the
    // checks below expect.
    data.enemies.idle_life.patrol_h = 0.0;
    data.enemies.idle_life.startle_hop_h = 0.0;
    // The blade unit walks on legs of its own; given the procedural gait here,
    // it shows the gait a type walking on its idle sheet would have.
    data.enemies
        .types
        .get_mut("blade_unit")
        .expect("the blade unit should be a type")
        .procedural_movement = Some(crate::data::ProceduralMovementConfig {
        bob_height_h: 0.06,
        cycles_per_h: 1.0,
        lean_degrees: 3.0,
    });
    // A fixed layout, independent of the authored rooms: a flat floor with
    // the player on the left and one blade_unit ahead.
    *data.rooms.get_mut(&1).expect("room 1 should exist") = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 48, height_h: 13.5 }
player_spawn: { x_h: 2.5, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: blade_unit, position_h: { x: 10, y: 1 } }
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

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_resource(data)
        .insert_resource(SpriteSheets(sheets))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .init_state::<GameScreen>()
        .insert_resource(RunSession {
            room_id: 1,
            ..default()
        })
        .insert_resource(RandomState(0x626f_6221_2121_2121))
        .init_resource::<SoundQueue>()
        .add_message::<BonusTell>()
        .add_message::<Tally>()
        .init_resource::<SlowTime>()
        .add_message::<SlowDown>()
        .add_systems(
            Startup,
            |mut commands: Commands,
             data: Res<GameData>,
             mut session: ResMut<RunSession>,
             sheets: Res<SpriteSheets>| {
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
                session.world_loaded = true;
            },
        )
        .add_systems(Update, combat::update_enemy_ai);

    app.update();
    let (blade_unit, home_y) = {
        let mut enemies = app.world_mut().query::<(Entity, &EnemyBody)>();
        let (entity, enemy) = enemies
            .iter(app.world())
            .find(|(_, enemy)| enemy.type_id == "blade_unit")
            .expect("room 1 should spawn a BladeUnit");
        (entity, enemy.home_y)
    };
    let mut highest_position = home_y;
    for _ in 0..6 {
        app.update();
        let position_y = app
            .world()
            .get::<Transform>(blade_unit)
            .expect("BladeUnit should remain spawned")
            .translation
            .y;
        highest_position = highest_position.max(position_y);
    }
    assert!(
        highest_position > home_y,
        "walking should produce a step bob"
    );

    let player = {
        let mut players = app.world_mut().query_filtered::<Entity, With<PlayerBody>>();
        players
            .single(app.world())
            .expect("room should spawn one player")
    };
    let blade_unit_x = app
        .world()
        .get::<Transform>(blade_unit)
        .expect("BladeUnit should remain spawned")
        .translation
        .x;
    // Within the BladeUnit's reach, whatever its authored hitbox is, so it
    // stops walking and settles back into its idle pose.
    let stand_off = {
        let enemy = app
            .world()
            .get::<EnemyBody>(blade_unit)
            .expect("BladeUnit should remain spawned");
        let half_width = app
            .world()
            .resource::<GameData>()
            .gameplay
            .player
            .hurtbox_h
            .width
            / 2.0;
        (enemy
            .attacks
            .first()
            .expect("the enemy has an attack")
            .reach_h
            + half_width)
            * 0.5
            * H_WORLD_UNITS
    };
    let player_y = app
        .world()
        .get::<Transform>(player)
        .expect("player should remain spawned")
        .translation
        .y;
    app.world_mut()
        .get_mut::<Transform>(player)
        .expect("player should remain spawned")
        .translation = Vec3::new(blade_unit_x - stand_off, player_y, 0.0);
    app.world_mut()
        .get_mut::<EnemyBody>(blade_unit)
        .expect("BladeUnit should remain spawned")
        .attack_cooldown = 10.0;

    app.update();
    let blade_unit_transform = app
        .world()
        .get::<Transform>(blade_unit)
        .expect("BladeUnit should remain spawned");
    assert_eq!(blade_unit_transform.translation.y, home_y);
    assert_eq!(blade_unit_transform.rotation, Quat::IDENTITY);
}
