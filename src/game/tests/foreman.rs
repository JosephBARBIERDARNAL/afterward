//! The Foreman, the boss of Chapter 1: what its volley and its leap have to be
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
                player::update_player,
                combat::update_enemy_ai,
                combat::update_enemy_platform_physics,
                combat::update_projectiles,
            )
                .chain(),
        );
    app
}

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
size: { width_h: 48, height_h: 13.5 }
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

/// A hall with every one of its attacks left to it and the player standing
/// six H off, which is far enough for the whole of its order to be legal.
const THE_WHOLE_FIGHT: &str = "
room_id: 1
size: { width_h: 48, height_h: 13.5 }
player_spawn: { x_h: 16, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: foreman, position_h: { x: 10, y: 1 }, facing: right }
bonus: { x_h: 43, y_h: 1 }
";

/// The whole fight, with nothing taken away: the Foreman as its boss room spawns it.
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
/// listed in. The Foreman's first line names the volley twice to the ram's
/// once, and that is what it throws.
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
        thrown.iter().map(String::as_str).collect::<Vec<_>>(),
        ["volley", "ram", "volley"],
        "its first phase's order is the gun, the arm and the gun again"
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
size: { width_h: 48, height_h: 13.5 }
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

/// The arm is the one blow in the fight that moves the player: it is heard
/// as `boss_blow` and throws whoever took it clear of the thing that threw
/// it, so being hit by it costs ground as well as health.
#[test]
fn its_arm_throws_whoever_it_lands_on_back() {
    let mut app = a_fight(
        "
room_id: 1
size: { width_h: 48, height_h: 13.5 }
player_spawn: { x_h: 12, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: foreman, position_h: { x: 10, y: 1 }, facing: right }
bonus: { x_h: 43, y_h: 1 }
",
        "ram",
    );
    let thrown_h = app
        .world()
        .resource::<GameData>()
        .enemies
        .types
        .get("foreman")
        .expect("the Foreman is in the data")
        .attacks
        .iter()
        .find(|attack| attack.label.as_deref() == Some("ram"))
        .and_then(|attack| attack.heavy)
        .expect("the ram should land heavily")
        .distance_h;
    engage(&mut app);
    let mut players = app.world_mut().query::<(&PlayerBody, &Transform)>();
    let start_x = players
        .single(app.world())
        .expect("the player should spawn")
        .1
        .translation
        .x;
    let mut away_h = 0.0_f32;
    for _ in 0..900 {
        app.update();
        let (_, transform) = players
            .single(app.world())
            .expect("the player should remain");
        away_h = away_h.max((transform.translation.x - start_x) / H_WORLD_UNITS);
        if away_h > thrown_h * 0.75 {
            break;
        }
    }
    assert!(
        away_h > thrown_h * 0.75,
        "the arm should have thrown the player most of the {thrown_h} H it asks for, but they moved {away_h} H"
    );
    assert!(
        app.world().resource::<RunSession>().health < 100.0,
        "and it should have hurt them on the way"
    );
}

#[test]
fn the_foreman_half_beaten_stops_the_fight_and_shoves_the_player_off() {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("Chapter 1 data should load");
    // A flat hall, independent of the authored rooms, the Foreman standing to
    // the player's right.
    *data.rooms.get_mut(&1).expect("room 1 should exist") = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 48, height_h: 13.5 }
player_spawn: { x_h: 20, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: foreman, position_h: { x: 22, y: 1 } }
bonus: { x_h: 43, y_h: 1 }
",
    )
    .expect("the test layout should parse");
    let phase = data
        .enemies
        .types
        .get("foreman")
        .expect("the type is in the data")
        .phases
        .first()
        .expect("the Foreman should have a second phase");
    let threshold = phase.health_fraction_at_or_below;
    let turn = phase
        .transition
        .as_ref()
        .expect("the Foreman's second phase should be staged");
    let (burst_at_s, duration_s) = (turn.burst_at_s, turn.duration_s);
    let mut sheets = data
        .player_animations
        .keyed()
        .into_iter()
        .map(|(key, clip)| {
            (
                key,
                SpriteSheet {
                    image: Handle::default(),
                    layout: Handle::default(),
                    frame_size: Vec2::new(128.0, 128.0),
                    frames: clip.frames,
                    fps: clip.fps,
                },
            )
        })
        .collect::<BTreeMap<_, _>>();
    for clip in ["idle", "walk", "buff", "ram", "volley", "discharge"] {
        sheets.insert(
            format!("foreman_{clip}"),
            SpriteSheet {
                image: Handle::default(),
                layout: Handle::default(),
                frame_size: Vec2::new(60.0, 42.0),
                frames: 16,
                fps: 10.0,
            },
        );
    }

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
            ..default()
        })
        .insert_resource(RandomState(0x6272_7574_6521_2121))
        .init_resource::<SoundQueue>()
        .init_resource::<CameraFocus>()
        .add_message::<BonusTell>()
        .add_message::<Tally>()
        .init_resource::<SlowTime>()
        .add_message::<SlowDown>()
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
                player::update_player,
                combat::update_enemy_ai,
                combat::shift_the_boss_phase,
                combat::update_enemy_platform_physics,
            )
                .chain(),
        );
    app.update();

    // Bring the Foreman down to its threshold, in the middle of a fight.
    let mut foremen = app.world_mut().query::<&mut EnemyBody>();
    let mut brute = foremen
        .single_mut(app.world_mut())
        .expect("the layout should spawn only the Foreman");
    brute.engaged = true;
    brute.attack_cooldown = 30.0;
    brute.health = brute.max_health * threshold;
    let health = brute.health;
    let mut players = app.world_mut().query::<(&PlayerBody, &Transform)>();
    let start_x = players
        .single(app.world())
        .expect("the player should spawn")
        .1
        .translation
        .x;

    let mut held_before_the_burst = true;
    let frames = usize::try_from(((duration_s + 0.2) / 0.02) as i64).unwrap_or(0);
    for frame in 0..frames {
        app.update();
        let elapsed_s = (frame + 1) as f32 * 0.02;
        let brute = foremen
            .single(app.world())
            .expect("the Foreman should remain");
        let (player, transform) = players
            .single(app.world())
            .expect("the player should remain");
        if elapsed_s < burst_at_s - 0.05 {
            assert!(
                brute.phase_shift_s.is_some(),
                "the Foreman should be turning"
            );
            held_before_the_burst &= player.held_still
                && (transform.translation.x - start_x).abs() < 0.5 * H_WORLD_UNITS;
        }
        assert_eq!(brute.health, health, "nothing should hurt the Foreman");
    }
    assert!(
        held_before_the_burst,
        "the player should be held where they stood until the burst"
    );
    let brute = foremen
        .single(app.world())
        .expect("the Foreman should remain");
    let (player, transform) = players
        .single(app.world())
        .expect("the player should remain");
    assert!(
        brute.phases_announced == 1 && brute.phase_shift_s.is_none(),
        "the turn should be over"
    );
    assert!(!player.held_still, "the player should be let go");
    assert!(
        start_x - transform.translation.x > 3.0 * H_WORLD_UNITS,
        "the burst should have shoved the player away from the Foreman, from {} to {}",
        start_x / H_WORLD_UNITS,
        transform.translation.x / H_WORLD_UNITS,
    );
    assert_eq!(app.world().resource::<RunSession>().health, 100.0);
}
