use super::super::*;
use crate::game::combat::Stance;
use std::{path::Path, time::Duration};

use bevy::{prelude::MinimalPlugins, state::app::StatesPlugin, time::TimeUpdateStrategy};

/// The knight the game once fielded as a boss, kept for these tests: the one
/// type that answers a beating with a roll and comes apart as it falls, and
/// a guard and a slam besides. It idles in the sheet every unknown type does.
pub(super) const KNIGHT: &str = "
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
  - kind: parry
    clip: guard
    strike_frame: 5
    damage: 14
    hitbox_h: { x: -0.35, y: 0, width: 1.7, height: 1.55 }
    strike_effect: { sheet: vfx_dark_rift_diagonal, size_h: 1.8 }
    cooldown_s: 1.4
    windup_s: 0.3
    guard:
      hold_s: 1.2
      counter_clip: counter
      counter_strike_frame: 2
      counter_windup_s: 0.35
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
roll:
  after_wounds: 3
  distance_h: 4.5
  duration_s: 0.6
  invulnerable_from_s: 0
  invulnerable_to_s: 0.5
split: { count: 2, health_fraction: 0.5, spread_h: 0.8 }
phases:
  - health_fraction_at_or_below: 0.5
    cooldown_multiplier: 0.75
";

/// Puts the knight in `data`, as `knight`.
pub(super) fn field_the_knight(data: &mut GameData) {
    data.enemies.types.insert(
        "knight".parse().expect("a valid type ID"),
        yaml_serde::from_str(KNIGHT).expect("the knight should parse"),
    );
}

#[test]
fn a_raised_guard_turns_the_chain_aside_and_answers_it() {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("Chapter 1 data should load");
    field_the_knight(&mut data);
    // A flat hall, independent of the authored rooms, with the knight within
    // arm's reach of the player.
    *data.rooms.get_mut(&1).expect("room 1 should exist") = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 48, height_h: 13.5 }
player_spawn: { x_h: 10, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: knight, position_h: { x: 11, y: 1 } }
bonus: { x_h: 43, y_h: 1 }
",
    )
    .expect("the test layout should parse");
    let knight = data
        .enemies
        .types
        .get("knight")
        .expect("the type is in the data");
    let parry_index = knight
        .attacks
        .iter()
        .position(|attack| attack.kind == "parry")
        .expect("the knight should have a parry");
    let parry = knight
        .attacks
        .get(parry_index)
        .expect("the parry is one of its attacks");
    let counter_damage = parry.damage.expect("the parry's answer should hurt");
    let hold_s = parry.guard.as_ref().expect("a parry has a guard").hold_s;
    let full_health = knight.health;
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
    sheets.insert(
        String::from("blade_unit_idle"),
        SpriteSheet {
            image: Handle::default(),
            layout: Handle::default(),
            frame_size: Vec2::new(150.0, 62.0),
            frames: 1,
            fps: 1.0,
        },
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
            ..default()
        })
        .insert_resource(RandomState(0x6b6e_6967_6874_2121))
        .init_resource::<SoundQueue>()
        .add_message::<BonusTell>()
        .add_message::<Tally>()
        .add_message::<combat::DustMoment>()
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
                combat::player_melee,
                combat::update_enemy_ai,
                combat::update_enemy_platform_physics,
                impact::let_go_of_the_held,
            )
                .chain(),
        );
    app.update();

    // Stand the knight in its guard, then throw the chain at it.
    let mut knights = app.world_mut().query::<&mut EnemyBody>();
    let mut knight = knights
        .single_mut(app.world_mut())
        .expect("the layout should spawn only the knight");
    knight.engaged = true;
    knight.active_attack = parry_index;
    knight.attack_cooldown = 30.0;
    knight.stance = Some((Stance::Guard, hold_s));
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyJ);

    let mut answered = false;
    for _ in 0..100 {
        app.update();
        let knight = knights
            .single(app.world())
            .expect("the knight should remain spawned");
        answered |= knight.countering;
        assert_eq!(
            (knight.health, knight.hurt_timer),
            (full_health, 0.0),
            "a blow on the guard, or on the answer to it, neither wounds nor interrupts"
        );
        if app.world().resource::<RunSession>().health < 50.0 {
            break;
        }
    }
    assert!(answered, "a blow on the guard should set off the counter");
    assert_eq!(
        app.world().resource::<RunSession>().health,
        50.0 - counter_damage
            * app
                .world()
                .resource::<GameData>()
                .gameplay
                .room_flow
                .enemy_damage
                .multiplier(1),
        "the counter should land on the player who struck the guard"
    );
}

#[test]
fn a_beaten_knight_rolls_through_the_player_untouched() {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("Chapter 1 data should load");
    field_the_knight(&mut data);
    // The same flat hall: the knight stands to the player's right.
    *data.rooms.get_mut(&1).expect("room 1 should exist") = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 48, height_h: 13.5 }
player_spawn: { x_h: 10, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: knight, position_h: { x: 11, y: 1 } }
bonus: { x_h: 43, y_h: 1 }
",
    )
    .expect("the test layout should parse");
    let knight = data
        .enemies
        .types
        .get("knight")
        .expect("the type is in the data");
    let roll = knight.roll.as_ref().expect("the knight should roll");
    let after_wounds = roll.after_wounds;
    let invulnerable_s = roll.invulnerable_from_s..=roll.invulnerable_to_s;
    let roll_s = roll.duration_s;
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
    sheets.insert(
        String::from("blade_unit_idle"),
        SpriteSheet {
            image: Handle::default(),
            layout: Handle::default(),
            frame_size: Vec2::new(150.0, 62.0),
            frames: 1,
            fps: 1.0,
        },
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
            ..default()
        })
        .insert_resource(RandomState(0x6b6e_6967_6874_2121))
        .init_resource::<SoundQueue>()
        .add_message::<BonusTell>()
        .add_message::<Tally>()
        .add_message::<combat::DustMoment>()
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
                combat::player_melee,
                combat::update_enemy_ai,
                combat::update_enemy_platform_physics,
                impact::let_go_of_the_held,
            )
                .chain(),
        );
    app.update();

    // Throw the chain at a knight with nothing in hand: every blow wounds
    // it, until it has taken as many as it stands for.
    let mut knights = app.world_mut().query::<(&mut EnemyBody, &Transform)>();
    let (mut knight, _) = knights
        .single_mut(app.world_mut())
        .expect("the layout should spawn only the knight");
    knight.engaged = true;
    knight.attack_cooldown = 30.0;
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyJ);
    let mut players = app
        .world_mut()
        .query_filtered::<&Transform, With<PlayerBody>>();

    let mut health_when_it_rolled = None;
    let mut rolled_out = false;
    let mut free_frames = 0;
    for _ in 0..400 {
        app.update();
        let (knight, transform) = knights
            .single(app.world())
            .expect("the knight should remain spawned");
        match (knight.stance, health_when_it_rolled) {
            (Some((Stance::Roll { .. }, left_s)), None) => {
                assert_eq!(
                    knight.wounds, 0,
                    "the roll spends the wounds that set it off"
                );
                assert!(
                    invulnerable_s.contains(&(roll_s - left_s))
                        || (left_s - roll_s).abs() < f32::EPSILON
                );
                health_when_it_rolled = Some(knight.health);
            }
            (Some((Stance::Roll { .. }, left_s)), Some(health))
                if invulnerable_s.contains(&(roll_s - left_s)) =>
            {
                assert_eq!(
                    knight.health, health,
                    "no blow reaches the knight through the middle of its roll"
                );
            }
            (None, Some(_)) => {
                rolled_out = true;
                let player_x = players
                    .single(app.world())
                    .expect("the layout should spawn one player")
                    .translation
                    .x;
                assert!(
                    transform.translation.x < player_x,
                    "the roll should carry the knight to the player's back"
                );
                break;
            }
            // A boss is not stopped by a blow: it rolls once the clip or
            // the attack it has in hand is through, the frame after it ends.
            _ => {
                let busy = knight.stance.is_some() || knight.windup_remaining > 0.0;
                free_frames = if knight.wounds >= after_wounds && !busy {
                    free_frames + 1
                } else {
                    0
                };
                assert!(
                    free_frames <= 1,
                    "the knight should roll as soon as what it has in hand lets it"
                );
            }
        }
    }
    assert!(
        rolled_out,
        "the knight should roll once it has been wounded {after_wounds} times"
    );
}

#[test]
fn a_knight_carries_on_through_a_blow_and_comes_apart_as_it_falls() {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("Chapter 1 data should load");
    field_the_knight(&mut data);
    // The same flat hall: the knight stands to the player's right.
    *data.rooms.get_mut(&1).expect("room 1 should exist") = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 48, height_h: 13.5 }
player_spawn: { x_h: 10, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: knight, position_h: { x: 11, y: 1 } }
bonus: { x_h: 43, y_h: 1 }
",
    )
    .expect("the test layout should parse");
    let knight = data
        .enemies
        .types
        .get("knight")
        .expect("the type is in the data");
    let full_health = knight.health;
    let split = knight.split.as_ref().expect("the knight should split");
    let (pieces, piece_health) = (
        usize::from(split.count),
        full_health * split.health_fraction,
    );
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
    sheets.insert(
        String::from("blade_unit_idle"),
        SpriteSheet {
            image: Handle::default(),
            layout: Handle::default(),
            frame_size: Vec2::new(150.0, 62.0),
            frames: 1,
            fps: 1.0,
        },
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
            ..default()
        })
        .insert_resource(RandomState(0x6b6e_6967_6874_2121))
        .init_resource::<SoundQueue>()
        .add_message::<BonusTell>()
        .add_message::<Tally>()
        .add_message::<combat::DustMoment>()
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
                combat::player_melee,
                combat::update_enemy_ai,
                combat::update_enemy_platform_physics,
                impact::let_go_of_the_held,
            )
                .chain(),
        );
    app.update();

    // A knight winding up is struck: it takes the wound and winds on.
    let mut knights = app.world_mut().query::<&mut EnemyBody>();
    {
        let mut knight = knights
            .single_mut(app.world_mut())
            .expect("the layout should spawn only the knight");
        knight.engaged = true;
        knight.attack_cooldown = 30.0;
        knight.windup_remaining = 2.0;
    }
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyJ);
    let mut wounded = false;
    for _ in 0..60 {
        app.update();
        let knight = knights
            .single(app.world())
            .expect("the knight should remain spawned");
        if knight.health < full_health {
            assert!(
                knight.hurt_timer == 0.0 && knight.windup_remaining > 0.0,
                "a blow neither makes the boss flinch nor drops its wind-up"
            );
            wounded = true;
            break;
        }
    }
    assert!(wounded, "the chain should reach the knight");

    // Felled, it stands two more knights up where it fell, who do not split.
    knights
        .single_mut(app.world_mut())
        .expect("the knight should remain spawned")
        .health = 1.0;
    for _ in 0..60 {
        app.update();
        if knights.iter(app.world()).count() > 1 {
            break;
        }
    }
    let standing = knights
        .iter(app.world())
        .filter(|knight| knight.health > 0.0)
        .collect::<Vec<_>>();
    assert_eq!(standing.len(), pieces, "the knight should come apart");
    for piece in standing {
        assert_eq!(piece.health, piece_health);
        assert!(!piece.splits, "a piece of a knight falls for good");
    }
}
