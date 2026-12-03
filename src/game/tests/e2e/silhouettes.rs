use super::*;
use crate::data::RoomConfig;

/// A wide hall of its own placing `props`, so the scenario survives edits to
/// the authored rooms: a floor, the player on it at x 30, and no enemies.
fn hall(props: &str) -> RoomConfig {
    yaml_serde::from_str(&format!(
        "
room_id: 1
chapter_id: 1
size: {{ width_h: 60, height_h: 13.5 }}
background_profiles: [sci_fi_industrial]
player_spawn: {{ x_h: 30, y_h: 1 }}
platforms:
  - {{ material: sci_fi_riveted_wall, rect_h: {{ x: 0, y: 0, width: 60, height: 1 }} }}
props: {props}
enemy_spawns: []
bonus: {{ x_h: 50, y_h: 1 }}
"
    ))
    .expect("the hall should parse")
}

/// The x of every silhouette, and of the camera.
fn silhouettes_and_camera(game: &mut HeadlessGame) -> (Vec<f32>, f32) {
    let world = game.app.world_mut();
    let silhouettes = world
        .query_filtered::<&Transform, With<lighting::Silhouette>>()
        .iter(world)
        .map(|transform| transform.translation.x)
        .collect();
    let camera = world
        .query_filtered::<&Transform, With<RoomCamera>>()
        .single(world)
        .expect("the room camera")
        .translation
        .x;
    (silhouettes, camera)
}

fn play_in(room: RoomConfig) -> HeadlessGame {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") = room;
    game.start_run();
    game.run_seconds(0.2);
    game
}

#[test]
fn a_room_shows_only_the_silhouettes_it_places_sliding_past_faster_than_it() {
    // Placing none, it shows none: the mood adds none of its own.
    let mut game = play_in(hall("[]"));
    let (none, _) = silhouettes_and_camera(&mut game);
    assert!(none.is_empty(), "a room placing no silhouettes shows none");

    let mut game = play_in(hall(
        "[{ prop: silhouette_hanging_lamp, position_h: { x: 34, y: 10 } }]",
    ));
    let (placed, camera) = silhouettes_and_camera(&mut game);
    assert_eq!(placed.len(), 1, "only the placed silhouette is shown");
    // The hero is drawn over the light, so a silhouette is too, or the
    // hero would show through it.
    let world = game.app.world_mut();
    assert_eq!(
        world
            .query_filtered::<(), (With<lighting::Silhouette>, With<Unlit>)>()
            .iter(world)
            .count(),
        1,
        "the silhouette is drawn over the light, in front of the hero"
    );
    // The camera never moves up or down in a room one view tall, so the lamp
    // hangs where the room places it: its middle 3.5 H / 2 over its foot.
    let world = game.app.world_mut();
    let lamp_y = world
        .query_filtered::<&Transform, With<lighting::Silhouette>>()
        .single(world)
        .expect("the placed lamp")
        .translation
        .y;
    assert!(
        (lamp_y - 11.75 * H_WORLD_UNITS).abs() < 0.01,
        "the lamp hangs where it is placed, not slid off the view: {lamp_y}"
    );

    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.run_seconds(2.0);
    game.key(KeyCode::KeyD, ButtonState::Released);
    let (moved, moved_camera) = silhouettes_and_camera(&mut game);
    let panned = moved_camera - camera;
    assert!(panned > 0.0, "the camera follows the player right");
    // Closer than the room, it slides back past the view faster than the
    // room does.
    let slid = moved.iter().sum::<f32>() - placed.iter().sum::<f32>();
    assert!(
        slid < -0.2 * panned,
        "the silhouette slides left as the camera pans right: {slid} for {panned}"
    );
}
