use super::*;
use crate::game::tells::{Overhead, OverheadKind};

/// A hall of its own, with a row of enemies ahead of the player, the first
/// near enough for a Grab.
const HALL: &str = "
room_id: 1
chapter_id: 1
size: { width_h: 24, height_h: 13.5 }
background_profiles: [city_teal_evening]
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: heavy_unit, position_h: { x: 6, y: 1 } }
  - { type_id: heavy_unit, position_h: { x: 8.5, y: 1 } }
  - { type_id: heavy_unit, position_h: { x: 11, y: 1 } }
  - { type_id: heavy_unit, position_h: { x: 13.5, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
exit: { x_h: 22, y_h: 1 }
";

#[test]
fn a_status_is_seen_over_the_enemy_carrying_it_and_a_technique_waiting_in_the_tray() {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") = yaml_serde::from_str(HALL).expect("the hall should parse");
    game.start_run();
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .playtest
        .infinite_health = true;
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .owned_bonuses = vec![BonusPick::new("grab", BonusRarity::Epic)];
    let overheads = |game: &mut HeadlessGame, kind: OverheadKind| {
        game.app
            .world_mut()
            .query::<&Overhead>()
            .iter(game.app.world())
            .filter(|overhead| overhead.kind == kind)
            .count()
    };
    assert_eq!(overheads(&mut game, OverheadKind::BurnBar), 0);
    let world = game.app.world_mut();
    for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
        enemy.statuses.burn_dps = 1.0;
        enemy.statuses.burn_s = 3.0;
        enemy.statuses.poison = 2;
        enemy.statuses.poison_s = 3.0;
    }
    game.run_seconds(0.1);
    assert_eq!(
        overheads(&mut game, OverheadKind::BurnBar),
        4,
        "every burning enemy wears the bar of its burn"
    );
    assert_eq!(
        overheads(&mut game, OverheadKind::PoisonPip(1)),
        4,
        "and a pip for each stack of poison"
    );

    game.tap(KeyCode::KeyU);
    game.run_seconds(0.1);
    let tray = game
        .app
        .world_mut()
        .query::<&Text>()
        .iter(game.app.world())
        .map(|text| text.0.clone())
        .collect::<Vec<_>>();
    assert!(
        tray.iter().any(|text| text == "GRAB"),
        "the tray says Grab is waiting to be used again: {tray:?}"
    );
}
