use super::*;
use crate::game::enemy_markers::EnemyMarker;

/// A hall two screens wide, so the scenario survives edits to the authored
/// rooms: one enemy by the door, in view, and one at the far end, out of it.
const LONG_HALL: &str = "
room_id: 1
size: { width_h: 48, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns:
  - { type_id: blade_unit, position_h: { x: 12, y: 1 } }
  - { type_id: rifle_unit, position_h: { x: 44, y: 1 } }
bonus: { x_h: 40, y_h: 1 }
";

/// The hall, played from its first frame.
fn the_long_hall() -> HeadlessGame {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") =
        yaml_serde::from_str(LONG_HALL).expect("the hall should parse");
    game.start_run();
    game.wait_for_screen(GameScreen::Playing, 5.0);
    game.run_seconds(0.2);
    game
}

/// The enemy at the far end of the hall, the one out of view.
fn the_far_enemy(game: &mut HeadlessGame) -> Entity {
    let world = game.app.world_mut();
    world
        .query::<(Entity, &EnemyBody)>()
        .iter(world)
        .find(|(_, enemy)| enemy.type_id == "rifle_unit")
        .map(|(entity, _)| entity)
        .expect("the far enemy stands there")
}

/// The enemies pointed at right now, leaving out the markers already fading
/// away.
fn marked(game: &mut HeadlessGame) -> Vec<Entity> {
    let world = game.app.world_mut();
    world
        .query::<&EnemyMarker>()
        .iter(world)
        .filter(|marker| !marker.leaving)
        .map(|marker| marker.enemy)
        .collect()
}

/// How many markers are still drawn, fading ones included.
fn markers(game: &mut HeadlessGame) -> usize {
    let world = game.app.world_mut();
    world.query::<&EnemyMarker>().iter(world).count()
}

#[test]
fn an_enemy_out_of_view_is_pointed_at_from_the_edge_until_the_markers_are_turned_off() {
    let mut game = the_long_hall();
    let far_one = the_far_enemy(&mut game);
    assert_eq!(
        marked(&mut game),
        [far_one],
        "only the enemy out of view is marked"
    );

    // Turned off in the settings, the marker goes.
    game.tap(KeyCode::Escape);
    game.press_menu(MenuAction::OpenSettings);
    assert_eq!(game.screen(), GameScreen::Settings);
    let switch = game.menu_button(MenuAction::Toggle(Switch::EnemyMarkers));
    game.click_mouse_on(switch, Vec2::ZERO);
    assert!(!game.app.world().resource::<PlayerSettings>().enemy_markers);
    game.tap(KeyCode::Escape);
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Playing);
    game.run_seconds(0.5);
    assert_eq!(markers(&mut game), 0, "no marker while they are off");

    // Back on, it comes back, and goes once its enemy is in view.
    game.app
        .world_mut()
        .resource_mut::<PlayerSettings>()
        .enemy_markers = true;
    game.run_seconds(0.1);
    assert_eq!(marked(&mut game), [far_one]);
    game.app
        .world_mut()
        .get_mut::<Transform>(far_one)
        .expect("the far enemy is still there")
        .translation
        .x = 8.0 * 48.0;
    game.run_seconds(0.5);
    assert!(
        marked(&mut game).is_empty(),
        "an enemy in view has no marker"
    );
}

#[test]
fn a_marker_fades_away_rather_than_vanishing_once_its_enemy_is_back_in_view() {
    let mut game = the_long_hall();
    let far_one = the_far_enemy(&mut game);
    // Fully out, so the whole fade is left to run.
    game.run_seconds(0.4);
    assert_eq!(marked(&mut game), [far_one]);

    // Walked back into view, it stops being pointed at at once, but the ring
    // is still on its way out.
    game.app
        .world_mut()
        .get_mut::<Transform>(far_one)
        .expect("the far enemy is still there")
        .translation
        .x = 8.0 * 48.0;
    game.run_seconds(1.0 / 60.0);
    assert!(marked(&mut game).is_empty(), "it is pointed at no more");
    assert_eq!(markers(&mut game), 1, "its ring is still fading");

    let fade_s = game
        .app
        .world()
        .resource::<GameData>()
        .gameplay
        .enemy_markers
        .fade_s;
    game.run_seconds(fade_s + 1.0 / 60.0);
    assert_eq!(markers(&mut game), 0, "once faded, it is gone");
}

#[test]
fn an_armored_enemy_wears_the_armored_ring_and_its_marker_lights_up_as_it_winds_up() {
    let mut game = the_long_hall();
    let far_one = the_far_enemy(&mut game);
    game.run_seconds(0.4);

    /// The frame of the ring sheet the only marker wears, and how bright it
    /// is drawn.
    fn ring(game: &mut HeadlessGame) -> (usize, f32) {
        let world = game.app.world_mut();
        let drawn = world
            .query::<&EnemyMarker>()
            .iter(world)
            .map(|marker| marker.ring)
            .next()
            .expect("the far enemy is marked");
        let image = world
            .get::<ImageNode>(drawn)
            .expect("the ring is drawn from the marker sheet");
        let color = image.color.to_srgba();
        (
            image
                .texture_atlas
                .as_ref()
                .expect("the ring reads a frame of its sheet")
                .index,
            color.red + color.green + color.blue,
        )
    }

    // Armor is rolled as a body comes in, so the scenario says which it has.
    game.app
        .world_mut()
        .get_mut::<EnemyBody>(far_one)
        .expect("the far enemy is still there")
        .armor = 0;
    game.run_seconds(1.0 / 60.0);
    assert_eq!(ring(&mut game).0, 0, "a bare body wears the plain ring");
    game.app
        .world_mut()
        .get_mut::<EnemyBody>(far_one)
        .expect("the far enemy is still there")
        .armor = 1;
    game.run_seconds(1.0 / 60.0);
    let (frame, resting) = ring(&mut game);
    assert_eq!(frame, 1, "an armored body wears the banded ring");

    // Winding an attack up lights the ring: off the screen it is the only
    // warning of the blow.
    game.app
        .world_mut()
        .get_mut::<EnemyBody>(far_one)
        .expect("the far enemy is still there")
        .windup_remaining = 0.5;
    game.run_seconds(1.0 / 60.0);
    let (_, flashing) = ring(&mut game);
    assert!(
        flashing > resting,
        "the ring flashes brighter over the wind-up: {flashing} over {resting}"
    );
}
