//! The run's weapon (`config/weapons.yaml`) and each of its moves, played
//! with Hands, the first weapon.

use super::*;
use crate::{
    data::{BonusTrigger, MoveSlot},
    game::player::Thrown,
};

/// A hall of its own with one enemy standing within a hit's reach of the
/// spawn.
const HALL: &str = "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 4, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: blade_unit, position_h: { x: 4.9, y: 1 }, facing: left }
bonus: { x_h: 20, y_h: 1 }
";

/// The game in `HALL`, holding no bonus, with the hero beyond harm and the
/// enemy a sparring partner: no armor, health to spare, and no attack.
fn in_the_hall() -> HeadlessGame {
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
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .playtest
        .infinite_health = true;
    let world = game.app.world_mut();
    for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
        enemy.armor = 0;
        enemy.max_health = 10_000.0;
        enemy.health = 10_000.0;
        enemy.attack_cooldown = 1_000.0;
    }
    game
}

/// The enemy's health.
fn health(game: &mut HeadlessGame) -> f32 {
    let world = game.app.world_mut();
    world
        .query::<&EnemyBody>()
        .iter(world)
        .next()
        .expect("the enemy stands")
        .health
}

fn hero(game: &mut HeadlessGame) -> &PlayerBody {
    let world = game.app.world_mut();
    world
        .query::<&PlayerBody>()
        .single(world)
        .expect("one hero")
}

/// Plays `seconds`, adding to `thrown` every blow thrown on the way, in
/// order.
fn gather_blows(game: &mut HeadlessGame, seconds: f32, thrown: &mut Vec<Thrown>) {
    for _ in 0..usize::try_from((seconds / FRAME_S).ceil() as i64).unwrap_or(0) {
        game.app.update();
        if let Some(strike) = hero(game).strike
            && thrown.last() != Some(&strike.thrown)
        {
            thrown.push(strike.thrown);
        }
    }
}

/// Plays `seconds`, gathering every blow thrown on the way, in order.
fn blows_thrown(game: &mut HeadlessGame, seconds: f32) -> Vec<Thrown> {
    let mut thrown = Vec::new();
    gather_blows(game, seconds, &mut thrown);
    thrown
}

#[test]
fn attack_throws_the_weapons_combo_in_order_and_each_blow_lands() {
    let mut game = in_the_hall();
    let steps = game
        .data()
        .weapon(None)
        .attack
        .steps
        .iter()
        .map(|step| step.damage)
        .collect::<Vec<_>>();
    let before = health(&mut game);
    let mut thrown = Vec::new();
    for _ in &steps {
        game.key(KeyCode::KeyJ, ButtonState::Pressed);
        gather_blows(&mut game, FRAME_S, &mut thrown);
        game.key(KeyCode::KeyJ, ButtonState::Released);
        gather_blows(&mut game, 0.3, &mut thrown);
    }
    assert_eq!(
        thrown,
        (0..steps.len())
            .map(|step| Thrown::Attack { air: false, step })
            .collect::<Vec<_>>(),
        "each press throws the combo's next blow"
    );
    let dealt = before - health(&mut game);
    assert!(
        (dealt - steps.iter().sum::<f32>()).abs() < 0.01,
        "every blow lands: dealt {dealt} of {steps:?}"
    );
}

#[test]
fn attack_in_mid_air_throws_the_air_combo() {
    let mut game = in_the_hall();
    let before = health(&mut game);
    game.tap(KeyCode::Space);
    game.tap(KeyCode::KeyJ);
    let thrown = blows_thrown(&mut game, 0.3);
    assert_eq!(
        thrown.first(),
        Some(&Thrown::Attack { air: true, step: 0 }),
        "Attack in mid-air throws the air combo's first blow"
    );
    assert!(health(&mut game) < before, "and it lands");
    // Back on the floor, the ground combo starts at its first blow.
    game.run_seconds(1.0);
    game.tap(KeyCode::KeyJ);
    assert_eq!(
        blows_thrown(&mut game, 0.1).first(),
        Some(&Thrown::Attack {
            air: false,
            step: 0
        })
    );
}

#[test]
fn attack_held_and_let_go_throws_the_heavy_a_rush_of_blows() {
    let mut game = in_the_hall();
    let (charge_s, rush, first) = {
        let weapon = game.data().weapon(None);
        (
            weapon.heavy.charge_s,
            weapon
                .heavy
                .blows
                .iter()
                .map(|blow| blow.damage)
                .collect::<Vec<_>>(),
            weapon.attack.steps.first().expect("a first blow").damage,
        )
    };
    // Let go before the charge: the press threw its Attack, and that is all.
    let before = health(&mut game);
    game.key(KeyCode::KeyJ, ButtonState::Pressed);
    let mut thrown = blows_thrown(&mut game, charge_s / 2.0);
    game.key(KeyCode::KeyJ, ButtonState::Released);
    gather_blows(&mut game, 1.0, &mut thrown);
    assert_eq!(
        thrown,
        [Thrown::Attack {
            air: false,
            step: 0
        }],
        "a short hold is only an Attack"
    );
    assert!((before - health(&mut game) - first).abs() < 0.01);

    // Held through the charge (the time a landed blow holds still not
    // counted), it flares; let go, the rush follows.
    game.run_seconds(1.0);
    let before = health(&mut game);
    game.key(KeyCode::KeyJ, ButtonState::Pressed);
    let mut thrown = blows_thrown(&mut game, charge_s + 0.2);
    game.key(KeyCode::KeyJ, ButtonState::Released);
    gather_blows(&mut game, 1.5, &mut thrown);
    let mut expected = vec![Thrown::Attack {
        air: false,
        step: 0,
    }];
    expected.extend((0..rush.len()).map(Thrown::Heavy));
    assert_eq!(
        thrown, expected,
        "the press's Attack, then every blow of the rush"
    );
    let dealt = before - health(&mut game);
    let total = first + rush.iter().sum::<f32>();
    assert!(
        (dealt - total).abs() < 0.01,
        "every blow lands: dealt {dealt} of {total}"
    );
    assert!(hero(&mut game).strike.is_none(), "and the rush ends");
}

#[test]
fn a_dash_cuts_the_heavy_short() {
    let mut game = in_the_hall();
    let charge_s = game.data().weapon(None).heavy.charge_s;
    game.key(KeyCode::KeyJ, ButtonState::Pressed);
    game.run_seconds(charge_s + 0.2);
    game.key(KeyCode::KeyJ, ButtonState::Released);
    let thrown = blows_thrown(&mut game, 0.08);
    assert_eq!(thrown.last(), Some(&Thrown::Heavy(0)));
    game.tap(KeyCode::KeyL);
    let thrown = blows_thrown(&mut game, 1.0);
    assert!(
        thrown.iter().all(|blow| *blow != Thrown::Heavy(2)),
        "the dash lets the rush go: {thrown:?}"
    );
}

#[test]
fn hands_cancel_a_blow_into_a_dash() {
    let mut game = in_the_hall();
    assert!(game.data().weapon(None).dash_cancels);
    game.tap(KeyCode::KeyJ);
    assert!(hero(&mut game).strike.is_some(), "a blow is in hand");
    game.tap(KeyCode::KeyL);
    game.app.update();
    let body = hero(&mut game);
    assert!(body.dash_s.is_some(), "the dash goes at once");
    assert!(body.strike.is_none(), "and lets the blow go");
}

#[test]
fn down_and_attack_in_mid_air_slam_from_the_start_and_break_the_floor() {
    let mut game = in_the_hall();
    let slam = game.data().weapon(None).slam.damage;
    assert_eq!(game.session().dust, 0.0, "with no dust to spend");
    let before = health(&mut game);
    game.tap(KeyCode::Space);
    game.run_seconds(0.25);
    game.key(KeyCode::KeyS, ButtonState::Pressed);
    game.key(KeyCode::KeyJ, ButtonState::Pressed);
    game.app.update();
    assert!(hero(&mut game).slamming, "Down + Attack in mid-air slams");
    game.key(KeyCode::KeyJ, ButtonState::Released);
    game.key(KeyCode::KeyS, ButtonState::Released);
    game.run_seconds(1.0);
    assert!(hero(&mut game).grounded);
    assert!(
        (before - health(&mut game) - slam).abs() < 0.01,
        "the floor breaks under the enemy beside the hero"
    );
}

#[test]
fn a_bonus_put_on_a_move_rides_only_that_moves_blows() {
    let mut game = in_the_hall();
    // Fire Fists, put on the Heavy for the test.
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        let fire_fists = data
            .bonuses
            .bonuses
            .iter_mut()
            .find(|bonus| bonus.id == "fire_fists")
            .expect("Fire Fists is in the pool");
        fire_fists.trigger = Some(BonusTrigger::Move(MoveSlot::Heavy));
    }
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .owned_bonuses = vec![BonusPick::new("fire_fists", BonusRarity::Common)];
    let burning = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<&EnemyBody>()
            .iter(world)
            .next()
            .expect("the enemy stands")
            .statuses
            .burning()
    };
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.3);
    assert!(!burning(&mut game), "the combo carries nothing");
    let charge_s = game.data().weapon(None).heavy.charge_s;
    game.run_seconds(1.0);
    game.key(KeyCode::KeyJ, ButtonState::Pressed);
    game.run_seconds(charge_s + 0.2);
    game.key(KeyCode::KeyJ, ButtonState::Released);
    game.run_seconds(0.3);
    assert!(burning(&mut game), "the Heavy carries the fire");
}

/// The game in `HALL` with the Axe in hand.
fn axe_in_the_hall() -> HeadlessGame {
    let mut game = in_the_hall();
    game.app.world_mut().resource_mut::<RunSession>().weapon =
        Some("axe".parse().expect("a weapon's name"));
    game
}

/// Attack held past the Heavy's charge, then let go, and `seconds` played.
fn charge_and_let_go(game: &mut HeadlessGame, seconds: f32) {
    let charge_s = game
        .data()
        .weapon(game.session().weapon.as_ref())
        .heavy
        .charge_s;
    game.key(KeyCode::KeyJ, ButtonState::Pressed);
    game.run_seconds(charge_s + 0.2);
    game.key(KeyCode::KeyJ, ButtonState::Released);
    game.run_seconds(seconds);
}

#[test]
fn the_axes_cleave_spends_all_the_dust_held_for_a_bigger_blow() {
    let mut game = axe_in_the_hall();
    let (chop, cleave, per_unit, per_hit) = {
        let axe = game.data().weapon(game.session().weapon.as_ref());
        (
            axe.attack.steps.first().expect("a chop").damage,
            axe.heavy.blows.last().expect("a cleave").damage,
            axe.heavy
                .spends_dust
                .as_ref()
                .expect("the Axe pours the dust into its cleave")
                .damage_per_unit,
            axe.dust.per_hit,
        )
    };
    let unit = game.data().gameplay.dust.unit;

    // With no dust but what the press's chop fills, the cleave pours in
    // only that.
    assert_eq!(game.session().dust, 0.0);
    let before = health(&mut game);
    charge_and_let_go(&mut game, 1.2);
    let dealt = before - health(&mut game);
    let poured = per_hit / unit * per_unit;
    assert!(
        (dealt - chop - cleave - poured).abs() < 0.01,
        "the chop, and the cleave {poured} harder: dealt {dealt}"
    );

    // Brimming, the cleave pours every bit of it in.
    game.run_seconds(1.0);
    let full = {
        let session = game.session();
        session.dust_capacity(game.data())
    };
    game.app.world_mut().resource_mut::<RunSession>().dust = full;
    let before = health(&mut game);
    charge_and_let_go(&mut game, 1.2);
    let dealt = before - health(&mut game);
    let poured = full / unit * per_unit;
    assert!(
        (dealt - chop - cleave - poured).abs() < 0.01,
        "the cleave lands {poured} harder: dealt {dealt}"
    );
    assert!(
        (game.session().dust - per_hit).abs() < 0.01,
        "all of it is spent, and the cleave's own hit fills the dust again: {}",
        game.session().dust
    );
}

#[test]
fn the_axes_cleave_strips_three_armor_layers_where_its_chop_strips_one() {
    let mut game = axe_in_the_hall();
    let armor = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<&EnemyBody>()
            .iter(world)
            .next()
            .expect("the enemy stands")
            .armor
    };
    {
        let world = game.app.world_mut();
        for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
            enemy.armor = 5;
        }
    }
    let before = health(&mut game);
    game.tap(KeyCode::KeyJ);
    game.run_seconds(1.0);
    assert_eq!(armor(&mut game), 4, "the chop strips one layer");
    charge_and_let_go(&mut game, 1.2);
    assert_eq!(
        armor(&mut game),
        0,
        "the press's chop strips one, the cleave the last three"
    );
    assert_eq!(health(&mut game), before, "the armor took every blow");
    game.run_seconds(1.0);
    game.tap(KeyCode::KeyJ);
    game.run_seconds(1.0);
    assert!(health(&mut game) < before, "bare, the chop bites");
}
