use super::*;

/// A hall of its own, so the scenario survives edits to the authored rooms:
/// two regular enemies and the boss, each standing on a slot its chapter fills.
const HALL: &str = "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { slot: 1, position_h: { x: 16, y: 1 } }
  - { slot: 2, position_h: { x: 18, y: 1 } }
  - { slot: boss, position_h: { x: 21, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
";

/// Plays the hall in `chapter_id` with the rolls' odds set to `stronger` and
/// `armor`, and lists who walked in and with how much armor.
fn walked_in(chapter_id: u8, stronger: f32, armor: Vec<f32>) -> Vec<(String, u8)> {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        *data.rooms.get_mut(&1).expect("room 1 should exist") =
            yaml_serde::from_str(HALL).expect("the hall should parse");
        let rolls = &mut data.gameplay.room_flow.enemy_rolls;
        rolls.stronger = stronger;
        rolls.armor = armor;
    }
    game.app.insert_resource(StartRoom {
        room_id: RoomConfig::HUB_ID,
        chapter_id,
    });
    game.start_run();
    assert_eq!(game.session().chapter_id, chapter_id);
    let world = game.app.world_mut();
    let mut enemies = world
        .query::<(&EnemyBody, &Transform)>()
        .iter(world)
        .map(|(enemy, transform)| {
            (
                transform.translation.x,
                enemy.type_id.to_string(),
                enemy.armor,
            )
        })
        .collect::<Vec<_>>();
    enemies.sort_by(|first, second| first.0.total_cmp(&second.0));
    enemies
        .into_iter()
        .map(|(_, type_id, armor)| (type_id, armor))
        .collect()
}

#[test]
fn a_room_brings_in_its_chapters_enemies_and_each_regular_one_rolls_apart() {
    let named = |pairs: &[(&str, u8)]| {
        pairs
            .iter()
            .map(|(type_id, armor)| ((*type_id).to_string(), *armor))
            .collect::<Vec<_>>()
    };
    // No luck at all: each slot holds its chapter's usual type, bare.
    assert_eq!(
        walked_in(1, 0.0, vec![0.0, 0.0, 0.0]),
        named(&[("blade_unit", 0), ("rifle_unit", 0), ("foreman", 0)])
    );
    // The same room in Chapter 2 holds Chapter 2's enemies.
    assert_eq!(
        walked_in(2, 0.0, vec![0.0, 0.0, 0.0]),
        named(&[("catto", 0), ("mage", 0), ("black_knight", 0)])
    );
    // Chapter 3 holds its own, and stands its slots' own type however the
    // stronger roll falls: it names no stronger type apart from its base yet.
    for stronger in [0.0, 1.0] {
        assert_eq!(
            walked_in(3, stronger, vec![0.0, 0.0, 0.0]),
            named(&[
                ("jade_swordsman", 0),
                ("crimson_duelist", 0),
                ("wetlands_boss", 0)
            ])
        );
    }
    // The stronger type and the armor are rolled apart: either comes without
    // the other, both may come together, and the boss rolls for neither.
    assert_eq!(
        walked_in(1, 1.0, vec![0.0, 0.0, 0.0]),
        named(&[
            ("dark_blade_unit", 0),
            ("dark_rifle_unit", 0),
            ("foreman", 0)
        ])
    );
    assert_eq!(
        walked_in(2, 0.0, vec![1.0, 0.0, 0.0]),
        named(&[("catto", 1), ("mage", 1), ("black_knight", 0)])
    );
    // Chapter 2's slots name forged monsters, which are their base type in
    // everything but the sheets they play, so the stronger roll changes who
    // walks in there as it does in Chapter 1.
    assert_eq!(
        walked_in(2, 1.0, vec![0.0, 0.0, 1.0]),
        named(&[("dark_catto", 3), ("dark_mage", 3), ("black_knight", 0)])
    );
}
