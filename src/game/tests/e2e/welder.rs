//! The Welder, chapter 1's fourth robot: it strikes no one, it takes the
//! ground. Its patch is laid under the player, wherever they stand, so what
//! it asks of them is to move.

use super::*;
use crate::game::combat::Hazard;

const HALL: &str = "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_green_edge, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: welder_unit, position_h: { x: 11, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
";

/// The hall above, played to the frame the Welder lays its patch; the patch
/// and the player's standing place come back in H, or nothing at all if it
/// never sets the floor.
fn until_the_floor_is_set(game: &mut HeadlessGame) -> Option<(Rect, f32)> {
    let room = yaml_serde::from_str(HALL).expect("the inline welder hall should parse");
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .insert(1, room);
    game.start_run();
    for _ in 0..600 {
        let world = game.app.world_mut();
        if let Some(hazard) = world.query::<&Hazard>().iter(world).next() {
            let area = hazard.area;
            let player = world
                .query_filtered::<&Transform, With<PlayerBody>>()
                .single(world)
                .expect("one player")
                .translation
                .x;
            return Some((
                Rect::from_corners(area.min / H_WORLD_UNITS, area.max / H_WORLD_UNITS),
                player / H_WORLD_UNITS,
            ));
        }
        game.app.update();
    }
    None
}

#[test]
fn the_welder_sets_the_floor_alight_under_the_player_and_burns_them_standing_there() {
    let mut game = HeadlessGame::new();
    let (patch, player_x) = until_the_floor_is_set(&mut game).expect("the welder sets the floor");
    // Under the player, not at the machine's feet: the Welder stands at 11.
    assert!(
        patch.min.x <= player_x && player_x <= patch.max.x,
        "the patch ({} to {}) is laid under the player at {player_x}",
        patch.min.x,
        patch.max.x,
    );
    let before = game.session().health;
    // Long enough for the patch to arm and burn.
    game.run_seconds(2.0);
    assert!(
        game.session().health < before,
        "standing in the patch costs health"
    );
}

#[test]
fn stepping_off_the_patch_while_it_arms_costs_nothing() {
    let mut game = HeadlessGame::new();
    let (patch, player_x) = until_the_floor_is_set(&mut game).expect("the welder sets the floor");
    let before = game.session().health;
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.run_seconds(0.6);
    game.key(KeyCode::KeyD, ButtonState::Released);
    let moved = {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .single(world)
            .expect("one player")
            .translation
            .x
            / H_WORLD_UNITS
    };
    assert!(
        moved > patch.max.x,
        "the player walked clear of the patch, from {player_x} to {moved}"
    );
    // The patch burns out where they were standing, and the next one is a
    // cooldown away.
    game.run_seconds(1.5);
    assert_eq!(
        game.session().health,
        before,
        "the floor it set is behind them"
    );
}
