//! Chapter 7's bodies hunt by sound: they hear the hero's dashes, blows and
//! landings, never their steps.

use super::*;
use crate::game::combat::{Burning, HitEffect};

/// A flat hall of the blackout with `spawns` in it, waiting, the hero at
/// `hero_x`.
fn dark_hall(spawns: &str, hero_x: f32, tune: impl FnOnce(&mut GameData)) -> HeadlessGame {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        let room = yaml_serde::from_str(&format!(
            "
room_id: 1
size: {{ width_h: 30, height_h: 11.25 }}
player_spawn: {{ x_h: {hero_x}, y_h: 1 }}
platforms:
  - {{ material: sci_fi_dark_rivets, rect_h: {{ x: 0, y: 0, width: 30, height: 1 }} }}
enemy_spawns:
{spawns}
bonus: {{ x_h: 27, y_h: 1 }}
"
        ))
        .expect("inline dark hall");
        data.rooms.insert(1, room);
        tune(&mut data);
    }
    game.app.insert_resource(StartRoom {
        room_id: 0,
        chapter_id: 7,
    });
    game.start_run();
    game.give_up_every_bonus();
    game
}

/// The body of `type_id`: whether it hunts, where it stands, in H, and
/// whether it is winding an attack up.
fn body(game: &mut HeadlessGame, type_id: &str) -> (bool, Vec2, bool) {
    let world = game.app.world_mut();
    world
        .query::<(&EnemyBody, &Transform)>()
        .iter(world)
        .find(|(enemy, _)| enemy.type_id == type_id)
        .map(|(enemy, transform)| {
            (
                enemy.engaged,
                transform.translation.truncate() / H_WORLD_UNITS,
                enemy.windup_remaining > 0.0,
            )
        })
        .expect("the body stands in the hall")
}

fn hero_x_h(game: &mut HeadlessGame) -> f32 {
    let world = game.app.world_mut();
    world
        .query_filtered::<&Transform, With<PlayerBody>>()
        .single(world)
        .expect("the hero")
        .translation
        .x
        / H_WORLD_UNITS
}

/// Whether an effect of `sheet` is playing.
fn playing(game: &mut HeadlessGame, sheet: &str) -> bool {
    let world = game.app.world_mut();
    world
        .query_filtered::<&AnimatedSprite, With<HitEffect>>()
        .iter(world)
        .any(|animation| animation.sheet == sheet)
}

fn unhurt(data: &mut GameData) {
    data.gameplay.player.hurt.invulnerability_s = 1000.0;
}

#[test]
fn a_splitjaw_hears_a_dash_not_steps_bites_where_it_heard_once_and_goes_back_to_waiting() {
    let mut game = dark_hall(
        "  - { type_id: splitjaw, position_h: { x: 14, y: 1 }, facing: left }",
        5.0,
        |_| {},
    );
    // Walking up to it is not heard.
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.run_seconds(0.5);
    game.key(KeyCode::KeyD, ButtonState::Released);
    game.run_seconds(1.0);
    assert!(hero_x_h(&mut game) > 7.0, "the hero walked up");
    assert!(!body(&mut game, "splitjaw").0, "steps are not heard");

    // A dash away is: it starts, and rings go out where the hero was heard.
    let heard_at = hero_x_h(&mut game);
    game.key(KeyCode::KeyA, ButtonState::Pressed);
    game.app.update();
    game.tap(KeyCode::KeyL);
    let mut alerted = false;
    let mut rang = false;
    for _ in 0..20 {
        game.app.update();
        alerted |= playing(&mut game, "vfx_alert");
        rang |= playing(&mut game, "chapter_seven_heard");
    }
    game.key(KeyCode::KeyA, ButtonState::Released);
    assert!(body(&mut game, "splitjaw").0, "the dash is heard");
    assert!(alerted && rang, "the hearing is shown");
    let hero_at = hero_x_h(&mut game);
    assert!(hero_at < heard_at - 1.5, "the hero dashed away");

    // It bites where it heard the dash, once, and the hero quietly away is
    // not hurt; with nothing heard it loses them and waits again.
    let health = game.session().health;
    let mut bites = 0;
    let mut was_winding = false;
    let mut lost = false;
    let mut bitten_at = None;
    for _ in 0..(60 * 6) {
        game.app.update();
        let (engaged, at, winding) = body(&mut game, "splitjaw");
        if winding && !was_winding {
            bites += 1;
            bitten_at = Some(at.x);
        }
        was_winding = winding;
        lost |= playing(&mut game, "chapter_seven_lost");
        if !engaged {
            break;
        }
    }
    assert_eq!(bites, 1, "it bites where it heard the hero once");
    let bitten_at = bitten_at.expect("it bit");
    assert!(
        (bitten_at - heard_at).abs() < 2.0 && bitten_at > hero_at + 1.0,
        "it bit at the dash, {bitten_at} for {heard_at}, not at the hero at {hero_at}"
    );
    assert_eq!(game.session().health, health, "the bite found no one");
    assert!(lost, "it shows it has lost the hero");
    assert!(!body(&mut game, "splitjaw").0, "and waits again");
}

#[test]
fn a_coilback_lies_unseen_until_it_hears_the_hero_close_and_springs_at_them() {
    let mut game = dark_hall(
        "  - { type_id: coilback, position_h: { x: 8.5, y: 1 }, facing: left }",
        5.0,
        |_| {},
    );
    game.run_seconds(0.5);
    let faint = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<(&EnemyBody, &Sprite)>()
            .iter(world)
            .any(|(enemy, sprite)| enemy.lurking && sprite.color.alpha() < 0.2)
    };
    assert!(faint(&mut game), "it lies hidden");
    let health = game.session().health;
    game.tap(KeyCode::KeyJ);
    let mut sprang = false;
    for _ in 0..150 {
        game.app.update();
        let world = game.app.world_mut();
        sprang |= world
            .query::<&EnemyBody>()
            .iter(world)
            .any(|enemy| enemy.jump.is_some() && !enemy.lurking);
    }
    assert!(sprang, "the blow is heard and it springs out");
    assert!(game.session().health < health, "it lands on the hero");
    let (_, at, _) = body(&mut game, "coilback");
    assert!((at.x - 5.0).abs() < 1.5, "where it heard them: {}", at.x);
}

#[test]
fn a_puffskull_flare_lights_the_room_and_gives_the_hero_away_to_every_body() {
    let mut game = dark_hall(
        "  - { type_id: puffskull, position_h: { x: 9, y: 1 }, facing: left }
  - { type_id: splitjaw, position_h: { x: 26, y: 1 }, facing: left }",
        5.0,
        unhurt,
    );
    game.tap(KeyCode::KeyJ);
    let mut burned = false;
    let woken = (0..(60 * 6)).any(|_| {
        game.app.update();
        let world = game.app.world_mut();
        burned |= world.query::<&Burning>().iter(world).count() > 0;
        body(&mut game, "splitjaw").0
    });
    assert!(body(&mut game, "puffskull").0, "the skull heard the blow");
    assert!(burned, "its flare bursts and burns");
    assert!(woken, "and the far body hears of the hero");
    let before = body(&mut game, "splitjaw").1.x;
    game.run_seconds(1.0);
    assert!(
        body(&mut game, "splitjaw").1.x < before - 1.0,
        "it comes for them"
    );
}

#[test]
fn a_bellows_snail_gust_throws_the_hero_back_and_its_roar_draws_the_others() {
    let mut game = dark_hall(
        "  - { type_id: bellows_snail, position_h: { x: 10, y: 1 }, facing: left }
  - { type_id: splitjaw, position_h: { x: 22, y: 1 }, facing: left }",
        7.0,
        |data| {
            data.gameplay.player.hurt.invulnerability_s = 0.05;
        },
    );
    game.tap(KeyCode::KeyJ);
    let start = hero_x_h(&mut game);
    let mut least = start;
    let mut gusted = false;
    let drawn = (0..(60 * 5)).any(|_| {
        game.app.update();
        least = least.min(hero_x_h(&mut game));
        gusted |= playing(&mut game, "chapter_seven_gust");
        body(&mut game, "splitjaw").0
    });
    game.run_seconds(0.5);
    least = least.min(hero_x_h(&mut game));
    assert!(gusted, "the gust is seen");
    assert!(
        least < start - 2.5,
        "it throws the hero back: {least} from {start}"
    );
    assert!(drawn, "the far body hears the roar");
    let before = body(&mut game, "splitjaw").1.x;
    game.run_seconds(1.0);
    assert!(
        body(&mut game, "splitjaw").1.x < before - 1.0,
        "and comes to it"
    );
}
