use super::super::*;
use crate::game::combat::CombatProjectile;
use std::{path::Path, time::Duration};

use bevy::{prelude::MinimalPlugins, state::app::StatesPlugin, time::TimeUpdateStrategy};

#[test]
fn crouching_slows_and_death_plays_out_before_the_run_ends() {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("Chapter 1 data should load");
    // The floor below is spawned by hand under this spawn point, so the test
    // doesn't depend on room 1's layout.
    data.rooms
        .get_mut(&1)
        .expect("room 1 should be authored")
        .player_spawn = crate::data::SpawnPosition { x_h: 2.5, y_h: 1.0 };
    let crouch_speed_h_s = data.gameplay.player.crouch_speed_h_s;
    let death = &data.gameplay.moments.death;
    let (vanish_at_s, death_s) = (death.vanish_at_s, death.ends_at_s());
    let sheets = data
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
        .collect();

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_resource(data)
        .insert_resource(SpriteSheets(sheets))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .insert_state(GameScreen::Playing)
        .insert_resource(RunSession {
            room_id: 1,
            ..default()
        })
        .insert_resource(RandomState(0x7374_616e_6365_7321))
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
                let room = &data.rooms[&1];
                world::spawn_player(&mut commands, room, &data, &sheets);
                let width = room.size.width_h * H_WORLD_UNITS;
                commands.spawn(PlatformSurface {
                    left: 0.0,
                    right: width,
                    bottom: -H_WORLD_UNITS,
                    top: room.player_spawn.y_h * H_WORLD_UNITS,
                    footstep: FootstepSound::Stone,
                    tilt: None,
                });
            },
        )
        .add_systems(
            Update,
            (
                player::update_player,
                combat::player_melee,
                combat::update_projectiles,
                death::stage_the_death,
                assets::animate_sprites,
            )
                .chain(),
        );
    app.update();
    let player = app
        .world_mut()
        .query_filtered::<Entity, With<PlayerBody>>()
        .single(app.world())
        .expect("one player should spawn");
    let hold = |app: &mut App, keys: &[KeyCode], frames: usize| {
        for _ in 0..frames {
            {
                let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                input.release_all();
                input.clear();
                for key in keys {
                    input.press(*key);
                }
            }
            app.update();
        }
    };
    let sheet = |app: &App| {
        app.world()
            .get::<AnimatedSprite>(player)
            .expect("the player should keep its animation")
            .sheet
            .clone()
    };
    // An enemy shot flying at the player from the right, where it faces.
    let shoot_at_player = |app: &mut App, damage: f32| {
        let position = app
            .world()
            .get::<Transform>(player)
            .expect("the player should remain spawned")
            .translation;
        app.world_mut()
            .get_mut::<PlayerBody>(player)
            .expect("the player should remain spawned")
            .invulnerability_timer = 0.0;
        app.world_mut().spawn((
            Transform::from_translation(position + Vec3::X * 10.0),
            CombatProjectile {
                velocity_x: -H_WORLD_UNITS,
                velocity_y: 0.0,
                damage,
                life_s: 1.0,
                remaining_range: H_WORLD_UNITS,
                half_size: Vec2::splat(4.0),
                cause: Cause::default(),
            },
        ));
        app.update();
    };

    // Holding Down crouches; moving while crouched is the slower crouch walk.
    hold(&mut app, &[KeyCode::KeyS], 2);
    assert_eq!(sheet(&app), "player_crouch");
    hold(&mut app, &[KeyCode::KeyS, KeyCode::KeyD], 10);
    let body = app
        .world()
        .get::<PlayerBody>(player)
        .expect("the player should remain spawned");
    assert!(body.crouching);
    assert!((body.velocity.x - crouch_speed_h_s * H_WORLD_UNITS).abs() < 0.5);
    assert_eq!(sheet(&app), "player_crouch_walk");

    // A lethal hit plays the death animation, then the body fades where it
    // lies, and the run ends once the screen has gone black.
    hold(&mut app, &[], 1);
    app.world_mut().resource_mut::<RunSession>().health = 5.0;
    shoot_at_player(&mut app, 10.0);
    app.update();
    assert_eq!(sheet(&app), "player_death");
    assert_eq!(
        *app.world().resource::<State<GameScreen>>().get(),
        GameScreen::Playing,
        "the run only ends after the death scene"
    );
    for _ in 0..(vanish_at_s / 0.05).ceil() as usize + 1 {
        app.update();
    }
    assert_eq!(sheet(&app), "player_death", "the body stays where it fell");
    let fading = app
        .world()
        .get::<Sprite>(player)
        .expect("the player keeps its sprite")
        .color
        .alpha();
    assert!(fading < 1.0, "and fades away there: {fading}");
    for _ in 0..((death_s - vanish_at_s) / 0.05).ceil() as usize + 2 {
        app.update();
    }
    assert_eq!(
        *app.world().resource::<State<GameScreen>>().get(),
        GameScreen::Dead
    );
}
