//! Each type gets about the room its own way (`movement` of
//! `enemies/enemy_types.yaml`): a walker keeps to its floor, a climber hauls
//! itself up a ledge's side, a flier takes to the air, a wall walker runs up
//! a wall, and one that stands its ground never moves.

use super::super::*;
use crate::data::RoomConfig;
use std::{path::Path, time::Duration};

use bevy::{prelude::MinimalPlugins, state::app::StatesPlugin, time::TimeUpdateStrategy};

/// A floor with a block on it whose top is `ledge_h` up, from x = 13 to 27,
/// one `type_id` at x = 6 and the player standing on the block at x = 18,
/// engaged from the start. Returns the app and the enemy.
fn on_a_ledge(type_id: &str, ledge_h: f32) -> (App, Entity) {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("the data should load");
    data.enemies.idle_life.startle_hop_h = 0.0;
    let layout: RoomConfig = yaml_serde::from_str(&format!(
        "
room_id: 3
size: {{ width_h: 40, height_h: 16 }}
player_spawn: {{ x_h: 2.5, y_h: 1 }}
platforms:
  - {{ material: city_pavement, rect_h: {{ x: 0, y: 0, width: 40, height: 1 }} }}
{}
enemy_spawns:
  - {{ type_id: {type_id}, position_h: {{ x: 6, y: 1 }}, facing: right }}
bonus: {{ x_h: 35, y_h: 1 }}
",
        if ledge_h > 1.0 {
            format!(
                "  - {{ material: city_pavement, rect_h: {{ x: 13, y: 1, width: 14, height: {} }} }}",
                ledge_h - 1.0
            )
        } else {
            String::new()
        }
    ))
    .expect("the test layout should parse");
    *data.rooms.get_mut(&3).expect("room 3 should exist") = layout;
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
        .insert_resource(data)
        .insert_resource(SpriteSheets(sheets))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .init_state::<GameScreen>()
        .insert_resource(session)
        .insert_resource(RandomState(0x6d6f_7665_2121_2121))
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
    let enemy = app
        .world_mut()
        .query_filtered::<Entity, With<EnemyBody>>()
        .single(app.world())
        .expect("the layout spawns one enemy");
    app.world_mut()
        .get_mut::<EnemyBody>(enemy)
        .expect("the enemy is spawned")
        .engaged = true;
    app.world_mut()
        .query_filtered::<&mut Transform, With<PlayerBody>>()
        .single_mut(app.world_mut())
        .expect("one player")
        .translation = Vec3::new(18.0, ledge_h + 0.5, 4.0) * H_WORLD_UNITS;
    (app, enemy)
}

/// What is seen of the enemy after a frame.
struct Seen {
    /// Its feet, in H.
    feet: Vec2,
    up: Vec2,
    leaping: bool,
    climbing: bool,
    grounded: bool,
    lulling: bool,
}

/// The enemy after each of `frames` frames.
fn track(app: &mut App, enemy: Entity, frames: usize) -> Vec<Seen> {
    (0..frames)
        .map(|_| {
            app.update();
            let world = app.world();
            let body = world.get::<EnemyBody>(enemy).expect("it stays spawned");
            let transform = world.get::<Transform>(enemy).expect("it has a place");
            Seen {
                feet: (transform.translation.truncate() - body.up * body.feet_offset)
                    / H_WORLD_UNITS,
                up: body.up,
                leaping: body.jump.is_some(),
                climbing: body.climb.is_some(),
                grounded: body.grounded,
                lulling: body.lull_s.is_some(),
            }
        })
        .collect()
}

#[test]
fn a_walker_never_leaves_its_floor_for_a_ledge() {
    let (mut app, enemy) = on_a_ledge("blade_unit", 2.0);
    for seen in track(&mut app, enemy, 120) {
        assert!(!seen.leaping, "a walker never leaps");
        let feet = seen.feet;
        assert!(
            (feet.y - 1.0).abs() < 0.05,
            "it keeps to the floor, at {feet}"
        );
    }
}

#[test]
fn a_climber_hauls_itself_up_a_ledge_too_high_to_leap() {
    let (mut app, enemy) = on_a_ledge("abomination", 4.0);
    let frames = track(&mut app, enemy, 240);
    assert!(frames.iter().any(|seen| seen.climbing), "it climbs");
    assert!(frames.iter().all(|seen| !seen.leaping), "it never leaps");
    let last = frames.last().expect("frames were played");
    let feet = last.feet;
    assert!(
        last.grounded && (feet.y - 4.0).abs() < 0.05 && feet.x > 13.0,
        "it stands on the ledge, at {feet}"
    );
}

#[test]
fn a_flier_takes_to_the_air_and_keeps_out_of_the_platforms() {
    let (mut app, enemy) = on_a_ledge("heliograph", 3.0);
    let frames = track(&mut app, enemy, 200);
    let highest = frames
        .iter()
        .map(|seen| seen.feet)
        .max_by(|first, second| first.y.total_cmp(&second.y))
        .expect("frames were played");
    assert!(highest.y > 3.5, "it flies up over the ledge, to {highest}");
    for Seen { feet, .. } in &frames {
        let inside_the_block = feet.x > 13.0 && feet.x < 27.0 && feet.y < 2.99;
        assert!(
            !inside_the_block && feet.y >= 0.99,
            "never inside a platform, at {feet}"
        );
    }
}

#[test]
fn a_wall_walker_runs_up_the_side_of_a_ledge() {
    let (mut app, enemy) = on_a_ledge("scarab", 5.0);
    let frames = track(&mut app, enemy, 200);
    assert!(
        frames
            .iter()
            .any(|seen| seen.up.x < -0.9 && seen.feet.y > 2.0),
        "it holds to the ledge's left side on the way up"
    );
    assert!(
        frames
            .iter()
            .any(|seen| seen.up.y > 0.9 && (seen.feet.y - 5.0).abs() < 0.05),
        "and gets onto its top"
    );
}

#[test]
fn one_standing_its_ground_never_moves() {
    let (mut app, enemy) = on_a_ledge("welder_unit", 1.5);
    let frames = track(&mut app, enemy, 120);
    for Seen { feet, .. } in frames {
        assert!(
            (feet.x - 6.0).abs() < 0.01,
            "it stays where it was put, not {feet}"
        );
    }
}

#[test]
fn a_flier_spent_by_its_shot_sinks_within_reach() {
    let (mut app, enemy) = on_a_ledge("heliograph", 2.0);
    let frames = track(&mut app, enemy, 300);
    assert!(
        frames.iter().any(|seen| seen.lulling && seen.feet.y < 1.4),
        "after a shot it comes down to the floor under it"
    );
    let low = frames
        .iter()
        .position(|seen| seen.lulling && seen.feet.y < 1.4);
    assert!(
        low.is_some_and(|low| frames.iter().skip(low).any(|seen| seen.feet.y > 2.5)),
        "and rises again once the lull is over"
    );
}
