use super::*;
use crate::game::{combat::Hazard, entrances::InkPool};

#[test]
fn marsh_enemies_rise_from_ink_in_the_intro_and_in_later_waves() {
    let mut game = HeadlessGame::new();
    let room = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 32, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_green_edge, rect_h: { x: 0, y: 0, width: 32, height: 1 } }
enemy_spawns:
  - { slot: 1, position_h: { x: 24, y: 1 } }
  - { slot: 2, position_h: { x: 25, y: 1 }, wave: 1 }
  - { slot: 3, position_h: { x: 27, y: 1 }, wave: 1 }
  - { slot: 4, position_h: { x: 29, y: 1 }, wave: 1 }
bonus: { x_h: 28, y_h: 1 }
",
    )
    .expect("inline marsh hall");
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.rooms.insert(1, room);
        data.gameplay.room_flow.enemy_rolls.stronger = 0.0;
    }
    game.app.insert_resource(StartRoom {
        room_id: 0,
        chapter_id: 3,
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
        chapter_id: 3,
    };
    // The run is planned to its end: the last chapter has no boss room of
    // its own, so it reuses one of the authored arenas, drawn at random.
    assert!(
        game.session()
            .room_order
            .last()
            .is_some_and(|room| [901, 902, 903].contains(&room.room_id)),
        "the run ends on a playable boss arena: {:?}",
        game.session().room_order.last()
    );
    game.put_on_the_mask();
    game.wait_for_screen(GameScreen::RoomIntro, 8.0);
    let pools = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Transform, With<InkPool>>()
            .iter(world)
            .map(|transform| transform.scale.x)
            .collect::<Vec<_>>()
    };
    for _ in 0..300 {
        if !pools(&mut game).is_empty() {
            break;
        }
        game.app.update();
    }
    let first = pools(&mut game);
    assert_eq!(first.len(), 1, "one ink pool precedes the first enemy");
    game.run_seconds(0.05);
    assert!(
        pools(&mut game)
            .first()
            .is_some_and(|width| *width > *first.first().expect("one pool")),
        "the ink spreads"
    );
    game.wait_for_screen(GameScreen::Playing, 5.0);
    assert!(
        pools(&mut game).is_empty(),
        "the ink leaves no entity behind"
    );
    assert_eq!(game.enemies().len(), 1);
    {
        let world = game.app.world_mut();
        for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
            assert_eq!(enemy.type_id, "jade_swordsman");
            enemy.health = 0.0;
        }
    }
    let mut seen = 0;
    for _ in 0..300 {
        seen = seen.max(pools(&mut game).len());
        game.app.update();
        if seen > 0 && pools(&mut game).is_empty() {
            break;
        }
    }
    assert_eq!(seen, 3, "all three later arrivals receive an ink pool");
    let world = game.app.world_mut();
    let types = world
        .query::<&EnemyBody>()
        .iter(world)
        .filter(|enemy| enemy.health > 0.0)
        .map(|enemy| enemy.type_id.to_string())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        types,
        ["crimson_duelist", "hooded_warden", "reed_stilt"]
            .map(String::from)
            .into()
    );
}

#[test]
fn the_warden_walks_the_floor_summons_spirits_and_casts_orbs() {
    let mut game = HeadlessGame::new();
    let room = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_green_edge, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: hooded_warden, position_h: { x: 10, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
",
    )
    .expect("inline warden hall");
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .insert(1, room);
    game.start_run();
    let mut spirit = false;
    let mut orb = false;
    let mut stood = false;
    for _ in 0..600 {
        let world = game.app.world_mut();
        spirit |= world.query::<&Hazard>().iter(world).next().is_some();
        orb |= world
            .query::<&CombatProjectile>()
            .iter(world)
            .any(|shot| shot.velocity_x != 0.0);
        let enemy = world
            .query::<&EnemyBody>()
            .single(world)
            .expect("one warden");
        if enemy.grounded {
            stood = true;
            assert!(
                ((enemy.home_y - enemy.feet_offset) / H_WORLD_UNITS - 1.0).abs() < 0.01,
                "the robe hangs down to the floor it stands on"
            );
        }
        if spirit && orb {
            break;
        }
        game.app.update();
    }
    assert!(stood, "the warden comes down onto the floor");
    assert!(spirit, "the warden summons a spirit hazard");
    assert!(orb, "then casts its orb");
}

#[test]
fn clearing_the_marsh_boss_awards_its_shard_and_continues_the_run() {
    let mut game = HeadlessGame::new();
    let room = yaml_serde::from_str(
        "
room_id: 903
playable: true
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_green_edge, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { slot: boss, position_h: { x: 18, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
",
    )
    .expect("inline marsh boss hall");
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .insert(903, room);
    game.app.insert_resource(StartRoom::new(903));
    game.begin_run();
    let max_health = game.session().max_health;
    assert_eq!(game.session().chapter_id, 3);
    game.defeat_enemies();
    game.take_bonus();
    game.choose_bonus(0);
    game.wait_for_screen(GameScreen::Playing, 3.0);
    game.run_seconds(0.1);
    assert_eq!(
        game.session().max_health,
        max_health,
        "a chapter cleared pays its shard, not health"
    );
    assert!(
        game.app
            .world()
            .resource::<PlayerSave>()
            .slot()
            .chapters_cleared
            .contains(&3)
    );
    game.wait_for_screen(GameScreen::Crossing, 8.0);
    assert_eq!(game.session().chapter_id, 4);
}

#[test]
fn the_marsh_boss_cuts_twice_on_its_frames_sends_one_wave_then_rolls() {
    let mut game = HeadlessGame::new();
    let room = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 32, height_h: 13.5 }
player_spawn: { x_h: 8, y_h: 1 }
platforms:
  - { material: sci_fi_green_edge, rect_h: { x: 0, y: 0, width: 32, height: 1 } }
enemy_spawns:
  - { type_id: wetlands_boss, position_h: { x: 11, y: 1 } }
bonus: { x_h: 28, y_h: 1 }
",
    )
    .expect("inline wetlands combat hall");
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .insert(1, room);
    game.start_run();
    let mut first = false;
    let mut second = false;
    let mut waves = BTreeSet::new();
    let mut jumped = false;
    for _ in 0..300 {
        let world = game.app.world_mut();
        waves.extend(
            world
                .query_filtered::<Entity, With<CombatProjectile>>()
                .iter(world),
        );
        let (enemy, animation) = world
            .query::<(&EnemyBody, &AnimatedSprite)>()
            .single(world)
            .expect("one boss");
        first |= enemy.combo_hit_pending.is_some() && animation.frame == 2;
        second |= first && enemy.combo_hit_pending.is_none() && animation.frame == 6;
        let jump = !jumped && enemy.windup_remaining > 0.0;
        if second {
            break;
        }
        if jump {
            // Jump the floor wave so it travels on instead of being consumed
            // against the player in the same frame it is spawned.
            game.key(KeyCode::Space, ButtonState::Pressed);
            jumped = true;
        }
        game.app.update();
    }
    assert!(first && second, "the two cuts land on frames 2 and 6");
    game.key(KeyCode::Space, ButtonState::Released);
    assert_eq!(waves.len(), 1, "only the first slash releases a floor wave");
    game.key(KeyCode::KeyA, ButtonState::Pressed);
    game.run_seconds(0.5);
    game.key(KeyCode::KeyA, ButtonState::Released);
    let mut roll = false;
    for _ in 0..240 {
        let world = game.app.world_mut();
        roll |= world
            .query::<&AnimatedSprite>()
            .iter(world)
            .any(|clip| clip.sheet == "wetlands_boss_roll_attack");
        if roll {
            break;
        }
        game.app.update();
    }
    assert!(roll, "at distance the boss curls up for its rolling attack");
}

#[test]
fn a_swordsman_whose_roll_withdraws_rolls_away_from_the_player() {
    let mut game = HeadlessGame::new();
    let room = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 8, y_h: 1 }
platforms:
  - { material: sci_fi_green_edge, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: jade_swordsman, position_h: { x: 9, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
",
    )
    .expect("inline swordsman hall");
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.rooms.insert(1, room);
        // No authored type withdraws today, so the scenario asks this one to.
        data.enemies
            .types
            .get_mut("jade_swordsman")
            .and_then(|swordsman| swordsman.roll.as_mut())
            .expect("the swordsman rolls")
            .away = true;
    }
    game.start_run();
    let mut retreats = false;
    for _ in 0..10 {
        game.tap(KeyCode::KeyJ);
        for _ in 0..14 {
            let world = game.app.world_mut();
            retreats |= world.query::<&EnemyBody>().iter(world).any(|enemy| matches!(
                enemy.stance, Some((crate::game::combat::Stance::Roll { direction }, _)) if direction > 0.0
            ));
            if retreats {
                break;
            }
            game.app.update();
        }
        if retreats {
            break;
        }
    }
    assert!(
        retreats,
        "three melee wounds send a withdrawing roller away"
    );
}

#[test]
fn the_reed_stilt_climbs_to_a_ledge_the_swordsman_gives_up_on() {
    // A ledge 2.5 H over the floor: above the 2.25 H every other body
    // jumps, under the stilt's 3.5 H. The player waits on its near edge,
    // which is the thing this enemy exists to punish — and standing on the
    // edge rather than the middle is what keeps the slab itself from
    // hiding them from anything below.
    let hall = |type_id: &str| {
        format!(
            "
room_id: 1
size: {{ width_h: 32, height_h: 13.5 }}
player_spawn: {{ x_h: 10.5, y_h: 3.5 }}
platforms:
  - {{ material: sci_fi_green_edge, rect_h: {{ x: 0, y: 0, width: 32, height: 1 }} }}
  - {{ material: sci_fi_green_edge, rect_h: {{ x: 10, y: 3, width: 14, height: 0.5 }} }}
enemy_spawns:
  - {{ type_id: {type_id}, position_h: {{ x: 4, y: 1 }}, facing: right }}
bonus: {{ x_h: 28, y_h: 4 }}
"
        )
    };
    // Plays `type_id` in that hall and reports how high its feet ever came.
    let climbed = |type_id: &str| {
        let mut game = HeadlessGame::new();
        game.app
            .world_mut()
            .resource_mut::<GameData>()
            .rooms
            .insert(
                1,
                yaml_serde::from_str(&hall(type_id)).expect("inline ledge hall"),
            );
        game.start_run();
        let mut highest = f32::MIN;
        for _ in 0..900 {
            let world = game.app.world_mut();
            if let Ok(enemy) = world.query::<&EnemyBody>().single(world) {
                highest = highest.max((enemy.home_y - enemy.feet_offset) / H_WORLD_UNITS);
            }
            game.app.update();
        }
        highest
    };
    let swordsman = climbed("jade_swordsman");
    assert!(
        swordsman < 3.4,
        "the swordsman never makes the ledge, it reached {swordsman}"
    );
    let stilt = climbed("reed_stilt");
    assert!(
        stilt > 3.4,
        "the stilt follows the player up, it reached {stilt}"
    );
}
