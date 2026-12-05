use super::*;

/// A hall with a high ceiling and no one in it, so the hero may jump freely.
const HALL: &str = "
room_id: 1
chapter_id: 1
size: { width_h: 24, height_h: 20 }
background_profiles: [city_teal_evening]
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
";

/// Double Jump gives one leap in mid-air and Double Jump+ two in its place,
/// the upgrade standing in for the bonus rather than adding to it.
#[test]
fn triple_jump_gives_two_leaps_in_mid_air_where_double_jump_gives_one() {
    let leaps = |held: Vec<&str>| {
        let mut game = HeadlessGame::new();
        *game
            .app
            .world_mut()
            .resource_mut::<GameData>()
            .rooms
            .get_mut(&1)
            .expect("room 1 should exist") =
            yaml_serde::from_str(HALL).expect("the hall should parse");
        game.start_run();
        game.give_up_every_bonus();
        game.app
            .world_mut()
            .resource_mut::<RunSession>()
            .owned_bonuses = held
            .iter()
            .map(|id| BonusPick::new(id, BonusRarity::Epic))
            .collect();
        // More presses than any of them allows, so each one stops where its
        // own leaps run out rather than where the keys do.
        for _ in 0..4 {
            game.tap(KeyCode::Space);
            game.run_seconds(0.1);
        }
        let world = game.app.world_mut();
        world
            .query::<&PlayerBody>()
            .single(world)
            .expect("one player")
            .jumps_used
    };
    let takeoff = leaps(Vec::new());
    assert_eq!(
        leaps(vec!["double_jump"]),
        takeoff + 1,
        "Double Jump adds one leap in mid-air"
    );
    assert_eq!(
        leaps(vec!["double_jump", "triple_jump"]),
        takeoff + 2,
        "Double Jump+ stands in its place with two"
    );
}
