use super::super::*;
use std::{path::Path, time::Duration};

use bevy::{prelude::MinimalPlugins, state::app::StatesPlugin, time::TimeUpdateStrategy};

#[test]
fn a_brute_half_beaten_stops_the_fight_and_shoves_the_player_off() {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("Chapter 1 data should load");
    // A flat hall, independent of the authored rooms, the brute standing to
    // the player's right.
    *data.rooms.get_mut(&1).expect("room 1 should exist") = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 48, height_h: 13.5 }
player_spawn: { x_h: 20, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: horned_brute, position_h: { x: 22, y: 1 } }
bonus: { x_h: 43, y_h: 1 }
",
    )
    .expect("the test layout should parse");
    let phase = data
        .enemies
        .types
        .get("horned_brute")
        .expect("the type is in the data")
        .phases
        .first()
        .expect("the brute should have a second phase");
    let threshold = phase.health_fraction_at_or_below;
    let turn = phase
        .transition
        .as_ref()
        .expect("the brute's second phase should be staged");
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
    for (clip, frames) in [("idle", 16), ("walk", 16), ("attack", 16)] {
        sheets.insert(
            format!("horned_brute_{clip}"),
            SpriteSheet {
                image: Handle::default(),
                layout: Handle::default(),
                frame_size: Vec2::new(60.0, 42.0),
                frames,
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

    // Bring the brute down to its threshold, in the middle of a fight.
    let mut brutes = app.world_mut().query::<&mut EnemyBody>();
    let mut brute = brutes
        .single_mut(app.world_mut())
        .expect("the layout should spawn only the brute");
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
        let brute = brutes.single(app.world()).expect("the brute should remain");
        let (player, transform) = players
            .single(app.world())
            .expect("the player should remain");
        if elapsed_s < burst_at_s - 0.05 {
            assert!(brute.phase_shift_s.is_some(), "the brute should be turning");
            held_before_the_burst &= player.held_still
                && (transform.translation.x - start_x).abs() < 0.5 * H_WORLD_UNITS;
        }
        assert_eq!(brute.health, health, "nothing should hurt the brute");
    }
    assert!(
        held_before_the_burst,
        "the player should be held where they stood until the burst"
    );
    let brute = brutes.single(app.world()).expect("the brute should remain");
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
        "the burst should have shoved the player away from the brute, from {} to {}",
        start_x / H_WORLD_UNITS,
        transform.translation.x / H_WORLD_UNITS,
    );
    assert_eq!(app.world().resource::<RunSession>().health, 100.0);
}
