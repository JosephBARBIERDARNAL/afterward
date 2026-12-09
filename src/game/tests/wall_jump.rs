use super::super::*;
use std::{path::Path, time::Duration};

use bevy::{prelude::MinimalPlugins, state::app::StatesPlugin, time::TimeUpdateStrategy};

/// A small room with a tall slab standing on the floor right of the spawn,
/// whose side the player can walk into, cling to and jump off, played by
/// `player::update_player` alone, a frame of 50 ms at a time.
struct WallRoom {
    app: App,
    player: Entity,
}

fn wall_room() -> WallRoom {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("Chapter 1 data should load");
    // A floor with a tall slab standing on it right of the spawn, so the
    // player can walk into its side and jump off it.
    *data.rooms.get_mut(&1).expect("room 1 should exist") = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 2.5, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
  - { material: city_plating, rect_h: { x: 4, y: 1, width: 2, height: 9 } }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
",
    )
    .expect("the test layout should parse");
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
        .insert_state(GameScreen::Playing)
        .insert_resource(data)
        .insert_resource(SpriteSheets(sheets))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .insert_resource(RunSession {
            room_id: 1,
            ..default()
        })
        .insert_resource(RandomState(0x7761_6c6c_6a75_6d70))
        .init_resource::<SoundQueue>()
        .add_message::<BonusTell>()
        .add_message::<Tally>()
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
            },
        )
        .add_systems(Update, player::update_player);
    app.update();
    let player = app
        .world_mut()
        .query_filtered::<Entity, With<PlayerBody>>()
        .single(app.world())
        .expect("one player should spawn");

    WallRoom { app, player }
}

impl WallRoom {
    /// One frame of input, with exactly `keys` held: anything held last frame
    /// and not named now is released, and anything new counts as just
    /// pressed, the way a real keyboard reports a hold rather than a run of
    /// taps.
    fn step(&mut self, keys: &[KeyCode]) {
        let app = &mut self.app;
        {
            let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            input.clear();
            for key in input.get_pressed().copied().collect::<Vec<_>>() {
                if !keys.contains(&key) {
                    input.release(key);
                }
            }
            for key in keys {
                if !input.pressed(*key) {
                    input.press(*key);
                }
            }
        }
        app.update();
    }

    fn body(&self) -> &PlayerBody {
        self.app
            .world()
            .get::<PlayerBody>(self.player)
            .expect("the player should remain spawned")
    }

    fn at(&self) -> Vec2 {
        self.app
            .world()
            .get::<Transform>(self.player)
            .expect("the player should remain spawned")
            .translation
            .truncate()
            / H_WORLD_UNITS
    }

    /// Walks into the slab, jumps with it held into, and holds it until the
    /// wall is caught on the way down.
    fn cling(&mut self) {
        for _ in 0..24 {
            self.step(&[KeyCode::KeyD]);
        }
        self.step(&[KeyCode::KeyD, KeyCode::Space]);
        let caught = (0..40).any(|_| {
            self.step(&[KeyCode::KeyD, KeyCode::Space]);
            self.body().wall_cling.is_some()
        });
        assert!(
            caught,
            "the rise should end against the slab, with the wall caught"
        );
    }
}

fn wall_tuning() -> (f32, f32, f32, f32, f32) {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let data = GameData::load(&asset_root).expect("Chapter 1 data should load");
    let wall = &data.gameplay.player.wall;
    (
        wall.slide_speed_h_s,
        wall.jump_impulse_h_s,
        wall.jump_push_h_s,
        wall.climb_impulse_h_s,
        wall.climb_push_h_s,
    )
}

/// A platform's side is something to cling to: a player pressed into one in
/// mid-air slides down it instead of falling, and Jump without the wall held
/// into throws them up and away from it, turning them to face the way they
/// are thrown.
#[test]
fn a_player_pressed_into_a_wall_slides_down_it_and_jumps_away_from_it() {
    let (slide_speed_h_s, jump_impulse_h_s, jump_push_h_s, _, _) = wall_tuning();
    let mut room = wall_room();

    // Walk into the slab's side: the player stops against it on the ground,
    // where there is nothing to cling to yet.
    for _ in 0..24 {
        room.step(&[KeyCode::KeyD]);
    }
    assert!(room.body().grounded, "the walk ends on the floor");
    assert!(
        room.body().wall_cling.is_none(),
        "a wall is only clung to in mid-air"
    );

    // Jump with the slab still held into: once the rise is spent, the player
    // catches the wall and slides down it instead of falling freely.
    room.cling();
    assert_eq!(
        room.body().wall_cling,
        Some(1.0),
        "pressing into the slab in mid-air clings to it"
    );
    assert!(
        room.body().velocity.y / H_WORLD_UNITS >= -slide_speed_h_s - 0.01,
        "a clung wall caps the fall at the slide speed, got {} H/s",
        room.body().velocity.y / H_WORLD_UNITS
    );
    assert_eq!(
        room.app
            .world()
            .get::<AnimatedSprite>(room.player)
            .expect("the player keeps its animation")
            .sheet,
        "player_wall_slide"
    );

    // The slide is slow: ten frames of it cover no more ground than the slide
    // speed allows, where a free fall would by now be far faster than that.
    let before_sliding_h = room.at().y;
    for _ in 0..10 {
        room.step(&[KeyCode::KeyD]);
    }
    let slid_h = before_sliding_h - room.at().y;
    assert!(
        slid_h > 0.0 && slid_h <= slide_speed_h_s * 0.5 + 0.1,
        "ten frames of sliding should cover about {} H, covered {slid_h} H",
        slide_speed_h_s * 0.5
    );

    // Steering away for a moment does not pull the player off the wall yet:
    // that leaves time to press Jump after it.
    let x_on_the_wall = room.at().x;
    room.step(&[KeyCode::KeyA]);
    room.step(&[KeyCode::KeyA]);
    assert_eq!(
        room.body().wall_cling,
        Some(1.0),
        "a moment's steering away keeps the wall held"
    );
    assert_eq!(
        room.body().velocity.x,
        0.0,
        "and gives no step away from it"
    );
    assert_eq!(room.at().x, x_on_the_wall, "the player stays against it");

    // Push off with the wall no longer held into: up, away, turned around,
    // and the wall let go of.
    room.step(&[KeyCode::Space]);
    let body = room.body();
    assert!(
        body.velocity.y / H_WORLD_UNITS > jump_impulse_h_s - 2.0,
        "the push throws the player upward, got {} H/s",
        body.velocity.y / H_WORLD_UNITS
    );
    assert!(
        body.velocity.x / H_WORLD_UNITS < -jump_push_h_s + 1.0,
        "and away from the wall, got {} H/s",
        body.velocity.x / H_WORLD_UNITS
    );
    assert_eq!(body.facing, -1.0, "the player faces the way they are sent");
    assert!(
        body.wall_cling.is_none(),
        "the wall is let go of as it is pushed off"
    );

    // Steering pulls only gently just after: holding into the wall again
    // does not take the push back.
    for _ in 0..2 {
        room.step(&[KeyCode::KeyD]);
    }
    assert!(
        room.body().velocity.x < 0.0,
        "the push carries the player clear before steering takes over"
    );

    // The push was the jump: Jump in mid-air after it throws nothing more.
    let rising_before_h_s = room.body().velocity.y / H_WORLD_UNITS;
    room.step(&[KeyCode::Space]);
    let rising_after_h_s = room.body().velocity.y / H_WORLD_UNITS;
    assert!(
        rising_after_h_s < rising_before_h_s,
        "no jump is left in the air after a wall jump: {rising_before_h_s} H/s became {rising_after_h_s} H/s"
    );
}

/// Jump with the wall still held into hops up it, steep and near, so holding
/// on brings the player back onto the same wall higher up: one wall can be
/// climbed.
#[test]
fn jumping_with_the_wall_held_into_hops_up_it() {
    let (_, _, _, climb_impulse_h_s, climb_push_h_s) = wall_tuning();
    let mut room = wall_room();
    room.cling();

    for hop in 0..2 {
        room.step(&[KeyCode::KeyD]);
        let clung_at_h = room.at().y;
        room.step(&[KeyCode::KeyD, KeyCode::Space]);
        let body = room.body();
        assert!(
            (body.velocity.y / H_WORLD_UNITS - climb_impulse_h_s).abs() < 2.0,
            "hop {hop}: the hop throws the player up, got {} H/s",
            body.velocity.y / H_WORLD_UNITS
        );
        assert!(
            (body.velocity.x / H_WORLD_UNITS + climb_push_h_s).abs() < 1.0,
            "hop {hop}: and only a little away from the wall, got {} H/s",
            body.velocity.x / H_WORLD_UNITS
        );
        let mut caught = false;
        for _ in 0..30 {
            room.step(&[KeyCode::KeyD, KeyCode::Space]);
            if room.body().wall_cling.is_some() {
                caught = true;
                break;
            }
        }
        assert!(caught, "hop {hop}: held into, the wall is caught again");
        assert!(
            room.at().y > clung_at_h + 1.0,
            "hop {hop}: higher up than before: {} H, from {clung_at_h} H",
            room.at().y
        );
    }
}

/// Steering away from a clung wall lets go of it once held a moment, and
/// Jump pressed just after still pushes off it. Down lets go at once, and
/// keeps the wall from being caught again while held.
#[test]
fn steering_away_or_down_lets_go_of_a_wall_and_jump_still_pushes_off_just_after() {
    let (slide_speed_h_s, jump_impulse_h_s, jump_push_h_s, _, _) = wall_tuning();
    let mut room = wall_room();
    room.cling();
    let mut frames = 0;
    while room.body().wall_cling.is_some() {
        room.step(&[KeyCode::KeyA]);
        frames += 1;
        assert!(frames < 6, "steering away lets go of the wall");
    }
    assert!(frames > 1, "but not on the first frame of it");
    room.step(&[KeyCode::KeyA, KeyCode::Space]);
    let body = room.body();
    assert!(
        body.velocity.y / H_WORLD_UNITS > jump_impulse_h_s - 2.0
            && body.velocity.x / H_WORLD_UNITS < -jump_push_h_s + 1.0,
        "Jump just after letting go pushes off the wall: {:?} H/s",
        body.velocity / H_WORLD_UNITS
    );

    let mut room = wall_room();
    room.cling();
    room.step(&[KeyCode::KeyD, KeyCode::KeyS]);
    assert!(room.body().wall_cling.is_none(), "Down lets go at once");
    for _ in 0..4 {
        room.step(&[KeyCode::KeyD, KeyCode::KeyS]);
    }
    assert!(room.body().wall_cling.is_none(), "and is not caught again");
    assert!(
        room.body().velocity.y / H_WORLD_UNITS < -slide_speed_h_s - 1.0,
        "the player falls free of it, at {} H/s",
        room.body().velocity.y / H_WORLD_UNITS
    );
}
