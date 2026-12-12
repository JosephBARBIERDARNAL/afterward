//! Chapter 6's paper bodies come in on its four slots.

use super::*;
use crate::data::RoomConfig;

#[test]
fn chapter_six_stronger_rolls_bring_in_the_vermilion_paper_bodies() {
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
  - { slot: 1, position_h: { x: 16, y: 1 } }
  - { slot: 2, position_h: { x: 21, y: 1 } }
  - { slot: 3, position_h: { x: 26, y: 1 } }
  - { slot: 4, position_h: { x: 31, y: 1 } }
bonus: { x_h: 36, y_h: 1 }
",
        )
        .expect("the paper hall should parse");
        data.gameplay.room_flow.enemy_rolls.stronger = 1.0;
        data.gameplay.room_flow.enemy_rolls.armor = vec![0.0, 0.0, 0.0];
    }
    game.app.insert_resource(StartRoom {
        room_id: RoomConfig::HUB_ID,
        chapter_id: 6,
    });
    game.start_run();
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
}
