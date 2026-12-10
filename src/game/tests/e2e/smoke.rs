use super::*;
use crate::game::combat::Wisp;

/// A hall of its own: one enemy within a hit's reach of the spawn and one
/// just behind the player, both within a Release's reach, and one far off.
const HALL: &str = "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 4, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: heavy_unit, position_h: { x: 4.9, y: 1 } }
  - { type_id: heavy_unit, position_h: { x: 2.5, y: 1 } }
  - { type_id: heavy_unit, position_h: { x: 16, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
";

/// The game in `HALL`, with no armor to soak what is measured and nothing
/// owned, the player unhurt by what they do not mean to test.
fn in_the_hall() -> HeadlessGame {
    let mut game = HeadlessGame::new();
    let mut data = game.app.world_mut().resource_mut::<GameData>();
    data.gameplay.room_flow.enemy_rolls.armor.clear();
    *data.rooms.get_mut(&1).expect("room 1 should exist") =
        yaml_serde::from_str(HALL).expect("the hall should parse");
    game.start_run();
    game.give_up_every_bonus();
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .playtest
        .infinite_health = true;
    game
}

fn smoke(game: &HeadlessGame) -> f32 {
    game.session().smoke
}

fn set_smoke(game: &mut HeadlessGame, smoke: f32) {
    game.app.world_mut().resource_mut::<RunSession>().smoke = smoke;
}

/// The enemies' health, nearest the spawn's left first.
fn health_by_place(game: &mut HeadlessGame) -> Vec<(f32, f32, f32)> {
    let world = game.app.world_mut();
    let mut found = world
        .query::<(&EnemyBody, &Transform)>()
        .iter(world)
        .map(|(enemy, transform)| (transform.translation.x, enemy.health, enemy.max_health))
        .collect::<Vec<_>>();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
}

#[test]
fn a_landed_blow_fills_the_smoke() {
    let mut game = in_the_hall();
    assert_eq!(smoke(&game), 0.0, "a run starts with no smoke");
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.4);
    assert_eq!(
        smoke(&game),
        game.data().gameplay.smoke.gain.hit,
        "a landed hit pays its smoke, once"
    );
}

#[test]
fn holding_attack_lets_all_the_smoke_go_around_the_hero() {
    let mut game = in_the_hall();
    set_smoke(&mut game, 100.0);
    game.key(KeyCode::KeyJ, ButtonState::Pressed);
    let mut released = false;
    for _ in 0..30 {
        game.run_seconds(1.0 / 60.0);
        let world = game.app.world_mut();
        released |= world
            .query::<&PlayerBody>()
            .single(world)
            .is_ok_and(|body| body.action == Some(PlayerAction::Release));
    }
    game.key(KeyCode::KeyJ, ButtonState::Released);
    game.run_seconds(0.3);
    assert!(released, "the hero plays the release");
    assert!(
        smoke(&game) < game.data().gameplay.smoke.gain.kill,
        "everything held went: {} left",
        smoke(&game)
    );
    let [
        (_, behind, behind_max),
        (_, ahead, ahead_max),
        (_, far, far_max),
    ] = <[_; 3]>::try_from(health_by_place(&mut game)).expect("three enemies stand in the hall");
    assert!(behind < behind_max, "the wave reaches behind the hero");
    assert!(ahead < ahead_max, "and ahead of them");
    assert_eq!(far, far_max, "but not across the hall");
}

#[test]
fn a_release_with_too_little_smoke_is_refused() {
    let mut game = in_the_hall();
    // Turned away from the enemy in reach, so the press lands nothing.
    game.tap(KeyCode::KeyA);
    game.run_seconds(0.1);
    set_smoke(&mut game, 10.0);
    game.key(KeyCode::KeyJ, ButtonState::Pressed);
    game.run_seconds(0.6);
    game.key(KeyCode::KeyJ, ButtonState::Released);
    let world = game.app.world_mut();
    let action = world
        .query::<&PlayerBody>()
        .single(world)
        .expect("the player stands in the hall")
        .action;
    assert_ne!(action, Some(PlayerAction::Release));
    assert!(smoke(&game) >= 10.0, "nothing was spent");
}

#[test]
fn a_wound_knocks_smoke_out_as_wisps_the_hero_can_take_back() {
    let mut game = in_the_hall();
    set_smoke(&mut game, 80.0);
    game.hit_player(5.0);
    game.run_seconds(0.05);
    let lost = 80.0 * game.data().gameplay.smoke.lost_share;
    assert!(
        (smoke(&game) - (80.0 - lost)).abs() < 0.01,
        "a wound knocks out its share: {} left",
        smoke(&game)
    );
    let wisps = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<(Entity, &Transform), With<Wisp>>()
            .iter(world)
            .map(|(entity, transform)| (entity, transform.translation))
            .collect::<Vec<_>>()
    };
    let thrown = wisps(&mut game);
    assert!(!thrown.is_empty(), "the smoke lost hangs as wisps");

    // Once they have hung a moment, touching one takes it back.
    game.run_seconds(0.5);
    let (_, at) = *wisps(&mut game).first().expect("the wisps still hang");
    let before = smoke(&game);
    let world = game.app.world_mut();
    let mut player = world
        .query_filtered::<&mut Transform, With<PlayerBody>>()
        .single_mut(world)
        .expect("the player stands in the hall");
    player.translation = at;
    game.run_seconds(0.05);
    assert!(smoke(&game) > before, "a wisp touched is taken back");

    // The rest fade if they are left (the enemies may knock out more).
    game.run_seconds(3.0);
    let left = wisps(&mut game);
    assert!(
        thrown
            .iter()
            .all(|(entity, _)| left.iter().all(|(other, _)| other != entity)),
        "the wisps left fade away"
    );
}

#[test]
fn a_dash_through_a_shot_pays_smoke_once() {
    let mut game = in_the_hall();
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .playtest
        .infinite_health = false;
    let health = game.session().health;
    game.tap(KeyCode::KeyL);
    game.run_seconds(0.05);
    game.hit_player(5.0);
    game.run_seconds(0.4);
    assert_eq!(
        game.session().health,
        health,
        "the dash carried them through"
    );
    assert_eq!(
        smoke(&game),
        game.data().gameplay.smoke.gain.dodge,
        "the dash through it paid its smoke"
    );
}

#[test]
fn a_technique_spends_its_smoke_and_is_refused_without_it() {
    let mut game = in_the_hall();
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .owned_bonuses = vec![BonusPick::new("grab", BonusRarity::Epic)];
    let hooks = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<&crate::game::combat::grab_hook::GrabHook>()
            .iter(world)
            .count()
    };
    game.tap(KeyCode::KeyU);
    game.run_seconds(0.05);
    assert_eq!(hooks(&mut game), 0, "no smoke, no Grab");

    let cost = game.data().gameplay.smoke.costs.grab;
    set_smoke(&mut game, cost);
    game.tap(KeyCode::KeyU);
    game.run_seconds(0.05);
    assert_eq!(hooks(&mut game), 1, "with enough smoke it is thrown");
    assert!(smoke(&game) < cost, "and spends it: {} left", smoke(&game));
}

#[test]
fn discharge_throws_an_arc_for_the_smoke_a_technique_spends() {
    let mut game = in_the_hall();
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .owned_bonuses = vec![
        BonusPick::new("grab", BonusRarity::Epic),
        BonusPick::new("discharge", BonusRarity::Uncommon),
    ];
    let cost = game.data().gameplay.smoke.costs.grab;
    set_smoke(&mut game, cost);
    // The Grab hauls the enemy ahead; the arc finds the one behind.
    game.tap(KeyCode::KeyU);
    game.run_seconds(0.3);
    let [(_, behind, behind_max), ..] =
        <[_; 3]>::try_from(health_by_place(&mut game)).expect("three enemies stand in the hall");
    assert!(behind < behind_max, "the arc wounds the enemy behind");
}

#[test]
fn breath_heals_the_hero_as_a_release_goes() {
    let mut game = in_the_hall();
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .owned_bonuses = vec![BonusPick::new("breath", BonusRarity::Epic)];
    let mut session = game.app.world_mut().resource_mut::<RunSession>();
    session.health = 50.0;
    session.smoke = 100.0;
    game.key(KeyCode::KeyJ, ButtonState::Pressed);
    game.run_seconds(0.5);
    game.key(KeyCode::KeyJ, ButtonState::Released);
    game.run_seconds(0.1);
    assert!(
        game.session().health > 50.0,
        "the release healed: {}",
        game.session().health
    );
}
