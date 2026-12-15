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
