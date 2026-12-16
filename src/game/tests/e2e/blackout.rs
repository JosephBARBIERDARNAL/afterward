use std::collections::HashSet;

use super::*;
use crate::game::blackout::{FloorLip, Glimpse, Heat, PulseClock, Spark};

#[test]
fn chapter_seven_enemies_attack_and_platforms_flash_briefly() {
    let mut game = HeadlessGame::new();
    let room = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 20, height_h: 11.25 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_dark_rivets, rect_h: { x: 0, y: 0, width: 20, height: 1 } }
  - { material: sci_fi_dark_rivets, rect_h: { x: 3.8, y: 1, width: 1, height: 4 } }
enemy_spawns:
  - { slot: 3, position_h: { x_h: 1.8, y_h: 1 }, facing: right }
bonus: { x_h: 3, y_h: 1 }
",
    )
    .expect("blackout room");
    let [shortest, longest] = [0.2, 0.3];
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.rooms.insert(1, room);
        let blackout = data
            .chapters
            .get_mut(&7)
            .and_then(|chapter| chapter.blackout.as_mut())
            .expect("Chapter 7 blackout");
        blackout.pulse_interval_s = [shortest, longest];
        blackout.pulse_duration_s = 0.45;
        // Never so many at once that one has to wait its turn.
        blackout.arc.at_once = 8;
        blackout.arc.afterglow_s = 0.3;
    }
    game.app.insert_resource(StartRoom {
        room_id: 0,
        chapter_id: 7,
    });
    game.start_run();
    assert_eq!(game.session().chapter_id, 7);
    game.app.update();
    assert!(!game.session().room_cleared);
    let health = game.session().health;

    let world = game.app.world_mut();
    assert_eq!(
        world
            .query::<(&EnemyBody, &shaders::FlatSilhouette)>()
            .iter(world)
            .count(),
        1
    );
    let (hero, _) = world
        .query_filtered::<(Entity, &Glowing), With<PlayerBody>>()
        .single(world)
        .expect("the hero carries a glow");
    assert_eq!(world.query::<&PlatformSurface>().iter(world).count(), 2);

    game.key(KeyCode::KeyD, ButtonState::Pressed);
    for _ in 0..30 {
        game.app.update();
    }
    game.key(KeyCode::KeyD, ButtonState::Released);
    let at = game.app.world().get::<Transform>(hero).expect("hero");
    assert!(at.translation.x > 3.0 * H_WORLD_UNITS);
    assert!(at.translation.x < 3.8 * H_WORLD_UNITS);
    // Nothing in the dark sees: a blow is heard.
    game.tap(KeyCode::KeyJ);

    let mut last_pulse = None;
    let mut pulse_count = 0;
    let world = game.app.world_mut();
    let mut traces = world.query_filtered::<(Entity, &lighting::Light), With<Spark>>();
    let mut previous_traces = traces.iter(world).map(|(entity, _)| entity).collect();
    let mut reached_peak = false;
    let mut overlapped = false;
    for _ in 0..180 {
        game.app.update();
        let world = game.app.world_mut();
        let mut current_traces = HashSet::new();
        for (entity, light) in traces.iter(world) {
            current_traces.insert(entity);
            reached_peak |= light.intensity > 0.1;
        }
        if !current_traces.is_subset(&previous_traces) {
            overlapped |= !current_traces.is_disjoint(&previous_traces);
            let now = world.resource::<Time>().elapsed_secs();
            if let Some(previous) = last_pulse {
                let elapsed = now - previous;
                assert!((shortest - FRAME_S..=longest + 2.0 * FRAME_S).contains(&elapsed));
            }
            last_pulse = Some(now);
            pulse_count += 1;
        }
        previous_traces = current_traces;
    }
    assert!(pulse_count >= 3 && reached_peak, "brief traces recur");
    assert!(
        overlapped,
        "a pulse starts while an earlier one is still visible"
    );
    assert!(game.session().health < health, "the silhouette attacks");

    game.defeat_enemies();
    game.wait_for_the_clear(3.0);
    let mut waited_s = 0.0;
    loop {
        game.app.update();
        waited_s += FRAME_S;
        assert!(waited_s < 5.0, "the bonus should light its spot");
        let world = game.app.world_mut();
        if world
            .query_filtered::<&lighting::Light, With<BonusPickup>>()
            .iter(world)
            .any(|light| light.intensity > 0.0)
        {
            break;
        }
    }
    game.take_bonus();
    game.choose_bonus(0);
    game.wait_for_screen(GameScreen::Crossing, 10.0);
    for _ in 0..3 {
        game.app.update();
    }
    assert_eq!(game.screen(), GameScreen::Crossing);
    let world = game.app.world_mut();
    let waiting = world
        .query_filtered::<&Children, With<PlayerBody>>()
        .single(world)
        .expect("the hero waits in the next room")
        .to_vec();
    let halos = waiting
        .into_iter()
        .filter(|child| world.get::<shaders::Halo>(*child).is_some())
        .map(|child| world.get::<Visibility>(child).copied())
        .collect::<Vec<_>>();
    assert_eq!(halos, [Some(Visibility::Hidden)], "their halo waits unseen");
}

#[test]
fn chapter_seven_slots_play_their_own_attack_clips() {
    for (slot, actor, enemy_x, enemy_y, stronger) in [
        (1, "coilback", 5.2, 1.0, false),
        (2, "puffskull", 7.3, 3.8, true),
        (3, "splitjaw", 3.8, 1.0, true),
        (4, "bellows_snail", 6.0, 1.0, false),
    ] {
        let mut game = HeadlessGame::new();
        let room = yaml_serde::from_str(&format!(
            "
room_id: 1
size: {{ width_h: 20, height_h: 11.25 }}
player_spawn: {{ x_h: 3, y_h: 1 }}
platforms:
  - {{ material: sci_fi_dark_rivets, rect_h: {{ x: 0, y: 0, width: 20, height: 1 }} }}
enemy_spawns:
  - {{ slot: {slot}, position_h: {{ x_h: {enemy_x}, y_h: {enemy_y} }}, facing: left }}
bonus: {{ x_h: 12, y_h: 1 }}
",
        ))
        .expect("Chapter 7 test room");
        {
            let mut data = game.app.world_mut().resource_mut::<GameData>();
            data.rooms.insert(1, room);
            data.gameplay.room_flow.enemy_rolls.stronger = if stronger { 1.0 } else { 0.0 };
        }
        game.app.insert_resource(StartRoom {
            room_id: 0,
            chapter_id: 7,
        });
        game.start_run();
        let health = game.session().health;
        let attack_clip = if stronger {
            format!("greater_{actor}_attack")
        } else {
            format!("{actor}_attack")
        };
        // A spring leaves its clip for the air as it strikes, at frame 12.
        let sprung = if actor == "coilback" { 11 } else { 12 };
        let mut attacked = false;
        for frame in 0..600 {
            // Nothing in the dark sees: the hero strikes now and then, and
            // is heard.
            if frame % 60 == 0 {
                game.tap(KeyCode::KeyJ);
            }
            game.app.update();
            let world = game.app.world_mut();
            attacked |= world
                .query::<(&EnemyBody, &AnimatedSprite)>()
                .iter(world)
                .any(|(_, animation)| animation.sheet == attack_clip && animation.frame >= sprung);
            if attacked && game.session().health < health {
                break;
            }
        }
        assert!(attacked, "{actor} should play its attack through contact");
        assert!(game.session().health < health, "{actor} should deal damage");
    }
}

/// Opens `room` in Chapter 7, its blackout changed by `tweak` and as many of
/// its enemies the stronger ones as `stronger` says.
fn open_in_the_dark(
    room: &str,
    stronger: f32,
    tweak: impl FnOnce(&mut crate::data::Blackout),
) -> HeadlessGame {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.rooms
            .insert(1, yaml_serde::from_str(room).expect("a dark room"));
        data.gameplay.room_flow.enemy_rolls.stronger = stronger;
        tweak(
            data.chapters
                .get_mut(&7)
                .and_then(|chapter| chapter.blackout.as_mut())
                .expect("Chapter 7 blackout"),
        );
    }
    game.app.insert_resource(StartRoom {
        room_id: 0,
        chapter_id: 7,
    });
    game.start_run();
    game.app.update();
    game
}

/// A floor in two pieces with a shelf over it: two seams, four floors' worth
/// of edges, one of them joined.
const SEAMED_ROOM: &str = "
room_id: 1
size: { width_h: 20, height_h: 11.25 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_dark_rivets, rect_h: { x: 0, y: 0, width: 12, height: 1 } }
  - { material: sci_fi_green_edge, rect_h: { x: 12, y: 0, width: 8, height: 1 } }
  - { material: sci_fi_dark_rivets, rect_h: { x: 6, y: 4, width: 5, height: 1 } }
enemy_spawns:
  - { slot: 4, position_h: { x_h: 18, y_h: 1 }, facing: right }
bonus: { x_h: 3, y_h: 1 }
";

#[test]
fn arcs_and_lips_keep_to_the_surfaces_a_body_can_touch() {
    let mut game = open_in_the_dark(SEAMED_ROOM, 0.0, |blackout| {
        blackout.pulse_interval_s = [0.05, 0.05];
        blackout.arc.at_once = 3;
    });
    let world = game.app.world_mut();
    let clock = world
        .query::<&PulseClock>()
        .single(world)
        .expect("the room keeps a clock");
    let floors = clock
        .surfaces
        .iter()
        .filter(|surface| surface.outward == Vec2::Y)
        .map(|surface| (surface.from, surface.to))
        .collect::<Vec<_>>();
    assert_eq!(
        floors,
        [
            (Vec2::new(0.0, 1.0), Vec2::new(20.0, 1.0)),
            (Vec2::new(6.0, 5.0), Vec2::new(11.0, 5.0)),
        ],
        "the floor is one, with no seam where its pieces meet"
    );
    assert_eq!(
        clock.surfaces.len(),
        5,
        "nothing facing out of the room is a surface: the floor, and the shelf's four sides"
    );
    assert_eq!(world.query::<&FloorLip>().iter(world).count(), floors.len());

    let mut most_at_once = 0;
    for _ in 0..240 {
        game.app.update();
        let world = game.app.world_mut();
        let sparks = world
            .query_filtered::<(&Transform, &lighting::Light), With<Spark>>()
            .iter(world)
            .map(|(transform, light)| (transform.translation.truncate(), *light))
            .collect::<Vec<_>>();
        most_at_once = most_at_once.max(sparks.len());
        for (at, light) in sparks {
            let at = at / H_WORLD_UNITS;
            assert!(
                (at.y - 1.0).abs() < 0.01
                    || ((5.99..=11.01).contains(&at.x) && (3.99..=5.01).contains(&at.y)),
                "an arc set off from {at}, on no surface"
            );
            assert!(light.intensity <= 1.0);
        }
    }
    assert_eq!(
        most_at_once, 3,
        "no more arcs at once than the chapter allows"
    );
}

#[test]
fn bodies_tell_their_strength_and_their_attacks_by_their_color() {
    for stronger in [false, true] {
        let mut game = open_in_the_dark(
            "
room_id: 1
size: { width_h: 20, height_h: 11.25 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_dark_rivets, rect_h: { x: 0, y: 0, width: 20, height: 1 } }
enemy_spawns:
  - { slot: 1, position_h: { x_h: 5.2, y_h: 1 }, facing: left }
bonus: { x_h: 12, y_h: 1 }
",
            if stronger { 1.0 } else { 0.0 },
            |_| {},
        );
        let blackout = game
            .data()
            .chapter(7)
            .blackout
            .clone()
            .expect("Chapter 7 blackout");
        let (body, rim) = blackout.body(stronger);
        assert_eq!(rim.is_some(), stronger);
        let (mut calm, mut struck) = (None, None);
        for frame in 0..240 {
            // A blow is heard once it has been seen at rest.
            if frame == 30 {
                game.tap(KeyCode::KeyJ);
            }
            game.app.update();
            let world = game.app.world_mut();
            let Some((flat, heat, light)) = world
                .query::<(&shaders::FlatSilhouette, &Heat, &lighting::Light)>()
                .iter(world)
                .next()
            else {
                continue;
            };
            assert_eq!(flat.rim.is_some(), stronger);
            if heat.0 <= 0.0 {
                assert_eq!(
                    flat.fill,
                    Color::from(body).mix(&Color::from(blackout.warning), 0.0)
                );
                calm = Some(light.intensity);
            } else if heat.0 > 0.95 {
                struck = Some((flat.fill, light.intensity));
                break;
            }
        }
        let (calm, (fill, lit)) = (calm.expect("it rests"), struck.expect("it winds up"));
        let warning = Color::from(blackout.warning).to_srgba();
        assert!((fill.to_srgba().green - warning.green).abs() < 0.1);
        assert!(
            lit > calm,
            "a strike lights the room more ({lit}) than a body at rest ({calm})"
        );
    }
}

#[test]
fn a_glimpse_swells_behind_the_room_and_leaves_it_dark() {
    let mut game = open_in_the_dark(SEAMED_ROOM, 0.0, |blackout| {
        blackout.glimpse.interval_s = [2.0, 2.0];
        blackout.glimpse.duration_s = 1.0;
    });
    let mut shares = Vec::new();
    for _ in 0..170 {
        game.app.update();
        let world = game.app.world_mut();
        if let Some(light) = world
            .query_filtered::<&lighting::Light, With<Glimpse>>()
            .iter(world)
            .next()
        {
            assert!(light.intensity < 0.01, "none of it falls on the room");
            shares.push(light.intensity * light.backdrop_share.unwrap_or_default());
        }
    }
    let peak = shares.iter().copied().fold(0.0, f32::max);
    assert!(peak > 0.5, "it lights the hall behind");
    let steepest = shares
        .windows(2)
        .filter_map(|pair| Some((pair.last()? - pair.first()?).abs()))
        .fold(0.0, f32::max);
    assert!(
        steepest < peak * 0.1,
        "it swells, with no flash: {steepest} in a frame"
    );
}

#[test]
fn the_blackout_settings_are_checked_and_kept_by_the_editor() {
    let game = HeadlessGame::new();
    let data = game.data();
    let chapter = data.chapter(7);
    let written = chapter.to_string();
    let read: crate::data::ChapterConfig = yaml_serde::from_str(&written).expect("it reads back");
    assert_eq!(read.to_string(), written);
    let blackout = read.blackout.expect("the blackout is kept");
    assert_eq!(blackout.misfit(), None);
    let refused = |change: &dyn Fn(&mut crate::data::Blackout)| {
        let mut changed = blackout.clone();
        change(&mut changed);
        changed.misfit().is_some()
    };
    assert!(refused(&|dark| dark.hero_light_radius_h = 0.0));
    assert!(refused(&|dark| dark.soak_h = f32::NAN));
    assert!(refused(&|dark| dark.warning_light = 9.0));
    assert!(refused(&|dark| dark.arc.at_once = 0));
    assert!(refused(&|dark| dark.glimpse.interval_s = [1.0, 0.5]));
    assert!(
        refused(&|dark| dark.glimpse.interval_s = [1.0, 9.0]),
        "glimpses never run into one another"
    );
}
