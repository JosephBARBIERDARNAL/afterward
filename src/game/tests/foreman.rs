//! The Foreman, the boss of room 10: what its volley and its leap have to be
//! able to reach for its room to work.

use super::super::*;
use crate::game::combat::CombatProjectile;
use std::{path::Path, time::Duration};

use bevy::{prelude::MinimalPlugins, state::app::StatesPlugin, time::TimeUpdateStrategy};

/// A hall of `layout`, with only the Foreman in it and only the attacks whose
/// clip is `keep` left to it, rooted where it spawns.
fn a_fight(layout: &str, keep: &str) -> App {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("Chapter 1 data should load");
    *data.rooms.get_mut(&1).expect("room 1 should exist") =
        yaml_serde::from_str(layout).expect("the test layout should parse");
    let foreman = data
        .enemies
        .types
        .get_mut("foreman")
        .expect("the Foreman is in the data");
    foreman
        .attacks
        .retain(|attack| attack.clip.as_deref() == Some(keep));
    assert_eq!(
        foreman.attacks.len(),
        1,
        "exactly one attack should be left"
    );
    let sheet = |frames| SpriteSheet {
        image: Handle::default(),
        layout: Handle::default(),
        frame_size: Vec2::new(224.0, 224.0),
        frames,
        fps: 12.0,
    };
    let sheets = BTreeMap::from_iter([
        (String::from("player_idle"), sheet(1)),
        (String::from("foreman_idle"), sheet(4)),
        (String::from("foreman_walk"), sheet(4)),
        (format!("foreman_{keep}"), sheet(30)),
        (String::from("foreman_land"), sheet(10)),
    ]);
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_state(GameScreen::Playing)
        .insert_resource(data)
        .insert_resource(SpriteSheets(sheets))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .insert_resource(RunSession {
            room_id: 1,
            health: 100.0,
            max_health: 100.0,
            ..default()
        })
        .insert_resource(RandomState(0x666f_7265_6d61_6e21))
        .init_resource::<SoundQueue>()
        .add_message::<BonusTell>()
        .add_message::<Tally>()
        .init_resource::<SlowTime>()
        .add_message::<SlowDown>()
        .init_resource::<CameraFocus>()
        .init_resource::<ControlBindings>()
        .insert_resource(PreferencesDir(None))
        .init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Startup, controls::initialize_control_bindings)
        .add_systems(
            Startup,
            |mut commands: Commands, data: Res<GameData>, sheets: Res<SpriteSheets>| {
                let room = data.rooms.get(&1).expect("the room is in the data");
                world::spawn_room_platforms(&mut commands, room, &data);
                world::spawn_player(&mut commands, room, &data, &sheets);
                world::spawn_enemies(&mut commands, room, &data, &sheets, None);
            },
        )
        .add_systems(
            Update,
            (
                player::update_player,
                combat::update_enemy_ai,
                combat::update_enemy_platform_physics,
                combat::update_projectiles,
            )
                .chain(),
        );
    app
}

/// Where the player's body sits while standing on a floor whose top is 1 H
/// up: the collision box is centred half an H over the feet.
const STANDING_Y: f32 = 1.5 * H_WORLD_UNITS;

/// A hall with the floor the magnet reaches along, the Foreman six H from
/// the player and facing them.
const A_FLOOR_APART: &str = "
room_id: 1
chapter_id: 1
size: { width_h: 48, height_h: 13.5 }
background_profiles: [city_teal_evening]
player_spawn: { x_h: 16, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: foreman, position_h: { x: 10, y: 1 }, facing: right }
bonus: { x_h: 43, y_h: 1 }
";

/// Wakes the Foreman, as the room's fight would, and hands back its body.
fn engage(app: &mut App) {
    app.update();
    let mut bodies = app.world_mut().query::<&mut EnemyBody>();
    let mut foreman = bodies
        .single_mut(app.world_mut())
        .expect("only the Foreman should spawn");
    foreman.engaged = true;
}

/// A shot leaves an enemy's origin and flies level, so how high the Foreman's
/// origin sits above its feet decides whether its volley can hit anyone at
/// all. Its body is 2.35 H tall: put the origin mid-body, where a smaller
/// type's belongs, and every rivet sails clean over a standing player's head.
#[test]
fn the_volley_is_fired_low_enough_to_hit_a_standing_player() {
    let mut app = a_fight(
        "
room_id: 1
chapter_id: 1
size: { width_h: 48, height_h: 13.5 }
background_profiles: [city_teal_evening]
player_spawn: { x_h: 10, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: foreman, position_h: { x: 18, y: 1 }, facing: left }
bonus: { x_h: 43, y_h: 1 }
",
        "volley",
    );
    // It holds the ground it spawned on, so nothing but the volley can reach
    // the player standing eight H away.
    engage(&mut app);
    let mut bodies = app.world_mut().query::<&mut EnemyBody>();
    bodies
        .single_mut(app.world_mut())
        .expect("only the Foreman should spawn")
        .movement_speed_h_s = 0.0;

    let mut shots_seen = 0;
    for _ in 0..900 {
        app.update();
        let world = app.world_mut();
        shots_seen += world
            .query_filtered::<&Transform, With<CombatProjectile>>()
            .iter(world)
            .count();
        if world.resource::<RunSession>().health < 100.0 {
            break;
        }
    }
    assert!(shots_seen > 0, "the Foreman should have fired its volley");
    assert!(
        app.world().resource::<RunSession>().health < 100.0,
        "a rivet should have hit the player standing in front of it"
    );
}

/// Room 10 stands its side ledges 4 H over the floor, which is well past the
/// 2.25 H every other enemy leaps: without a leap of its own the Foreman
/// could not follow anyone up, and each ledge would be a place to wait the
/// fight out.
#[test]
fn its_leap_follows_the_player_onto_a_ledge_of_room_tens_height() {
    let mut app = a_fight(
        "
room_id: 1
chapter_id: 1
size: { width_h: 48, height_h: 13.5 }
background_profiles: [city_teal_evening]
player_spawn: { x_h: 20, y_h: 5 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
  - { material: city_pavement, rect_h: { x: 16, y: 4, width: 10, height: 1 } }
enemy_spawns:
  - { type_id: foreman, position_h: { x: 10, y: 1 }, facing: right }
bonus: { x_h: 43, y_h: 1 }
",
        "jump",
    );
    engage(&mut app);
    let mut reached_the_ledge = false;
    for _ in 0..900 {
        app.update();
        let world = app.world_mut();
        let mut bodies = world.query::<(&EnemyBody, &Transform)>();
        let (_, transform) = bodies.single(world).expect("the Foreman should remain");
        reached_the_ledge |= transform.translation.y > 4.5 * H_WORLD_UNITS;
        if world.resource::<RunSession>().health < 100.0 {
            break;
        }
    }
    assert!(
        reached_the_ledge,
        "the Foreman should have leapt up to the ledge the player stands on"
    );
    assert!(
        app.world().resource::<RunSession>().health < 100.0,
        "and come down on them once it was there"
    );
}

/// The magnet is the Foreman's one move that moves the player rather than
/// hurting them: the clamp shuts and whoever it caught is dragged in, set
/// down inside the reach of whatever it throws next.
#[test]
fn the_magnet_hauls_a_player_standing_on_the_floor_in() {
    let mut app = a_fight(A_FLOOR_APART, "pull");
    engage(&mut app);
    let mut players = app.world_mut().query::<(&PlayerBody, &Transform)>();
    let start_x = players
        .single(app.world())
        .expect("the player should spawn")
        .1
        .translation
        .x;
    let mut hauled_h = 0.0_f32;
    for _ in 0..900 {
        app.update();
        let (_, transform) = players
            .single(app.world())
            .expect("the player should remain");
        hauled_h = hauled_h.max((start_x - transform.translation.x) / H_WORLD_UNITS);
        if hauled_h > 3.0 {
            break;
        }
    }
    assert!(
        hauled_h > 3.0,
        "the clamp should have hauled the player in, but they moved {hauled_h} H"
    );
    assert!(
        app.world().resource::<RunSession>().health < 100.0,
        "and the clamp itself should have cost them something"
    );
}

/// And the whole of the answer to it: be off the floor when it shuts. The
/// player is pinned exactly where the test above has them and only marked
/// airborne, so nothing but that decides it — stepping out of the clamp's
/// box would pass for the wrong reason.
#[test]
fn the_magnet_catches_nobody_who_is_off_the_floor() {
    let mut app = a_fight(A_FLOOR_APART, "pull");
    engage(&mut app);
    app.add_systems(
        Update,
        (|mut players: Query<(&mut PlayerBody, &mut Transform)>| {
            for (mut player, mut transform) in &mut players {
                player.grounded = false;
                player.velocity.y = 0.0;
                transform.translation.y = STANDING_Y;
            }
        })
        .after(player::update_player)
        .before(combat::update_enemy_ai),
    );
    let mut players = app.world_mut().query::<(&PlayerBody, &Transform)>();
    let start_x = players
        .single(app.world())
        .expect("the player should spawn")
        .1
        .translation
        .x;
    for _ in 0..900 {
        app.update();
    }
    let (_, transform) = players
        .single(app.world())
        .expect("the player should remain");
    assert!(
        (transform.translation.x - start_x).abs() < 0.5 * H_WORLD_UNITS,
        "a player in the air should not be hauled anywhere"
    );
    assert_eq!(
        app.world().resource::<RunSession>().health,
        100.0,
        "nor touched by a clamp that shut on air"
    );
}
