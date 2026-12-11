use super::*;

/// A new game wakes in the first room of a run, the mask on, and meets the
/// Hub only once a run has led back to it.
#[test]
fn a_new_game_opens_in_room_1_masked_and_its_first_death_leads_to_the_hub() {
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
    let bare = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        (
            world
                .query_filtered::<(), With<BareFace>>()
                .iter(world)
                .count(),
            world.query::<&mask::LyingMask>().iter(world).count(),
        )
    };

    // New, nothing saved: the hero leaps into a fresh game.
    game.tap(KeyCode::Enter);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().room_id, 1, "the run opens past the Hub");
    assert_eq!(game.session().room_place(), 1);
    assert_eq!(bare(&mut game), (0, 0), "the mask is on, none lies about");
    assert!(game.save().slot().hub_unmet);

    // The first death leads to the Hub, bare-faced, the mask lying there.
    game.hit_player(1000.0);
    let death_s = game.data().gameplay.moments.death.ends_at_s();
    game.wait_for_screen(GameScreen::Dead, death_s + 0.5);
    game.tap(KeyCode::Enter);
    game.tap(KeyCode::Enter);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
    assert_eq!(bare(&mut game), (1, 1));
    assert_eq!(game.save().slot().deaths, 1);
    assert!(!game.save().slot().hub_unmet, "every run opens there now");
}
