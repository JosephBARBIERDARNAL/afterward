use super::*;
use crate::{
    data::RoomConfig,
    game::combat::{
        CombatProjectile, DeadEnemy, DeathBlast, FaultLine, RainDrop, Rubble, Shattering, StuckShot,
    },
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
        let knapper = data
            .enemies
            .types
            .get_mut("knapper")
            .expect("the knapper should exist");
        knapper.health = 1.0;
        // It holds its ground by the player rather than stepping back to
        // throw.
        knapper.backs_away_within_h = None;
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
        let knapper = data
            .enemies
            .types
            .get_mut("knapper")
            .expect("the knapper should exist");
        knapper.health = 400.0;
        // It holds its ground by the player rather than stepping back to
        // throw.
        knapper.backs_away_within_h = None;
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

/// Plays a flat hall 28 H wide, with `platforms` past its floor and the
/// player at 4 H, its enemies placed by type; `tune` changes the data first.
fn golem_hall(platforms: &str, spawns: &str, tune: impl FnOnce(&mut GameData)) -> HeadlessGame {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        let room = yaml_serde::from_str(&format!(
            "
room_id: 1
size: {{ width_h: 28, height_h: 13.5 }}
player_spawn: {{ x_h: 4, y_h: 1 }}
platforms:
  - {{ material: sci_fi_riveted_wall, rect_h: {{ x: 0, y: 0, width: 28, height: 1 }} }}
{platforms}
enemy_spawns:
{spawns}
bonus: {{ x_h: 24, y_h: 1 }}
"
        ))
        .expect("inline golem hall");
        data.rooms.insert(1, room);
        tune(&mut data);
    }
    game.start_run();
    game
}

fn hero_x_h(game: &mut HeadlessGame) -> f32 {
    let world = game.app.world_mut();
    world
        .query_filtered::<&Transform, With<PlayerBody>>()
        .single(world)
        .expect("one player")
        .translation
        .x
        / H_WORLD_UNITS
}

fn golem(game: &mut HeadlessGame, type_id: &str) -> (f32, bool, Color) {
    let world = game.app.world_mut();
    world
        .query::<(&EnemyBody, &Sprite)>()
        .iter(world)
        .find(|(enemy, _)| enemy.type_id == type_id && enemy.health > 0.0)
        .map(|(enemy, sprite)| (enemy.health, enemy.shut(), sprite.color))
        .expect("the golem stands in the hall")
}

/// Blind and deaf: the golems stand where they are put until struck.
fn unseeing(data: &mut GameData) {
    let detection = &mut data.enemies.detection;
    detection.range_h = 0.0;
    detection.behind_range_h = 0.0;
    detection.hearing_range_h = 0.0;
}

#[test]
fn a_geode_is_shut_and_only_hit_while_it_opens_to_throw() {
    let mut game = golem_hall(
        "",
        "  - { type_id: geode, position_h: { x: 5.2, y: 1 }, facing: left }",
        |data| {
            unseeing(data);
            data.enemies.damage_triggers_combat = false;
            let geode = data.enemies.types.get_mut("geode").expect("the geode");
            geode.patrol_h = Some(0.0);
        },
    );
    let (full, shut, color) = golem(&mut game, "geode");
    assert!(shut, "it stands shut");
    assert_ne!(color, Color::WHITE, "and is drawn dimmed so");
    for _ in 0..4 {
        game.tap(KeyCode::KeyJ);
        game.run_seconds(0.3);
    }
    assert_eq!(golem(&mut game, "geode").0, full, "blows glance off it");

    // Woken and kept close, it opens to throw: struck then, it is hit.
    {
        let world = game.app.world_mut();
        for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
            enemy.engaged = true;
            enemy.preferred_distance_h = Some(1.0);
        }
        let mut data = world.resource_mut::<GameData>();
        let geode = data.enemies.types.get_mut("geode").expect("the geode");
        geode.backs_away_within_h = None;
    }
    let mut opened = false;
    for _ in 0..600 {
        let (health, shut, color) = golem(&mut game, "geode");
        if health < full {
            break;
        }
        if !shut {
            opened = true;
            assert_eq!(color, Color::WHITE, "drawn in its own colours while open");
        }
        game.key(
            KeyCode::KeyJ,
            if shut {
                ButtonState::Released
            } else {
                ButtonState::Pressed
            },
        );
        game.run_seconds(1.0 / 60.0);
    }
    game.key(KeyCode::KeyJ, ButtonState::Released);
    assert!(opened, "it opens to throw");
    assert!(
        golem(&mut game, "geode").0 < full,
        "and is hit while it stands open"
    );
}

#[test]
fn an_anvils_slam_brings_rocks_down_around_the_player_each_marked_first() {
    let mut game = golem_hall(
        "",
        "  - { type_id: anvil, position_h: { x: 6.5, y: 1 }, facing: left }",
        |_| {},
    );
    let mut drops = Vec::new();
    for _ in 0..600 {
        game.run_seconds(1.0 / 60.0);
        let world = game.app.world_mut();
        drops = world
            .query_filtered::<&Transform, With<RainDrop>>()
            .iter(world)
            .map(|transform| transform.translation.x / H_WORLD_UNITS)
            .collect();
        if !drops.is_empty() {
            break;
        }
    }
    assert_eq!(
        drops.len(),
        3,
        "the slam shakes three rocks loose: {drops:?}"
    );
    let hero = hero_x_h(&mut game);
    assert!(
        drops.iter().any(|x| (x - hero).abs() < 0.6),
        "one right over the player at {hero}: {drops:?}"
    );
    // Each is marked before it lands, and the room goes on without them.
    game.run_seconds(0.2);
    let world = game.app.world_mut();
    assert_eq!(world.query::<&RainDrop>().iter(world).count(), 3);
    game.run_seconds(1.5);
    let world = game.app.world_mut();
    assert_eq!(world.query::<&RainDrop>().iter(world).count(), 0);
}

#[test]
fn a_knappers_shrapnel_that_misses_sticks_in_the_floor_and_cuts_until_it_goes() {
    let mut game = golem_hall(
        "",
        "  - { type_id: knapper, position_h: { x: 9, y: 1 }, facing: left }",
        |_| {},
    );
    let health = game.session().health;
    // The flake thrown, the player runs out from under it.
    let mut thrown = false;
    for _ in 0..600 {
        game.run_seconds(1.0 / 60.0);
        let world = game.app.world_mut();
        if world
            .query::<&CombatProjectile>()
            .iter(world)
            .next()
            .is_some()
        {
            thrown = true;
            break;
        }
    }
    assert!(thrown, "the knapper throws its shrapnel");
    let thrown_at = hero_x_h(&mut game);
    game.key(KeyCode::KeyA, ButtonState::Pressed);
    let mut stuck = None;
    for _ in 0..120 {
        game.run_seconds(1.0 / 60.0);
        let world = game.app.world_mut();
        stuck = world
            .query_filtered::<&Transform, With<StuckShot>>()
            .iter(world)
            .next()
            .map(|transform| transform.translation.truncate() / H_WORLD_UNITS);
        if stuck.is_some() {
            break;
        }
    }
    game.key(KeyCode::KeyA, ButtonState::Released);
    let stuck = stuck.expect("the flake that missed sticks where it struck");
    assert_eq!(game.session().health, health, "it missed");
    assert!(
        (stuck.y - 1.0).abs() < 0.4 && (stuck.x - thrown_at).abs() < 1.5,
        "in the floor where the player stood: {stuck} (they were at {thrown_at})"
    );
    // Walked back into, it cuts.
    {
        let world = game.app.world_mut();
        for mut transform in world
            .query_filtered::<&mut Transform, With<PlayerBody>>()
            .iter_mut(world)
        {
            transform.translation.x = stuck.x * H_WORLD_UNITS;
        }
    }
    game.run_seconds(0.1);
    assert!(
        game.session().health < health,
        "and cuts whoever touches it"
    );
    game.run_seconds(4.0);
    let world = game.app.world_mut();
    assert!(
        world.query::<&StuckShot>().iter(world).count() <= 1,
        "then blinks out, leaving only what was thrown since"
    );
}

#[test]
fn a_splinter_drops_on_the_player_from_a_wall() {
    // A pillar the splinter stands on top of, the player beside its foot.
    let mut game = golem_hall(
        "  - { material: sci_fi_riveted_wall, rect_h: { x: 10, y: 1, width: 2, height: 5 } }",
        "  - { type_id: splinter, position_h: { x: 11, y: 6 }, facing: left }",
        |_| {},
    );
    {
        let world = game.app.world_mut();
        for mut transform in world
            .query_filtered::<&mut Transform, With<PlayerBody>>()
            .iter_mut(world)
        {
            transform.translation.x = 8.0 * H_WORLD_UNITS;
        }
        for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
            enemy.engaged = true;
        }
    }
    let health = game.session().health;
    let mut from_the_wall = false;
    for _ in 0..900 {
        game.run_seconds(1.0 / 60.0);
        let world = game.app.world_mut();
        from_the_wall |= world
            .query::<&EnemyBody>()
            .iter(world)
            .any(|enemy| enemy.windup_remaining > 0.0 && enemy.clinging && enemy.up.y < 0.7);
        if game.session().health < health {
            break;
        }
    }
    assert!(
        from_the_wall,
        "it winds up its drop held to the pillar's side"
    );
    assert!(
        game.session().health < health,
        "and comes down on the player"
    );
}

#[test]
fn an_ember_golem_goes_off_where_it_falls_and_catches_whoever_stays() {
    let mut game = golem_hall(
        "",
        "  - { type_id: ember_anvil, position_h: { x: 5.6, y: 1 }, facing: left }
  - { type_id: knapper, position_h: { x: 26, y: 1 }, facing: left }",
        |data| {
            unseeing(data);
            data.enemies.damage_triggers_combat = false;
            for type_id in ["ember_anvil", "knapper"] {
                data.enemies.types.get_mut(type_id).expect("golem").patrol_h = Some(0.0);
            }
        },
    );
    {
        let world = game.app.world_mut();
        for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
            if enemy.type_id == "ember_anvil" {
                enemy.health = 1.0;
            }
        }
    }
    let health = game.session().health;
    let mut lit = false;
    for _ in 0..10 {
        game.tap(KeyCode::KeyJ);
        game.run_seconds(0.1);
        let world = game.app.world_mut();
        if world.query::<&DeathBlast>().iter(world).next().is_some() {
            lit = true;
            break;
        }
    }
    assert!(lit, "its fuse is lit where it falls");
    assert_eq!(game.session().health, health, "and burns a while first");
    game.run_seconds(1.3);
    let world = game.app.world_mut();
    assert_eq!(
        world.query::<&DeathBlast>().iter(world).count(),
        0,
        "then it goes off"
    );
    assert!(
        game.session().health < health,
        "catching the player still by it"
    );
}
