use super::*;

/// The Hub's opening item offers a bonus before the run leaves for its first
/// room.
#[test]
fn the_hub_starts_the_run_with_a_bonus_choice() {
    let mut game = HeadlessGame::new();
    game.begin_run();
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
    game.run_seconds(0.7);
    let world = game.app.world_mut();
    assert_eq!(
        world
            .query_filtered::<(), With<BonusPickup>>()
            .iter(world)
            .count(),
        1
    );
    assert!(game.session().owned_bonuses.is_empty());

    game.choose_opening_bonus();
    assert!(game.session().way_open);
    assert_eq!(game.session().owned_bonuses.len(), 1);
    game.drift_on();
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().room_place(), 1);
}
