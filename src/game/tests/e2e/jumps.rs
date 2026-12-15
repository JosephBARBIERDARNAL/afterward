use super::*;

/// A hall with a high ceiling and no one in it, so the hero may jump freely.
const HALL: &str = "
room_id: 1
size: { width_h: 24, height_h: 20 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
";

/// Double Jump gives one leap in mid-air and Double Jump+ two in its place,
/// the upgrade standing in for the bonus rather than adding to it.
#[test]
fn triple_jump_gives_two_leaps_in_mid_air_where_double_jump_gives_one() {
    let leaps = |held: Vec<&str>| {
        let mut game = HeadlessGame::new();
        *game
            .app
            .world_mut()
            .resource_mut::<GameData>()
            .rooms
            .get_mut(&1)
            .expect("room 1 should exist") =
            yaml_serde::from_str(HALL).expect("the hall should parse");
        game.start_run();
        game.give_up_every_bonus();
        game.app
            .world_mut()
            .resource_mut::<RunSession>()
            .owned_bonuses = held
            .iter()
            .map(|id| BonusPick::new(id, BonusRarity::Epic))
            .collect();
        // More presses than any of them allows, so each one stops where its
        // own leaps run out rather than where the keys do.
        for _ in 0..4 {
            game.tap(KeyCode::Space);
            game.run_seconds(0.1);
        }
        let world = game.app.world_mut();
        world
            .query::<&PlayerBody>()
            .single(world)
            .expect("one player")
            .jumps_used
    };
    let takeoff = leaps(Vec::new());
    assert_eq!(
        leaps(vec!["double_jump"]),
        takeoff + 1,
        "Double Jump adds one leap in mid-air"
    );
    assert_eq!(
        leaps(vec!["double_jump", "triple_jump"]),
        takeoff + 2,
        "Double Jump+ stands in its place with two"
    );
}

/// The clips the hero plays over `frames` frames, each once in the order it came,
/// with the frame it came in on.
fn clips_over(game: &mut HeadlessGame, frames: usize) -> Vec<(String, usize)> {
    let mut seen: Vec<(String, usize)> = Vec::new();
    for _ in 0..frames {
        game.app.update();
        let world = game.app.world_mut();
        let shown = world
            .query_filtered::<&AnimatedSprite, With<PlayerBody>>()
            .single(world)
            .expect("one player");
        if seen.last().is_none_or(|(sheet, _)| *sheet != shown.sheet) {
            seen.push((shown.sheet.clone(), shown.frame));
        }
    }
    seen
}

/// Setting off from standing, the hero's dust trail grows out of the body
/// (`set_off`) before the jog takes over from where it left off; over the
/// top of a jump it swings from down to up (`apex`) before the fall.
#[test]
fn the_dust_trail_grows_setting_off_and_swings_over_the_top_of_a_jump() {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") = yaml_serde::from_str(HALL).expect("the hall should parse");
    game.start_run();
    game.give_up_every_bonus();
    game.run_seconds(0.5);

    game.key(KeyCode::KeyD, ButtonState::Pressed);
    let running = clips_over(&mut game, 36);
    game.key(KeyCode::KeyD, ButtonState::Released);
    let sheets: Vec<&str> = running.iter().map(|(sheet, _)| sheet.as_str()).collect();
    assert_eq!(
        sheets.first().copied(),
        Some("player_set_off"),
        "setting off from standing: {sheets:?}"
    );
    let (jog, first) = running
        .iter()
        .find(|(sheet, _)| sheet == "player_jog")
        .expect("the jog takes over");
    let set_off = game.data().player_animations.clips.set_off.frames;
    assert!(
        *first >= set_off,
        "{jog} plays on from where the set-off left it, not from its start: {first}"
    );

    game.run_seconds(0.6);
    game.key(KeyCode::Space, ButtonState::Pressed);
    let jumping = clips_over(&mut game, 84);
    game.key(KeyCode::Space, ButtonState::Released);
    let sheets: Vec<&str> = jumping.iter().map(|(sheet, _)| sheet.as_str()).collect();
    let order: Vec<Option<usize>> = ["player_jump", "player_apex", "player_descend"]
        .iter()
        .map(|clip| sheets.iter().position(|sheet| sheet == clip))
        .collect();
    assert!(
        order.iter().all(Option::is_some) && order.is_sorted(),
        "take-off, over the top, then the fall: {sheets:?}"
    );
}
