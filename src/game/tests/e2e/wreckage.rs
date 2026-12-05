use super::*;
use crate::{
    data::RoomConfig,
    game::combat::{DeadEnemy, Wreck},
};
use bevy::audio::AudioPlayer;

/// A robot downed by the player's blow comes apart at once: its pieces are thrown
/// with a crack of metal, fall and settle on the floor, and fade away.
#[test]
fn a_downed_robot_breaks_into_pieces_that_settle_on_the_floor_and_fade() {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.enemies
            .types
            .get_mut("blade_unit")
            .expect("the blade unit should exist")
            .health = 1.0;
        // A second robot far off, facing away, so the first is not the
        // room's last and is not held for the win.
        *data.rooms.get_mut(&1).expect("room 1 should exist") = yaml_serde::from_str::<RoomConfig>(
            "
room_id: 1
chapter_id: 1
size: { width_h: 40, height_h: 13.5 }
background_profiles: [sci_fi_industrial]
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_riveted_wall, rect_h: { x: 0, y: 0, width: 40, height: 1 } }
enemy_spawns:
  - { type_id: blade_unit, position_h: { x: 4, y: 1 } }
  - { type_id: heavy_unit, position_h: { x: 36, y: 1 }, facing: right }
bonus: { x_h: 30, y_h: 1 }
",
        )
        .expect("the test room should parse");
    }
    let pieces = game
        .data()
        .enemies
        .types
        .get("blade_unit")
        .and_then(|blade| blade.wreckage.as_ref())
        .expect("the blade unit breaks")
        .pieces_px
        .len();
    let last_s = game.data().enemies.wreckage.last_s;
    game.start_run();
    game.give_up_every_bonus();
    let wrecks = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Transform, With<Wreck>>()
            .iter(world)
            .map(|transform| transform.translation.truncate())
            .collect::<Vec<_>>()
    };
    let cracks = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<&AudioPlayer>()
            .iter(world)
            .filter(|player| {
                player.0.path().is_some_and(|asset| {
                    [
                        Path::new("audio/sfx/metal-crack.wav"),
                        Path::new("audio/sfx/metal-explode.wav"),
                    ]
                    .contains(&asset.path())
                })
            })
            .count()
    };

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
    assert!(downed, "the blow should down the robot");
    let thrown = wrecks(&mut game);
    assert_eq!(
        thrown.len(),
        pieces,
        "every piece is thrown on the frame the blow downs it"
    );
    assert_eq!(cracks(&mut game), 1, "with one crack of metal");
    let middle = thrown.iter().sum::<Vec2>() / thrown.len() as f32;
    assert!(
        (middle.x - 4.0 * H_WORLD_UNITS).abs() < H_WORLD_UNITS
            && middle.y > H_WORLD_UNITS
            && middle.y < 2.0 * H_WORLD_UNITS,
        "the pieces start where the body stood: {middle}"
    );

    game.run_seconds(last_s * 0.7);
    let lying = wrecks(&mut game);
    assert_eq!(lying.len(), pieces, "they lie a while");
    let floor = H_WORLD_UNITS;
    assert!(
        lying
            .iter()
            .all(|piece| piece.y >= floor && piece.y < floor + 0.15 * H_WORLD_UNITS),
        "every piece has settled on the floor: {lying:?}"
    );
    assert!(
        lying
            .iter()
            .any(|piece| (piece.x - middle.x).abs() > H_WORLD_UNITS),
        "scattered, not left in a heap: {lying:?}"
    );

    game.run_seconds(last_s * 0.4);
    assert!(wrecks(&mut game).is_empty(), "then they are gone");
}
