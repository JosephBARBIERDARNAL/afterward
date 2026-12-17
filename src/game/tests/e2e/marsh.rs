use super::*;
use crate::game::{
    combat::{DeadEnemy, Draining, ExposureGlow},
    entrances::EnemyEntrance,
};

#[test]
fn marsh_enemies_are_kindled_from_their_core_in_the_intro_and_in_later_waves() {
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
        // Its wave comes in all at once, so the three husks are seen dark
        // together.
        data.gameplay.room_flow.waves.arrive_gap_min_s = 0.0;
        data.gameplay.room_flow.waves.arrive_gap_max_s = 0.0;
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
            .is_some_and(|room| [901, 902, 903, 904, 905].contains(&room.room_id)),
        "the run ends on a playable boss arena: {:?}",
        game.session().room_order.last()
    );
    game.choose_opening_bonus();
    game.wait_for_screen(GameScreen::RoomIntro, 8.0);
    // The husk is not drawn while the core shows alone, then comes in dark
    // and is lit into its own colours. (The core is cut out of the art,
    // which a headless game does not load.)
    let husks = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Sprite, With<EnemyBody>>()
            .iter(world)
            .map(|sprite| sprite.color)
            .collect::<Vec<_>>()
    };
    let core_fraction = game
        .data()
        .gameplay
        .moments
        .enemy_entrance
        .kindle
        .core_fraction;
    let mut alone = false;
    let mut dark = false;
    for _ in 0..300 {
        let world = game.app.world_mut();
        alone |=
            world
                .query::<(&EnemyEntrance, &Sprite)>()
                .iter(world)
                .any(|(entrance, sprite)| {
                    (0.0..core_fraction).contains(&entrance.appear)
                        && entrance.appear > 0.0
                        && sprite.color.alpha() == 0.0
                });
        dark |= husks(&mut game)
            .iter()
            .any(|color| color.alpha() > 0.5 && color.to_srgba().red < 0.5);
        if game.screen() == GameScreen::Playing {
            break;
        }
        game.app.update();
    }
    assert!(alone, "the husk is not drawn while its core shows alone");
    assert!(dark, "the husk comes in dark, before it is lit");
    game.wait_for_screen(GameScreen::Playing, 5.0);
    assert!(
        husks(&mut game).iter().all(|color| *color == Color::WHITE),
        "the husk is lit into its own colours"
    );
    assert_eq!(game.enemies().len(), 1);
    {
        let world = game.app.world_mut();
        for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
            assert_eq!(enemy.type_id, "crimson_duelist");
            enemy.health = 0.0;
        }
    }
    let mut dark = 0;
    for _ in 0..300 {
        dark = dark.max(
            husks(&mut game)
                .iter()
                .filter(|color| color.alpha() > 0.5 && color.to_srgba().red < 0.5)
                .count(),
        );
        game.app.update();
    }
    assert_eq!(
        dark, 3,
        "all three later arrivals are kindled from dark husks"
    );
    let world = game.app.world_mut();
    let types = world
        .query::<&EnemyBody>()
        .iter(world)
        .filter(|enemy| enemy.health > 0.0)
        .map(|enemy| enemy.type_id.to_string())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        types,
        ["hooded_warden", "reed_stilt", "chain_reaper"]
            .map(String::from)
            .into()
    );
}

/// A downed Marsh body seizes, darkens while its core drinks its light,
/// then it is no longer drawn: its core has burst and its husk crumbled.
#[test]
fn a_downed_marsh_body_is_drained_by_its_core_then_crumbles() {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.enemies
            .types
            .get_mut("hooded_warden")
            .expect("the warden should exist")
            .health = 1.0;
        // A second body far off, facing away, so the first is not the room's
        // last and is not held for the win.
        data.rooms.insert(
            1,
            yaml_serde::from_str(
                "
room_id: 1
size: { width_h: 40, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_green_edge, rect_h: { x: 0, y: 0, width: 40, height: 1 } }
enemy_spawns:
  - { type_id: hooded_warden, position_h: { x: 4, y: 1 } }
  - { type_id: reed_stilt, position_h: { x: 36, y: 1 }, facing: right }
bonus: { x_h: 30, y_h: 1 }
",
            )
            .expect("inline drain hall"),
        );
    }
    let drain_s = game.data().gameplay.moments.enemy_exit.drain.drain_s;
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
    assert!(downed, "the blow should down the warden");
    let drained = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<(&Sprite, &AnimatedSprite), With<Draining>>()
            .iter(world)
            .map(|(sprite, clip)| (sprite.color, clip.timer.is_paused()))
            .next()
    };
    let (_, seized) = drained(&mut game).expect("the warden is drained");
    assert!(seized, "it seizes in the pose the blow caught it in");
    game.run_seconds(drain_s * 0.6);
    let (color, _) = drained(&mut game).expect("still standing");
    assert!(
        color.alpha() > 0.99 && color.to_srgba().red < 0.8,
        "it darkens to a husk while its core drinks: {color:?}"
    );

    game.run_seconds(drain_s);
    let (color, _) = drained(&mut game).expect("its body lingers, unseen");
    assert_eq!(color.alpha(), 0.0, "the body is no longer drawn");
    // Its core and husk are read from the art, which a headless game does
    // not load: `combat::drain` tests the reading.
}

#[test]
fn the_warden_walks_the_floor_and_casts_orbs() {
    for prefix in ["", "dark_"] {
        let mut game = HeadlessGame::new();
        let hall = "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_green_edge, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: hooded_warden, position_h: { x: 10, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
";
        let hall = hall.replace(
            "type_id: hooded_warden",
            &format!("type_id: {prefix}hooded_warden"),
        );
        let room = yaml_serde::from_str(&hall).expect("inline warden hall");
        game.app
            .world_mut()
            .resource_mut::<GameData>()
            .rooms
            .insert(1, room);
        game.start_run();
        let mut orb = false;
        let mut stood = false;
        for _ in 0..600 {
            let world = game.app.world_mut();
            let effect_prefix = if prefix.is_empty() { "" } else { "crimson_" };
            if let Some((at, down, sheet)) = world
                .query::<(&CombatProjectile, &Transform, &AnimatedSprite)>()
                .iter(world)
                .next()
                .map(|(shot, at, animation)| {
                    (at.translation, shot.velocity_y, animation.sheet.clone())
                })
            {
                if !orb {
                    let enemy = world
                        .query::<&EnemyBody>()
                        .single(world)
                        .expect("one warden");
                    let feet = enemy.home_y - enemy.feet_offset;
                    assert!(
                        (at.y - feet - 1.02 * H_WORLD_UNITS).abs() < 0.2 * H_WORLD_UNITS,
                        "the orb leaves the raised staff, not the caster's belly"
                    );
                    assert!(
                        down < 0.0,
                        "the raised staff aims down toward a grounded player"
                    );
                    assert_eq!(sheet, format!("{effect_prefix}marsh_orb"));
                }
                orb = true;
            }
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
            if orb {
                break;
            }
            game.app.update();
        }
        assert!(stood, "the warden comes down onto the floor");
        assert!(orb, "the warden casts its orb");
    }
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
fn the_drowned_bell_flings_a_lantern_then_sweeps_and_tolls_a_floor_wave() {
    let mut game = HeadlessGame::new();
    let room = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 32, height_h: 13.5 }
player_spawn: { x_h: 6, y_h: 1 }
platforms:
  - { material: sci_fi_green_edge, rect_h: { x: 0, y: 0, width: 32, height: 1 } }
enemy_spawns:
  - { type_id: drowned_bell, position_h: { x: 16, y: 1 }, facing: left }
bonus: { x_h: 28, y_h: 1 }
",
    )
    .expect("inline drowned bell hall");
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .insert(1, room);
    game.start_run();
    // Each move, and whether a shot or a wave left it while its clip played.
    let mut played = BTreeSet::new();
    let mut launched = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut jumped = false;
    for _ in 0..2400 {
        let world = game.app.world_mut();
        let sheet = world
            .query_filtered::<&AnimatedSprite, With<EnemyBody>>()
            .single(world)
            .expect("one boss")
            .sheet
            .clone();
        let fresh = world
            .query_filtered::<Entity, With<CombatProjectile>>()
            .iter(world)
            .filter(|projectile| seen.insert(*projectile))
            .count();
        if let Some(clip) = sheet.strip_prefix("drowned_bell_") {
            played.insert(clip.to_string());
            if fresh > 0 {
                launched.insert(clip.to_string());
            }
        }
        // Jump the toll, so its wave travels on instead of being spent on
        // the player in the frame it leaves the bell.
        if sheet == "drowned_bell_toll" && !jumped {
            game.key(KeyCode::Space, ButtonState::Pressed);
            jumped = true;
        }
        if ["fling", "sweep", "toll"]
            .iter()
            .all(|clip| played.contains(*clip))
            && launched.contains("toll")
        {
            break;
        }
        game.app.update();
    }
    game.key(KeyCode::Space, ButtonState::Released);
    assert!(
        launched.contains("fling"),
        "at range it flings a lantern: {played:?} {launched:?}"
    );
    assert!(played.contains("sweep"), "it swings the yoke: {played:?}");
    assert!(
        launched.contains("toll"),
        "the toll sends a wave along the floor: {played:?} {launched:?}"
    );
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
  - { type_id: crimson_duelist, position_h: { x: 9, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
",
    )
    .expect("inline swordsman hall");
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.rooms.insert(1, room);
        // No authored type withdraws today, so the scenario asks this one to.
        let swordsman = data
            .enemies
            .types
            .get_mut("crimson_duelist")
            .expect("the duelist");
        swordsman.health = 500.0;
        swordsman.attacks.clear();
        swordsman.roll = Some(yaml_serde::from_str(
            "after_wounds: 3\ndistance_h: 3.5\nduration_s: 0.5\ninvulnerable_from_s: 0\ninvulnerable_to_s: 0.45\naway: true"
        ).expect("inline withdrawing roll"));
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
        {
            let mut data = game.app.world_mut().resource_mut::<GameData>();
            data.rooms.insert(
                1,
                yaml_serde::from_str(&hall(type_id)).expect("inline ledge hall"),
            );
            // Found out, as a lurker hunts once it has struck.
            data.enemies
                .types
                .get_mut(type_id)
                .expect("the type is in the data")
                .lurk = None;
        }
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
    let swordsman = climbed("crimson_duelist");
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

#[test]
fn a_duelists_lunge_that_is_jumped_leaves_it_open() {
    for prefix in ["", "dark_"] {
        let mut game = marsh_hall(&format!(
            "  - {{ type_id: {prefix}crimson_duelist, position_h: {{ x: 10.2, y: 1 }}, facing: left }}"
        ));
        let health = game.session().health;
        let mut charged = false;
        for _ in 0..180 {
            charged = the_marsh_body(&mut game)
                .windup_remaining
                .is_some_and(|left| left < 0.4);
            if charged {
                break;
            }
            game.app.update();
        }
        assert!(
            charged,
            "the duelist gives a readable charge before lunging"
        );
        game.key(KeyCode::Space, ButtonState::Pressed);
        game.run_seconds(0.18);
        game.key(KeyCode::Space, ButtonState::Released);
        let mut opened = None;
        for _ in 0..60 {
            game.app.update();
            let body = the_marsh_body(&mut game);
            if body.open {
                opened = Some(body.x_h);
                break;
            }
        }
        assert!(
            (game.session().health - health).abs() < f32::EPSILON,
            "a jump clears the lunge's horizontal blade"
        );
        let opened = opened.expect("the missed lunge leaves the duelist open");
        game.run_seconds(0.5);
        let body = the_marsh_body(&mut game);
        assert!(body.open, "it is still open half a second on");
        assert!(
            (body.x_h - opened).abs() < 0.05,
            "and stands where its lunge left it"
        );
    }
}

#[test]
fn a_reapers_overhead_throw_commits_and_can_be_dashed_past_before_it_lands() {
    let mut game = HeadlessGame::new();
    let room = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 8, y_h: 1 }
platforms:
  - { material: sci_fi_green_edge, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: chain_reaper, position_h: { x: 10, y: 1 }, facing: left }
bonus: { x_h: 20, y_h: 1 }
",
    )
    .expect("inline chain hall");
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .insert(1, room);
    game.start_run();
    let health = game.session().health;
    let mut spinning = false;
    for _ in 0..180 {
        let world = game.app.world_mut();
        spinning = world
            .query::<(&EnemyBody, &AnimatedSprite)>()
            .iter(world)
            .any(|(enemy, animation)| {
                enemy.windup_remaining > 0.7
                    && animation.sheet == "chain_reaper_attack"
                    && animation.frame >= 10
            });
        if spinning {
            break;
        }
        game.app.update();
    }
    assert!(spinning, "the chain spins overhead before it can hit");
    assert!((game.session().health - health).abs() < f32::EPSILON);
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.tap(KeyCode::KeyL);
    game.run_seconds(0.2);
    game.key(KeyCode::KeyD, ButtonState::Released);
    let mut thrown = false;
    let mut retrieving = false;
    for _ in 0..150 {
        let world = game.app.world_mut();
        let (enemy_x, facing, frame, winding, stance) = world
            .query::<(&EnemyBody, &Transform, &AnimatedSprite)>()
            .single(world)
            .map(|(enemy, at, animation)| {
                (
                    at.translation.x,
                    enemy.facing,
                    animation.frame,
                    enemy.windup_remaining,
                    enemy.stance,
                )
            })
            .expect("one reaper");
        if winding > 0.0 || stance.is_some() {
            assert!(
                facing < 0.0,
                "the committed throw cannot turn around during its wind-up"
            );
        }
        let player_x = world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .single(world)
            .expect("the player")
            .translation
            .x;
        if frame >= 44 && stance.is_some() {
            assert!(player_x > enemy_x, "the dash crosses behind the reaper");
            thrown = true;
        }
        retrieving |= thrown && frame >= 60 && stance.is_some();
        if retrieving {
            break;
        }
        game.app.update();
    }
    assert!(
        thrown && retrieving,
        "the throw is followed by a vulnerable retrieval"
    );
    assert!(
        (game.session().health - health).abs() < f32::EPSILON,
        "the chain misses a player who dashed behind the committed throw"
    );
    let sheets = game.app.world().resource::<SpriteSheets>();
    let sheet = sheets.0.get("chain_reaper_attack").expect("chain sheet");
    let layouts = game.app.world().resource::<Assets<TextureAtlasLayout>>();
    let layout = layouts.get(&sheet.layout).expect("chain atlas");
    assert!(
        layout.textures.get(60).is_some_and(|cell| cell.min.y > 0),
        "retrieval art occupies the second row of the wrapped atlas"
    );
}

#[test]
fn a_stilt_hides_stabs_whoever_comes_in_reach_then_hides_again() {
    let mut game =
        marsh_hall("  - { type_id: reed_stilt, position_h: { x: 12, y: 1 }, facing: left }");
    game.run_seconds(1.5);
    let hidden = the_marsh_body(&mut game);
    assert!(hidden.lurking, "it hides where it stands");
    assert!(hidden.alpha < 0.5, "drawn faint, at {}", hidden.alpha);
    assert!(
        (hidden.x_h - 12.0).abs() < 0.05,
        "and does not come out for the player"
    );

    let health = game.session().health;
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    let mut revealed_at = None;
    for _ in 0..600 {
        game.run_seconds(1.0 / 60.0);
        let body = the_marsh_body(&mut game);
        if !body.lurking {
            revealed_at = Some((body.x_h - player_x_h(&mut game)).abs());
            game.key(KeyCode::KeyD, ButtonState::Released);
            assert!(body.alpha > 0.99, "it comes out of hiding whole");
            break;
        }
    }
    let across = revealed_at.expect("it strikes out at the player passing by");
    assert!(across < 1.8, "once they are in its reach, {across} H off");
    let mut stabbed = false;
    for _ in 0..90 {
        game.run_seconds(1.0 / 60.0);
        stabbed |= game.session().health < health;
    }
    assert!(stabbed, "and its stab out of hiding lands");
    // Walked away from, it fights in the open a while, then hides again.
    game.key(KeyCode::KeyA, ButtonState::Pressed);
    game.run_seconds(1.2);
    game.key(KeyCode::KeyA, ButtonState::Released);
    let mut hid_again = false;
    for _ in 0..600 {
        game.run_seconds(1.0 / 60.0);
        hid_again |= the_marsh_body(&mut game).lurking;
        if hid_again {
            break;
        }
    }
    assert!(hid_again, "it hides again");
}

#[test]
fn a_wardens_orb_lights_the_player_up_and_their_next_wound_goes_deeper() {
    let mut game =
        marsh_hall("  - { type_id: hooded_warden, position_h: { x: 9, y: 1 }, facing: left }");
    let exposed = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<&PlayerBody>()
            .single(world)
            .expect("one player")
            .exposed
            .is_some()
    };
    let mut wounds = Vec::new();
    let mut lit = false;
    let mut health = game.session().health;
    for _ in 0..900 {
        game.run_seconds(1.0 / 60.0);
        let now = game.session().health;
        if now < health {
            wounds.push(health - now);
            if wounds.len() == 1 {
                lit = exposed(&mut game);
            }
        }
        health = now;
        if wounds.len() == 2 {
            break;
        }
    }
    assert!(lit, "the orb that lands lights the player up");
    let (first, second) = wounds
        .first()
        .zip(wounds.get(1))
        .map(|(first, second)| (*first, *second))
        .expect("the warden lands two orbs");
    assert!(
        (second / first - 1.5).abs() < 0.01,
        "the wound taken lit goes half again as deep: {first} then {second}"
    );
    let world = game.app.world_mut();
    assert_eq!(
        world.query::<&ExposureGlow>().iter(world).count(),
        1,
        "and the light rides with them while they are lit again"
    );
}

#[test]
fn a_reapers_hook_drags_whoever_it_catches_to_its_front() {
    let mut game =
        marsh_hall("  - { type_id: chain_reaper, position_h: { x: 10, y: 1 }, facing: left }");
    let health = game.session().health;
    let from = player_x_h(&mut game);
    let mut caught = false;
    for _ in 0..300 {
        game.run_seconds(1.0 / 60.0);
        if game.session().health < health {
            caught = true;
            break;
        }
    }
    assert!(caught, "the hook catches the player standing in reach");
    game.run_seconds(0.4);
    let reaper = the_marsh_body(&mut game).x_h;
    let to = player_x_h(&mut game);
    assert!(to - from > 0.6, "it drags them in, from {from} to {to}");
    assert!(
        (reaper - 0.8 - to).abs() < 0.35,
        "to its front: {to}, the reaper at {reaper}"
    );
}

/// Plays a flat hall with the player at 8 H and the one enemy `spawn`.
fn marsh_hall(spawn: &str) -> HeadlessGame {
    let mut game = HeadlessGame::new();
    let room = yaml_serde::from_str(&format!(
        "
room_id: 1
size: {{ width_h: 28, height_h: 13.5 }}
player_spawn: {{ x_h: 8, y_h: 1 }}
platforms:
  - {{ material: sci_fi_green_edge, rect_h: {{ x: 0, y: 0, width: 28, height: 1 }} }}
enemy_spawns:
{spawn}
bonus: {{ x_h: 24, y_h: 1 }}
"
    ))
    .expect("inline marsh hall");
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .insert(1, room);
    game.start_run();
    game
}

/// What the hall's one enemy is about: its middle across, in H, its
/// wind-up while it winds up, whether it is open or lurking, and how
/// solid it is drawn.
struct MarshBody {
    x_h: f32,
    windup_remaining: Option<f32>,
    open: bool,
    lurking: bool,
    alpha: f32,
}

fn the_marsh_body(game: &mut HeadlessGame) -> MarshBody {
    let world = game.app.world_mut();
    let (enemy, transform, sprite) = world
        .query::<(&EnemyBody, &Transform, &Sprite)>()
        .single(world)
        .expect("one enemy in the hall");
    MarshBody {
        x_h: transform.translation.x / H_WORLD_UNITS,
        windup_remaining: Some(enemy.windup_remaining).filter(|left| *left > 0.0),
        open: matches!(enemy.stance, Some((crate::game::combat::Stance::Open, _))),
        lurking: enemy.lurking,
        alpha: sprite.color.alpha(),
    }
}

fn player_x_h(game: &mut HeadlessGame) -> f32 {
    let world = game.app.world_mut();
    world
        .query_filtered::<&Transform, With<PlayerBody>>()
        .single(world)
        .expect("one player")
        .translation
        .x
        / H_WORLD_UNITS
}

#[test]
fn a_stronger_marsh_roll_loads_all_four_ivory_bodies_with_their_own_idle_art() {
    let mut game = HeadlessGame::new();
    let hall = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 28, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_green_edge, rect_h: { x: 0, y: 0, width: 28, height: 1 } }
enemy_spawns:
  - { slot: 1, position_h: { x: 16, y: 1 } }
  - { slot: 2, position_h: { x: 19, y: 1 } }
  - { slot: 3, position_h: { x: 22, y: 1 } }
  - { slot: 4, position_h: { x: 25, y: 1 } }
bonus: { x_h: 26, y_h: 1 }
",
    )
    .expect("inline stronger Marsh hall");
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.rooms.insert(1, hall);
        data.gameplay.room_flow.enemy_rolls.stronger = 1.0;
        data.gameplay.room_flow.enemy_rolls.armor = vec![0.0, 0.0, 0.0];
        data.enemies.idle_life.patrol_h = 0.0;
    }
    game.app.insert_resource(StartRoom {
        room_id: 0,
        chapter_id: 3,
    });
    game.start_run();
    let world = game.app.world_mut();
    let bodies = world
        .query::<(&EnemyBody, &AnimatedSprite)>()
        .iter(world)
        .map(|(enemy, animation)| {
            assert_eq!(enemy.armor, 0, "the recolor adds no armor");
            assert_eq!(animation.sheet, format!("{}_idle", enemy.type_id));
            enemy.type_id.to_string()
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(
        bodies,
        [
            "dark_crimson_duelist",
            "dark_hooded_warden",
            "dark_reed_stilt",
            "dark_chain_reaper"
        ]
        .map(String::from)
        .into()
    );
}
