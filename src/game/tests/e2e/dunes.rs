use super::*;
use crate::{
    data::{EnemyDeath, EntranceStyle, RoomConfig},
    game::{
        combat::{Beam, Burrowed, DeadEnemy, Eroding, GlassShard, SandMote, Stance},
        entrances::{EnemyEntrance, MirageRow},
    },
};
use bevy::{
    asset::RenderAssetUsages,
    audio::AudioPlayer,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

#[test]
fn chapter_five_stronger_rolls_bring_in_all_four_amethyst_bodies() {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        *data.rooms.get_mut(&1).expect("room 1 should exist") = yaml_serde::from_str(
            "
room_id: 1
size: { width_h: 40, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 40, height: 1 } }
enemy_spawns:
  - { slot: 1, position_h: { x: 16, y: 1 } }
  - { slot: 2, position_h: { x: 21, y: 1 } }
  - { slot: 3, position_h: { x: 26, y: 1 } }
  - { slot: 4, position_h: { x: 31, y: 1 } }
bonus: { x_h: 36, y_h: 1 }
",
        )
        .expect("the dune hall should parse");
        data.gameplay.room_flow.enemy_rolls.stronger = 1.0;
        data.gameplay.room_flow.enemy_rolls.armor = vec![0.0, 0.0, 0.0];
    }
    game.app.insert_resource(StartRoom {
        room_id: RoomConfig::HUB_ID,
        chapter_id: 5,
    });
    game.start_run();
    let world = game.app.world_mut();
    let mut bodies = world
        .query::<(&EnemyBody, &Sprite)>()
        .iter(world)
        .map(|(enemy, sprite)| {
            let prefix = format!("{}_", enemy.type_id);
            assert!(
                world
                    .resource::<SpriteSheets>()
                    .0
                    .iter()
                    .any(|(key, sheet)| {
                        key.starts_with(&prefix) && sheet.image == sprite.image
                    }),
                "the enemy should use its own amethyst sheets"
            );
            assert_eq!(enemy.armor, 0);
            enemy.type_id.to_string()
        })
        .collect::<Vec<_>>();
    bodies.sort();
    assert_eq!(
        bodies,
        [
            "amethyst_burrower",
            "amethyst_heliograph",
            "amethyst_lancer",
            "amethyst_scarab",
        ]
    );
}

/// An enemy of a chapter that comes in by `mirage` shimmers in as heat
/// haze: with the sound of sand, it is drawn by rows of its art pushed
/// sideways, faint at first, then stands still, solid and whole, and the
/// fight starts.
#[test]
fn a_mirage_shimmers_in_then_stands_solid() {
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
    .expect("inline dune hall");
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.rooms.insert(1, room);
        data.gameplay.room_flow.enemy_rolls.stronger = 0.0;
        data.chapters
            .get_mut(&4)
            .expect("chapter 4 should exist")
            .enemy_entrance = EntranceStyle::Mirage;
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

    let mut sand = 0;
    let mut rows = 0;
    let mut faintest = 1.0_f32;
    let mut pushed = false;
    for _ in 0..400 {
        game.app.update();
        let world = game.app.world_mut();
        sand = sand.max(
            world
                .query::<&AudioPlayer>()
                .iter(world)
                .filter(|player| {
                    player
                        .0
                        .path()
                        .is_some_and(|asset| asset.path() == Path::new("audio/sfx/sand.wav"))
                })
                .count(),
        );
        let shown = world
            .query_filtered::<(&Transform, &Sprite), With<MirageRow>>()
            .iter(world)
            .map(|(transform, sprite)| (transform.translation.x, sprite.color.alpha()))
            .collect::<Vec<_>>();
        rows = rows.max(shown.len());
        if let Some((x, alpha)) = shown.first() {
            faintest = faintest.min(*alpha);
            pushed |= shown.iter().any(|(other, _)| (other - x).abs() >= 1.0);
        }
        if game.screen() == GameScreen::Playing {
            break;
        }
    }
    assert_eq!(sand, 1, "the sand blows in once");
    assert!(rows > 10, "it is drawn by the rows of its art: {rows}");
    assert!(faintest < 0.5, "faint at first: {faintest}");
    assert!(pushed, "its rows pushed sideways, some more than others");

    game.run_seconds(0.2);
    let world = game.app.world_mut();
    assert_eq!(
        world
            .query_filtered::<(), With<MirageRow>>()
            .iter(world)
            .count(),
        0,
        "the rows are gone once it stands"
    );
    let (appear, alpha, scale) = world
        .query::<(&EnemyEntrance, &Sprite, &Transform)>()
        .iter(world)
        .map(|(entrance, sprite, transform)| {
            (
                entrance.appear,
                sprite.color.alpha(),
                transform.scale.y / entrance.base_scale.y,
            )
        })
        .next()
        .expect("the enemy is in the room");
    assert_eq!(appear, 1.0, "its entrance is over");
    assert_eq!(alpha, 1.0, "it stands solid");
    assert!((scale - 1.0).abs() < 1e-4, "no longer stretched: {scale}");
}

/// A body of the dunes downed by the player's blow seizes in its pose for a
/// beat, then the wind strips it away into sand blown off downwind, while
/// its glass drops to the floor and lies there; then both are gone.
#[test]
fn an_eroded_body_is_blown_away_as_sand_and_leaves_its_glass() {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        let knapper = data
            .enemies
            .types
            .get_mut("knapper")
            .expect("the knapper should exist");
        knapper.health = 1.0;
        knapper.death = EnemyDeath::Erode;
        // It holds its ground by the player rather than stepping back to
        // throw.
        knapper.backs_away_within_h = None;
        // A second body far off, facing away, so the first is not the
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
    let erode = {
        let erode = &game.data().gameplay.moments.enemy_exit.erode;
        (erode.hold_s, erode.sweep_s, erode.mote_life_s)
    };
    let shard_s = {
        let erode = &game.data().gameplay.moments.enemy_exit.erode;
        erode.shard_lie_s + erode.shard_fade_s
    };
    game.start_run();
    game.give_up_every_bonus();

    // A headless game loads no art, so the knapper's sheets are drawn here:
    // dark bronze, with columns of glowing glass.
    {
        let world = game.app.world_mut();
        let sheets = world
            .resource::<SpriteSheets>()
            .0
            .iter()
            .filter(|(key, _)| key.starts_with("knapper_"))
            .filter_map(|(_, sheet)| {
                world
                    .resource::<Assets<TextureAtlasLayout>>()
                    .get(&sheet.layout)
                    .map(|layout| (sheet.image.clone(), layout.size))
            })
            .collect::<Vec<_>>();
        assert!(!sheets.is_empty(), "the knapper's sheets");
        for (image, size) in sheets {
            let mut data = Vec::with_capacity((size.x * size.y * 4) as usize);
            for _ in 0..size.y {
                for x in 0..size.x {
                    data.extend(if x % 7 == 3 {
                        [40, 170, 255, 255]
                    } else {
                        [70, 48, 30, 255]
                    });
                }
            }
            world
                .resource_mut::<Assets<Image>>()
                .insert(
                    image.id(),
                    Image::new(
                        Extent3d {
                            width: size.x,
                            height: size.y,
                            depth_or_array_layers: 1,
                        },
                        TextureDimension::D2,
                        data,
                        TextureFormat::Rgba8UnormSrgb,
                        RenderAssetUsages::default(),
                    ),
                )
                .expect("the art is drawn in");
        }
    }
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
    assert!(downed, "the blow should down the knapper");
    let (hold_s, sweep_s, mote_life_s) = erode;
    let count = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        (
            world
                .query_filtered::<(), With<Eroding>>()
                .iter(world)
                .count(),
            world
                .query_filtered::<(), With<SandMote>>()
                .iter(world)
                .count(),
            world
                .query_filtered::<(), With<GlassShard>>()
                .iter(world)
                .count(),
        )
    };
    let seized = {
        let world = game.app.world_mut();
        world
            .query_filtered::<&AnimatedSprite, With<Eroding>>()
            .iter(world)
            .map(|clip| clip.timer.is_paused())
            .next()
    };
    assert_eq!(seized, Some(true), "it seizes in the pose it was caught in");
    assert_eq!(count(&mut game), (1, 0, 0), "it stands whole for a beat");

    // The blow's hit-stop holds the game first; then the wind takes it.
    let (mut sand, mut glass) = (0, 0);
    let mut sand_x = Vec::new();
    let mut waited_s = 0.0;
    while waited_s < hold_s + sweep_s + 0.5 {
        game.run_seconds(FRAME_S);
        waited_s += FRAME_S;
        let (_, motes, shards) = count(&mut game);
        sand = sand.max(motes);
        glass = glass.max(shards);
        let world = game.app.world_mut();
        sand_x.extend(
            world
                .query_filtered::<&Transform, With<SandMote>>()
                .iter(world)
                .map(|transform| transform.translation.x),
        );
    }
    assert_eq!(count(&mut game).0, 0, "the body is gone");
    assert!(sand > 20, "it was blown off as sand: {sand}");
    assert!(glass > 0, "its glass dropped as shards");
    // Struck from the left, it is blown off to the right.
    assert!(
        sand_x.iter().any(|x| *x > 5.0 * H_WORLD_UNITS),
        "the sand is blown downwind"
    );

    game.run_seconds(mote_life_s.max(shard_s) + 1.0);
    let (_, motes, shards) = count(&mut game);
    assert_eq!((motes, shards), (0, 0), "the sand and the glass are gone");
}

/// The Glass Serpent fights a hero who stands still: it spits glass at range,
/// strikes along the floor, dives under the sand and comes up beside them,
/// and sweeps — and every one of those is its own clip.
#[test]
fn the_glass_serpent_spits_strikes_dives_up_under_the_hero_and_sweeps() {
    let mut game = HeadlessGame::new();
    let room = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 32, height_h: 13.5 }
player_spawn: { x_h: 6, y_h: 1 }
platforms:
  - { material: sci_fi_green_edge, rect_h: { x: 0, y: 0, width: 32, height: 1 } }
enemy_spawns:
  - { type_id: glass_serpent, position_h: { x: 16, y: 1 }, facing: left }
bonus: { x_h: 28, y_h: 1 }
",
    )
    .expect("inline serpent hall");
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .insert(1, room);
    game.start_run();
    let mut played = BTreeSet::new();
    let mut launched = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut wounded = false;
    let mut dived_beside = false;
    let mut burst_wounds = false;
    for _ in 0..3000 {
        let world = game.app.world_mut();
        let (sheet, x) = world
            .query_filtered::<(&AnimatedSprite, &Transform), With<EnemyBody>>()
            .single(world)
            .map(|(clip, transform)| (clip.sheet.clone(), transform.translation.x))
            .expect("one boss");
        let hero_x = world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .single(world)
            .expect("one hero")
            .translation
            .x;
        let fresh = world
            .query_filtered::<Entity, With<CombatProjectile>>()
            .iter(world)
            .filter(|projectile| seen.insert(*projectile))
            .count();
        if let Some(clip) = sheet.strip_prefix("glass_serpent_") {
            played.insert(clip.to_string());
            if fresh > 0 {
                launched.insert(clip.to_string());
            }
            // Under the sand it is moved past the hero, who started on its
            // left and stands still.
            dived_beside |= clip == "dive" && x < hero_x;
        }
        // The hero is kept alive to see every move through.
        let mut session = world.resource_mut::<RunSession>();
        let hurt = session.health < session.max_health;
        wounded |= hurt;
        // Bursting back up out of the sand beside them wounds them too.
        burst_wounds |= hurt && sheet == "glass_serpent_dive";
        session.health = session.max_health;
        if ["spit", "strike", "dive", "sweep"]
            .iter()
            .all(|clip| played.contains(*clip))
            && launched.contains("spit")
            && dived_beside
            && burst_wounds
            && wounded
        {
            break;
        }
        game.app.update();
    }
    assert!(
        launched.contains("spit"),
        "at range it spits glass: {played:?} {launched:?}"
    );
    assert!(played.contains("strike"), "it strikes: {played:?}");
    assert!(
        dived_beside,
        "it dives and comes up past the hero: {played:?}"
    );
    assert!(played.contains("sweep"), "it sweeps: {played:?}");
    assert!(
        burst_wounds,
        "bursting up out of the sand beside a hero who stands still wounds them"
    );
    assert!(wounded, "it wounds a hero who stands still");
}

/// A hall of the Dunes with `spawns` in it, the player at x 4.
fn dune_hall(spawns: &str, tune: impl FnOnce(&mut GameData)) -> HeadlessGame {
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
enemy_spawns:
{spawns}
bonus: {{ x_h: 24, y_h: 1 }}
"
        ))
        .expect("inline dune hall");
        data.rooms.insert(1, room);
        tune(&mut data);
    }
    game.start_run();
    game
}

fn wake_them_all(game: &mut HeadlessGame) {
    let world = game.app.world_mut();
    for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
        enemy.engaged = true;
    }
}

fn health_of(game: &mut HeadlessGame, type_id: &str) -> f32 {
    let world = game.app.world_mut();
    world
        .query::<&EnemyBody>()
        .iter(world)
        .find(|enemy| enemy.type_id == type_id)
        .map(|enemy| enemy.health)
        .expect("the body stands in the hall")
}

/// Sets the player down at `x_h` on the floor, turned toward `facing`.
fn stand_player(game: &mut HeadlessGame, x_h: f32, facing: f32) {
    let world = game.app.world_mut();
    for (mut transform, mut player) in world
        .query::<(&mut Transform, &mut PlayerBody)>()
        .iter_mut(world)
    {
        transform.translation.x = x_h * H_WORLD_UNITS;
        player.facing = facing;
    }
}

#[test]
fn a_lancers_front_turns_blows_aside_and_its_back_does_not() {
    let mut game = dune_hall(
        "  - { type_id: lancer, position_h: { x: 5.4, y: 1 }, facing: left }",
        |data| {
            let detection = &mut data.enemies.detection;
            detection.range_h = 0.0;
            detection.behind_range_h = 0.0;
            detection.hearing_range_h = 0.0;
            data.enemies.damage_triggers_combat = false;
            data.enemies
                .types
                .get_mut("lancer")
                .expect("the lancer")
                .patrol_h = Some(0.0);
        },
    );
    let full = health_of(&mut game, "lancer");
    for _ in 0..4 {
        game.tap(KeyCode::KeyJ);
        game.run_seconds(0.3);
    }
    assert_eq!(
        health_of(&mut game, "lancer"),
        full,
        "blows from in front glance off it"
    );
    // Round at its back, the same blows land.
    stand_player(&mut game, 6.4, -1.0);
    for _ in 0..4 {
        stand_player(&mut game, 6.4, -1.0);
        game.tap(KeyCode::KeyJ);
        game.run_seconds(0.3);
    }
    assert!(
        health_of(&mut game, "lancer") < full,
        "struck from behind, it is hit"
    );
}

#[test]
fn a_lancer_is_slow_to_turn_on_a_player_at_its_back() {
    let mut game = dune_hall(
        "  - { type_id: lancer, position_h: { x: 10, y: 1 }, facing: left }",
        |_| {},
    );
    wake_them_all(&mut game);
    game.run_seconds(0.2);
    stand_player(&mut game, 11.5, 1.0);
    game.run_seconds(0.4);
    let facing = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<&EnemyBody>()
            .single(world)
            .expect("one lancer")
            .facing
    };
    assert_eq!(facing(&mut game), -1.0, "it has not turned yet");
    game.run_seconds(1.0);
    assert_eq!(facing(&mut game), 1.0, "then it turns round");
}

#[test]
fn a_burrower_travels_under_the_floor_and_bites_up_under_the_player() {
    let mut game = dune_hall(
        "  - { type_id: burrower, position_h: { x: 14, y: 1 }, facing: left }",
        |_| {},
    );
    wake_them_all(&mut game);
    let health = game.session().health;
    let mut under_and_untouchable = false;
    let mut nearest_under = f32::MAX;
    for _ in 0..900 {
        game.run_seconds(1.0 / 60.0);
        let world = game.app.world_mut();
        let (enemy, transform) = world
            .query::<(&EnemyBody, &Transform)>()
            .single(world)
            .expect("one burrower");
        if enemy.burrowed == Burrowed::Under {
            under_and_untouchable |= enemy.untouchable();
            nearest_under =
                nearest_under.min((transform.translation.x / H_WORLD_UNITS - 4.0).abs());
        }
        if game.session().health < health {
            break;
        }
    }
    assert!(
        under_and_untouchable,
        "it goes under, where nothing reaches it"
    );
    assert!(
        nearest_under < 0.6,
        "and travels to under the player: {nearest_under} H off"
    );
    assert!(
        game.session().health < health,
        "then bites up out of the floor"
    );
    let world = game.app.world_mut();
    let enemy = world
        .query::<&EnemyBody>()
        .single(world)
        .expect("one burrower");
    assert_eq!(enemy.burrowed, Burrowed::Up, "and stands in the open");
    assert!(!enemy.untouchable());
}

#[test]
fn a_heliographs_beam_shows_where_it_starts_then_sweeps_across_the_player() {
    let mut game = dune_hall(
        "  - { type_id: heliograph, position_h: { x: 12, y: 1 }, facing: left }",
        |_| {},
    );
    wake_them_all(&mut game);
    let health = game.session().health;
    let mut warned = false;
    let mut lit = false;
    for _ in 0..1200 {
        game.run_seconds(1.0 / 60.0);
        let world = game.app.world_mut();
        for (beam, sprite) in world.query::<(&Beam, &Sprite)>().iter(world) {
            if beam.elapsed_s < beam.warn_s {
                warned |= sprite.color.alpha() > 0.0;
            } else {
                lit = true;
            }
        }
        if game.session().health < health {
            break;
        }
    }
    assert!(warned, "a faint line shows first where the beam will start");
    assert!(lit, "then it lights");
    assert!(
        game.session().health < health,
        "and sweeps across the player standing in front of it"
    );
}

#[test]
fn a_scarab_shuts_into_a_ball_and_rolls_into_the_player() {
    let mut game = dune_hall(
        "  - { type_id: scarab, position_h: { x: 10, y: 1 }, facing: left }",
        |_| {},
    );
    wake_them_all(&mut game);
    let health = game.session().health;
    let mut rolled = false;
    for _ in 0..900 {
        game.run_seconds(1.0 / 60.0);
        let world = game.app.world_mut();
        rolled |= world
            .query::<&EnemyBody>()
            .iter(world)
            .any(|enemy| matches!(enemy.stance, Some((Stance::Rolling { .. }, _))));
        if game.session().health < health {
            break;
        }
    }
    assert!(rolled, "it rolls as a ball");
    assert!(game.session().health < health, "into the player");
}
