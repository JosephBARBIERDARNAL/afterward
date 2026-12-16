//! Chapter 6's paper bodies come in on its four slots.

use super::*;
use crate::{
    data::RoomConfig,
    game::combat::{DeadEnemy, DiveLine, Redrawn, Remains, Stance},
};

#[test]
fn vermilion_paper_bodies_unfold_on_arrival_and_fold_when_defeated() {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        *data.rooms.get_mut(&1).expect("room 1 should exist") = yaml_serde::from_str(
            "
room_id: 1
size: { width_h: 40, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 40, height: 1 } }
enemy_spawns:
  - { slot: 1, position_h: { x: 4, y: 1 } }
  - { slot: 2, position_h: { x: 21, y: 1 } }
  - { slot: 3, position_h: { x: 26, y: 1 } }
  - { slot: 4, position_h: { x: 31, y: 1 } }
bonus: { x_h: 36, y_h: 1 }
",
        )
        .expect("the paper hall should parse");
        data.enemies
            .types
            .get_mut("vermilion_inkclaw")
            .expect("stronger Inkclaw")
            .health = 1.0;
        data.gameplay.room_flow.enemy_rolls.stronger = 1.0;
        data.gameplay.room_flow.enemy_rolls.armor = vec![0.0, 0.0, 0.0];
    }
    game.app.insert_resource(StartRoom {
        room_id: RoomConfig::HUB_ID,
        chapter_id: 6,
    });
    game.begin_run();
    *game
        .app
        .world_mut()
        .resource_mut::<RunSession>()
        .room_order
        .get_mut(1)
        .expect("first pool room") = PlannedRoom {
        room_id: 1,
        chapter_id: 6,
    };
    game.choose_opening_bonus();
    game.wait_for_screen(GameScreen::RoomIntro, 8.0);
    let mut folded = None;
    let mut unfolded = false;
    for _ in 0..400 {
        game.app.update();
        let world = game.app.world_mut();
        let frame = world
            .query::<(&EnemyBody, &AnimatedSprite, &Sprite)>()
            .iter(world)
            .filter(|(enemy, animation, sprite)| {
                enemy.type_id == "vermilion_inkclaw"
                    && animation.sheet == "vermilion_inkclaw_fold"
                    && sprite.color.alpha() > 0.0
            })
            .map(|(_, animation, _)| animation.frame)
            .min();
        if let Some(frame) = frame {
            unfolded |= folded.is_some_and(|earlier| earlier > frame);
            folded = Some(frame);
        }
        if game.screen() == GameScreen::Playing {
            break;
        }
    }
    assert!(unfolded, "the visible fold frames should play in reverse");
    game.wait_for_screen(GameScreen::Playing, 2.0);
    let world = game.app.world_mut();
    let mut bodies = world
        .query::<(&EnemyBody, &Sprite)>()
        .iter(world)
        .map(|(enemy, sprite)| {
            let prefix = format!("{}_", enemy.type_id);
            assert!(
                world
                    .resource::<SpriteSheets>()
                    .0
                    .iter()
                    .any(|(key, sheet)| {
                        key.starts_with(&prefix) && sheet.image == sprite.image
                    }),
                "the enemy should use its own vermilion sheets"
            );
            assert_eq!(enemy.armor, 0);
            enemy.type_id.to_string()
        })
        .collect::<Vec<_>>();
    bodies.sort();
    assert_eq!(
        bodies,
        [
            "vermilion_inkclaw",
            "vermilion_inkclaw",
            "vermilion_inkwing",
            "vermilion_scribe",
        ]
    );

    game.tap(KeyCode::KeyJ);
    let mut frames = std::collections::BTreeSet::new();
    for _ in 0..90 {
        game.app.update();
        let world = game.app.world_mut();
        frames.extend(
            world
                .query_filtered::<&AnimatedSprite, With<DeadEnemy>>()
                .iter(world)
                .filter(|animation| animation.sheet == "vermilion_inkclaw_fold")
                .map(|animation| animation.frame),
        );
    }
    assert!(
        frames.len() > 1,
        "the defeated Inkclaw should animate through its fold"
    );
}

/// A hall of the paper theatre with `spawns` in it, all of them roused, the
/// player at x 4.
fn paper_hall(spawns: &str, tune: impl FnOnce(&mut GameData)) -> HeadlessGame {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        let room = yaml_serde::from_str(&format!(
            "
room_id: 1
size: {{ width_h: 28, height_h: 13.5 }}
player_spawn: {{ x_h: 4, y_h: 1 }}
platforms:
  - {{ material: city_pavement, rect_h: {{ x: 0, y: 0, width: 28, height: 1 }} }}
enemy_spawns:
{spawns}
bonus: {{ x_h: 24, y_h: 1 }}
"
        ))
        .expect("inline paper hall");
        data.rooms.insert(1, room);
        tune(&mut data);
    }
    game.start_run();
    game.give_up_every_bonus();
    let world = game.app.world_mut();
    for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
        enemy.engaged = true;
    }
    game
}

/// Sets the player down beside the enemy of `type_id`, facing it.
fn stand_by(game: &mut HeadlessGame, type_id: &str) {
    let world = game.app.world_mut();
    let x = world
        .query::<(&EnemyBody, &Transform)>()
        .iter(world)
        .find(|(enemy, _)| enemy.type_id == type_id)
        .map(|(_, transform)| transform.translation.x)
        .expect("the body stands in the hall");
    for (mut transform, mut player) in world
        .query::<(&mut Transform, &mut PlayerBody)>()
        .iter_mut(world)
    {
        transform.translation.x = x - 0.9 * H_WORLD_UNITS;
        player.facing = 1.0;
    }
}

/// The health of every living enemy of `type_id`.
fn living(game: &mut HeadlessGame, type_id: &str) -> Vec<f32> {
    let world = game.app.world_mut();
    world
        .query_filtered::<&EnemyBody, Without<DeadEnemy>>()
        .iter(world)
        .filter(|enemy| enemy.type_id == type_id && enemy.health > 0.0)
        .map(|enemy| enemy.health)
        .collect()
}

fn count<F: bevy::ecs::query::QueryFilter>(game: &mut HeadlessGame) -> usize {
    let world = game.app.world_mut();
    world.query_filtered::<(), F>().iter(world).count()
}

/// Runs the game until `reached`, for at most `timeout_s`; whether it was.
fn run_until(
    game: &mut HeadlessGame,
    timeout_s: f32,
    mut reached: impl FnMut(&mut HeadlessGame) -> bool,
) -> bool {
    let mut waited_s = 0.0;
    while waited_s < timeout_s {
        if reached(game) {
            return true;
        }
        game.run_seconds(FRAME_S);
        waited_s += FRAME_S;
    }
    false
}

/// Keeps the hero alive however long a scenario takes.
fn unhurt(data: &mut GameData) {
    data.gameplay.player.hurt.invulnerability_s = 1000.0;
}

#[test]
fn an_inkclaw_turned_edge_on_is_not_hit_and_is_hit_again_once_it_turns_back() {
    let mut game = paper_hall(
        "  - { type_id: inkclaw, position_h: { x: 5.5, y: 1 }, facing: left }",
        |data| {
            unhurt(data);
            let claw = data.enemies.types.get_mut("inkclaw").expect("the Inkclaw");
            claw.health = 1000.0;
            let fold = claw.fold.as_mut().expect("it folds");
            fold.every_s = [0.2, 0.2];
            fold.hold_s = 1.5;
        },
    );
    let edge_on = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<&EnemyBody>()
            .iter(world)
            .any(EnemyBody::edge_on)
    };
    assert!(run_until(&mut game, 5.0, edge_on), "it turns edge-on");
    let sheets = {
        let world = game.app.world_mut();
        world
            .query_filtered::<&AnimatedSprite, With<EnemyBody>>()
            .iter(world)
            .map(|animation| {
                (
                    animation.sheet.clone(),
                    animation.frame + 1 == animation.frames,
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(sheets, [(String::from("inkclaw_edge"), true)]);
    let full = living(&mut game, "inkclaw");
    stand_by(&mut game, "inkclaw");
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.4);
    assert!(edge_on(&mut game), "it is still edge-on");
    let passed = living(&mut game, "inkclaw");
    assert_eq!(full, passed, "the blow passes it by");
    assert!(
        run_until(&mut game, 3.0, |game| !edge_on(game)),
        "it turns back"
    );
    stand_by(&mut game, "inkclaw");
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.3);
    assert!(living(&mut game, "inkclaw") < passed, "and is hit as ever");
}

#[test]
fn an_inkwing_shows_its_line_dives_straight_down_it_and_glides_back_up_in_reach() {
    let mut game = paper_hall(
        "  - { type_id: inkwing, position_h: { x: 12, y: 1 }, facing: left }",
        |_| {},
    );
    let health = game.session().health;
    let mut lined = false;
    let mut path = Vec::new();
    let gliding = run_until(&mut game, 15.0, |game| {
        lined |= count::<With<DiveLine>>(game) > 0;
        let world = game.app.world_mut();
        let stance = world
            .query::<&EnemyBody>()
            .iter(world)
            .find_map(|enemy| enemy.stance.map(|(stance, _)| stance));
        if matches!(stance, Some(Stance::Diving { .. })) {
            let world = game.app.world_mut();
            path.extend(
                world
                    .query_filtered::<&Transform, With<EnemyBody>>()
                    .iter(world)
                    .map(|transform| transform.translation.truncate()),
            );
        }
        stance == Some(Stance::Gliding)
    });
    assert!(lined, "a line shows the way it will go");
    assert!(gliding, "it dives, then glides");
    assert!(path.len() > 5, "the dive is seen: {}", path.len());
    let first = path.first().copied().expect("the dive has a start");
    let last = path.last().copied().expect("and an end");
    let way = (last - first).normalize();
    for at in &path {
        assert!(
            (*at - first).perp_dot(way).abs() < 1.0,
            "its dive is one straight line: {path:?}"
        );
    }
    assert!(last.y < first.y - H_WORLD_UNITS, "downward");
    assert!(
        game.session().health < health,
        "and wounds the player standing at the end of it"
    );
    // It is hit while it glides.
    let full = living(&mut game, "inkwing");
    stand_by(&mut game, "inkwing");
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.3);
    assert!(
        living(&mut game, "inkwing") < full,
        "gliding, it is in reach"
    );
    // Left alone, it is up at its height again.
    let risen = run_until(&mut game, 8.0, |game| {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Transform, With<EnemyBody>>()
            .iter(world)
            .any(|transform| transform.translation.y > last.y + H_WORLD_UNITS)
    });
    assert!(risen, "it rises again");
}

/// An Inkclaw that dies of one blow beside the player, and a Scribe far off.
const CLAW_AND_SCRIBE: &str = "  - { type_id: inkclaw, position_h: { x: 5, y: 1 }, facing: left }
  - { type_id: scribe, position_h: { x: 14, y: 1 }, facing: left }";

fn fell_the_claw(game: &mut HeadlessGame) {
    stand_by(game, "inkclaw");
    game.tap(KeyCode::KeyJ);
    assert!(
        run_until(game, 1.0, |game| living(game, "inkclaw").is_empty()),
        "the blow fells the Inkclaw"
    );
}

fn frail_claw(data: &mut GameData) {
    unhurt(data);
    let claw = data.enemies.types.get_mut("inkclaw").expect("the Inkclaw");
    claw.health = 1.0;
    claw.fold = None;
}

#[test]
fn a_scribe_left_standing_redraws_the_fallen_inkclaw_from_its_ink() {
    let mut game = paper_hall(CLAW_AND_SCRIBE, frail_claw);
    fell_the_claw(&mut game);
    assert!(
        run_until(&mut game, 1.0, |game| count::<With<Remains>>(game) == 1),
        "it leaves its ink"
    );
    assert!(
        run_until(&mut game, 8.0, |game| count::<With<Redrawn>>(game) == 1),
        "the Scribe starts to redraw it"
    );
    assert!(
        living(&mut game, "inkclaw").is_empty(),
        "it is not back until the drawing is done"
    );
    assert!(
        run_until(&mut game, 4.0, |game| living(game, "inkclaw").len() == 1),
        "then the Inkclaw is back"
    );
    game.run_seconds(FRAME_S * 2.0);
    assert_eq!(count::<With<Remains>>(&mut game), 0, "its ink is used up");
    assert_eq!(count::<With<Redrawn>>(&mut game), 0);
    assert!(!game.session().room_cleared);
}

#[test]
fn a_blow_undoes_the_scribes_drawing_and_its_death_dries_the_ink() {
    let mut game = paper_hall(CLAW_AND_SCRIBE, frail_claw);
    fell_the_claw(&mut game);
    assert!(
        run_until(&mut game, 8.0, |game| count::<With<Redrawn>>(game) == 1),
        "the Scribe starts to redraw the Inkclaw"
    );
    stand_by(&mut game, "scribe");
    game.tap(KeyCode::KeyJ);
    assert!(
        run_until(&mut game, 1.0, |game| count::<With<Redrawn>>(game) == 0),
        "struck, it loses the drawing"
    );
    assert!(living(&mut game, "inkclaw").is_empty());
    assert_eq!(count::<With<Remains>>(&mut game), 1, "the ink still lies");
    // Kept at it, the Scribe falls before it can draw again.
    {
        let world = game.app.world_mut();
        for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
            enemy.health = enemy.health.min(1.0);
        }
    }
    stand_by(&mut game, "scribe");
    game.tap(KeyCode::KeyJ);
    assert!(
        run_until(&mut game, 1.0, |game| living(game, "scribe").is_empty()),
        "the Scribe falls"
    );
    assert!(
        run_until(&mut game, 2.0, |game| count::<With<Remains>>(game) == 0),
        "and the ink dries"
    );
    assert!(living(&mut game, "inkclaw").is_empty());
    assert!(game.session().room_cleared, "the fight is won");
}
