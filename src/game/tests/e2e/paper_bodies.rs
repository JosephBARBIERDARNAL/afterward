//! Chapter 6's paper bodies come in on its four slots.

use super::*;
use crate::{data::RoomConfig, game::combat::DeadEnemy};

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
