use super::*;
use crate::game::bloom::BloomRoom;

fn garden(chapter_id: u8) -> HeadlessGame {
    let mut game = HeadlessGame::new();
    let room: RoomConfig = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 24, height_h: 12 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { slot: 2, position_h: { x_h: 4.1, y_h: 1 }, facing: left }
  - { slot: 2, position_h: { x_h: 21, y_h: 1 }, facing: left }
bonus: { x_h: 16, y_h: 1 }
",
    )
    .expect("inline garden");
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.rooms.insert(1, room.clone());
        data.rooms.insert(2, RoomConfig { room_id: 2, ..room });
        let rolls = &mut data.gameplay.room_flow.enemy_rolls;
        rolls.stronger = 0.0;
        rolls.armor.fill(0.0);
    }
    game.app.insert_resource(StartRoom {
        room_id: RoomConfig::HUB_ID,
        chapter_id,
    });
    game.start_run();
    game
}

fn alive(game: &mut HeadlessGame, at: Vec2) -> bool {
    let world = game.app.world_mut();
    world
        .query::<&BloomRoom>()
        .single(world)
        .expect("one garden")
        .alive_at(at)
}

#[test]
fn the_hero_leaves_a_living_trail() {
    let mut game = garden(8);
    let at = Vec2::new(6.0, 1.5);
    assert!(!alive(&mut game, at));
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.run_seconds(0.85);
    assert!(alive(&mut game, at));
    game.run_seconds(0.85);
    game.key(KeyCode::KeyD, ButtonState::Released);
    let world = game.app.world_mut();
    let hero = world
        .query_filtered::<&Transform, With<PlayerBody>>()
        .single(world)
        .expect("hero");
    assert!(hero.translation.x / H_WORLD_UNITS > 8.0);
    assert!(alive(&mut game, at));
}

#[test]
fn a_melee_kill_brings_the_ground_beyond_the_hero_alive() {
    let mut game = garden(8);
    {
        let world = game.app.world_mut();
        for (mut enemy, transform) in world
            .query::<(&mut EnemyBody, &Transform)>()
            .iter_mut(world)
        {
            if transform.translation.x / H_WORLD_UNITS < 7.0 {
                enemy.health = 1.0;
            }
        }
    }
    let at = Vec2::new(5.5, 1.5);
    assert!(!alive(&mut game, at));
    for _ in 0..10 {
        game.tap(KeyCode::KeyJ);
        game.run_seconds(0.18);
        if alive(&mut game, at) {
            break;
        }
    }
    assert!(
        game.enemies()
            .iter()
            .filter(|(health, _)| *health > 0.0)
            .count()
            == 1
    );
    assert!(!game.session().room_cleared);
    assert!(alive(&mut game, at));
    let world = game.app.world_mut();
    assert!(
        world
            .query::<(&EnemyBody, &AnimatedSprite)>()
            .iter(world)
            .any(|(enemy, animation)| enemy.health <= 0.0 && animation.sheet == "ash_censer_dead"),
        "the kill plays the Censer's own death clip"
    );
}

#[test]
fn the_clear_spreads_and_the_next_room_starts_over() {
    let mut game = garden(8);
    *game
        .app
        .world_mut()
        .resource_mut::<RunSession>()
        .room_order
        .get_mut(2)
        .expect("next pool room") = PlannedRoom {
        room_id: 2,
        chapter_id: 8,
    };
    let corner = Vec2::new(23.5, 11.5);
    assert!(!alive(&mut game, corner));
    game.defeat_enemies();
    game.wait_for_the_clear(3.0);
    assert!(!alive(&mut game, corner));
    let data = game.data();
    let spread_s = data.chapter(8).bloom.expect("garden").clear_spread_s;
    let freeze_s = data.gameplay.moments.room_won.freeze_s;
    // The room's win freezes the spread before it starts running.
    game.run_seconds(freeze_s + spread_s + 3.0 * FRAME_S);
    {
        let world = game.app.world_mut();
        assert!(
            world
                .query::<&BloomRoom>()
                .single(world)
                .expect("garden")
                .is_full()
        );
    }
    game.take_bonus();
    game.choose_bonus(0);
    game.drift_on();
    game.wait_for_screen(GameScreen::Playing, 8.0);
    assert_eq!(game.session().room_id, 2);
    assert!(alive(&mut game, Vec2::new(3.0, 1.5)));
    assert!(!alive(&mut game, corner));
}

#[test]
fn other_chapters_create_no_garden() {
    let mut game = garden(1);
    let world = game.app.world_mut();
    assert_eq!(world.query::<&BloomRoom>().iter(world).count(), 0);
}

#[test]
fn bloom_slots_play_their_own_attacks_and_use_the_elder_sheets() {
    for (slot, actor, clip, strike, effect) in [
        (1, "ash_hare", "pounce", 8, None),
        (2, "ash_censer", "attack", 13, Some("bloom_seed")),
        (3, "shrineback", "tuck", 8, None),
        (4, "gravebough", "attack", 12, Some("bloom_root_wave")),
    ] {
        for elder in [false, true] {
            let mut game = HeadlessGame::new();
            let room = yaml_serde::from_str(&format!(
                "
room_id: 1
size: {{ width_h: 20, height_h: 11.25 }}
player_spawn: {{ x_h: 3, y_h: 1 }}
platforms:
  - {{ material: city_pavement, rect_h: {{ x: 0, y: 0, width: 20, height: 1 }} }}
enemy_spawns:
  - {{ slot: {slot}, position_h: {{ x_h: 14, y_h: 1 }}, facing: left }}
bonus: {{ x_h: 12, y_h: 1 }}
",
            ))
            .expect("inline Bloom arena");
            {
                let mut data = game.app.world_mut().resource_mut::<GameData>();
                data.rooms.insert(1, room);
                data.gameplay.room_flow.enemy_rolls.stronger = if elder { 1.0 } else { 0.0 };
                data.enemies.idle_life.patrol_h = 0.0;
            }
            game.app.insert_resource(StartRoom {
                room_id: RoomConfig::HUB_ID,
                chapter_id: 8,
            });
            game.start_run();

            let id = if elder {
                format!("elder_{actor}")
            } else {
                actor.to_owned()
            };
            let idle = format!("{id}_idle");
            let attack = format!("{id}_{clip}");
            // An elder's first two blows would fell a hero of 50 health.
            game.app.world_mut().resource_mut::<RunSession>().health = 400.0;
            let health = game.session().health;
            let world = game.app.world_mut();
            // A hare comes in with its herd, every one of them the slot's.
            for (enemy, clip) in world.query::<(&EnemyBody, &AnimatedSprite)>().iter(world) {
                assert_eq!(&*enemy.type_id, id.as_str());
                assert_eq!(clip.sheet, idle);
            }

            game.key(KeyCode::KeyD, ButtonState::Pressed);
            let mut struck = false;
            let mut showed_effect = effect.is_none();
            for tick in 0..480 {
                if tick == 51 {
                    game.key(KeyCode::KeyD, ButtonState::Released);
                }
                game.app.update();
                let world = game.app.world_mut();
                for clip in world.query::<&AnimatedSprite>().iter(world) {
                    struck |= clip.sheet == attack && clip.frame >= strike;
                    showed_effect |= effect == Some(clip.sheet.as_str());
                }
                if struck && showed_effect && game.session().health < health {
                    break;
                }
            }
            assert!(struck, "{id} plays its own attack through contact");
            assert!(showed_effect, "{id} shows the art for its attack");
            assert!(game.session().health < health, "{id} deals damage");
        }
    }
}

#[test]
fn chapter_bloom_round_trips_and_rejects_bad_radii_and_times() {
    let mut game = HeadlessGame::new();
    let mut data = game.app.world_mut().resource_mut::<GameData>();
    let original = data.chapter(8);
    let saved: crate::data::ChapterConfig =
        yaml_serde::from_str(&original.to_string()).expect("chapter YAML");
    assert_eq!(original.bloom, saved.bloom);
    let valid = saved.bloom.expect("Chapter 8 Bloom");
    for invalid in [
        crate::data::ChapterBloom {
            trail_radius_h: -0.5,
            ..valid
        },
        crate::data::ChapterBloom {
            kill_radius_h: f32::NAN,
            ..valid
        },
        crate::data::ChapterBloom {
            growth_s: 0.0,
            ..valid
        },
        crate::data::ChapterBloom {
            clear_spread_s: f32::INFINITY,
            ..valid
        },
    ] {
        data.chapters.get_mut(&8).expect("chapter").bloom = Some(invalid);
        let error = data.validate().expect_err("invalid Bloom config");
        assert!(error.to_string().contains("chapter 8 bloom"));
    }
}
