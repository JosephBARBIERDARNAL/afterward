use super::*;
use crate::game::{
    boss_drops::{BossDrop, Lift},
    combat::HealthPickup,
};
use bevy::text::FontSize;

#[test]
fn floating_combat_and_health_labels_stay_small_with_detailed_glyphs() {
    let mut game = HeadlessGame::new();
    let room = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: heavy_unit, position_h: { x: 4, y: 1 } }
  - { type_id: heavy_unit, position_h: { x: 18, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
",
    )
    .expect("the hall should parse");
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .insert(1, room);
    game.start_run();
    // Let the critical window on room entry pass before an ordinary strike.
    game.run_seconds(1.0);
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.2);

    let check_number = |game: &mut HeadlessGame, color: Color, max_size: f32| {
        let world = game.app.world_mut();
        let (font, transform) = world
            .query::<(&TextFont, &Transform, &DamageNumber)>()
            .iter(world)
            .find(|(_, _, number)| number.color == color)
            .map(|(font, transform, _)| (font, transform))
            .expect("the action produced its floating number");
        let raster_size = match font.font_size {
            FontSize::Px(size) => size,
            _ => 0.0,
        };
        assert!(raster_size * transform.scale.x <= max_size);
        assert!(raster_size >= max_size * 3.0, "glyphs retain detail");
    };
    check_number(&mut game, Color::WHITE, 12.0);

    game.hit_player(8.0);
    check_number(&mut game, Color::srgb(1.0, 0.15, 0.18), 15.0);
    let position = {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .single(world)
            .expect("one player")
            .translation
    };
    game.app.world_mut().spawn((
        Transform::from_translation(position),
        HealthPickup {
            healing: 8.0,
            fall_speed: 0.0,
        },
        RoomEntity,
    ));
    game.run_seconds(0.1);
    let healed = Color::from(game.data().gameplay.effects.tells.healed_color);
    check_number(&mut game, healed, 12.0);

    // The hall stands where the chapter's boss room does.
    let boss_place = usize::from(game.data().gameplay.room_flow.chapter_rooms_played);
    let mut session = game.app.world_mut().resource_mut::<RunSession>();
    session.room_order.swap(1, boss_place);
    session.place = u16::try_from(boss_place).expect("a place in the run");
    game.defeat_enemies();
    // The boss drops what it held; picked up, a drop says so over the head
    // for `room_flow.boss_drops.label_s`.
    game.run_seconds(0.1);
    let world = game.app.world_mut();
    let dropped = world
        .query_filtered::<&Transform, With<BossDrop>>()
        .iter(world)
        .next()
        .expect("the boss drops what it held")
        .translation;
    world
        .query_filtered::<&mut Transform, With<PlayerBody>>()
        .single_mut(world)
        .expect("the player stands in the room")
        .translation = dropped;
    game.run_seconds(0.05);
    let world = game.app.world_mut();
    let (font, transform) = world
        .query_filtered::<(&TextFont, &Transform), With<Lift>>()
        .single(world)
        .expect("picking up what the boss dropped says so");
    let raster_size = match font.font_size {
        FontSize::Px(size) => size,
        _ => 0.0,
    };
    assert!(raster_size * transform.scale.x <= 10.0);
    assert!(raster_size >= 30.0, "the label retains detail");
}

/// A hall of its own, with a row of enemies ahead of the player, the first
/// near enough for a Grab.
const HALL: &str = "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: heavy_unit, position_h: { x: 6, y: 1 } }
  - { type_id: heavy_unit, position_h: { x: 8.5, y: 1 } }
  - { type_id: heavy_unit, position_h: { x: 11, y: 1 } }
  - { type_id: heavy_unit, position_h: { x: 13.5, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
";

#[test]
fn a_technique_waits_in_the_tray() {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") = yaml_serde::from_str(HALL).expect("the hall should parse");
    game.start_run();
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .playtest
        .infinite_health = true;
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .owned_bonuses = vec![BonusPick::new("grab", BonusRarity::Epic)];
    // Techniques spend dust.
    game.app.world_mut().resource_mut::<RunSession>().dust = 100.0;
    game.tap(KeyCode::KeyU);
    game.run_seconds(0.1);
    let tray = game
        .app
        .world_mut()
        .query::<&Text>()
        .iter(game.app.world())
        .map(|text| text.0.clone())
        .collect::<Vec<_>>();
    assert!(
        tray.iter().any(|text| text == "GRAB"),
        "the tray says Grab is waiting to be used again: {tray:?}"
    );
}
