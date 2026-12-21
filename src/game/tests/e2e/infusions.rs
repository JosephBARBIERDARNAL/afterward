//! The kinds of dust a move is infused with (`combat/infusions.rs`): each
//! kind at work and seen, the combos of two, an infusion raised and
//! replaced through the bonus screen, and the critical hit.

use super::*;
use crate::game::{
    bonus_screen::BonusSpan,
    bonus_text::Description,
    combat::{DamageNumber, Eroding, Erosion, Fleck},
    interface::HeldLevel,
    marks::LevelTicks,
};
use bevy::text::FontSize;

/// A hall of its own, with a row of enemies ahead of the player: the first
/// within a hit's reach of the spawn, the others standing close together.
const HALL: &str = "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: heavy_unit, position_h: { x: 3.9, y: 1 } }
  - { type_id: heavy_unit, position_h: { x: 6.5, y: 1 } }
  - { type_id: heavy_unit, position_h: { x: 8, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
";

/// The game in `HALL` holding `owned` and `dust`, with no armor rolled and
/// the hero unhurt by what is not measured.
fn in_the_hall(owned: &[(&str, BonusRarity)], dust: f32) -> HeadlessGame {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.gameplay.room_flow.enemy_rolls.armor.clear();
        *data.rooms.get_mut(&1).expect("room 1 should exist") =
            yaml_serde::from_str(HALL).expect("the hall should parse");
    }
    game.start_run();
    game.app
        .world_mut()
        .resource_scope(|world, mut session: Mut<RunSession>| {
            let data = world.resource::<GameData>();
            for (id, rarity) in owned {
                session.take(data, BonusPick::new(id, *rarity));
            }
            session.dust = dust;
            session.playtest.infinite_health = true;
        });
    game
}

/// The enemies of the hall, nearest the spawn first.
fn row(game: &mut HeadlessGame) -> Vec<Entity> {
    let world = game.app.world_mut();
    let mut found = world
        .query::<(Entity, &EnemyBody, &Transform)>()
        .iter(world)
        .map(|(entity, _, transform)| (transform.translation.x, entity))
        .collect::<Vec<_>>();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, entity)| entity).collect()
}

/// What is measured of an enemy.
struct Seen {
    health: f32,
    max_health: f32,
    armor: u8,
    knockback_velocity: f32,
    hurt_timer: f32,
    eroding: bool,
}

fn body(game: &mut HeadlessGame, entity: Entity) -> Seen {
    let enemy = game
        .app
        .world()
        .get::<EnemyBody>(entity)
        .expect("the enemy stands");
    Seen {
        health: enemy.health,
        max_health: enemy.max_health,
        armor: enemy.armor,
        knockback_velocity: enemy.knockback_velocity,
        hurt_timer: enemy.hurt_timer,
        eroding: enemy.dust_on.eroding(),
    }
}

fn set_body(game: &mut HeadlessGame, entity: Entity, change: impl FnOnce(&mut EnemyBody)) {
    let mut enemy = game
        .app
        .world_mut()
        .get_mut::<EnemyBody>(entity)
        .expect("the enemy stands");
    change(&mut enemy);
}

/// How many flecks of `kind`'s colour are flying.
fn flecks_of(game: &mut HeadlessGame, kind: DustKind) -> usize {
    let color = Color::from(game.data().bonuses.infusions.kinds[kind].color).to_srgba();
    let world = game.app.world_mut();
    world
        .query_filtered::<&Sprite, With<Fleck>>()
        .iter(world)
        .filter(|sprite| {
            let shown = sprite.color.to_srgba();
            (shown.red - color.red).abs() < 0.01
                && (shown.green - color.green).abs() < 0.01
                && (shown.blue - color.blue).abs() < 0.01
        })
        .count()
}

/// How many staggered bodies wear their stars.
fn stars(game: &mut HeadlessGame) -> usize {
    let world = game.app.world_mut();
    world
        .query::<&AnimatedSprite>()
        .iter(world)
        .filter(|animation| animation.sheet == "vfx_stunned")
        .count()
}

/// Whether the effect sheet `key` is playing.
fn plays(game: &mut HeadlessGame, key: &str) -> bool {
    let world = game.app.world_mut();
    world
        .query::<&AnimatedSprite>()
        .iter(world)
        .any(|animation| animation.sheet == key)
}

/// What the first hit of the combo pays into the dust.
fn per_hit(game: &HeadlessGame) -> f32 {
    game.data().weapon(None).dust.per_hit
}

#[test]
fn a_fast_hit_jumps_on_to_the_next_enemy_paying_a_little_dust_a_jump() {
    let mut game = in_the_hall(&[("fast_attack", BonusRarity::Common)], 50.0);
    let [first, second, third] = <[_; 3]>::try_from(row(&mut game)).expect("three enemies");
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.25);
    let level = &game.data().bonuses.infusions.kinds.fast;
    let (damage, cost) = (
        level.effect(BonusRarity::Common, "jump_damage"),
        level.effect(BonusRarity::Common, "jump_cost"),
    );
    assert!(body(&mut game, first).health < body(&mut game, first).max_health);
    let jumped_to = body(&mut game, second);
    assert!(
        (jumped_to.max_health - jumped_to.health - damage).abs() < 0.01,
        "the jump deals its damage to the next enemy"
    );
    let last = body(&mut game, third);
    assert_eq!(last.health, last.max_health, "one jump at level 1");
    assert!(
        (game.session().dust - (50.0 + per_hit(&game) - cost)).abs() < 0.01,
        "the jump pays its cost: {} left",
        game.session().dust
    );
    assert!(plays(&mut game, "dust_fast_snap"), "the jump is seen");
}

#[test]
fn a_fast_hit_jumps_no_further_than_the_dust_pays_for() {
    let mut game = in_the_hall(&[("fast_attack", BonusRarity::Legendary)], 0.0);
    let [_, second, _] = <[_; 3]>::try_from(row(&mut game)).expect("three enemies");
    // The hit itself pays less than a jump costs once the cost is raised.
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .bonuses
        .infusions
        .kinds
        .fast
        .levels
        .iter_mut()
        .for_each(|level| {
            level.insert(
                "jump_cost".to_owned(),
                yaml_serde::from_str("40").expect("a number"),
            );
        });
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.25);
    let next = body(&mut game, second);
    assert_eq!(next.health, next.max_health, "no dust, no jump");
}

#[test]
fn heavy_dust_breaks_more_armor_and_throws_back_and_staggers_paying_a_lot_at_once() {
    let mut game = in_the_hall(&[("heavy_attack", BonusRarity::Common)], 50.0);
    let first = *row(&mut game).first().expect("an enemy");
    set_body(&mut game, first, |enemy| enemy.armor = 2);
    let cost = game
        .data()
        .bonuses
        .infusions
        .kinds
        .heavy
        .effect(BonusRarity::Common, "cost");
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.25);
    assert_eq!(
        body(&mut game, first).armor,
        0,
        "the hit takes a layer, the Heavy Dust another"
    );
    assert!(
        (game.session().dust - (50.0 + per_hit(&game) - cost)).abs() < 0.01,
        "it pays its cost at once: {} left",
        game.session().dust
    );
    assert!(plays(&mut game, "dust_heavy_hit"), "it is seen");

    // On a body with no armor left, it throws it back and holds it.
    game.run_seconds(1.0);
    // Wounds meanwhile knock some dust out: enough again for another.
    game.app.world_mut().resource_mut::<RunSession>().dust = 50.0;
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.2);
    let shoved = body(&mut game, first);
    let melee = game.data().gameplay.player.melee.knockback_h_s;
    assert!(
        shoved.knockback_velocity.abs() > melee,
        "thrown back harder than a hit throws: {}",
        shoved.knockback_velocity
    );
    assert!(shoved.hurt_timer > 0.3, "staggered: {}", shoved.hurt_timer);
    assert!(stars(&mut game) > 0, "stars over its head while it reels");
}

#[test]
fn heavy_dust_does_nothing_without_the_dust_to_pay_for_it() {
    let mut game = in_the_hall(&[("heavy_attack", BonusRarity::Common)], 10.0);
    let first = *row(&mut game).first().expect("an enemy");
    set_body(&mut game, first, |enemy| enemy.armor = 2);
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.25);
    assert_eq!(body(&mut game, first).armor, 1, "only the hit's own layer");
    assert!(
        (game.session().dust - (10.0 + per_hit(&game))).abs() < 0.01,
        "nothing is spent"
    );
}

#[test]
fn eating_dust_clings_and_erodes_feeding_the_dust_and_waits_for_armor() {
    let mut game = in_the_hall(&[("eating_attack", BonusRarity::Common)], 0.0);
    let first = *row(&mut game).first().expect("an enemy");
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.25);
    assert!(body(&mut game, first).eroding, "it clings");
    let (struck, fed) = (body(&mut game, first).health, game.session().dust);
    game.run_seconds(1.5);
    assert!(
        body(&mut game, first).health < struck,
        "it erodes the body on its own"
    );
    assert!(game.session().dust > fed, "and feeds the dust as it eats");
    assert!(
        flecks_of(&mut game, DustKind::Eating) > 0,
        "grains come away"
    );

    set_body(&mut game, first, |enemy| enemy.armor = 1);
    let armored = body(&mut game, first).health;
    game.run_seconds(1.0);
    assert_eq!(
        body(&mut game, first).health,
        armored,
        "no erosion reaches a body behind its armor"
    );
    game.run_seconds(5.0);
    assert!(!body(&mut game, first).eroding, "and it lets go");
}

#[test]
fn contagion_carries_the_erosion_along_a_fast_jump() {
    let mut game = in_the_hall(
        &[
            ("fast_attack", BonusRarity::Common),
            ("eating_slam", BonusRarity::Common),
            ("contagion", BonusRarity::Epic),
        ],
        50.0,
    );
    let [first, second, _] = <[_; 3]>::try_from(row(&mut game)).expect("three enemies");
    set_body(&mut game, first, |enemy| {
        enemy.dust_on.cling(
            Erosion {
                dps: 4.0,
                left_s: 10.0,
                dust_per_s: 1.0,
            },
            0.5,
        );
    });
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.25);
    assert!(
        body(&mut game, second).eroding,
        "the enemy jumped to erodes too"
    );
}

#[test]
fn crumble_makes_an_eroding_body_fall_apart_under_heavy_dust() {
    let mut game = in_the_hall(
        &[
            ("heavy_attack", BonusRarity::Common),
            ("eating_dash", BonusRarity::Common),
            ("crumble", BonusRarity::Epic),
        ],
        50.0,
    );
    let first = *row(&mut game).first().expect("an enemy");
    set_body(&mut game, first, |enemy| {
        enemy.health = 40.0;
        enemy.dust_on.cling(
            Erosion {
                dps: 5.0,
                left_s: 10.0,
                dust_per_s: 1.0,
            },
            0.5,
        );
    });
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.25);
    assert!(
        game.app.world().get::<Eroding>(first).is_some(),
        "the erosion left lands at once and the body falls apart"
    );
}

#[test]
fn battering_throws_back_every_enemy_a_fast_jump_reaches() {
    let mut game = in_the_hall(
        &[
            ("fast_attack", BonusRarity::Common),
            ("heavy_dash", BonusRarity::Common),
            ("battering", BonusRarity::Epic),
        ],
        50.0,
    );
    let [_, second, _] = <[_; 3]>::try_from(row(&mut game)).expect("three enemies");
    let before = game.session().dust;
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.2);
    let jumped_to = body(&mut game, second);
    assert!(
        jumped_to.knockback_velocity.abs() > 1.0,
        "thrown back: {}",
        jumped_to.knockback_velocity
    );
    assert!(jumped_to.hurt_timer > 0.2, "and staggered");
    let cost = game
        .data()
        .bonuses
        .infusions
        .kinds
        .fast
        .effect(BonusRarity::Common, "jump_cost");
    assert!(
        (game.session().dust - (before + per_hit(&game) - cost)).abs() < 0.01,
        "with no more dust spent than the jump's"
    );
}

#[test]
fn a_dash_through_an_enemy_puts_the_dashs_dust_on_it() {
    let mut game = in_the_hall(&[("eating_dash", BonusRarity::Common)], 0.0);
    let first = *row(&mut game).first().expect("an enemy");
    game.tap(KeyCode::KeyL);
    game.run_seconds(0.3);
    assert!(
        body(&mut game, first).eroding,
        "the dash leaves its Eating Dust on the enemy it passed through"
    );
}

#[test]
fn each_move_throws_the_dust_it_holds_in_the_shape_of_the_weapons_blow() {
    for (weapon, held, shape) in [
        ("hands", "eating_attack", "dust_eating_thrust"),
        ("sword", "fast_attack", "dust_fast_sweep"),
        ("axe", "heavy_attack", "dust_heavy_sweep"),
    ] {
        let mut game = in_the_hall(&[(held, BonusRarity::Common)], 50.0);
        game.app.world_mut().resource_mut::<RunSession>().weapon =
            Some(weapon.parse().expect("a weapon's name"));
        game.tap(KeyCode::KeyJ);
        game.run_seconds(0.35);
        assert!(plays(&mut game, shape), "{weapon} throws {shape}");
    }
    let mut game = in_the_hall(&[("heavy_slam", BonusRarity::Common)], 50.0);
    game.tap(KeyCode::Space);
    game.run_seconds(0.2);
    game.key(KeyCode::KeyS, ButtonState::Pressed);
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.25);
    assert!(
        plays(&mut game, "dust_heavy_floor"),
        "the slam throws it out over the floor"
    );
}

#[test]
fn a_move_whose_dust_cannot_be_paid_for_is_thrown_bare() {
    let mut game = in_the_hall(&[("heavy_attack", BonusRarity::Common)], 0.0);
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.25);
    assert!(!plays(&mut game, "dust_heavy_thrust"));
}

/// The Axe's cleave pours in the dust held, but not what its own infusion
/// needs.
#[test]
fn the_axes_cleave_pays_for_its_infusion_before_it_pours_the_rest() {
    for kind in ["heavy_heavy", "fast_heavy"] {
        let mut game = in_the_hall(&[(kind, BonusRarity::Common)], 80.0);
        game.app.world_mut().resource_mut::<RunSession>().weapon =
            Some("axe".parse().expect("a weapon's name"));
        let [first, second, _] = <[_; 3]>::try_from(row(&mut game)).expect("three enemies");
        for entity in [first, second] {
            set_body(&mut game, entity, |enemy| {
                enemy.max_health = 1000.0;
                enemy.health = 1000.0;
            });
        }
        game.key(KeyCode::KeyJ, ButtonState::Pressed);
        game.run_seconds(0.9);
        let before = body(&mut game, first).health;
        let held = game.session().dust;
        game.key(KeyCode::KeyJ, ButtonState::Released);
        game.run_seconds(0.3);

        let data = game.data();
        let axe = data.weapon(game.session().weapon.as_ref());
        let cleave = axe.heavy.blows.last().expect("a cleave").damage;
        let per_unit = axe
            .heavy
            .spends_dust
            .as_ref()
            .expect("the Axe pours the dust into its cleave")
            .damage_per_unit;
        let kinds = &data.bonuses.infusions.kinds;
        let cost = if kind == "heavy_heavy" {
            kinds.heavy.effect(BonusRarity::Common, "cost")
        } else {
            kinds.fast.effect(BonusRarity::Common, "jump_cost")
        };
        let poured = (held - cost) / data.gameplay.dust.unit * per_unit;
        let (per_hit, dealt) = (axe.dust.per_hit, before - body(&mut game, first).health);
        assert!(
            (dealt - cleave - poured).abs() < 0.01,
            "{kind}: the rest is poured in: dealt {dealt}, not {}",
            cleave + poured
        );
        assert!(
            (game.session().dust - per_hit).abs() < 0.01,
            "{kind}: all of it is spent but the hit's own: {}",
            game.session().dust
        );
        if kind == "heavy_heavy" {
            assert!(stars(&mut game) > 0, "it staggers");
        } else {
            let next = body(&mut game, second);
            assert!(next.health < next.max_health, "it jumps on");
        }
    }
}

#[test]
fn a_dash_trails_its_dust_and_a_charging_heavy_gathers_its_own() {
    let mut game = in_the_hall(
        &[
            ("fast_dash", BonusRarity::Common),
            ("heavy_heavy", BonusRarity::Common),
        ],
        50.0,
    );
    game.tap(KeyCode::KeyL);
    game.run_seconds(0.1);
    assert!(flecks_of(&mut game, DustKind::Fast) > 0, "the dash's trail");
    game.run_seconds(1.0);
    assert_eq!(flecks_of(&mut game, DustKind::Heavy), 0);
    game.key(KeyCode::KeyJ, ButtonState::Pressed);
    game.run_seconds(0.4);
    assert!(
        flecks_of(&mut game, DustKind::Heavy) > 0,
        "the dust gathers as the Heavy charges"
    );
}

/// What the bonus screen writes over and under its offers, each text's spans
/// read in their order.
fn offer_texts(game: &mut HeadlessGame) -> String {
    let world = game.app.world_mut();
    let mut spans = world.query_filtered::<&TextSpan, With<BonusSpan>>();
    let spans = world
        .query_filtered::<&Children, With<Text>>()
        .iter(world)
        .map(|children| {
            spans
                .iter_many(world, children)
                .flatten()
                .map(|span| span.0.as_str())
                .collect::<String>()
        })
        .collect::<Vec<_>>();
    let descriptions = world
        .query::<&Description>()
        .iter(world)
        .map(|description| description.text.clone())
        .collect::<Vec<_>>();
    [spans, descriptions].concat().join(" | ")
}

/// The game on the bonus screen of a cleared room, owning `owned` and
/// offered `offers`.
fn offered(owned: &[(&str, BonusRarity)], offers: &[(&str, BonusRarity)]) -> HeadlessGame {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.defeat_enemies();
    game.take_bonus();
    game.app
        .world_mut()
        .resource_scope(|world, mut session: Mut<RunSession>| {
            let data = world.resource::<GameData>();
            session.owned_bonuses.clear();
            for (id, rarity) in owned {
                session.take(data, BonusPick::new(id, *rarity));
            }
            session.offered_bonuses = offers
                .iter()
                .map(|(id, rarity)| BonusPick::new(id, *rarity))
                .collect();
        });
    game.run_seconds(0.2);
    game
}

#[test]
fn taking_the_kind_a_move_holds_raises_its_level_on_the_bonus_screen() {
    let mut game = offered(
        &[("fast_attack", BonusRarity::Common)],
        &[
            ("fast_attack", BonusRarity::Common),
            ("vigor", BonusRarity::Common),
            ("fleet", BonusRarity::Common),
        ],
    );
    assert!(
        offer_texts(&mut game).contains("LEVEL 1 TO 2"),
        "{}",
        offer_texts(&mut game)
    );
    game.choose_bonus(0);
    game.wait_for_screen(GameScreen::Playing, 2.0);
    let session = game.session();
    assert_eq!(
        session.infusion(game.data(), MoveSlot::Attack),
        Some((DustKind::Fast, BonusRarity::Uncommon)),
        "level 2"
    );
}

/// The HUD counts the level of each move holding a kind, and the build
/// window lists the moves first, in their order, then the other families.
#[test]
fn the_hud_and_the_build_window_show_what_each_move_holds() {
    let mut game = in_the_hall(
        &[
            ("vigor", BonusRarity::Common),
            ("eating_slam", BonusRarity::Common),
            ("quicksilver", BonusRarity::Rare),
            ("fast_attack", BonusRarity::Rare),
        ],
        0.0,
    );
    game.run_seconds(0.1);
    let world = game.app.world_mut();
    let shown = world
        .query::<(&HeldLevel, &LevelTicks, &Visibility)>()
        .iter(world)
        .filter(|(.., visibility)| **visibility != Visibility::Hidden)
        .map(|(on, ticks, _)| (on.0, ticks.held))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(
        shown,
        BTreeMap::from([(MoveSlot::Attack, 3), (MoveSlot::Slam, 1)])
    );

    game.tap(KeyCode::Tab);
    assert_eq!(game.screen(), GameScreen::Build);
    let order = &game.app.world().resource::<BuildFocus>().order;
    assert_eq!(
        order.iter().map(|pick| &*pick.id).collect::<Vec<_>>(),
        ["fast_attack", "eating_slam", "quicksilver", "vigor"]
    );
}

#[test]
fn taking_another_kind_replaces_a_moves_dust_from_the_cards_level() {
    let mut game = offered(
        &[("fast_attack", BonusRarity::Epic)],
        &[
            ("heavy_attack", BonusRarity::Uncommon),
            ("vigor", BonusRarity::Common),
            ("fleet", BonusRarity::Common),
        ],
    );
    let texts = offer_texts(&mut game);
    for words in [
        "UNCOMMON - INFUSION - SPEND",
        "HEAVY DUST: ATTACK",
        "LEVEL 2, REPLACES FAST DUST LEVEL 4",
    ] {
        assert!(texts.contains(words), "{words} in {texts}");
    }
    game.choose_bonus(0);
    game.wait_for_screen(GameScreen::Playing, 2.0);
    let session = game.session();
    assert_eq!(
        session.infusion(game.data(), MoveSlot::Attack),
        Some((DustKind::Heavy, BonusRarity::Uncommon)),
        "the new kind at its own card's level"
    );
    assert!(
        !session.has_bonus("fast_attack"),
        "nothing of the old stays"
    );
}

#[test]
fn a_critical_hit_deals_twice_its_damage_and_is_written_large_in_its_own_colour() {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        *data.rooms.get_mut(&1).expect("room 1 should exist") =
            yaml_serde::from_str(HALL).expect("the hall should parse");
        // Every hit lands as a critical one.
        data.gameplay.player.melee.critical.chance = 1.0;
    }
    game.start_run();
    let health_of_the_nearest = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<(&EnemyBody, &Transform)>()
            .iter(world)
            .min_by(|a, b| a.1.translation.x.total_cmp(&b.1.translation.x))
            .map(|(enemy, _)| enemy.health)
            .expect("an enemy stands ahead")
    };
    let first_damage = |game: &HeadlessGame| {
        game.data()
            .weapon(None)
            .attack
            .steps
            .first()
            .expect("the combo has a first hit")
            .damage
    };
    {
        let mut session = game.app.world_mut().resource_mut::<RunSession>();
        session.playtest.infinite_health = true;
        // Until critical hits are bought at the merchant, none lands.
        session.critical_hits = false;
    }
    let before = health_of_the_nearest(&mut game);
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.3);
    let dealt = before - health_of_the_nearest(&mut game);
    assert!(
        (dealt - first_damage(&game)).abs() < 0.01,
        "no critical hit before they are bought: dealt {dealt}"
    );
    // Let the combo lapse, then buy them.
    game.run_seconds(1.5);
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .critical_hits = true;
    let before = health_of_the_nearest(&mut game);
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.3);
    let data = game.data();
    let first = data
        .weapon(None)
        .attack
        .steps
        .first()
        .expect("the combo has a first hit");
    let expected = first.damage * data.gameplay.player.melee.critical.damage_multiplier;
    let dealt = before - health_of_the_nearest(&mut game);
    assert!(
        (dealt - expected).abs() < 0.01,
        "a critical hit deals {expected}, dealt {dealt}"
    );
    // Its colour says what dealt it - the hero's own steel, not the dust's
    // - and only its size says it was critical.
    let tells = &game.data().gameplay.effects.tells;
    let (critical_px, critical_slam) = (tells.critical_px, tells.critical_slam);
    let world = game.app.world_mut();
    let (font, number) = world
        .query::<(&TextFont, &DamageNumber)>()
        .iter(world)
        .find(|(_, number)| number.slam > 1.0)
        .expect("the critical left its number");
    assert_eq!(number.color, Color::WHITE);
    assert!((number.slam - critical_slam).abs() < 0.01);
    let written = match font.font_size {
        FontSize::Px(size) => size / crate::game::fonts::FLOATING_TEXT_RESOLUTION,
        _ => 0.0,
    };
    assert!(
        (written - critical_px).abs() < 0.01,
        "written {critical_px} tall, not {written}"
    );
}
