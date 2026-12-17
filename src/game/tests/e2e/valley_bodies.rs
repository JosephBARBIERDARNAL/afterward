//! Chapter 8's bodies, where time is the rule: left alive they turn into
//! their elder forms; hares run in herds that scatter when one falls; the
//! censer's seed bursts into smoke the others hide in; the shrineback
//! charges along the outlines; the gravebough's roots stay where they rose.

use super::*;
use crate::game::combat::{AgingSign, EnemyMind, Hazard, HitEffect, Smoke};

/// A flat stretch of the valley with `spawns` in it, the hero at `hero_x`;
/// nothing ages unless `tune` says so.
fn valley(spawns: &str, hero_x: f32, tune: impl FnOnce(&mut GameData)) -> HeadlessGame {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        let room = yaml_serde::from_str(&format!(
            "
room_id: 1
size: {{ width_h: 30, height_h: 11.25 }}
player_spawn: {{ x_h: {hero_x}, y_h: 1 }}
platforms:
  - {{ material: city_pavement, rect_h: {{ x: 0, y: 0, width: 30, height: 1 }} }}
enemy_spawns:
{spawns}
bonus: {{ x_h: 27, y_h: 1 }}
"
        ))
        .expect("inline valley");
        data.rooms.insert(1, room);
        data.enemies.aging.after_s = 1000.0;
        data.enemies.idle_life.patrol_h = 0.0;
        tune(&mut data);
    }
    game.app.insert_resource(StartRoom {
        room_id: 0,
        chapter_id: 8,
    });
    game.start_run();
    game.give_up_every_bonus();
    game
}

fn unhurt(data: &mut GameData) {
    data.gameplay.player.hurt.invulnerability_s = 1000.0;
}

/// Every living body: its type, where it stands in H, and its health.
fn bodies(game: &mut HeadlessGame) -> Vec<(String, Vec2, f32)> {
    let world = game.app.world_mut();
    world
        .query::<(&EnemyBody, &Transform)>()
        .iter(world)
        .filter(|(enemy, _)| enemy.health > 0.0)
        .map(|(enemy, transform)| {
            (
                enemy.type_id.to_string(),
                transform.translation.truncate() / H_WORLD_UNITS,
                enemy.health,
            )
        })
        .collect()
}

fn playing(game: &mut HeadlessGame, sheet: &str) -> bool {
    let world = game.app.world_mut();
    world
        .query_filtered::<&AnimatedSprite, With<HitEffect>>()
        .iter(world)
        .any(|animation| animation.sheet == sheet)
}

#[test]
fn a_body_left_alive_is_warned_of_then_turns_into_its_elder_keeping_its_share_of_health() {
    let mut game = valley(
        "  - { type_id: gravebough, position_h: { x: 24, y: 1 }, facing: right }",
        3.0,
        |data| {
            data.enemies.aging.after_s = 2.0;
            data.enemies.aging.warn_s = 1.0;
        },
    );
    {
        let world = game.app.world_mut();
        for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
            enemy.health /= 2.0;
        }
    }
    game.run_seconds(0.6);
    let signs = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world.query::<&AgingSign>().iter(world).count()
    };
    assert_eq!(signs(&mut game), 0, "no warning before its time");
    game.run_seconds(0.8);
    assert_eq!(signs(&mut game), 1, "the sign is up over its last moments");
    let mut ripened = false;
    for _ in 0..120 {
        game.app.update();
        ripened |= playing(&mut game, "bloom_ripen");
    }
    assert!(ripened, "it turns in a burst of petals");
    let world = game.app.world_mut();
    let elder = world
        .query::<&EnemyBody>()
        .iter(world)
        .find(|enemy| enemy.health > 0.0)
        .expect("one body stands");
    assert_eq!(&*elder.type_id, "elder_gravebough");
    assert!(elder.stronger, "an elder is its slot's stronger type");
    assert!(
        (elder.health / elder.max_health - 0.5).abs() < 0.01,
        "it keeps its share of health: {} of {}",
        elder.health,
        elder.max_health
    );
    assert!(!elder.engaged, "and stays unaware of the hero");
    assert_eq!(signs(&mut game), 0, "the sign goes with the young body");
}

#[test]
fn a_hare_comes_in_with_its_herd_which_scatters_when_one_falls_then_regroups() {
    let mut game = valley(
        "  - { type_id: ash_hare, position_h: { x: 10, y: 1 }, facing: left }",
        8.0,
        |data| {
            unhurt(data);
            if let Some(hare) = data.enemies.types.get_mut("ash_hare") {
                hare.dodge = None;
            }
        },
    );
    let hares = bodies(&mut game);
    assert_eq!(hares.len(), 3, "a hare comes in as its herd");
    // The nearest falls to a single blow.
    {
        let world = game.app.world_mut();
        let mut enemies = world.query::<(&mut EnemyBody, &Transform)>();
        let mut nearest = enemies
            .iter_mut(world)
            .min_by(|(_, a), (_, b)| a.translation.x.total_cmp(&b.translation.x))
            .expect("a hare");
        nearest.0.health = 1.0;
    }
    let mut fell = false;
    for _ in 0..12 {
        game.tap(KeyCode::KeyJ);
        game.run_seconds(0.2);
        if bodies(&mut game).len() == 2 {
            fell = true;
            break;
        }
    }
    assert!(fell, "the hero fells one");
    let hero_x = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .single(world)
            .expect("the hero")
            .translation
            .x
            / H_WORLD_UNITS
    };
    let scattering = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<&EnemyMind>()
            .iter(world)
            .filter(|mind| mind.herd_post.is_some())
            .count()
    };
    game.app.update();
    assert_eq!(scattering(&mut game), 2, "the rest of the herd runs");
    let from = hero_x(&mut game);
    let before = bodies(&mut game)
        .iter()
        .map(|(_, at, _)| (at.x - from).abs())
        .fold(f32::INFINITY, f32::min);
    game.run_seconds(1.2);
    let after = bodies(&mut game)
        .iter()
        .map(|(_, at, _)| (at.x - hero_x(&mut game)).abs())
        .fold(f32::INFINITY, f32::min);
    assert!(
        after > before + 2.0,
        "they run from the hero: {before} to {after}"
    );
    let mut back = false;
    for _ in 0..(60 * 5) {
        game.app.update();
        if scattering(&mut game) == 0 {
            back = true;
            break;
        }
    }
    assert!(back, "they gather and fight on");
    let herd = bodies(&mut game)
        .into_iter()
        .map(|(_, at, _)| at.x)
        .collect::<Vec<_>>();
    assert_eq!(herd.len(), 2, "two hares are left");
    let apart = herd.iter().copied().fold(f32::MIN, f32::max)
        - herd.iter().copied().fold(f32::MAX, f32::min);
    assert!(apart < 3.0, "together again: {apart} apart");
}

#[test]
fn a_censer_seed_bursts_into_smoke_that_hides_the_others_but_while_they_attack() {
    let mut game = valley(
        "  - { type_id: ash_censer, position_h: { x: 11, y: 1 }, facing: left }
  - { type_id: gravebough, position_h: { x: 5.4, y: 1 }, facing: left }",
        4.0,
        unhurt,
    );
    let (mut clouds, mut hidden, mut seen_attacking) = (false, false, false);
    for _ in 0..(60 * 8) {
        game.app.update();
        let world = game.app.world_mut();
        clouds |= world.query::<&Smoke>().iter(world).count() > 0;
        for (enemy, sprite) in world.query::<(&EnemyBody, &Sprite)>().iter(world) {
            if enemy.type_id != "gravebough" {
                continue;
            }
            hidden |= enemy.veiled.is_some() && sprite.color.alpha() < 0.2;
            seen_attacking |= clouds && enemy.windup_remaining > 0.0 && sprite.color.alpha() > 0.9;
        }
        if hidden && seen_attacking {
            break;
        }
    }
    assert!(clouds, "the seed bursts into smoke");
    assert!(hidden, "the body in it is all but unseen");
    assert!(seen_attacking, "and seen as it winds up");
}

#[test]
fn a_shrineback_tucks_in_and_charges_along_the_floor_into_the_hero() {
    let mut game = valley(
        "  - { type_id: shrineback, position_h: { x: 9, y: 1 }, facing: left }",
        4.0,
        |_| {},
    );
    let health = game.session().health;
    let (mut tucked, mut charged) = (false, false);
    let shell_x = |game: &mut HeadlessGame| {
        bodies(game)
            .first()
            .map(|(_, at, _)| at.x)
            .expect("the shrineback")
    };
    let start = shell_x(&mut game);
    let mut least = start;
    for _ in 0..(60 * 4) {
        game.app.update();
        let world = game.app.world_mut();
        for clip in world.query::<&AnimatedSprite>().iter(world) {
            tucked |= clip.sheet == "shrineback_tuck";
            charged |= tucked && clip.sheet == "shrineback_roll";
        }
        least = least.min(shell_x(&mut game));
    }
    assert!(tucked && charged, "it tucks in, then charges");
    assert!(game.session().health < health, "into the hero");
    assert!(least < 4.0, "and on past where they stood: {least}");
}

#[test]
fn a_gravebough_leaves_roots_standing_along_the_floor_that_cut_whoever_stays() {
    let mut game = valley(
        "  - { type_id: gravebough, position_h: { x: 6, y: 1 }, facing: right }",
        8.2,
        |data| {
            if let Some(attack) = data
                .enemies
                .types
                .get_mut("gravebough")
                .and_then(|tree| tree.attack.as_mut())
            {
                attack.cooldown_s = 100.0;
            }
        },
    );
    game.app.world_mut().resource_mut::<RunSession>().health = 1000.0;
    let patches = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world.query::<&Hazard>().iter(world).count()
    };
    let health = game.session().health;
    let rose = (0..(60 * 3)).any(|_| {
        game.app.update();
        patches(&mut game) > 0
    });
    let world = game.app.world_mut();
    let state = world
        .query::<&EnemyBody>()
        .iter(world)
        .map(|enemy| (enemy.engaged, enemy.windup_remaining, enemy.attack_cooldown))
        .collect::<Vec<_>>();
    assert!(
        rose,
        "roots rise along the floor: {state:?}, hurt {}",
        game.session().health < health
    );
    game.run_seconds(1.0);
    let standing = patches(&mut game);
    assert!(standing >= 4, "a run of them, standing: {standing}");
    let health = game.session().health;
    game.run_seconds(1.0);
    assert!(
        game.session().health < health,
        "standing in them still cuts"
    );
    game.run_seconds(4.0);
    assert_eq!(patches(&mut game), 0, "until they wither");
}
