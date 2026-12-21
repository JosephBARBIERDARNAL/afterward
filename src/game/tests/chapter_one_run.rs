use super::super::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    time::Duration,
};

use bevy::{
    input::keyboard::KeyboardInput, prelude::MinimalPlugins, state::app::StatesPlugin,
    time::TimeUpdateStrategy,
};

const TEST_PILOT_COMBAT_DISTANCE_H: f32 = 0.65;

/// How long one frame of the pilot's run lasts, as the harness steps it.
const PILOT_FRAME_S: f32 = 0.05;

type TestPilotPlayers<'w, 's> = Query<
    'w,
    's,
    (&'static Transform, &'static PlayerBody),
    (With<PlayerBody>, Without<EnemyBody>),
>;
type TestPilotEnemies<'w, 's> =
    Query<'w, 's, (&'static EnemyBody, &'static Transform), Without<PlayerBody>>;
/// The shots in the air, which a melee pilot has to watch as much as the
/// body in front of it.
type TestPilotShots<'w, 's> =
    Query<'w, 's, (&'static Transform, &'static combat::CombatProjectile)>;

/// A scripted pilot plays all of Chapter 1 for several seeds, so this depends
/// on every room's layout. The seeds draw the chapter's rooms and roll each
/// enemy that walks into them, so one run says little on its own: a chapter
/// the pilot can only sometimes finish is one the rooms or the tuning have
/// outgrown. It is ignored while the rooms are being designed: run it on
/// demand with `just playthrough`.
#[test]
#[ignore = "depends on the authored room layouts; run with `just playthrough`"]
fn chapter_one_combat_runs_reach_completion_with_unique_bonus_choices() {
    for seed in [0x4a75_6572_6e65_7974, 1, 2, 3] {
        play_chapter_one(seed);
    }
}

/// One run of Chapter 1 under `seed`, played to its last room.
fn play_chapter_one(seed: u64) {
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut data = GameData::load(&asset_root).expect("Chapter 1 data should load");
    // The pilot plays as a hero who bought some Vitality: on the 50 health
    // a new game starts with, its scripted fighting does not last.
    data.gameplay.player.max_health = 100.0;
    // It is carried on as smoke, not walked out: it cannot find its way
    // through a layout, and the gates have scenarios of their own.
    for room in data.rooms.values_mut() {
        room.exit = None;
    }
    let chapter_rooms_played = usize::from(data.gameplay.room_flow.chapter_rooms_played);
    let expected_rosters = data
        .rooms
        .iter()
        .filter(|(_, room)| !room.enemy_spawns.is_empty())
        .map(|(room_id, room)| (*room_id, room.enemy_spawns.len()))
        .collect::<BTreeMap<_, _>>();
    let placeholder_sheet = SpriteSheet {
        image: Handle::default(),
        layout: Handle::default(),
        frame_size: Vec2::new(128.0, 128.0),
        frames: 1,
        fps: 1.0,
    };
    let mut sheets = BTreeMap::from([
        (String::from("player_idle"), placeholder_sheet.clone()),
        (
            bonus_pickup::BonusPickup::SHEET.to_string(),
            placeholder_sheet.clone(),
        ),
        (
            bonus_pickup::BonusPickup::OPEN_SHEET.to_string(),
            placeholder_sheet.clone(),
        ),
        (String::from("pickup_shard"), placeholder_sheet.clone()),
    ]);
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
        .init_resource::<RunSession>()
        .init_resource::<Crossing>()
        .init_resource::<skyline::SkylineVeil>()
        .init_resource::<drift::Drift>()
        .init_resource::<CameraFocus>()
        .init_resource::<Assets<Image>>()
        .init_resource::<crossing::IrisHole>()
        .init_resource::<InReach>()
        .init_resource::<StartRoom>()
        .init_resource::<PlayerSave>()
        .init_resource::<SlotChoice>()
        .init_resource::<title::Title>()
        .init_resource::<shop::ShopFocus>()
        .init_resource::<PlayerSettings>()
        .init_resource::<SettingsReturn>()
        .init_resource::<PendingLeave>()
        .init_resource::<build_window::BuildFocus>()
        .init_resource::<menus::MenuFocus>()
        .init_resource::<UiScale>()
        .init_resource::<stats::PlayerStats>()
        .insert_resource(RandomState(seed))
        .insert_resource(PhaseTimer(Timer::from_seconds(1.0, TimerMode::Once)))
        .init_resource::<SoundQueue>()
        .add_message::<BonusTell>()
        .add_message::<Tally>()
        .add_message::<combat::DustMoment>()
        .add_message::<menus::MenuPressed>()
        .add_message::<combat::DustJump>()
        .init_resource::<ControlBindings>()
        .insert_resource(PreferencesDir(None))
        .init_resource::<ButtonInput<KeyCode>>()
        .add_message::<KeyboardInput>()
        .add_message::<PointerOver>()
        .add_message::<PointerClick>()
        // The pan between rooms moves the camera; this harness draws nothing,
        // so it stands one in for the pan to carry.
        .add_systems(
            Startup,
            (
                controls::initialize_control_bindings,
                |mut commands: Commands| {
                    commands.spawn((
                        Camera2d,
                        RoomCamera { size_h: Vec2::ONE },
                        Transform::default(),
                    ));
                },
            ),
        )
        // The menu stands up already, as once the opening scene has woken.
        .add_systems(Startup, |mut title: ResMut<title::Title>| {
            title.stage = title::TitleStage::Awake;
        })
        .add_systems(OnEnter(GameScreen::Playing), spawn_test_room)
        .add_systems(
            Update,
            (
                |mut keys: ResMut<ButtonInput<KeyCode>>| {
                    keys.release_all();
                    keys.clear();
                    keys.press(KeyCode::Enter);
                },
                menus::navigate_menus.run_if(title::menu_is_up),
                screens::handle_screen_input.run_if(title::menu_is_up),
                title::land_the_leap,
            )
                .chain()
                // A new game is begun in the first free save slot.
                .run_if(|screen: Res<State<GameScreen>>| {
                    matches!(screen.get(), GameScreen::MainMenu | GameScreen::Saves)
                }),
        )
        .add_systems(
            OnEnter(GameScreen::RoomLoading),
            (
                crossing::leave_the_room,
                spawn_test_room,
                crossing::start_the_crossing,
            )
                .chain(),
        )
        .add_systems(
            OnEnter(GameScreen::RoomIntro),
            (spawn_test_room, room_intro::start_room_intro).chain(),
        )
        .add_systems(
            Update,
            (
                |screen: Res<State<GameScreen>>,
                 data: Res<GameData>,
                 session: Res<RunSession>,
                 mut keys: ResMut<ButtonInput<KeyCode>>,
                 players: TestPilotPlayers<'_, '_>,
                 enemies: TestPilotEnemies<'_, '_>,
                 projectiles: TestPilotShots<'_, '_>| {
                    // Keep holding jump like a player would: re-pressing it
                    // every frame would count as fresh presses.
                    let space_was_held = keys.pressed(KeyCode::Space);
                    let press_jump = |keys: &mut ButtonInput<KeyCode>| {
                        keys.press(KeyCode::Space);
                        if space_was_held {
                            keys.clear_just_pressed(KeyCode::Space);
                        }
                    };
                    keys.release_all();
                    keys.clear();
                    if *screen.get() != GameScreen::Playing {
                        return;
                    }
                    let Ok((player_transform, player)) = players.single() else {
                        return;
                    };
                    // The body to work on is the nearest, except that one
                    // which shoots counts nearer than it stands: a rifle
                    // across a long room lands more on the pilot than the
                    // blade in front of it, and only closing on it stops the
                    // shots.
                    let press = |enemy: &EnemyBody, at: &Transform| {
                        let shoots = enemy.attacks.iter().any(|attack| attack.hitbox.is_none());
                        at.translation
                            .truncate()
                            .distance_squared(player_transform.translation.truncate())
                            * if shoots { 0.25 } else { 1.0 }
                    };
                    if let Some((enemy, enemy_transform)) = enemies
                        .iter()
                        .filter(|(enemy, _)| enemy.health > 0.0)
                        .min_by(|(one, at), (other, at_other)| {
                            press(one, at).total_cmp(&press(other, at_other))
                        })
                    {
                        let dx = enemy_transform.translation.x - player_transform.translation.x;
                        let enemy_above_player = enemy_transform.translation.y
                            > player_transform.translation.y + H_WORLD_UNITS * 0.5;
                        // Close to melee range.
                        let combat_distance_h = TEST_PILOT_COMBAT_DISTANCE_H;
                        // Walk off the ledge toward an enemy well below (on, in the
                        // facing direction, when it is right below).
                        let step_off_ledge = enemy_transform.translation.y
                            < player_transform.translation.y - H_WORLD_UNITS * 1.5
                            && player.grounded;
                        let walking = step_off_ledge
                            || dx.abs() > H_WORLD_UNITS * combat_distance_h
                            || (dx.signum() - player.facing).abs() > f32::EPSILON;
                        let direction = if step_off_ledge && dx.abs() < H_WORLD_UNITS * 1.5 {
                            player.facing
                        } else {
                            dx.signum()
                        };
                        if walking {
                            keys.press(if direction >= 0.0 {
                                KeyCode::KeyD
                            } else {
                                KeyCode::KeyA
                            });
                        }
                        // Dash through a nearby attack as its windup ends,
                        // unless that would carry it off its ledge: a dash
                        // on the ground runs off an edge, where one in
                        // mid-air holds the player level.
                        let dash = &data.gameplay.player.dash;
                        let feet_h = player_transform.translation.y / H_WORLD_UNITS - 0.5;
                        let dash_keeps_footing = |direction: f32| {
                            let landing_h = (player_transform.translation.x
                                + direction * dash.speed_h_s * dash.duration_s * H_WORLD_UNITS)
                                / H_WORLD_UNITS;
                            !player.grounded
                                || data.rooms.get(&session.room_id).is_some_and(|room| {
                                    room.platforms.iter().map(|block| block.rect_h).any(|rect| {
                                        (rect.x..=rect.right()).contains(&landing_h)
                                            && (rect.top() - feet_h).abs() <= 0.01
                                    })
                                })
                        };
                        if enemy.windup_remaining > 0.0
                            && enemy.windup_remaining <= 0.2
                            && dx.abs() < H_WORLD_UNITS * 3.0
                            && dash_keeps_footing(dx.signum())
                        {
                            keys.press(if dx >= 0.0 {
                                KeyCode::KeyD
                            } else {
                                KeyCode::KeyA
                            });
                            keys.press(KeyCode::KeyL);
                        }
                        // A shot already in the air is the damage a melee
                        // pilot never sees: the riflemen fire from across
                        // the room while it works on the body in front of
                        // it. A dash carries the player through a shot, so
                        // it dashes into the one about to land.
                        // The dash only turns a shot aside over its own
                        // stretch of invulnerability, so the pilot waits
                        // until the shot lands inside it.
                        let incoming = projectiles
                            .iter()
                            .filter_map(|(shot, flight)| {
                                let toward = shot.translation.x - player_transform.translation.x;
                                let level = (shot.translation.y - player_transform.translation.y)
                                    .abs()
                                    < H_WORLD_UNITS * 0.75;
                                // Closing: it lies the way it is not travelling.
                                let closing = toward * flight.velocity_x < 0.0;
                                // The press is read on the next frame, so the
                                // shot is that much nearer by the time the dash
                                // begins.
                                let lands_in_s =
                                    toward.abs() / flight.velocity_x.abs().max(1.0) - PILOT_FRAME_S;
                                (level && closing).then_some((lands_in_s, toward))
                            })
                            // The soonest of them: one dash covers the rest of
                            // that stretch.
                            .filter(|(lands_in_s, _)| {
                                *lands_in_s >= dash.invulnerable_from_s
                                    && *lands_in_s <= dash.invulnerable_to_s
                            })
                            .min_by(|(one, _), (other, _)| one.total_cmp(other))
                            .map(|(_, toward)| toward);
                        if let Some(toward) = incoming
                            && dash_keeps_footing(toward.signum())
                        {
                            keys.press(if toward >= 0.0 {
                                KeyCode::KeyD
                            } else {
                                KeyCode::KeyA
                            });
                            keys.press(KeyCode::KeyL);
                        }
                        // An enemy right below a plank: drop through it.
                        let enemy_below = enemy_transform.translation.y
                            < player_transform.translation.y - H_WORLD_UNITS
                            && dx.abs() < H_WORLD_UNITS * 1.5;
                        if enemy_below && player.grounded {
                            keys.press(KeyCode::KeyS);
                            press_jump(&mut keys);
                        }
                        // Jumping at an enemy out of reach would keep the pilot
                        // airborne forever, and enemies only drop down to a
                        // grounded player; wait below for those instead.
                        let enemy_within_jump_reach = enemy_transform.translation.y
                            - player_transform.translation.y
                            <= data.gameplay.player.jump_height_h * H_WORLD_UNITS;
                        // Hold jump through the rise for a full-height jump.
                        if (enemy_above_player && enemy_within_jump_reach && player.grounded)
                            || player.jump_held
                        {
                            press_jump(&mut keys);
                        }
                        keys.press(KeyCode::KeyJ);
                    } else {
                        let room = data
                            .rooms
                            .get(&session.room_id)
                            .expect("the room is in the data");
                        // The bonus item: once it is taken, the room carries
                        // the player on by itself.
                        let target = room.bonus;
                        let feet_h = player_transform.translation.y / H_WORLD_UNITS - 0.5;
                        // Asked every frame: it only does anything in reach.
                        keys.press(KeyCode::Enter);
                        let exit_below = target.y_h < feet_h - 0.5 && player.grounded;
                        if exit_below {
                            keys.press(KeyCode::KeyS);
                            press_jump(&mut keys);
                        } else if target.x_h * H_WORLD_UNITS - player_transform.translation.x
                            > H_WORLD_UNITS * 0.65
                        {
                            keys.press(KeyCode::KeyD);
                            if player.jump_held {
                                press_jump(&mut keys);
                            }
                        }
                    }
                },
                player::update_player,
                combat::throw_weapon_moves,
                (
                    combat::jump_the_dust,
                    combat::erode_the_clinging,
                    combat::deal_the_turns,
                    combat::update_enemy_ai,
                    combat::shift_the_boss_phase,
                )
                    .chain(),
                combat::update_enemy_platform_physics,
                combat::update_projectiles,
                death::stage_the_death,
                (
                    combat::send_in_the_next_wave,
                    combat::raise_the_arriving,
                    impact::let_go_of_the_held,
                )
                    .chain(),
                bonus_pickup::spawn_bonus_pickup,
                interact::mark_what_is_in_reach,
                bonus_pickup::update_bonus_pickup,
                bonus_pickup::start_the_opening,
                bonus_pickup::open_the_bonus,
                drift::set_off,
                flow::room_clear_check,
            )
                .chain()
                .run_if(in_state(GameScreen::Playing)),
        )
        // What a boss drops falls and is picked up before its bonus.
        .add_systems(
            Update,
            (
                boss_drops::drop_what_the_boss_held,
                boss_drops::pick_up_what_the_boss_held,
            )
                .chain()
                .before(bonus_pickup::spawn_bonus_pickup),
        )
        .add_systems(
            Update,
            room_won::play_the_win.run_if(in_state(GameScreen::Playing)),
        )
        .add_systems(
            Update,
            (
                |screen: Res<State<GameScreen>>,
                 mut session: ResMut<RunSession>,
                 mut keys: ResMut<ButtonInput<KeyCode>>| {
                    keys.release_all();
                    keys.clear();
                    if *screen.get() == GameScreen::Bonus {
                        let preferred_bonus = ["vigor", "deep_lungs", "second_wind", "fast_attack"]
                            .into_iter()
                            .find(|preferred| {
                                session
                                    .offered_bonuses
                                    .iter()
                                    .any(|offered| offered.id == *preferred)
                            });
                        let index = preferred_bonus
                            .and_then(|preferred| {
                                session
                                    .offered_bonuses
                                    .iter()
                                    .position(|offered| offered.id == preferred)
                            })
                            .unwrap_or(0);
                        session.selected_choice = bonus_screen::BonusChoice::Offer(index);
                        keys.press(KeyCode::Enter);
                    }
                },
                flow::handle_bonus_input,
            )
                .chain()
                .run_if(in_state(GameScreen::Bonus)),
        )
        .add_systems(
            Update,
            flow::update_room_transition.run_if(in_state(GameScreen::Transitioning)),
        )
        .add_systems(
            Update,
            flow::update_room_transition_fade_out.run_if(in_state(GameScreen::TransitioningOut)),
        )
        .add_systems(
            Update,
            crossing::update_the_crossing.run_if(in_state(GameScreen::Crossing)),
        )
        .add_systems(
            Update,
            room_intro::update_room_intro.run_if(in_state(GameScreen::RoomIntro)),
        );

    assert_eq!(
        *app.world().resource::<State<GameScreen>>().get(),
        GameScreen::MainMenu,
        "a complete run should begin at the main menu"
    );

    let mut bonus_rooms = BTreeSet::new();
    // The cards taken, each changing the build: an infusion on a move that
    // holds one raises or replaces it, so the build may not grow.
    let mut cards_taken = 0;
    let mut build = Vec::new();
    let mut cleared_rosters = BTreeMap::new();
    let mut intro_rooms = BTreeSet::new();
    let mut enemy_bodies = app.world_mut().query::<&EnemyBody>();
    let mut targets = app.world_mut().query::<(&EnemyBody, &Transform)>();
    let mut player_bodies = app.world_mut().query::<(&mut Transform, &mut PlayerBody)>();
    let mut last_progress = None;
    let mut frames_without_progress = 0;
    // How many times running the pilot has been carried somewhere without
    // the fight moving on: standing beside a body is no use when a wall
    // stands between them, so after a few goes it is stood on the body.
    let mut stranded = 0;
    // Melee fights through successive waves need more time than the old
    // ranged pilot, including the shortcuts between distant platforms.
    let mut boss_drops = app
        .world_mut()
        .query_filtered::<&Transform, With<boss_drops::BossDrop>>();
    for _ in 0..30_000 {
        app.update();
        // This layout-dependent pilot covers Chapter 1 only.
        app.world_mut()
            .resource_mut::<RunSession>()
            .room_order
            .retain(|room| room.chapter_id == 1);
        let screen = *app.world().resource::<State<GameScreen>>().get();
        let room_id = app.world().resource::<RunSession>().room_id;
        // Shortcut: the pilot fights through inputs but cannot find its way
        // through a room's layout. When nothing progresses for a while, it
        // travels next to the nearest living enemy, or to what a boss
        // dropped, or to the bonus item.
        let way_open = app.world().resource::<RunSession>().way_open;
        let enemy_health = enemy_bodies
            .iter(app.world())
            .map(|enemy| enemy.health.max(0.0))
            .sum::<f32>();
        let progress = (screen, room_id, way_open, enemy_health.to_bits());
        if last_progress == Some(progress) {
            frames_without_progress += 1;
        } else {
            last_progress = Some(progress);
            frames_without_progress = 0;
            stranded = 0;
        }
        if screen == GameScreen::Playing && frames_without_progress >= 120 {
            frames_without_progress = 0;
            stranded += 1;
            let data = app.world().resource::<GameData>();
            let room = data.rooms.get(&room_id).expect("the room is in the data");
            let player_x = player_bodies
                .iter(app.world())
                .next()
                .map_or(0.0, |(transform, _)| transform.translation.x);
            let room_cleared = app.world().resource::<RunSession>().room_cleared;
            let feet_h = if way_open {
                None
            } else if room_cleared {
                // What a boss dropped first, which the bonus waits for.
                Some(
                    boss_drops
                        .iter(app.world())
                        .next()
                        .map_or(Vec2::new(room.bonus.x_h, room.bonus.y_h), |drop| {
                            drop.translation.truncate() / H_WORLD_UNITS - Vec2::Y * 0.25
                        }),
                )
            } else {
                let any_grounded = targets
                    .iter(app.world())
                    .any(|(enemy, _)| enemy.health > 0.0 && enemy.grounded);
                targets
                    .iter(app.world())
                    // A body standing on a floor is the one to walk to; one
                    // still in the air is only walked to once no other is
                    // left, so a wave that hangs does not strand the pilot.
                    .filter(|(enemy, _)| enemy.health > 0.0 && (enemy.grounded || !any_grounded))
                    .min_by(|(_, first), (_, second)| {
                        (first.translation.x - player_x)
                            .abs()
                            .total_cmp(&(second.translation.x - player_x).abs())
                    })
                    .map(|(enemy, transform)| {
                        let x_h = transform.translation.x / H_WORLD_UNITS;
                        let y_h = (transform.translation.y - enemy.feet_offset) / H_WORLD_UNITS;
                        let beside: &[f32] = if stranded > 3 {
                            &[0.0]
                        } else {
                            &[-2.5, 2.5, -1.5, 1.5]
                        };
                        beside
                            .iter()
                            .copied()
                            .map(|offset| x_h + offset)
                            .find(|x_h| {
                                // On a platform top, beside the enemy.
                                room.platforms.iter().map(|block| block.rect_h).any(|rect| {
                                    (rect.x..=rect.right()).contains(x_h)
                                        && (rect.top() - y_h).abs() <= 0.01
                                })
                            })
                            .map_or(Vec2::new(x_h, y_h), |x_h| Vec2::new(x_h, y_h))
                    })
            };
            if let Some(feet_h) = feet_h {
                for (mut transform, mut body) in player_bodies.iter_mut(app.world_mut()) {
                    transform.translation.x = feet_h.x * H_WORLD_UNITS;
                    transform.translation.y = (feet_h.y + 0.5) * H_WORLD_UNITS;
                    body.velocity = Vec2::ZERO;
                }
            }
        }
        if app.world().resource::<RunSession>().room_cleared
            && expected_rosters.contains_key(&room_id)
            && !cleared_rosters.contains_key(&room_id)
        {
            let (enemy_count, living_enemies) = {
                let enemies = enemy_bodies.iter(app.world());
                let mut enemy_count = 0;
                let mut living_enemies = 0;
                for enemy in enemies {
                    enemy_count += 1;
                    living_enemies += usize::from(enemy.health > 0.0);
                }
                (enemy_count, living_enemies)
            };
            assert_eq!(
                enemy_count,
                *expected_rosters
                    .get(&room_id)
                    .expect("every combat room has a roster"),
                "room {room_id} should spawn its complete roster"
            );
            assert_eq!(
                living_enemies, 0,
                "room {room_id} cleared with live enemies"
            );
            cleared_rosters.insert(room_id, enemy_count);
        }
        if screen == GameScreen::Bonus {
            bonus_rooms.insert(room_id);
        }
        let owned = &app.world().resource::<RunSession>().owned_bonuses;
        if *owned != build {
            build.clone_from(owned);
            cards_taken += 1;
        }
        if screen == GameScreen::RoomIntro {
            intro_rooms.insert(room_id);
        }
        // The pilot's shortened run ends after Chapter 1.
        if screen == GameScreen::TransitioningOut {
            break;
        }
    }

    let living_enemy_count = enemy_bodies
        .iter(app.world())
        .filter(|enemy| enemy.health > 0.0)
        .count();
    let mut player_query = app
        .world_mut()
        .query_filtered::<(&Transform, &PlayerBody), With<PlayerBody>>();
    let (player_transform, player) = player_query
        .single(app.world())
        .expect("the player should remain spawned during the run");
    let player_position = player_transform.translation;
    let player_velocity = player.velocity;
    let player_facing = player.facing;
    let player_grounded = player.grounded;
    let input = app.world().resource::<ButtonInput<KeyCode>>();
    let left_pressed = app
        .world()
        .resource::<ControlBindings>()
        .pressed(GameAction::MoveLeft, input);
    let right_pressed = app
        .world()
        .resource::<ControlBindings>()
        .pressed(GameAction::MoveRight, input);
    let mut living_enemies = app.world_mut().query::<(&EnemyBody, &Transform)>();
    let living_enemy_positions = living_enemies
        .iter(app.world())
        .filter(|(enemy, _)| enemy.health > 0.0)
        .map(|(enemy, transform)| {
            (
                enemy.type_id.to_string(),
                transform.translation.x / H_WORLD_UNITS,
                transform.translation.y / H_WORLD_UNITS,
                enemy.health,
                enemy.windup_remaining,
            )
        })
        .collect::<Vec<_>>();
    let session = app.world().resource::<RunSession>();
    let owned_bonuses = session
        .owned_bonuses
        .iter()
        .map(|owned| &owned.id)
        .collect::<BTreeSet<_>>();
    // The rooms the run drew for Chapter 1. A new game's run opens past the
    // Hub.
    let chapter_one = session
        .room_order
        .get(1..=chapter_rooms_played)
        .expect("the run orders its rooms")
        .iter()
        .map(|planned| planned.room_id)
        .collect::<BTreeSet<_>>();
    assert_eq!(
        Some(session.room_id),
        session.room_order.last().map(|planned| planned.room_id),
        "the run under seed {seed:#x} should end from Chapter 1's last room; room: {}, health: {}, bonuses: {:?}, living enemies: {}, enemy states: {:?}, way open: {}, player position: {:?}, velocity: {:?}, grounded: {}, facing: {}, left pressed: {}, right pressed: {}, current screen: {:?}, current offers: {:?}, interact binding: {}",
        session.room_id,
        session.health,
        session.owned_bonuses,
        living_enemy_count,
        living_enemy_positions,
        session.way_open,
        player_position,
        player_velocity,
        player_grounded,
        player_facing,
        left_pressed,
        right_pressed,
        app.world().resource::<State<GameScreen>>().get(),
        session.offered_bonuses,
        app.world()
            .resource::<ControlBindings>()
            .binding_label(GameAction::Interact),
    );
    assert_eq!(
        intro_rooms, chapter_one,
        "every room should open on its entrance animation"
    );
    assert_eq!(bonus_rooms, chapter_one);
    // One from each room, and the opening bonus before the first.
    assert_eq!(cards_taken, chapter_rooms_played + 1);
    assert_eq!(owned_bonuses.len(), session.owned_bonuses.len());
    assert_eq!(
        cleared_rosters,
        expected_rosters
            .into_iter()
            .filter(|(room_id, _)| chapter_one.contains(room_id))
            .collect()
    );
}

fn spawn_test_room(
    mut commands: Commands,
    data: Res<GameData>,
    mut session: ResMut<RunSession>,
    sheets: Res<SpriteSheets>,
) {
    if session.world_loaded {
        return;
    }
    let room = data
        .rooms
        .get(&session.room_id)
        .expect("the room is in the data");
    let chapter = data.chapter(session.chapter_id);
    world::spawn_room_platforms(&mut commands, room, &data);
    world::spawn_player(&mut commands, room, &data, &sheets);
    session.wave = 0;
    session.untouched = true;
    session.flawless = false;
    session.wave_wait_s = 0.0;
    world::spawn_enemies(&mut commands, room, chapter, &data, &sheets, Some(0), None);
    session.world_loaded = true;
}
