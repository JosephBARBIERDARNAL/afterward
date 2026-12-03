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
    let clip = foreman
        .attacks
        .iter()
        .find(|attack| attack.label.as_deref() == Some(keep))
        .and_then(|attack| attack.clip.clone())
        .expect("the attack kept should be one of its own, and name a clip");
    foreman
        .attacks
        .retain(|attack| attack.label.as_deref() == Some(keep));
    assert_eq!(
        foreman.attacks.len(),
        1,
        "exactly one attack should be left"
    );
    // Its written order names attacks this test has taken away, so the order
    // goes with them and what is left falls back to the attacks themselves.
    foreman.sequences.clear();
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
        (format!("foreman_{clip}"), sheet(30)),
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

/// Its pound is thrown from across the floor, and the leap it is thrown with
/// is its own: well past the 2.25 H every other enemy manages. Without it,
/// anything a room gave the player to stand on would be a place to wait the
/// fight out.
#[test]
fn its_leap_follows_the_player_onto_a_ledge_no_other_enemy_could_reach() {
    let mut app = a_fight(
        "
room_id: 1
chapter_id: 1
size: { width_h: 48, height_h: 13.5 }
background_profiles: [city_teal_evening]
player_spawn: { x_h: 20, y_h: 4 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
  - { material: city_pavement, rect_h: { x: 16, y: 3, width: 10, height: 1 } }
enemy_spawns:
  - { type_id: foreman, position_h: { x: 10, y: 1 }, facing: right }
bonus: { x_h: 43, y_h: 1 }
",
        "pound",
    );
    engage(&mut app);
    let mut reached_the_ledge = false;
    for _ in 0..900 {
        app.update();
        let world = app.world_mut();
        let mut bodies = world.query::<(&EnemyBody, &Transform)>();
        let (_, transform) = bodies.single(world).expect("the Foreman should remain");
        reached_the_ledge |= transform.translation.y > 3.5 * H_WORLD_UNITS;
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
    let mut app = a_fight(A_FLOOR_APART, "magnet");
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
    let mut app = a_fight(A_FLOOR_APART, "magnet");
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

/// A hall with every one of its attacks left to it and the player standing
/// six H off, which is far enough for the whole of its first phase's order to
/// be legal.
const THE_WHOLE_FIGHT: &str = "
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

/// The whole fight, with nothing taken away: the Foreman as room 10 spawns it.
fn the_fight() -> App {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("Chapter 1 data should load");
    *data.rooms.get_mut(&1).expect("room 1 should exist") =
        yaml_serde::from_str(THE_WHOLE_FIGHT).expect("the test layout should parse");
    let clips = data
        .enemies
        .types
        .get("foreman")
        .expect("the Foreman is in the data")
        .attacks
        .iter()
        .filter_map(|attack| attack.clip.clone())
        .collect::<Vec<_>>();
    let sheet = |frames| SpriteSheet {
        image: Handle::default(),
        layout: Handle::default(),
        frame_size: Vec2::new(224.0, 224.0),
        frames,
        fps: 12.0,
    };
    let sheets = BTreeMap::from_iter(
        [
            (String::from("player_idle"), sheet(1)),
            (String::from("foreman_idle"), sheet(4)),
            (String::from("foreman_walk"), sheet(4)),
            (String::from("foreman_land"), sheet(10)),
            (String::from("foreman_buff"), sheet(14)),
        ]
        .into_iter()
        .chain(
            clips
                .into_iter()
                .map(|clip| (format!("foreman_{clip}"), sheet(30))),
        ),
    );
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
        .insert_resource(RandomState(0x666f_7265_6d61_6e32))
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
                combat::shift_the_boss_phase,
                combat::update_enemy_platform_physics,
                combat::update_projectiles,
                combat::update_hazards,
            )
                .chain(),
        );
    app
}

/// What label stands at `index` of the Foreman's attacks, which is the place
/// `EnemyBody::active_attack` names: `world::spawn_enemies` builds its
/// attacks in the order its type writes them.
fn label_at(app: &App, index: usize) -> String {
    app.world()
        .resource::<GameData>()
        .enemies
        .types
        .get("foreman")
        .expect("the Foreman is in the data")
        .attacks
        .get(index)
        .and_then(|attack| attack.label.clone())
        .unwrap_or_default()
}

/// The order a boss throws its attacks in is a thing its type writes down
/// (`sequences`), not a thing that falls out of the order they happen to be
/// listed in. The Foreman's first line opens with the magnet and answers it
/// with the ram, which is the pairing the whole move exists for.
#[test]
fn it_throws_its_attacks_in_the_order_its_type_writes_down() {
    let mut app = the_fight();
    engage(&mut app);
    let mut thrown: Vec<String> = Vec::new();
    for _ in 0..1200 {
        app.update();
        let world = app.world_mut();
        let mut bodies = world.query::<&EnemyBody>();
        let Ok(foreman) = bodies.single(world) else {
            break;
        };
        let (winding, active) = (foreman.windup_remaining > 0.0, foreman.active_attack);
        if winding {
            let label = label_at(&app, active);
            if thrown.last() != Some(&label) {
                thrown.push(label);
            }
        }
        if thrown.len() >= 3 {
            break;
        }
    }
    assert_eq!(
        thrown.first().map(String::as_str),
        Some("magnet"),
        "its first phase opens on the magnet, but it threw {thrown:?}"
    );
    assert_eq!(
        thrown.get(1).map(String::as_str),
        Some("ram"),
        "and answers the haul with the ram, but it threw {thrown:?}"
    );
}

/// It turns once, at half, and the move the turn adds is in the order from
/// then on and not before it.
#[test]
fn it_turns_once_and_only_discharges_after_it_has_turned() {
    let mut app = the_fight();
    engage(&mut app);

    // The fight has to run long enough to come round the order twice, which
    // is longer than anyone standing still survives: the player is kept on
    // their feet so that what is being watched is the order and nothing else.
    let thrown = |app: &mut App, label: &str, frames: usize| {
        let mut seen = false;
        for _ in 0..frames {
            app.update();
            app.world_mut().resource_mut::<RunSession>().health = 100.0;
            let world = app.world_mut();
            let mut bodies = world.query::<&EnemyBody>();
            let Ok(foreman) = bodies.single(world) else {
                break;
            };
            let (winding, active) = (foreman.windup_remaining > 0.0, foreman.active_attack);
            seen |= winding && label_at(app, active) == label;
            if seen {
                break;
            }
        }
        seen
    };
    let announced = |app: &mut App| {
        let world = app.world_mut();
        let mut bodies = world.query::<&EnemyBody>();
        bodies
            .single(world)
            .expect("the Foreman should remain")
            .phases_announced
    };

    assert!(
        !thrown(&mut app, "discharge", 1200),
        "its first phase has no discharge in its order"
    );
    assert_eq!(announced(&mut app), 0, "and it should not have turned yet");

    // Under half, which is the one threshold it has.
    {
        let world = app.world_mut();
        let mut bodies = world.query::<&mut EnemyBody>();
        let mut foreman = bodies.single_mut(world).expect("the Foreman should remain");
        foreman.health = foreman.max_health * 0.4;
    }
    assert!(
        thrown(&mut app, "discharge", 1600),
        "its second phase should throw the discharge"
    );
    assert_eq!(
        announced(&mut app),
        1,
        "and it should have turned exactly once"
    );
}

/// `recovery_s` is the opening an attack leaves on purpose. The ram's clip
/// has about a third of a second of frames left once the blow lands; the ram
/// asks for nine tenths, and that is what the enemy has to stand rooted for.
#[test]
fn a_stated_recovery_roots_it_for_longer_than_its_clip_would() {
    let mut app = a_fight(
        "
room_id: 1
chapter_id: 1
size: { width_h: 48, height_h: 13.5 }
background_profiles: [city_teal_evening]
player_spawn: { x_h: 12, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: foreman, position_h: { x: 10, y: 1 }, facing: right }
bonus: { x_h: 43, y_h: 1 }
",
        "ram",
    );
    let asked = app
        .world()
        .resource::<GameData>()
        .enemies
        .types
        .get("foreman")
        .expect("the Foreman is in the data")
        .attacks
        .iter()
        .find(|attack| attack.label.as_deref() == Some("ram"))
        .and_then(|attack| attack.recovery_s)
        .expect("the ram should ask for a recovery");
    engage(&mut app);
    let mut longest = 0.0_f32;
    for _ in 0..900 {
        app.update();
        let world = app.world_mut();
        let mut bodies = world.query::<&EnemyBody>();
        let Ok(foreman) = bodies.single(world) else {
            break;
        };
        if let Some((_, left_s)) = foreman.stance {
            longest = longest.max(left_s);
        }
    }
    assert!(
        longest >= asked - 0.05,
        "the ram should have left the {asked} s opening it asks for, but the longest was {longest} s"
    );
}
