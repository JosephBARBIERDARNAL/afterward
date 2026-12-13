use super::*;

/// A new game chooses its first bonus before entering room 1, then returns to
/// the Hub after its first death.
#[test]
fn a_new_game_opens_with_a_bonus_and_its_first_death_leads_to_the_hub() {
    let mut game = HeadlessGame::new();
    let inline: RoomConfig = yaml_serde::from_str(
        "
room_id: 1
playable: true
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_green_edge, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
",
    )
    .expect("inline arena");
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        for room in data.rooms.values_mut() {
            if room.room_id != RoomConfig::HUB_ID {
                *room = RoomConfig {
                    room_id: room.room_id,
                    // Only room 1 can be drawn first.
                    playable: room.room_id == 1,
                    ..inline.clone()
                };
            }
        }
    }
    // New, nothing saved: choose the opening bonus before room 1.
    game.tap(KeyCode::Enter);
    game.wait_for_screen(GameScreen::Bonus, 10.0);
    game.tap(KeyCode::KeyE);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().room_id, 1, "the run opens past the Hub");
    assert_eq!(game.session().room_place(), 1);
    assert_eq!(game.session().owned_bonuses.len(), 1);
    assert!(!game.session().way_open, "room 1 is still to be played");
    assert!(game.save().slot().hub_unmet);

    // The first death leads to the Hub, where the next run's bonus waits.
    game.hit_player(1000.0);
    let death_s = game.data().gameplay.moments.death.ends_at_s();
    game.wait_for_screen(GameScreen::RoomIntro, death_s + 0.5);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
    game.run_seconds(0.1);
    let world = game.app.world_mut();
    assert_eq!(world.query::<&BonusPickup>().iter(world).count(), 1);
    assert_eq!(
        world.query::<&hub::Echo>().iter(world).count(),
        1,
        "an echo stands in the Hub for the run that died"
    );
    assert_eq!(game.save().slot().deaths, 1);
    assert!(!game.save().slot().hub_unmet, "every run opens there now");

    // The echoes stay in the Hub.
    game.choose_opening_bonus();
    game.drift_on();
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().room_place(), 1);
    let world = game.app.world_mut();
    assert_eq!(world.query::<&hub::Echo>().iter(world).count(), 0);
}
