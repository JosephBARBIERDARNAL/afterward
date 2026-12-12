use super::*;
use crate::{
    data::{BossPhase, RoomConfig},
    game::combat::RainDrop,
};

/// A flat hall with the Lamplighter across it from the player, throwing only
/// the attacks `order` names, over and over.
fn the_hall(order: &[&str]) -> HeadlessGame {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        let room: RoomConfig = yaml_serde::from_str(
            "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 6, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: lamplighter, position_h: { x: 15, y: 1 }, facing: left }
bonus: { x_h: 20, y_h: 1 }
",
        )
        .expect("the hall should parse");
        data.rooms.insert(1, room);
        data.enemies
            .types
            .get_mut("lamplighter")
            .expect("the Lamplighter is a type")
            .sequences = [(
            BossPhase::One,
            order.iter().map(|label| (*label).to_owned()).collect(),
        )]
        .into();
    }
    game.start_run();
    game
}

fn player_x(game: &mut HeadlessGame) -> f32 {
    let world = game.app.world_mut();
    world
        .query_filtered::<&Transform, With<PlayerBody>>()
        .single(world)
        .expect("one player")
        .translation
        .x
}

fn drops(game: &mut HeadlessGame) -> Vec<f32> {
    let world = game.app.world_mut();
    world
        .query_filtered::<&Transform, With<RainDrop>>()
        .iter(world)
        .map(|transform| transform.translation.x)
        .collect()
}

/// Waits for the lamps to be let go of: the frame the first are marked.
fn wait_for_the_lamps(game: &mut HeadlessGame) {
    let mut waited_s = 0.0;
    while drops(game).is_empty() {
        assert!(
            waited_s < 6.0,
            "the Lamplighter should bring its lamps down"
        );
        game.run_seconds(FRAME_S);
        waited_s += FRAME_S;
    }
}

/// The lamps come down where they were marked: one right over a player who
/// stands still, which wounds them, and none on one who steps from under it
/// into the gap beside it as the marks go down.
#[test]
fn the_lamps_fall_where_they_are_marked_and_are_stepped_out_from_under() {
    let mut game = the_hall(&["lamps"]);
    let health = game.session().health;
    wait_for_the_lamps(&mut game);
    let under = player_x(&mut game);
    assert!(
        drops(&mut game)
            .iter()
            .any(|x| (x - under).abs() < 0.1 * H_WORLD_UNITS),
        "a lamp should be marked right over the player"
    );
    // The mark is a warning: nothing has landed yet.
    game.run_seconds(0.3);
    assert_eq!(
        game.session().health,
        health,
        "the mark warns before it hurts"
    );
    game.run_seconds(1.2);
    assert!(
        game.session().health < health,
        "a lamp should land on a player who stood under its mark"
    );

    // The next volley: stepped half a gap aside as the marks go down.
    game.run_seconds(1.0);
    while !drops(&mut game).is_empty() {
        game.run_seconds(FRAME_S);
    }
    let health = game.session().health;
    wait_for_the_lamps(&mut game);
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.run_seconds(0.2);
    game.key(KeyCode::KeyD, ButtonState::Released);
    let aside = player_x(&mut game);
    assert!(
        drops(&mut game)
            .iter()
            .all(|x| (x - aside).abs() > 0.6 * H_WORLD_UNITS),
        "the player should stand in a gap between the marks"
    );
    while !drops(&mut game).is_empty() {
        game.run_seconds(FRAME_S);
    }
    assert_eq!(
        game.session().health,
        health,
        "a player who stepped out from under the lamps should be untouched"
    );
}

/// It goes out and comes back far across the floor from the player, and
/// stands there before it acts again.
#[test]
fn the_lamplighter_comes_back_far_from_the_player_and_stands_there() {
    let mut game = the_hall(&["blink"]);
    let (apart_h, stands_s) = game
        .data()
        .enemies
        .types
        .get("lamplighter")
        .expect("the Lamplighter is a type")
        .attacks
        .iter()
        .find(|attack| attack.kind == "blink")
        .map(|attack| {
            (
                attack.lands_apart_h.expect("its blink keeps its distance"),
                // Back, it stands its recovery out before anything else:
                // what it throws next is the time the player has to cross
                // that floor.
                attack.recovery_s.expect("its blink leaves an opening"),
            )
        })
        .expect("it has a blink");
    let standing_x = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<(&Transform, &EnemyBody)>()
            .single(world)
            .expect("the Lamplighter alone")
            .0
            .translation
            .x
    };
    let from = standing_x(&mut game);
    let mut waited_s = 0.0;
    while (standing_x(&mut game) - from).abs() < 0.5 * H_WORLD_UNITS {
        assert!(waited_s < 6.0, "the Lamplighter should blink");
        game.run_seconds(FRAME_S);
        waited_s += FRAME_S;
    }
    let landed = standing_x(&mut game);
    assert!(
        (landed - player_x(&mut game)).abs() >= apart_h * H_WORLD_UNITS - 1.0,
        "it should come back at least {apart_h} H from the player"
    );
    game.run_seconds(stands_s * 0.9);
    assert!(
        (standing_x(&mut game) - landed).abs() < 1.0,
        "it should stand where it came back for a while"
    );
}
