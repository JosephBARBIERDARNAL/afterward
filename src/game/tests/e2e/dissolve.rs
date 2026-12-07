use super::*;
use crate::{
    data::RoomConfig,
    game::{
        combat::{DeadEnemy, Dissolving},
        shaders::DissolveMaterial,
    },
};

/// A monster downed by the player's blow lies where it fell for a beat, then
/// is eaten away from the wound: a quad of its own stands in for the body,
/// the eating starts on the side the blow came in on and spreads over the
/// rest of it, and nothing is left behind.
#[test]
fn a_downed_monster_is_eaten_away_from_the_wound() {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.enemies
            .types
            .get_mut("abomination")
            .expect("the abomination should exist")
            .health = 1.0;
        // A second monster far off, facing away, so the first is not the
        // room's last and is not held for the win.
        *data.rooms.get_mut(&1).expect("room 1 should exist") = yaml_serde::from_str::<RoomConfig>(
            "
room_id: 1
size: { width_h: 40, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_riveted_wall, rect_h: { x: 0, y: 0, width: 40, height: 1 } }
enemy_spawns:
  - { type_id: abomination, position_h: { x: 4, y: 1 } }
  - { type_id: abomination, position_h: { x: 36, y: 1 }, facing: right }
bonus: { x_h: 30, y_h: 1 }
",
        )
        .expect("the test room should parse");
    }
    let eats_over = game.data().gameplay.moments.enemy_exit.dissolve.eats_over;
    game.start_run();
    game.give_up_every_bonus();
    game.run_seconds(2.5);

    game.tap(KeyCode::KeyJ);
    let mut downed = false;
    for _ in 0..40 {
        game.run_seconds(FRAME_S);
        let world = game.app.world_mut();
        downed = world
            .query_filtered::<(), With<DeadEnemy>>()
            .iter(world)
            .next()
            .is_some();
        if downed {
            break;
        }
    }
    assert!(downed, "the blow should down the monster");

    // The body, as it is drawn: how much of it is still shown, and the quad
    // standing in for it, if one is hung yet.
    let body = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        let shown = world
            .query_filtered::<&Sprite, With<Dissolving>>()
            .iter(world)
            .map(|sprite| sprite.color.alpha())
            .next();
        let quads = world
            .query::<&MeshMaterial2d<DissolveMaterial>>()
            .iter(world)
            .map(|quad| quad.0.clone())
            .collect::<Vec<_>>();
        let eating = quads
            .first()
            .and_then(|handle| world.resource::<Assets<DissolveMaterial>>().get(handle))
            .map(|material| (material.settings.state.x, material.settings.grid.zw()));
        (shown, quads.len(), eating)
    };
    // Runs on until the body is `mark` of the way through its time as a
    // corpse, which the eating is paced by.
    let run_to = |game: &mut HeadlessGame, mark: f32| {
        for _ in 0..120 {
            let world = game.app.world_mut();
            if world
                .query::<&DeadEnemy>()
                .iter(world)
                .any(|dead| dead.timer.fraction() >= mark)
            {
                return true;
            }
            game.run_seconds(FRAME_S);
        }
        false
    };

    // It lies where it fell, whole and drawn as itself, for its first beat.
    let lies_for = 1.0 - eats_over;
    assert!(run_to(&mut game, lies_for * 0.5), "it lies there a while");
    let (shown, quads, _) = body(&mut game);
    assert!(
        shown.is_some_and(|alpha| alpha > 0.0),
        "the body is still drawn as itself"
    );
    assert_eq!(quads, 0, "and nothing is eating it yet");

    // Then the quad takes over and the eating starts at the wound.
    assert!(run_to(&mut game, lies_for + eats_over * 0.3), "it is eaten");
    let (shown, quads, eating) = body(&mut game);
    assert_eq!(shown, Some(0.0), "the body is no longer drawn as itself");
    assert_eq!(quads, 1, "it is redrawn on one quad of its own");
    let (started, wound) = eating.expect("the quad is eating it");
    assert!(
        started > 0.0 && started < 1.0,
        "partway eaten, not all at once: {started}"
    );
    // The player struck it from their side of it, so that is the side it
    // goes from first.
    assert!(
        wound.x < 0.5,
        "the wound is on the side the blow came in on: {wound}"
    );

    let (_, _, later) = {
        assert!(run_to(&mut game, lies_for + eats_over * 0.7), "it goes on");
        body(&mut game)
    };
    let (eaten, _) = later.expect("the quad is eating it still");
    assert!(eaten > started, "more of it has gone: {started} to {eaten}");

    game.run_seconds(0.9);
    let (shown, quads, _) = body(&mut game);
    assert_eq!(shown, None, "and then there is no body");
    assert_eq!(quads, 0, "and no quad left standing in for it");
}
