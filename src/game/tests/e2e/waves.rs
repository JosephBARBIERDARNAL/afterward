use super::*;
use crate::game::combat::Hazard;

/// A small hall of its own, so the scenario survives edits to the authored
/// rooms: one enemy standing there as it opens, one more in each later wave.
const HALL: &str = "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: blade_unit, position_h: { x: 18, y: 1 } }
  - { type_id: catto, position_h: { x: 20, y: 1 }, wave: 1 }
  - { type_id: mad_ghost, position_h: { x: 21, y: 1 }, wave: 2 }
bonus: { x_h: 20, y_h: 1 }
";

#[test]
fn a_room_sends_its_waves_in_one_after_the_other_and_is_only_cleared_after_the_last() {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        *data.rooms.get_mut(&1).expect("room 1 should exist") =
            yaml_serde::from_str(HALL).expect("the hall should parse");
        // The waves are what this scenario is about, so neither roll a
        // wave makes is left to the seed: armor and the stronger type are
        // drawn from the same stream the room order is, and a chapter
        // added to the game moves every draw after it along.
        data.gameplay.room_flow.enemy_rolls.armor = Vec::new();
        data.gameplay.room_flow.enemy_rolls.stronger = 0.0;
    }
    game.start_run();
    assert_eq!(game.enemies().len(), 1, "only the first wave stands there");

    let living = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<&EnemyBody>()
            .iter(world)
            .filter(|enemy| enemy.health > 0.0)
            .map(|enemy| (enemy.type_id.to_string(), enemy.engaged, enemy.armor))
            .collect::<Vec<_>>()
    };
    let kill_everyone = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
            enemy.health = 0.0;
        }
    };

    kill_everyone(&mut game);
    game.run_seconds(2.0);
    assert_eq!(
        game.screen(),
        GameScreen::Playing,
        "a wave is still to come"
    );
    assert!(!game.session().room_cleared);
    assert_eq!(
        living(&mut game),
        [(String::from("catto"), false, 0)],
        "the second wave arrives unaware of a player out of its sight"
    );

    kill_everyone(&mut game);
    game.run_seconds(2.0);
    assert_eq!(
        living(&mut game),
        [(String::from("mad_ghost"), false, 0)],
        "the third wave arrives unaware too, and unarmored: armor is rolled, not given"
    );

    kill_everyone(&mut game);
    game.wait_for_the_clear(1.0);
    assert_eq!(
        game.save().slot().rooms_cleared.get(&1),
        Some(&1),
        "the room cleared counts towards how far chapter 1 was played"
    );
    assert!(
        game.session().flawless,
        "nothing touched the player, and the room says so"
    );

    // Choosing the bonus opens the way on.
    game.take_bonus();
    game.choose_bonus(0);
    game.wait_for_screen(GameScreen::Playing, 3.0);
    game.run_seconds(0.1);
    assert!(game.session().way_open);
}

#[test]
fn a_patch_that_burns_warns_first_and_a_hit_ends_the_untouched_room() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.give_up_every_bonus();
    let health = game.session().health;
    assert!(game.session().untouched);
    let world = game.app.world_mut();
    let player = world
        .query_filtered::<&Transform, With<PlayerBody>>()
        .single(world)
        .expect("the player stands in the room")
        .translation
        .truncate();
    world.spawn((
        Flame {
            size: Vec2::splat(2.0 * H_WORLD_UNITS),
            heat: 0.0,
            burning: false,
        },
        Hazard {
            area: Rect::from_center_half_size(player, Vec2::splat(H_WORLD_UNITS)),
            damage: 10.0,
            arm_s: 0.5,
            burn_s: 0.3,
            elapsed_s: 0.0,
            cause: Cause::default(),
        },
    ));
    game.run_seconds(0.3);
    assert_eq!(game.session().health, health, "the warning costs nothing");
    game.run_seconds(0.4);
    assert!(game.session().health < health, "the burn does");
    assert!(!game.session().untouched);
    game.run_seconds(0.5);
    let world = game.app.world_mut();
    assert_eq!(
        world.query::<&Hazard>().iter(world).count(),
        0,
        "the patch goes once it has burned"
    );
}

#[test]
fn a_later_wave_comes_in_one_by_one_and_the_room_waits_for_the_last_of_it() {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        *data.rooms.get_mut(&1).expect("room 1 should exist") = yaml_serde::from_str(
            "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: blade_unit, position_h: { x: 18, y: 1 } }
  - { type_id: catto, position_h: { x: 16, y: 1 }, wave: 1 }
  - { type_id: catto, position_h: { x: 19, y: 1 }, wave: 1 }
  - { type_id: catto, position_h: { x: 22, y: 1 }, wave: 1 }
bonus: { x_h: 20, y_h: 1 }
",
        )
        .expect("the hall should parse");
        data.gameplay.room_flow.enemy_rolls.armor = Vec::new();
        data.gameplay.room_flow.enemy_rolls.stronger = 0.0;
    }
    game.start_run();
    let (delay_s, gap_min_s, gap_max_s) = {
        let waves = &game.data().gameplay.room_flow.waves;
        (
            waves.delay_s,
            waves.arrive_gap_min_s,
            waves.arrive_gap_max_s,
        )
    };
    let bodies = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<Entity, With<EnemyBody>>()
            .iter(world)
            .collect::<BTreeSet<_>>()
    };
    let kill_everyone = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
            enemy.health = 0.0;
        }
    };
    kill_everyone(&mut game);

    // When each of the wave comes in, as the frames go by.
    let mut seen = bodies(&mut game);
    let mut arrived_at = Vec::new();
    let mut elapsed_s = 0.0;
    while elapsed_s < delay_s + 2.0 * gap_max_s + 0.5 {
        game.app.update();
        elapsed_s += FRAME_S;
        for body in bodies(&mut game) {
            if seen.insert(body) {
                arrived_at.push(elapsed_s);
            }
        }
        // The first to come is put straight down: the room still waits
        // for the rest of its wave.
        if arrived_at.len() == 1 && !game.session().arrivals.is_empty() {
            kill_everyone(&mut game);
            assert!(!game.session().room_cleared, "the wave is not all in yet");
        }
    }
    assert_eq!(
        arrived_at.len(),
        3,
        "the whole wave came in: {arrived_at:?}"
    );
    let first = *arrived_at.first().expect("one came in");
    assert!(
        first <= delay_s + 0.1,
        "the first comes in a breath after the last went down: {arrived_at:?}"
    );
    for gap in arrived_at
        .iter()
        .zip(arrived_at.iter().skip(1))
        .map(|(before, after)| after - before)
    {
        assert!(
            gap >= gap_min_s - 0.05 && gap <= gap_max_s + 0.05,
            "each comes a gap after the one before: {arrived_at:?}"
        );
    }
    assert!(!game.session().room_cleared);
    kill_everyone(&mut game);
    game.wait_for_the_clear(1.0);
}
