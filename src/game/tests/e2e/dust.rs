use super::*;
use crate::game::{combat::Wisp, player::Veins};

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
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .playtest
        .infinite_health = true;
    game
}

fn dust(game: &HeadlessGame) -> f32 {
    game.session().dust
}

fn set_dust(game: &mut HeadlessGame, dust: f32) {
    game.app.world_mut().resource_mut::<RunSession>().dust = dust;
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

/// The dust held shows on the body, a stage of the veins for each quarter,
/// on the frame the body stands on.
#[test]
fn the_dust_held_spreads_over_the_body_as_veins() {
    let mut game = in_the_hall();
    let veins = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        let (body, clip) = world
            .query_filtered::<(&Sprite, &AnimatedSprite), With<PlayerBody>>()
            .single(world)
            .map(|(body, clip)| (body.clone(), clip.sheet.clone()))
            .expect("one hero");
        let worn = world
            .query_filtered::<&Sprite, With<Veins>>()
            .iter(world)
            .next()
            .cloned()?;
        let frame = |sprite: &Sprite| sprite.texture_atlas.as_ref().map(|atlas| atlas.index);
        assert_eq!(frame(&worn), frame(&body), "frame for frame");
        let layout = worn.texture_atlas.map(|atlas| atlas.layout);
        let sheets = &world.resource::<SpriteSheets>().0;
        (1..=4).find(|stage| {
            sheets
                .get(&format!("{clip}_veins_{stage}"))
                .is_some_and(|sheet| Some(&sheet.layout) == layout.as_ref())
        })
    };
    game.run_seconds(0.1);
    assert_eq!(veins(&mut game), None, "none without any dust");
    for (held, stage) in [(10.0, 1), (45.0, 2), (70.0, 3), (100.0, 4)] {
        set_dust(&mut game, held);
        game.run_seconds(0.1);
        assert_eq!(veins(&mut game), Some(stage), "{held} held");
    }
    set_dust(&mut game, 0.0);
    game.run_seconds(0.1);
    assert_eq!(veins(&mut game), None);
}

#[test]
fn a_landed_blow_fills_the_dust() {
    let mut game = in_the_hall();
    assert_eq!(dust(&game), 0.0, "a run starts with no dust");
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.4);
    assert_eq!(
        dust(&game),
        game.data().weapon(None).dust.per_hit,
        "a landed hit pays its dust, once"
    );
}

#[test]
fn release_lets_every_whole_unit_go_and_keeps_what_fills_the_next() {
    let mut game = in_the_hall();
    let unit = game.data().gameplay.dust.unit;
    let mut session = game.app.world_mut().resource_mut::<RunSession>();
    session.dust_units = 3;
    session.dust = unit * 2.5;
    game.tap(KeyCode::KeyK);
    let mut released = false;
    for _ in 0..12 {
        game.run_seconds(1.0 / 60.0);
        let world = game.app.world_mut();
        released |= world
            .query::<&PlayerBody>()
            .single(world)
            .is_ok_and(|body| body.action == Some(PlayerAction::Release));
    }
    game.run_seconds(0.3);
    assert!(released, "the hero plays the release");
    let kills = game.data().gameplay.dust.gain.kill * 3.0;
    assert!(
        dust(&game) >= unit * 0.5 - 0.01 && dust(&game) <= unit * 0.5 + kills,
        "two units went and half a unit stayed: {} left",
        dust(&game)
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
fn a_release_with_less_than_a_unit_is_refused_and_attack_held_lets_nothing_go() {
    let mut game = in_the_hall();
    // Turned away from the enemy in reach, so a press of Attack lands
    // nothing.
    game.tap(KeyCode::KeyA);
    game.run_seconds(0.1);
    // Nobody to fight, so nothing pays or knocks dust out meanwhile.
    let world = game.app.world_mut();
    let bodies = world
        .query_filtered::<Entity, With<EnemyBody>>()
        .iter(world)
        .collect::<Vec<_>>();
    for body in bodies {
        world.despawn(body);
    }
    let unit = game.data().gameplay.dust.unit;
    set_dust(&mut game, unit * 0.9);
    game.tap(KeyCode::KeyK);
    game.run_seconds(0.3);
    // Attack held is Attack, nothing more.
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
    assert!(dust(&game) >= unit * 0.9 - 0.01, "nothing was spent");
}

#[test]
fn a_wound_knocks_dust_out_as_wisps_the_hero_can_take_back() {
    let mut game = in_the_hall();
    set_dust(&mut game, 80.0);
    game.hit_player(5.0);
    game.run_seconds(0.05);
    let lost = 80.0 * game.data().gameplay.dust.lost_share;
    assert!(
        (dust(&game) - (80.0 - lost)).abs() < 0.01,
        "a wound knocks out its share: {} left",
        dust(&game)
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
    assert!(!thrown.is_empty(), "the dust lost hangs as wisps");

    // Once they have hung a moment, touching one takes it back.
    game.run_seconds(0.5);
    let (_, at) = *wisps(&mut game).first().expect("the wisps still hang");
    let before = dust(&game);
    let world = game.app.world_mut();
    let mut player = world
        .query_filtered::<&mut Transform, With<PlayerBody>>()
        .single_mut(world)
        .expect("the player stands in the hall");
    player.translation = at;
    game.run_seconds(0.05);
    assert!(dust(&game) > before, "a wisp touched is taken back");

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
fn a_dash_through_a_shot_pays_dust_once() {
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
        dust(&game),
        game.data().gameplay.dust.gain.dodge,
        "the dash through it paid its dust"
    );
}

#[test]
fn a_technique_spends_its_dust_and_is_refused_without_it() {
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
    assert_eq!(hooks(&mut game), 0, "no dust, no Grab");

    let cost = game.data().gameplay.dust.costs.grab;
    set_dust(&mut game, cost);
    game.tap(KeyCode::KeyU);
    game.run_seconds(0.05);
    assert_eq!(hooks(&mut game), 1, "with enough dust it is thrown");
    assert!(dust(&game) < cost, "and spends it: {} left", dust(&game));
}

#[test]
fn a_boss_drops_a_shard_the_bonus_waits_for() {
    use crate::game::{bonus_pickup::BonusPickup, boss_drops::BossDrop};
    let mut game = HeadlessGame::with_copied_data();
    game.start_run();
    // The run's first room stands where the chapter's boss room does.
    let boss_place = usize::from(game.data().gameplay.room_flow.chapter_rooms_played);
    let mut session = game.app.world_mut().resource_mut::<RunSession>();
    session.room_order.swap(1, boss_place);
    session.place = u16::try_from(boss_place).expect("a place in the run");
    let shards = game.save().slot().shards;
    game.defeat_enemies();
    game.run_seconds(1.5);
    let drops = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Transform, With<BossDrop>>()
            .iter(world)
            .map(|transform| transform.translation)
            .collect::<Vec<_>>()
    };
    let bonus_items = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world.query::<&BonusPickup>().iter(world).count()
    };
    let lying = drops(&mut game);
    assert_eq!(lying.len(), 1, "a shard falls");
    assert_eq!(bonus_items(&mut game), 0, "the bonus waits for it");
    for at in lying {
        let world = game.app.world_mut();
        world
            .query_filtered::<&mut Transform, With<PlayerBody>>()
            .single_mut(world)
            .expect("the player stands in the room")
            .translation = at;
        game.run_seconds(0.1);
        assert_eq!(drops(&mut game).len(), 1, "walking onto it takes nothing");
        game.tap(KeyCode::KeyE);
    }
    assert!(drops(&mut game).is_empty(), "it is picked up with Interact");
    assert_eq!(game.save().slot().shards, shards + 1);
    game.run_seconds(1.5);
    assert_eq!(bonus_items(&mut game), 1, "then the bonus is laid out");
}

/// The hero's shed flecks, each across from the hero's middle (in H, + ahead
/// of a hero facing right).
fn flecks_off_the_hero(game: &mut HeadlessGame) -> Vec<f32> {
    let world = game.app.world_mut();
    let hero = world
        .query_filtered::<&Transform, With<PlayerBody>>()
        .single(world)
        .expect("the hero is in the room")
        .translation
        .x;
    world
        .query_filtered::<&Transform, With<crate::game::combat::Fleck>>()
        .iter(world)
        .map(|transform| (transform.translation.x - hero) / H_WORLD_UNITS)
        .collect()
}

#[test]
fn held_dust_leaves_the_hero_every_way_standing_or_running() {
    const FIELD: &str = "
room_id: 1
size: { width_h: 40, height_h: 13.5 }
player_spawn: { x_h: 4, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 40, height: 1 } }
enemy_spawns:
  - { type_id: heavy_unit, position_h: { x: 38, y: 1 } }
bonus: { x_h: 36, y_h: 1 }
";
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") =
        yaml_serde::from_str(FIELD).expect("the field should parse");
    game.start_run();
    let unit = game.data().gameplay.dust.unit;
    set_dust(&mut game, unit * 0.9);

    game.run_seconds(1.0);
    let still = flecks_off_the_hero(&mut game);
    assert!(
        still.iter().any(|&x| x < -0.3) && still.iter().any(|&x| x > 0.3),
        "standing, the dust leaves the hero on both sides: {still:?}"
    );

    game.key(KeyCode::KeyD, ButtonState::Pressed);
    // long enough for every fleck shed standing to have gone
    game.run_seconds(1.6);
    let running = flecks_off_the_hero(&mut game);
    game.key(KeyCode::KeyD, ButtonState::Released);
    assert!(
        running.iter().any(|&x| x > 0.3),
        "running, the dust still leaves the hero ahead too: {running:?}"
    );
}
