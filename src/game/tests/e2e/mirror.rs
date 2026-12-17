use super::*;
use crate::game::mirror::{MirrorRoom, Reflection};

/// A flat hall played in `chapter_id`, the hero at x 10 facing right, with
/// an enemy on slot 1 at each of `enemies_x` (facing away from the hero),
/// and nothing bought nor rolled.
fn hall(chapter_id: u8, enemies_x: &[f32]) -> HeadlessGame {
    let mut game = HeadlessGame::new();
    let spawns = enemies_x
        .iter()
        .map(|x| {
            let facing = if *x < 10.0 { "left" } else { "right" };
            format!("  - {{ slot: 1, position_h: {{ x_h: {x}, y_h: 1 }}, facing: {facing} }}\n")
        })
        .collect::<String>();
    let room: RoomConfig = yaml_serde::from_str(&format!(
        "
room_id: 1
size: {{ width_h: 30, height_h: 12 }}
player_spawn: {{ x_h: 10, y_h: 1 }}
platforms:
  - {{ material: city_pavement, rect_h: {{ x: 0, y: 0, width: 30, height: 1 }} }}
enemy_spawns:
{spawns}bonus: {{ x_h: 14, y_h: 1 }}
"
    ))
    .expect("inline hall");
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.rooms.insert(1, room.clone());
        data.rooms.insert(2, RoomConfig { room_id: 2, ..room });
        let rolls = &mut data.gameplay.room_flow.enemy_rolls;
        rolls.stronger = 0.0;
        rolls.armor.fill(0.0);
        data.enemies.idle_life.patrol_h = 0.0;
    }
    game.app.insert_resource(StartRoom {
        room_id: RoomConfig::HUB_ID,
        chapter_id,
    });
    game.start_run();
    game.give_up_every_bonus();
    let world = game.app.world_mut();
    let (mut transform, mut body) = world
        .query::<(&mut Transform, &mut PlayerBody)>()
        .single_mut(world)
        .expect("hero");
    transform.translation.x = 10.0 * H_WORLD_UNITS;
    body.facing = 1.0;
    body.velocity = Vec2::ZERO;
    game
}

fn hero_x(game: &mut HeadlessGame) -> f32 {
    let world = game.app.world_mut();
    world
        .query_filtered::<&Transform, With<PlayerBody>>()
        .single(world)
        .expect("hero")
        .translation
        .x
}

/// Where the reflection stands, and whether it faces left; `None` while it
/// is not seen.
fn reflection(game: &mut HeadlessGame) -> Option<(f32, bool)> {
    let world = game.app.world_mut();
    let (transform, sprite, visibility) = world
        .query_filtered::<(&Transform, &Sprite, &Visibility), With<Reflection>>()
        .single(world)
        .expect("one reflection");
    (*visibility != Visibility::Hidden).then_some((transform.translation.x, sprite.flip_x))
}

fn echoes_waiting(game: &mut HeadlessGame) -> usize {
    let world = game.app.world_mut();
    world
        .query::<&MirrorRoom>()
        .single(world)
        .expect("the glass")
        .echoes
        .len()
}

fn mirror(game: &HeadlessGame) -> crate::data::ChapterMirror {
    game.data().chapter(9).mirror.expect("Chapter 9's mirror")
}

#[test]
fn the_reflection_walks_where_the_hero_walked_late_and_faced_away() {
    let mut game = hall(9, &[28.0]);
    let delay_s = mirror(&game).delay_s;
    game.run_seconds(delay_s + 0.5);
    let (standing_x, faced_left) = reflection(&mut game).expect("the reflection has risen");
    assert!((standing_x - hero_x(&mut game)).abs() < 0.05 * H_WORLD_UNITS);
    assert!(
        faced_left,
        "a hero facing right shows a reflection facing left"
    );

    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.run_seconds(0.6);
    let then = hero_x(&mut game);
    game.run_seconds(delay_s);
    game.key(KeyCode::KeyD, ButtonState::Released);
    let (now_x, _) = reflection(&mut game).expect("still seen");
    assert!(
        (now_x - then).abs() < 0.25 * H_WORLD_UNITS,
        "the reflection stands where the hero stood {delay_s} s before: {now_x} vs {then}"
    );
    assert!(hero_x(&mut game) - now_x > 2.0 * H_WORLD_UNITS);
}

#[test]
fn a_blow_thrown_again_lands_behind_the_hero_on_the_enemy_there() {
    let mut game = hall(9, &[9.2, 28.0]);
    let config = mirror(&game);
    let damage = game
        .data()
        .gameplay
        .player
        .melee
        .steps
        .first()
        .expect("a first hit")
        .damage;
    let behind = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<(&EnemyBody, &Transform)>()
            .iter(world)
            .find(|(_, transform)| transform.translation.x < 15.0 * H_WORLD_UNITS)
            .map(|(enemy, _)| enemy.health)
            .expect("the enemy behind the hero")
    };
    let before = behind(&mut game);
    // The body behind holds still: a Glint would go off to the hero's
    // mirror image.
    {
        let world = game.app.world_mut();
        for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
            enemy.movement_speed_h_s = 0.0;
            enemy.attack_cooldown = f32::INFINITY;
        }
    }
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.2);
    assert_eq!(behind(&mut game), before, "the hero's own blow goes ahead");
    assert_eq!(echoes_waiting(&mut game), 1, "the glass is cracked behind");
    // Out of the way of the reflection's blow.
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.run_seconds(config.delay_s);
    game.key(KeyCode::KeyD, ButtonState::Released);
    let health = game.session().health;
    let lost = before - behind(&mut game);
    assert!(
        (lost - damage * config.enemy_damage_share).abs() < 0.01,
        "the reflection deals its share of the blow: {lost}"
    );
    assert_eq!(echoes_waiting(&mut game), 0);
    assert_eq!(game.session().health, health);
}

#[test]
fn a_hero_who_stays_where_they_struck_is_hit_by_their_reflection() {
    let mut game = hall(9, &[28.0]);
    let config = mirror(&game);
    let health = game.session().health;
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.2);
    assert_eq!(echoes_waiting(&mut game), 1);
    assert_eq!(
        game.session().health,
        health,
        "the crack warns before it lands"
    );
    game.run_seconds(config.delay_s);
    assert_eq!(echoes_waiting(&mut game), 0);
    assert_eq!(game.session().health, health - config.hero_damage);
    assert!(!game.session().untouched);
}

#[test]
fn a_won_room_lets_the_reflection_fade_and_its_blows_go() {
    let mut game = hall(9, &[28.0]);
    let config = mirror(&game);
    game.run_seconds(config.delay_s + config.rise_s);
    assert!(reflection(&mut game).is_some());
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.2);
    assert_eq!(echoes_waiting(&mut game), 1);
    let health = game.session().health;
    game.defeat_enemies();
    game.wait_for_the_clear(3.0);
    game.run_seconds(config.fade_s + config.delay_s);
    assert_eq!(echoes_waiting(&mut game), 0);
    assert_eq!(game.session().health, health);
    assert!(reflection(&mut game).is_none(), "the reflection has faded");
}

#[test]
fn the_next_room_raises_its_own_glass() {
    let mut game = hall(9, &[28.0]);
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.2);
    assert_eq!(
        game.session().habits.most,
        Some(crate::game::combat::BlowKind::Combo)
    );
    *game
        .app
        .world_mut()
        .resource_mut::<RunSession>()
        .room_order
        .get_mut(2)
        .expect("next pool room") = PlannedRoom {
        room_id: 2,
        chapter_id: 9,
    };
    game.defeat_enemies();
    game.wait_for_the_clear(3.0);
    game.take_bonus();
    game.choose_bonus(0);
    game.drift_on();
    game.wait_for_screen(GameScreen::Playing, 8.0);
    assert_eq!(game.session().room_id, 2);
    assert_eq!(
        game.session().habits.most,
        None,
        "the hero's habits are the room's"
    );
    let world = game.app.world_mut();
    let rooms = world.query::<&MirrorRoom>().iter(world).count();
    assert_eq!(rooms, 1);
    assert_eq!(echoes_waiting(&mut game), 0);
    let delay_s = mirror(&game).delay_s;
    game.run_seconds(delay_s + 0.2);
    assert!(reflection(&mut game).is_some());
}

#[test]
fn other_chapters_and_the_hub_have_no_glass() {
    let mut game = hall(1, &[28.0]);
    let world = game.app.world_mut();
    assert_eq!(world.query::<&MirrorRoom>().iter(world).count(), 0);
    assert_eq!(world.query::<&Reflection>().iter(world).count(), 0);
}

#[test]
fn the_mirror_settings_are_checked_on_load_and_kept_by_the_editor() {
    let mut game = HeadlessGame::new();
    let written = game.data().chapter(9).to_string();
    let read: crate::data::ChapterConfig = yaml_serde::from_str(&written).expect("it reads back");
    assert_eq!(read.to_string(), written);
    let kept = read.mirror.expect("the mirror is kept");
    assert_eq!(kept, mirror(&game));
    let mut refused = |change: fn(&mut crate::data::ChapterMirror)| {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        let chapter = data.chapters.get_mut(&9).expect("Chapter 9");
        let mut changed = kept;
        change(&mut changed);
        chapter.mirror = Some(changed);
        let refused = data.validate().is_err();
        data.chapters.get_mut(&9).expect("Chapter 9").mirror = Some(kept);
        refused
    };
    assert!(!refused(|_| {}));
    assert!(refused(|glass| glass.delay_s = 0.0));
    assert!(refused(|glass| glass.delay_s = f32::NAN));
    assert!(refused(|glass| glass.enemy_damage_share = 5.0));
    assert!(refused(|glass| glass.hero_damage = -1.0));
    assert!(refused(|glass| glass.opacity = 0.0));
    assert!(refused(|glass| glass.fade_s = 0.0));
}

/// An arena with one enemy on `slot`, rolled stronger or not, and a hero
/// strong enough to stand up to it.
fn arena(slot: u8, stronger: bool) -> HeadlessGame {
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
    .expect("inline Mirror arena");
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.rooms.insert(1, room);
        let rolls = &mut data.gameplay.room_flow.enemy_rolls;
        rolls.stronger = if stronger { 1.0 } else { 0.0 };
        rolls.armor.fill(0.0);
        data.enemies.idle_life.patrol_h = 0.0;
    }
    game.app.insert_resource(StartRoom {
        room_id: RoomConfig::HUB_ID,
        chapter_id: 9,
    });
    game.start_run();
    game.give_up_every_bonus();
    game.app.world_mut().resource_mut::<RunSession>().health = 400.0;
    game
}

#[test]
fn mirror_slots_play_their_own_attacks_and_the_silvered_sheets() {
    // The hero walks right until `walk_ticks`: up to the middle of the room
    // for the Glint, which stands as their mirror image across it. Its
    // strike is its leap's landing: its wind-up is seen to its last frame on
    // the floor.
    for (slot, actor, clip, strike, effect, walk_ticks) in [
        (1, "glint", "pounce", 8, None, 70),
        (2, "lensbearer", "attack", 13, Some("mirror_shard"), 51),
        (3, "quickmere", "attack", 8, None, 51),
        (4, "framewarden", "attack", 14, Some("mirror_ripple"), 51),
    ] {
        for stronger in [false, true] {
            let mut game = arena(slot, stronger);
            let id = if stronger {
                format!("silvered_{actor}")
            } else {
                actor.to_owned()
            };
            let attack = format!("{id}_{clip}");
            let health = game.session().health;
            {
                let world = game.app.world_mut();
                let (enemy, clip) = world
                    .query::<(&EnemyBody, &AnimatedSprite)>()
                    .single(world)
                    .expect("the room resolves its one enemy slot");
                assert_eq!(&*enemy.type_id, id.as_str());
                assert_eq!(clip.sheet, format!("{id}_idle"));
            }
            game.key(KeyCode::KeyD, ButtonState::Pressed);
            let mut struck = false;
            let mut showed_effect = effect.is_none();
            for tick in 0..600 {
                if tick == walk_ticks {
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
fn a_silvered_enemy_strikes_again_behind_itself_in_crimson() {
    let mut game = arena(3, true);
    let delay_s = game
        .data()
        .enemies
        .types
        .get("silvered_quickmere")
        .and_then(|profile| profile.echo)
        .expect("the silvered Quickmere echoes")
        .delay_s;
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    let mut cracked = None;
    for tick in 0..600 {
        if tick == 51 {
            game.key(KeyCode::KeyD, ButtonState::Released);
        }
        game.app.update();
        let world = game.app.world_mut();
        let room = world
            .query::<&MirrorRoom>()
            .single(world)
            .expect("the glass");
        if let Some(echo) = room.echoes.first() {
            cracked = Some((echo.area, echo.from_x, echo.blow.is_none()));
            break;
        }
    }
    let (area, from_x, an_enemys) = cracked.expect("its blow cracks the glass");
    assert!(an_enemys, "the crack is the enemy's, not the hero's");
    let hero = hero_x(&mut game);
    assert!(
        (area.center().x - from_x).signum() != (hero - from_x).signum(),
        "its reflection strikes away from the hero it struck at"
    );
    let crimson = Color::from(mirror(&game).warning);
    game.run_seconds(delay_s + 0.1);
    assert_eq!(echoes_waiting(&mut game), 0);
    let world = game.app.world_mut();
    assert!(
        world
            .query_filtered::<&shaders::FlatSilhouette, Without<Reflection>>()
            .iter(world)
            .any(|flat| flat.fill == crimson),
        "its reflection is seen in crimson as it strikes"
    );
}

#[test]
fn a_silvered_lensbearer_swaps_places_with_its_reflection_across_the_room() {
    let mut game = arena(2, true);
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    let mut rift = false;
    let mut swapped = None;
    let mut last_x = None;
    for tick in 0..900 {
        if tick == 40 {
            game.key(KeyCode::KeyD, ButtonState::Released);
        }
        game.app.update();
        let world = game.app.world_mut();
        rift |= world
            .query::<&AnimatedSprite>()
            .iter(world)
            .any(|clip| clip.sheet == "mirror_rift");
        let x = world
            .query::<(&EnemyBody, &Transform)>()
            .single(world)
            .expect("the lensbearer")
            .1
            .translation
            .x
            / H_WORLD_UNITS;
        if let Some(last) = last_x.filter(|last: &f32| (x - last).abs() > 1.0) {
            swapped = Some((last, x));
            break;
        }
        last_x = Some(x);
    }
    let (from, to) = swapped.expect("it swaps places");
    assert!(rift, "a crimson rift marks where it comes back");
    assert!(
        (to - (20.0 - from)).abs() < 0.3,
        "it comes back mirrored across the room's middle: from {from} to {to}"
    );
}

/// A flat hall in Chapter 9, the Sovereign across it at x 16 throwing only
/// the attacks `order` names, the hero at x 6 with health to spare.
fn throne(order: &[&str]) -> HeadlessGame {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        let room: RoomConfig = yaml_serde::from_str(
            "
room_id: 1
size: { width_h: 24, height_h: 14 }
player_spawn: { x_h: 6, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: sovereign, position_h: { x: 16, y: 1 }, facing: left }
bonus: { x_h: 20, y_h: 1 }
",
        )
        .expect("the throne room should parse");
        data.rooms.insert(1, room);
        let sovereign = data
            .enemies
            .types
            .get_mut("sovereign")
            .expect("the Sovereign");
        sovereign.sequences = [crate::data::BossPhase::One, crate::data::BossPhase::Two]
            .map(|phase| (phase, order.iter().map(|id| (*id).to_owned()).collect()))
            .into();
    }
    game.app.insert_resource(StartRoom {
        room_id: RoomConfig::HUB_ID,
        chapter_id: 9,
    });
    game.start_run();
    game.give_up_every_bonus();
    game.app.world_mut().resource_mut::<RunSession>().health = 2000.0;
    game
}

fn sovereign(game: &mut HeadlessGame) -> (f32, f32, f32) {
    let world = game.app.world_mut();
    let (enemy, transform) = world
        .query::<(&EnemyBody, &Transform)>()
        .iter(world)
        .find(|(enemy, _)| &*enemy.type_id == "sovereign")
        .expect("the Sovereign stands in the room");
    (
        transform.translation.x / H_WORLD_UNITS,
        enemy.health,
        enemy.max_health,
    )
}

fn sheets_seen(game: &mut HeadlessGame, seconds: f32, wanted: &[&str]) -> Vec<String> {
    let mut seen = Vec::new();
    let mut elapsed = 0.0;
    while elapsed < seconds {
        elapsed += FRAME_S;
        game.app.update();
        let world = game.app.world_mut();
        for clip in world.query::<&AnimatedSprite>().iter(world) {
            if wanted.contains(&clip.sheet.as_str()) && !seen.contains(&clip.sheet) {
                seen.push(clip.sheet.clone());
            }
        }
        if seen.len() == wanted.len() {
            break;
        }
    }
    seen
}

#[test]
fn the_sovereign_steps_out_of_its_reflection_mirrored_across_the_room() {
    let mut game = throne(&["swap"]);
    let (from, ..) = sovereign(&mut game);
    let mut rift_first = false;
    let mut landed = None;
    let mut elapsed = 0.0;
    while elapsed < 6.0 {
        elapsed += FRAME_S;
        game.app.update();
        let (x, ..) = sovereign(&mut game);
        let world = game.app.world_mut();
        let rift = world
            .query::<&AnimatedSprite>()
            .iter(world)
            .any(|clip| clip.sheet == "mirror_rift");
        if (x - from).abs() > 1.0 {
            landed = Some(x);
            break;
        }
        rift_first |= rift;
    }
    let landed = landed.expect("it swaps sides");
    assert!(
        rift_first,
        "a rift marks where it will stand before it moves"
    );
    assert!(
        (landed - (24.0 - from)).abs() < 0.3,
        "it stands mirrored across the room's middle: {landed} from {from}"
    );
}

#[test]
fn the_sovereign_throws_shards_and_slams_a_ripple_along_the_floor() {
    let mut game = throne(&["volley"]);
    let seen = sheets_seen(&mut game, 6.0, &["sovereign_volley", "mirror_shard"]);
    assert_eq!(seen.len(), 2, "it throws shards out of its glass: {seen:?}");

    let mut game = throne(&["slam"]);
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.run_seconds(0.9);
    game.key(KeyCode::KeyD, ButtonState::Released);
    let seen = sheets_seen(&mut game, 8.0, &["sovereign_slam", "mirror_ripple"]);
    assert_eq!(seen.len(), 2, "it slams and the water runs off: {seen:?}");
    let world = game.app.world_mut();
    let room = world
        .query::<&MirrorRoom>()
        .single(world)
        .expect("the glass");
    assert!(room.echoes.iter().all(|echo| echo.blow.is_none()));
}

#[test]
fn past_half_only_the_heros_reflection_can_hurt_the_sovereign() {
    let mut game = throne(&["volley"]);
    // Down to just under half: it turns, and nothing hurts it meanwhile.
    {
        let world = game.app.world_mut();
        for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
            enemy.health = enemy.max_health * 0.49;
        }
    }
    game.run_seconds(3.5);
    let (boss_x, before, max) = sovereign(&mut game);
    assert!(before < max * 0.5);
    // The hero faces it from up close and strikes: the glass turns it aside.
    {
        let world = game.app.world_mut();
        let (mut transform, mut body) = world
            .query::<(&mut Transform, &mut PlayerBody)>()
            .single_mut(world)
            .expect("hero");
        transform.translation.x = (boss_x - 1.0) * H_WORLD_UNITS;
        body.facing = 1.0;
        body.velocity = Vec2::ZERO;
    }
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.3);
    let glanced = sovereign(&mut game).1;
    assert_eq!(glanced, before, "its glass turns the hero's own blow aside");
    // Back to it, the hero swings at nothing: the reflection's blow lands.
    game.run_seconds(1.0);
    {
        let world = game.app.world_mut();
        let (mut transform, mut body) = world
            .query::<(&mut Transform, &mut PlayerBody)>()
            .single_mut(world)
            .expect("hero");
        transform.translation.x = (boss_x + 1.0) * H_WORLD_UNITS;
        body.facing = 1.0;
        body.velocity = Vec2::ZERO;
    }
    let before = sovereign(&mut game).1;
    game.tap(KeyCode::KeyJ);
    let delay_s = mirror(&game).delay_s;
    game.run_seconds(delay_s + 0.2);
    let after = sovereign(&mut game).1;
    let step = game
        .data()
        .gameplay
        .player
        .melee
        .steps
        .first()
        .expect("a first hit")
        .damage;
    let share = mirror(&game).enemy_damage_share;
    assert!(
        (before - after - step * share * 2.0).abs() < 0.01,
        "the reflection's blow reaches it twice as hard: {}",
        before - after
    );
}

#[test]
fn a_run_opened_on_the_sovereign_goes_on_after_it() {
    let mut game = HeadlessGame::new();
    game.app.insert_resource(StartRoom {
        room_id: 909,
        chapter_id: 9,
    });
    game.begin_run();
    if game.session().room_id == RoomConfig::HUB_ID {
        game.choose_opening_bonus();
        game.drift_on();
        game.wait_for_screen(GameScreen::Playing, 10.0);
    }
    assert_eq!(game.session().room_id, 909);
    assert_eq!(game.session().chapter_id, 9);
    assert_eq!(sovereign(&mut game).1, sovereign(&mut game).2);
    game.defeat_enemies();
    game.wait_for_the_clear(4.0);
    game.take_bonus();
    game.choose_bonus(0);
    let next = game.session().next_room().expect("the run goes on");
    assert_eq!(next.chapter_id, 10);
    game.drift_on();
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().chapter_id, 10);
    let world = game.app.world_mut();
    assert_eq!(world.query::<&MirrorRoom>().iter(world).count(), 0);
}

#[test]
fn a_run_crosses_from_the_bloom_into_the_mirror() {
    let mut game = hall(8, &[28.0]);
    *game
        .app
        .world_mut()
        .resource_mut::<RunSession>()
        .room_order
        .get_mut(2)
        .expect("next pool room") = PlannedRoom {
        room_id: 2,
        chapter_id: 9,
    };
    {
        let world = game.app.world_mut();
        assert_eq!(world.query::<&MirrorRoom>().iter(world).count(), 0);
    }
    game.defeat_enemies();
    game.wait_for_the_clear(4.0);
    game.take_bonus();
    game.choose_bonus(0);
    game.drift_on();
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().chapter_id, 9);
    let delay_s = mirror(&game).delay_s;
    game.run_seconds(delay_s + 0.3);
    assert!(
        reflection(&mut game).is_some(),
        "the glass is up in the Mirror"
    );
}
