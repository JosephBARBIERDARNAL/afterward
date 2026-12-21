use super::*;

/// A new game opens in room 1 with nothing yet, then returns to the Hub after
/// its first death.
#[test]
fn a_new_game_opens_in_room_1_and_its_first_death_leads_to_the_hub() {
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
    // New, nothing saved: straight into room 1.
    game.tap(KeyCode::Enter);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().room_id, 1, "the run opens past the Hub");
    assert_eq!(game.session().room_place(), 1);
    assert!(game.session().owned_bonuses.is_empty(), "with no bonus");
    assert!(!game.session().way_open, "room 1 is still to be played");
    assert!(game.save().slot().hub_unmet);

    assert_eq!(
        game.session().held_weapon(game.data()).to_string(),
        "hands",
        "with Hands"
    );

    // The first death leads to the Hub, which offers no bonus.
    game.hit_player(1000.0);
    let death_s = game.data().gameplay.moments.death.ends_at_s();
    game.wait_for_screen(GameScreen::RoomIntro, death_s + 0.5);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
    game.run_seconds(0.1);
    let world = game.app.world_mut();
    assert_eq!(world.query::<&BonusPickup>().iter(world).count(), 0);
    assert_eq!(
        world.query::<&hub::Echo>().iter(world).count(),
        1,
        "an echo stands in the Hub for the run that died"
    );
    assert_eq!(game.save().slot().deaths, 1);
    assert!(!game.save().slot().hub_unmet, "every run opens there now");

    // The echoes stay in the Hub.
    game.enter_the_rift();
    game.drift_on();
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().room_place(), 1);
    let world = game.app.world_mut();
    assert_eq!(world.query::<&hub::Echo>().iter(world).count(), 0);
}
