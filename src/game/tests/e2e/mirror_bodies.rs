//! Chapter 9's bodies, which read the hero: the Glint stands as their mirror
//! image across the room and leaps on them as they come near its middle;
//! the Quickmere goes where they went a second after them; the Framewarden
//! turns aside the blow they have thrown most in the room.

use super::*;
use crate::game::combat::{BlowKind, HabitSign, PathDrop};

/// A flat hall of the Mirror 30 H across with `spawns` in it, the hero at
/// `hero_x` facing right, health to spare and nothing rolled.
fn gallery(spawns: &str, hero_x: f32) -> HeadlessGame {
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
        .expect("inline gallery");
        data.rooms.insert(1, room);
        data.enemies.idle_life.patrol_h = 0.0;
        let rolls = &mut data.gameplay.room_flow.enemy_rolls;
        rolls.stronger = 0.0;
        rolls.armor.fill(0.0);
    }
    game.app.insert_resource(StartRoom {
        room_id: 0,
        chapter_id: 9,
    });
    game.start_run();
    game.give_up_every_bonus();
    game.app.world_mut().resource_mut::<RunSession>().health = 1000.0;
    game
}

/// Where the hero's feet stand, in H.
fn hero_feet(game: &mut HeadlessGame) -> Vec2 {
    let world = game.app.world_mut();
    world
        .query_filtered::<&Transform, With<PlayerBody>>()
        .single(world)
        .expect("hero")
        .translation
        .truncate()
        / H_WORLD_UNITS
        - Vec2::Y * 0.5
}

/// The one body's feet, in H, its health and its clip.
fn body(game: &mut HeadlessGame) -> (Vec2, f32, String) {
    let world = game.app.world_mut();
    let (enemy, transform, clip) = world
        .query::<(&EnemyBody, &Transform, &AnimatedSprite)>()
        .single(world)
        .expect("one body");
    let feet = Vec2::new(
        transform.translation.x,
        enemy.home_y - enemy.feet_offset - enemy.hover,
    ) / H_WORLD_UNITS;
    (feet, enemy.health, clip.sheet.clone())
}

#[test]
fn the_glint_stands_as_the_heros_mirror_image_and_leaps_as_they_near_the_middle() {
    let mut game = gallery(
        "  - { type_id: glint, position_h: { x: 9, y: 1 }, facing: left }",
        5.0,
    );
    game.run_seconds(0.3);
    assert!(
        {
            let world = game.app.world_mut();
            world
                .query::<&EnemyBody>()
                .single(world)
                .expect("glint")
                .engaged
        },
        "it has seen the hero"
    );
    for walk_s in [0.0, 0.6] {
        game.key(KeyCode::KeyD, ButtonState::Pressed);
        game.run_seconds(walk_s);
        game.key(KeyCode::KeyD, ButtonState::Released);
        game.run_seconds(5.0);
        let hero = hero_feet(&mut game).x;
        let (glint, ..) = body(&mut game);
        assert!(
            (glint.x - (30.0 - hero)).abs() < 0.5,
            "it stands across the middle from the hero at {hero}: {}",
            glint.x
        );
    }
    let health = game.session().health;
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    let mut leapt = false;
    for _ in 0..240 {
        game.app.update();
        let (glint, _, clip) = body(&mut game);
        leapt |= clip == "glint_pounce" && (glint.x - hero_feet(&mut game).x).abs() <= 4.5;
        if hero_feet(&mut game).x > 14.0 {
            game.key(KeyCode::KeyD, ButtonState::Released);
        }
    }
    assert!(leapt, "it gathers to leap once the hero comes near it");
    assert!(game.session().health < health, "and comes down on them");
}

#[test]
fn the_quickmere_goes_where_the_hero_went_a_second_later_over_drops_it_wipes_up() {
    let mut game = gallery(
        "  - { type_id: quickmere, position_h: { x: 8, y: 1 }, facing: left }",
        4.0,
    );
    let delay_s = game
        .data()
        .enemies
        .types
        .get("quickmere")
        .and_then(|profile| profile.retrace.as_ref())
        .expect("the Quickmere retraces")
        .delay_s;
    game.run_seconds(0.2);
    // The hero runs right through it, jumps on the way, and runs on.
    let mut path = Vec::new();
    let mut compared = 0;
    let mut highest = 0.0_f32;
    let mut drops_seen = 0;
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    for tick in 0..170 {
        if tick == 40 {
            game.key(KeyCode::Space, ButtonState::Pressed);
        }
        if tick == 52 {
            game.key(KeyCode::Space, ButtonState::Released);
        }
        game.app.update();
        let now = game.app.world().resource::<Time>().elapsed_secs();
        path.push((now, hero_feet(&mut game)));
        let (feet, ..) = body(&mut game);
        highest = highest.max(feet.y);
        drops_seen = drops_seen.max({
            let world = game.app.world_mut();
            world.query::<&PathDrop>().iter(world).count()
        });
        // Once it has joined the path, it stands where the hero stood a
        // second before.
        if tick >= 110
            && let Some((_, then)) = path
                .iter()
                .rev()
                .find(|(at, _)| *at <= now - delay_s + 0.001)
        {
            assert!(
                feet.distance(*then) < 0.3,
                "it is where the hero was {delay_s} s before: {feet} against {then}"
            );
            compared += 1;
        }
    }
    game.key(KeyCode::KeyD, ButtonState::Released);
    assert!(compared > 30, "it was followed along the path");
    assert!(highest > 2.0, "it leapt where the hero leapt: {highest}");
    assert!(drops_seen >= 4, "drops mark the path it has still to take");
    // The hero stops: it catches up, stops short of them and bites.
    let health = game.session().health;
    game.run_seconds(3.0);
    let world = game.app.world_mut();
    let drops = world.query::<&PathDrop>().iter(world).count();
    assert!(drops <= 2, "it wiped up the drops it passed: {drops} left");
    assert!(
        game.session().health < health,
        "it bites a hero standing still"
    );
}

#[test]
fn the_framewarden_turns_aside_the_blow_thrown_most_and_shows_which() {
    let mut game = gallery(
        "  - { type_id: framewarden, position_h: { x: 11.2, y: 1 }, facing: left }",
        10.0,
    );
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .gameplay
        .player
        .hurt
        .invulnerability_s = 1000.0;
    let sign = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<(&HabitSign, &Sprite, &Transform)>()
            .iter(world)
            .next()
            .map(|(_, sprite, transform)| {
                (
                    sprite.texture_atlas.as_ref().map_or(0, |atlas| atlas.index),
                    transform.scale.x,
                )
            })
    };
    // Each blow is thrown from the same spot, the hero facing it, with the
    // Framewarden standing in reach and between two slams.
    let blow = |game: &mut HeadlessGame, upward: bool| {
        {
            let world = game.app.world_mut();
            let (mut hero, mut player) = world
                .query::<(&mut Transform, &mut PlayerBody)>()
                .single_mut(world)
                .expect("hero");
            hero.translation.x = 10.0 * H_WORLD_UNITS;
            player.facing = 1.0;
            let (mut warden, mut transform) = world
                .query::<(&mut EnemyBody, &mut Transform)>()
                .single_mut(world)
                .expect("framewarden");
            transform.translation.x = 10.9 * H_WORLD_UNITS;
            warden.knockback_velocity = 0.0;
            warden.attack_cooldown = 10.0;
        }
        let before = body(game).1;
        if upward {
            game.key(KeyCode::KeyW, ButtonState::Pressed);
        }
        game.tap(KeyCode::KeyJ);
        game.key(KeyCode::KeyW, ButtonState::Released);
        game.run_seconds(0.2);
        let flared = sign(game).is_some_and(|(_, scale)| scale > 1.05);
        game.run_seconds(0.5);
        (before - body(game).1, flared)
    };
    assert_eq!(sign(&mut game), None, "nothing is read before a blow");
    let (dealt, _) = blow(&mut game, false);
    assert!(dealt > 0.0, "the first hit of the combo lands");
    assert_eq!(game.session().habits.most, Some(BlowKind::Combo));
    assert_eq!(
        sign(&mut game).map(|(index, _)| index),
        Some(0),
        "the sign shows the combo"
    );
    let (dealt, flared) = blow(&mut game, false);
    assert_eq!(dealt, 0.0, "the combo, thrown most, glances off it");
    assert!(flared, "the sign flares as it does");
    let (dealt, _) = blow(&mut game, true);
    assert!(dealt > 0.0, "an uppercut lands");
    let (dealt, _) = blow(&mut game, true);
    assert!(
        dealt > 0.0,
        "and another, the combo still thrown most before it"
    );
    assert_eq!(game.session().habits.most, Some(BlowKind::Uppercut));
    assert_eq!(
        sign(&mut game).map(|(index, _)| index),
        Some(1),
        "the sign shows the uppercut"
    );
    let (dealt, _) = blow(&mut game, true);
    assert_eq!(
        dealt, 0.0,
        "the uppercut, thrown as often and later, glances off"
    );
    let (dealt, _) = blow(&mut game, false);
    assert!(dealt > 0.0, "while the combo lands again");
}
