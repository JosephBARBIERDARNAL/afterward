//! What a room's item offers (`flow::draw_bonus_offers`): three cards, one
//! of them always an infusion, and each family only once the run holds the
//! way to it. Every scenario clears an inline room with a blow and opens the
//! item on the spot it stands, then reads the cards on the bonus screen.

use super::*;
use crate::game::bonus_screen::BonusChoice;

/// A hall of its own with one enemy within a blow's reach of the spawn, and
/// the room's item standing on the spawn.
const HALL: &str = "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 4, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: blade_unit, position_h: { x: 4.9, y: 1 }, facing: left }
bonus: { x_h: 4, y_h: 1 }
";

/// Every trait, so a scenario's draw is left the families it is about.
const TRAITS: [&str; 5] = ["vigor", "deep_lungs", "precision", "fleet", "second_wind"];

/// The game on the bonus screen of `HALL`, cleared with one blow, with
/// `weapon` in hand, holding `owned` (each at its first rarity) and
/// `rerolls` to draw again with.
fn offered(weapon: Option<&str>, owned: &[&str], rerolls: u8) -> HeadlessGame {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.gameplay.room_flow.enemy_rolls.armor.clear();
        *data.rooms.get_mut(&1).expect("room 1 should exist") =
            yaml_serde::from_str(HALL).expect("the hall should parse");
    }
    game.app.world_mut().resource_mut::<RunSession>().weapon =
        weapon.map(|weapon| weapon.parse().expect("a weapon's name"));
    game.start_run();
    game.give_up_every_bonus();
    game.app
        .world_mut()
        .resource_scope(|world, mut session: Mut<RunSession>| {
            let data = world.resource::<GameData>();
            for id in owned {
                let bonus = data.bonuses.bonus(id).expect("in the pool");
                let rarity = *bonus.rarities.keys().next().expect("a version");
                session.take(data, BonusPick::new(id, rarity));
            }
            session.rerolls = rerolls;
            session.playtest.infinite_health = true;
        });
    let world = game.app.world_mut();
    for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
        enemy.health = 1.0;
        enemy.attack_cooldown = 1_000.0;
    }
    game.tap(KeyCode::KeyJ);
    game.wait_for_the_clear(3.0);
    game.take_bonus();
    game
}

/// The cards on offer, each with its family.
fn cards(game: &HeadlessGame) -> Vec<(String, BonusFamily)> {
    game.session()
        .offered_bonuses
        .iter()
        .map(|offer| {
            let bonus = game.data().bonuses.bonus(&offer.id).expect("in the pool");
            (offer.id.clone(), bonus.family.clone())
        })
        .collect()
}

/// The ids of the cards that are no infusion.
fn not_infusions(cards: &[(String, BonusFamily)]) -> BTreeSet<&str> {
    cards
        .iter()
        .filter(|(_, family)| !matches!(family, BonusFamily::Infusion(..)))
        .map(|(id, _)| id.as_str())
        .collect()
}

/// Draws the cards again with a reroll, through the screen.
fn reroll(game: &mut HeadlessGame) {
    for _ in 0..BonusChoice::OFFERS {
        game.tap(KeyCode::ArrowDown);
    }
    assert_eq!(game.session().selected_choice, BonusChoice::Reroll);
    game.tap(KeyCode::Enter);
    let animation_s = game.data().gameplay.room_flow.bonus_reroll_animation_s;
    game.run_seconds(animation_s + 0.1);
}

#[test]
fn every_draw_offers_three_cards_one_about_a_move_and_none_the_run_cannot_use() {
    let mut game = offered(None, &[], 8);
    for _ in 0..9 {
        let cards = cards(&game);
        assert_eq!(cards.len(), 3, "{cards:?}");
        assert_eq!(
            cards
                .iter()
                .map(|(id, _)| id)
                .collect::<BTreeSet<_>>()
                .len(),
            3,
            "three different cards: {cards:?}"
        );
        assert_eq!(
            cards
                .iter()
                .filter(|(_, family)| matches!(family, BonusFamily::Infusion(..)))
                .count(),
            1,
            "one card is about a move: {cards:?}"
        );
        for (id, family) in &cards {
            let fits = match family {
                BonusFamily::Infusion(_, slot) => *slot != MoveSlot::Technique,
                BonusFamily::WeaponUpgrade(weapon) => weapon.to_string() == "hands",
                BonusFamily::Trait => true,
                _ => false,
            };
            assert!(
                fits,
                "{id} ({family:?}) is offered to a run holding no kind of dust, no \
                 technique and the hands"
            );
        }
        if game.session().rerolls > 0 {
            reroll(&mut game);
        }
    }
}

#[test]
fn a_kind_upgrade_is_offered_once_its_kind_is_held_and_no_other() {
    let mut owned = vec!["fast_attack", "flurry", "siphon"];
    owned.extend(TRAITS);
    let game = offered(None, &owned, 0);
    let cards = cards(&game);
    assert_eq!(
        not_infusions(&cards),
        BTreeSet::from(["quicksilver", "forking"]),
        "Fast Dust held, its upgrades are what is left beside the infusion: {cards:?}"
    );
}

#[test]
fn a_combo_is_offered_once_both_its_kinds_are_held() {
    let mut owned = vec![
        "fast_attack",
        "eating_slam",
        "flurry",
        "siphon",
        "quicksilver",
        "forking",
        "gnawing",
        "gorging",
    ];
    owned.extend(TRAITS);
    let game = offered(None, &owned, 0);
    let cards = cards(&game);
    assert_eq!(
        not_infusions(&cards),
        BTreeSet::from(["contagion"]),
        "Fast and Eating held, their combo and not Heavy's: {cards:?}"
    );
    assert_eq!(cards.len(), 3, "the rest made up with infusions: {cards:?}");
}

#[test]
fn a_weapon_upgrade_is_offered_only_for_the_weapon_held() {
    for (weapon, upgrades) in [
        ("hands", ["flurry", "siphon"]),
        ("sword", ["riposte", "clean_cut"]),
        ("axe", ["sunder", "heft"]),
    ] {
        let game = offered(Some(weapon), &TRAITS, 0);
        let cards = cards(&game);
        assert_eq!(
            not_infusions(&cards),
            BTreeSet::from(upgrades),
            "with the {weapon}, its own upgrades: {cards:?}"
        );
    }
}

#[test]
fn vigor_taken_on_the_bonus_screen_raises_max_health_and_fills_it() {
    let mut game = offered(None, &[], 0);
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .offered_bonuses = vec![
        BonusPick::new("vigor", BonusRarity::Epic),
        BonusPick::new("fast_attack", BonusRarity::Common),
        BonusPick::new("fleet", BonusRarity::Common),
    ];
    let max_health = game.session().max_health;
    game.choose_bonus(0);
    game.wait_for_screen(GameScreen::Playing, 2.0);
    let gained = game
        .data()
        .bonuses
        .bonus("vigor")
        .and_then(|bonus| bonus.effect(BonusRarity::Epic, "max_health"))
        .expect("Vigor gives max health");
    let session = game.session();
    assert_eq!(session.max_health, max_health + gained);
    assert_eq!(session.health, session.max_health, "and fills it");
}

#[test]
fn fleet_runs_the_hero_faster() {
    let ran = |owned: &[&str]| {
        let mut game = HeadlessGame::new();
        *game
            .app
            .world_mut()
            .resource_mut::<GameData>()
            .rooms
            .get_mut(&1)
            .expect("room 1 should exist") =
            yaml_serde::from_str(&HALL.replace("x: 4.9", "x: 22")).expect("the hall should parse");
        game.start_run();
        game.give_up_every_bonus();
        game.app
            .world_mut()
            .resource_scope(|world, mut session: Mut<RunSession>| {
                let data = world.resource::<GameData>();
                for id in owned {
                    session.take(data, BonusPick::new(id, BonusRarity::Legendary));
                }
            });
        let x = |game: &mut HeadlessGame| {
            let world = game.app.world_mut();
            world
                .query_filtered::<&Transform, With<PlayerBody>>()
                .single(world)
                .expect("one hero")
                .translation
                .x
        };
        let from = x(&mut game);
        game.key(KeyCode::KeyD, ButtonState::Pressed);
        game.run_seconds(0.8);
        game.key(KeyCode::KeyD, ButtonState::Released);
        x(&mut game) - from
    };
    let (plain, fleet) = (ran(&[]), ran(&["fleet"]));
    assert!(plain > 0.0, "the hero runs");
    assert!(fleet > plain * 1.1, "{plain} plain, {fleet} with Fleet");
}
