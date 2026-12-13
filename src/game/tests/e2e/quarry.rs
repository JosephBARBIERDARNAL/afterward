use super::*;
use crate::{
    data::RoomConfig,
    game::combat::{DeadEnemy, FaultLine, Rubble, Shattering},
};
use bevy::audio::AudioPlayer;

/// How many of the sounds playing come from one of `assets`.
fn playing(game: &mut HeadlessGame, assets: &[&str]) -> usize {
    let world = game.app.world_mut();
    world
        .query::<&AudioPlayer>()
        .iter(world)
        .filter(|player| {
            player
                .0
                .path()
                .is_some_and(|asset| assets.iter().any(|known| asset.path() == Path::new(known)))
        })
        .count()
}

fn rubble(game: &mut HeadlessGame) -> Vec<Vec2> {
    let world = game.app.world_mut();
    world
        .query_filtered::<&Transform, With<Rubble>>()
        .iter(world)
        .map(|transform| transform.translation.truncate())
        .collect()
}

/// A golem of the Quarry is heaved up out of the floor: with the ground's
/// rumble, pebbles are spat out of it, and the body is cut off where the
/// floor is until it stands whole on its spot.
#[test]
fn quarry_golems_are_heaved_up_out_of_the_floor() {
    let mut game = HeadlessGame::new();
    let room = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 32, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_riveted_wall, rect_h: { x: 0, y: 0, width: 32, height: 1 } }
enemy_spawns:
  - { slot: 1, position_h: { x: 24, y: 1 } }
bonus: { x_h: 28, y_h: 1 }
",
    )
    .expect("inline quarry hall");
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.rooms.insert(1, room);
        data.gameplay.room_flow.enemy_rolls.stronger = 0.0;
    }
    game.app.insert_resource(StartRoom {
        room_id: 0,
        chapter_id: 4,
    });
    game.begin_run();
    *game
        .app
        .world_mut()
        .resource_mut::<RunSession>()
        .room_order
        .get_mut(1)
        .expect("first pool room") = PlannedRoom {
        room_id: 1,
        chapter_id: 4,
    };
    game.choose_opening_bonus();
    game.wait_for_screen(GameScreen::RoomIntro, 8.0);

    let body = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<(&EnemyBody, &Transform, &Sprite)>()
            .iter(world)
            .map(|(enemy, transform, sprite)| {
                (
                    enemy.home_y,
                    transform.translation.y,
                    sprite.rect.map(|rect| rect.height()),
                )
            })
            .next()
            .expect("the golem is in the room")
    };
    let mut cut = None;
    let mut ground = 0;
    let mut pebbles = 0;
    for _ in 0..400 {
        game.app.update();
        ground = ground.max(playing(&mut game, &["audio/sfx/chapter-4-ground.wav"]));
        pebbles = pebbles.max(rubble(&mut game).len());
        if let (_, _, Some(height)) = body(&mut game) {
            cut = cut.or(Some(height));
        }
        if game.screen() == GameScreen::Playing {
            break;
        }
    }
    assert_eq!(ground, 1, "the ground rumbles once");
    assert_eq!(
        pebbles,
        usize::from(game.data().gameplay.moments.enemy_entrance.heave.pebbles),
        "every pebble is spat out of the floor"
    );
    assert!(
        cut.is_some_and(|height| height > 0.0),
        "the body is drawn cut off at the floor as it comes up: {cut:?}"
    );
    game.run_seconds(0.1);
    let (home_y, y, rect) = body(&mut game);
    assert_eq!(rect, None, "then it is drawn whole");
    assert!(
        (y - home_y).abs() < 0.5,
        "standing on its spot: {y} vs {home_y}"
    );
    game.run_seconds(2.0);
    assert!(rubble(&mut game).is_empty(), "the pebbles crumble away");
}

/// A golem downed by the player's blow is struck as stone is, and seizes in
/// the pose the blow caught it in: it stands whole for a beat while fault
/// lines run over it, then bursts with a sound of breaking rock into shards
/// of itself, with splinters and grit, that drop to the floor near where it
/// stood and crumble away.
#[test]
fn a_downed_golem_cracks_then_breaks_into_shards_that_crumble_on_the_floor() {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.enemies
            .types
            .get_mut("knapper")
            .expect("the knapper should exist")
            .health = 1.0;
        // A second golem far off, facing away, so the first is not the
        // room's last and is not held for the win.
        *data.rooms.get_mut(&1).expect("room 1 should exist") = yaml_serde::from_str::<RoomConfig>(
            "
room_id: 1
size: { width_h: 40, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_riveted_wall, rect_h: { x: 0, y: 0, width: 40, height: 1 } }
enemy_spawns:
  - { type_id: knapper, position_h: { x: 4, y: 1 } }
  - { type_id: anvil, position_h: { x: 36, y: 1 }, facing: right }
bonus: { x_h: 30, y_h: 1 }
",
        )
        .expect("the test room should parse");
    }
    let (crack_s, last_s) = {
        let shatter = &game.data().gameplay.moments.enemy_exit.shatter;
        (shatter.crack_s, shatter.last_s)
    };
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
    assert!(downed, "the blow should down the golem");
    let rocks = [
        "audio/sfx/rock-1.wav",
        "audio/sfx/rock-2.wav",
        "audio/sfx/rock-3.wav",
    ];
    let stones = ["audio/sfx/stone-1.wav", "audio/sfx/stone-2.wav"];
    assert_eq!(playing(&mut game, &stones), 1, "the blow lands on stone");
    assert_eq!(playing(&mut game, &rocks), 0, "and nothing breaks yet");
    {
        let world = game.app.world_mut();
        assert!(
            world
                .query_filtered::<&AnimatedSprite, With<Shattering>>()
                .iter(world)
                .all(|clip| clip.timer.is_paused()),
            "it seizes in the pose the blow caught it in"
        );
    }
    let shown = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Sprite, With<Shattering>>()
            .iter(world)
            .map(|sprite| sprite.color.alpha())
            .next()
    };
    assert!(rubble(&mut game).is_empty(), "it stands whole, cracked");
    assert!(shown(&mut game).is_some_and(|alpha| alpha > 0.0));

    // The blow's hit-stop holds the game still first, so the crack's
    // beat is counted on from there.
    let faults = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world.query::<&FaultLine>().iter(world).count()
    };
    let mut cracked_for = 0;
    let mut most_faults = 0;
    let mut chunks = Vec::new();
    for _ in 0..60 {
        most_faults = most_faults.max(faults(&mut game));
        game.run_seconds(FRAME_S);
        chunks = rubble(&mut game);
        if !chunks.is_empty() {
            break;
        }
        cracked_for += 1;
    }
    assert!(
        cracked_for as f32 * FRAME_S >= crack_s - FRAME_S,
        "it stood cracked for its beat: {cracked_for} frames"
    );
    assert!(most_faults > 0, "fault lines ran over it as it stood");
    assert_eq!(
        playing(&mut game, &rocks),
        1,
        "it bursts with a crack of rock"
    );
    assert_eq!(faults(&mut game), 0, "and went with the body");
    assert!(chunks.len() >= 4, "then it breaks into chunks: {chunks:?}");
    assert_eq!(
        shown(&mut game),
        Some(0.0),
        "and the body is no longer drawn"
    );
    let middle = chunks.iter().sum::<Vec2>() / chunks.len() as f32;
    assert!(
        (middle.x - 4.0 * H_WORLD_UNITS).abs() < H_WORLD_UNITS && middle.y > H_WORLD_UNITS,
        "the chunks start where the body stood: {middle}"
    );

    game.run_seconds(0.6);
    let lying = rubble(&mut game);
    let floor = H_WORLD_UNITS;
    assert!(
        lying
            .iter()
            .all(|chunk| chunk.y >= floor - 0.1 * H_WORLD_UNITS
                && chunk.y < floor + H_WORLD_UNITS
                && (chunk.x - 4.0 * H_WORLD_UNITS).abs() < 4.0 * H_WORLD_UNITS),
        "they drop to the floor near where it stood: {lying:?}"
    );

    game.run_seconds(last_s);
    assert!(rubble(&mut game).is_empty(), "then they have crumbled away");
}

/// Each blow that leaves a golem standing opens cracks over its body where
/// it went in, and the next opens more.
#[test]
fn each_blow_on_a_golem_opens_cracks_where_it_lands() {
    use crate::game::combat::Weathered;
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.enemies
            .types
            .get_mut("knapper")
            .expect("the knapper should exist")
            .health = 400.0;
        *data.rooms.get_mut(&1).expect("room 1 should exist") = yaml_serde::from_str::<RoomConfig>(
            "
room_id: 1
size: { width_h: 40, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_riveted_wall, rect_h: { x: 0, y: 0, width: 40, height: 1 } }
enemy_spawns:
  - { type_id: knapper, position_h: { x: 4, y: 1 } }
bonus: { x_h: 30, y_h: 1 }
",
        )
        .expect("the test room should parse");
    }
    game.start_run();
    game.give_up_every_bonus();
    game.run_seconds(2.5);
    let open = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        let lines = world
            .query::<&Weathered>()
            .iter(world)
            .flat_map(Weathered::lines)
            .collect::<Vec<_>>();
        lines
            .into_iter()
            .filter(|line| {
                world
                    .get::<Sprite>(*line)
                    .is_some_and(|sprite| sprite.color.alpha() > 0.0)
            })
            .count()
    };
    let health = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<&EnemyBody>()
            .iter(world)
            .map(|enemy| enemy.health)
            .next()
            .expect("the golem stands")
    };
    assert_eq!(open(&mut game), 0, "a whole golem shows no cracks");

    let full = health(&mut game);
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.5);
    assert!(health(&mut game) < full, "the blow lands");
    let first = open(&mut game);
    assert!(first >= 2, "and opens cracks where it went in: {first}");

    let hit = health(&mut game);
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.5);
    assert!(health(&mut game) < hit, "the next blow lands");
    assert!(
        open(&mut game) > first,
        "and opens more: {first} then {}",
        open(&mut game)
    );
}
