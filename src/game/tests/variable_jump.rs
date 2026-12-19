use super::super::*;
use std::{path::Path, time::Duration};

use bevy::{prelude::MinimalPlugins, state::app::StatesPlugin, time::TimeUpdateStrategy};

/// Jumps from the ground, holding Space for `hold_frames` frames, and returns
/// the highest point the player's feet reach above the take-off, in H.
fn jump_peak_h(hold_frames: usize) -> (f32, f32) {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let data = GameData::load(&asset_root).expect("Chapter 1 data should load");
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_state(GameScreen::Playing)
        .insert_resource(data)
        .insert_resource(SpriteSheets(Default::default()))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(
            1_000_000 / 240,
        )))
        .insert_resource(RunSession {
            room_id: 1,
            ..default()
        })
        .init_resource::<SoundQueue>()
        .add_message::<BonusTell>()
        .add_message::<Tally>()
        .add_message::<combat::DustMoment>()
        .init_resource::<ControlBindings>()
        .insert_resource(PreferencesDir(None))
        .init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Startup, controls::initialize_control_bindings)
        .add_systems(Startup, |mut commands: Commands, data: Res<GameData>| {
            let room = data.rooms.get(&1).expect("the room is in the data");
            let width = room.size.width_h * H_WORLD_UNITS;
            let ground_top = room.spawn().y_h * H_WORLD_UNITS;
            commands.spawn((
                Transform::from_xyz(width / 2.0, ground_top + H_WORLD_UNITS / 2.0, 0.0),
                Sprite::default(),
                AnimatedSprite {
                    sheet: "player_idle".to_string(),
                    frame: 0,
                    frames: 1,
                    timer: Timer::from_seconds(1.0, TimerMode::Repeating),
                    looping: true,
                },
                PlayerBody::default(),
            ));
            commands.spawn(PlatformSurface {
                left: 0.0,
                right: width,
                bottom: ground_top - H_WORLD_UNITS,
                top: ground_top,
            });
        })
        .add_systems(Update, player::update_player);

    app.update();
    let start_y = {
        let mut players = app.world_mut().query::<(&Transform, &PlayerBody)>();
        players
            .single(app.world())
            .expect("one player should exist")
            .0
            .translation
            .y
    };
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Space);
    let mut peak = start_y;
    for frame in 0..480 {
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.clear();
        if frame + 1 == hold_frames {
            keys.release(KeyCode::Space);
        }
        let mut players = app.world_mut().query::<(&Transform, &PlayerBody)>();
        let (transform, body) = players
            .single(app.world())
            .expect("one player should exist");
        peak = peak.max(transform.translation.y);
        if body.grounded && frame > 0 {
            break;
        }
    }
    let full_height_h = app
        .world()
        .resource::<GameData>()
        .gameplay
        .player
        .jump_height_h;
    ((peak - start_y) / H_WORLD_UNITS, full_height_h)
}

#[test]
fn jump_height_grows_with_how_long_jump_is_held() {
    let (tap, full_height_h) = jump_peak_h(1);
    let (medium, _) = jump_peak_h(40);
    let (held, _) = jump_peak_h(480);

    assert!(
        (held - full_height_h).abs() < 0.1,
        "holding jump reaches the full jump height, got {held} H"
    );
    assert!(tap < medium && medium < held, "{tap} < {medium} < {held}");
    assert!(
        tap < full_height_h * 0.4,
        "a tap gives a short hop, got {tap} H"
    );
}
