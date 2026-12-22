use super::*;
use crate::game::gallery::{
    Address, Gallery, GalleryPlugin, Subject,
    acts::Act,
    casts,
    hero::Move,
    orders::Order,
    stage::Shown,
    track::{Beat, Moment, Track},
};

/// The gallery opened on `address`, its first take measured.
fn gallery(address: &str) -> HeadlessGame {
    let address = address.parse::<Address>().expect("an address");
    let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let mut game = HeadlessGame::with_plugins(asset_root, None, |app| {
        app.add_plugins(GalleryPlugin {
            address,
            shots: false,
            panels: true,
            hitboxes: false,
        });
    });
    measure(&mut game);
    game
}

fn on_show(game: &HeadlessGame) -> &Gallery {
    game.app.world().resource::<Gallery>()
}

fn order(game: &mut HeadlessGame, order: Order) {
    game.app
        .world_mut()
        .resource_mut::<Gallery>()
        .orders
        .push(order);
    game.app.update();
}

/// Runs until the take on show was played to its end, then holds it.
fn measure(game: &mut HeadlessGame) {
    for _ in 0..2000 {
        let gallery = on_show(game);
        if gallery.track.length.is_some() && !gallery.reset && gallery.seek.is_none() {
            break;
        }
        game.app.update();
    }
    assert!(
        on_show(game).track.length.is_some(),
        "the take should come to an end"
    );
    game.app.world_mut().resource_mut::<Gallery>().playing = false;
}

/// What the enemy on show is drawn as now.
fn drawn(game: &mut HeadlessGame) -> (String, usize) {
    let world = game.app.world_mut();
    world
        .query_filtered::<&AnimatedSprite, With<Shown>>()
        .iter(world)
        .next()
        .map(|animation| (animation.sheet.clone(), animation.frame))
        .expect("an enemy stands on the stage")
}

fn go_to(game: &mut HeadlessGame, frame: usize) {
    order(game, Order::GoTo(frame));
    for _ in 0..200 {
        if on_show(game).seek.is_none() && !on_show(game).reset {
            break;
        }
        game.app.update();
    }
    assert_eq!(on_show(game).track.at, frame);
}

#[test]
fn an_attack_is_measured_and_goes_the_same_way_again() {
    let mut game = gallery("foreman/ram");
    let track = &on_show(&game).track;
    let moments = track.moments.clone();
    let strike = *track.strikes.first().expect("the ram lands");
    let windup = game
        .data()
        .enemies
        .types
        .get("foreman")
        .and_then(|foreman| foreman.attacks.first())
        .map(|ram| (ram.windup_s / FRAME_S).round() as i64)
        .and_then(|frames| usize::try_from(frames).ok())
        .expect("the ram has a wind-up");
    let wound_up = moments
        .iter()
        .filter(|moment| moment.beat == Beat::WindUp)
        .count();
    assert!(
        wound_up.abs_diff(windup) <= 1,
        "its wind-up lasts what the YAML says: {wound_up} frames for {windup}"
    );
    assert!(
        !track.wounds.is_empty(),
        "the hero stands where the ram lands"
    );
    // Forward, back before the strike, forward past it.
    for frame in [strike + 1, 5, strike + 12, strike - 3] {
        go_to(&mut game, frame);
        let Moment {
            sheet, frame: cell, ..
        } = moments.get(frame - 1).expect("a frame of the take").clone();
        assert_eq!(drawn(&mut game), (sheet, cell), "frame {frame}");
    }
}

#[test]
fn keys_pause_step_and_leave_the_hero_alone() {
    let mut game = gallery("blade_unit/attack");
    go_to(&mut game, 10);
    let hero = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .iter(world)
            .next()
            .expect("a hero")
            .translation
            .x
    };
    let stood = hero(&mut game);
    game.tap(KeyCode::ArrowRight);
    game.tap(KeyCode::ArrowRight);
    assert_eq!(on_show(&game).track.at, 12);
    game.tap(KeyCode::ArrowLeft);
    assert_eq!(on_show(&game).track.at, 11);
    assert!(
        (hero(&mut game) - stood).abs() < 0.01,
        "the arrows are not theirs"
    );
    assert_eq!(game.screen(), GameScreen::Playing);

    game.tap(KeyCode::ArrowDown);
    assert_eq!(on_show(&game).act, Act::Appear, "the act after the attack");
    game.tap(KeyCode::KeyE);
    assert_eq!(on_show(&game).subject.to_string(), "dark_blade_unit");
    assert_eq!(
        on_show(&game).act,
        Act::Appear,
        "the same act of its stronger type"
    );
}

#[test]
fn a_fight_hands_the_keys_to_the_player_until_escape() {
    let mut game = gallery("blade_unit/attack");
    game.app.world_mut().resource_mut::<Gallery>().playing = true;
    order(&mut game, Order::Show(Act::Fight(0)));
    let hero = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .iter(world)
            .next()
            .expect("a hero")
            .translation
            .x
    };
    // The gallery keeps to the wall clock: run until enough was played.
    let play = |game: &mut HeadlessGame, frames: usize| {
        let until = on_show(game).track.at + frames;
        for _ in 0..200_000 {
            if on_show(game).track.at >= until {
                return;
            }
            game.app.update();
        }
    };
    play(&mut game, 5);
    let stood = hero(&mut game);
    game.key(KeyCode::KeyA, ButtonState::Pressed);
    play(&mut game, 20);
    game.key(KeyCode::KeyA, ButtonState::Released);
    assert!(
        hero(&mut game) < stood - 0.5 * H_WORLD_UNITS,
        "the hero runs"
    );
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Playing, "nothing is paused");
    assert_eq!(
        on_show(&game).act,
        Act::Attack(0),
        "back to the first attack"
    );
}

/// Every act of every enemy a chapter brings in plays and ends by itself.
fn every_act_of(chapter_id: u8, stronger: bool) {
    let mut game = gallery("blade_unit/hurt");
    let cast = casts(game.data())
        .into_iter()
        .find(|cast| cast.chapter_id == chapter_id)
        .expect("the chapter is made");
    let enemies = cast
        .slots
        .into_iter()
        .flatten()
        .map(|slot| if stronger { slot.stronger } else { slot.base })
        .chain(cast.boss.filter(|_| !stronger));
    let mut wrong = Vec::new();
    for enemy in enemies {
        order(&mut game, Order::Pick(Subject::Enemy(enemy.clone())));
        for named in on_show(&game).acts.clone() {
            if matches!(named.act, Act::Fight(_) | Act::Clip(_)) {
                continue;
            }
            order(&mut game, Order::Show(named.act.clone()));
            measure(&mut game);
            let track = &on_show(&game).track;
            let has = |beat| track.moments.iter().any(|moment| moment.beat == beat);
            let length = track.length.unwrap_or(0);
            let played = match named.act {
                Act::Attack(_) => has(Beat::WindUp),
                Act::Appear => has(Beat::Arrive),
                Act::Hurt => length > 15,
                Act::Die => has(Beat::Down),
                Act::Turn(_) => has(Beat::Turn) || has(Beat::Recover),
                _ => true,
            };
            if !played || length >= 12 * 60 {
                wrong.push(format!("{enemy}/{}: {length} frames", named.name));
            }
        }
    }
    assert!(wrong.is_empty(), "never came, or never ended: {wrong:#?}");
}

macro_rules! chapters {
    ($($name:ident: $chapter:literal, $stronger:literal),* $(,)?) => {
        $(#[test]
        fn $name() {
            every_act_of($chapter, $stronger);
        })*
    };
}

chapters! {
    every_act_of_chapter_1_plays: 1, false,
    every_act_of_chapter_1_plays_stronger: 1, true,
    every_act_of_chapter_2_plays: 2, false,
    every_act_of_chapter_2_plays_stronger: 2, true,
    every_act_of_chapter_3_plays: 3, false,
    every_act_of_chapter_3_plays_stronger: 3, true,
    every_act_of_chapter_4_plays: 4, false,
    every_act_of_chapter_4_plays_stronger: 4, true,
    every_act_of_chapter_5_plays: 5, false,
    every_act_of_chapter_5_plays_stronger: 5, true,
    every_act_of_chapter_6_plays: 6, false,
    every_act_of_chapter_6_plays_stronger: 6, true,
    every_act_of_chapter_7_plays: 7, false,
    every_act_of_chapter_7_plays_stronger: 7, true,
    every_act_of_chapter_8_plays: 8, false,
    every_act_of_chapter_8_plays_stronger: 8, true,
    every_act_of_chapter_9_plays: 9, false,
    every_act_of_chapter_9_plays_stronger: 9, true,
}

/// Every act `subject` has, but those in the player's hands, each measured and
/// handed to `wrong` with its take.
fn every_act(address: &str, wrong: impl Fn(&Act, &Track) -> bool) {
    let mut game = gallery(address);
    let mut failed = Vec::new();
    for named in on_show(&game).acts.clone() {
        if matches!(named.act, Act::Fight(_)) {
            continue;
        }
        order(&mut game, Order::Show(named.act.clone()));
        measure(&mut game);
        let track = &on_show(&game).track;
        if wrong(&named.act, track) {
            let beats = track.moments.iter().map(|moment| moment.beat);
            let mut beats = beats.collect::<Vec<_>>();
            beats.dedup();
            failed.push(format!("{}: {:?} {beats:?}", named.name, track.length));
        }
    }
    assert!(failed.is_empty(), "not what was asked for: {failed:#?}");
}

/// Each move the hero is asked for is the one they make.
fn every_move_with(address: &str, blows: [usize; 3]) {
    every_act(address, |act, track| {
        let has = |beat| track.moments.iter().any(|moment| moment.beat == beat);
        let plays = |clip: &str| track.moments.iter().any(|moment| moment.sheet == clip);
        let [combo, air_combo, heavy] = blows;
        let done = match act {
            Act::Move(Move::Combo) => track.strikes.len() == combo,
            Act::Move(Move::AirCombo) => has(Beat::Air) && track.strikes.len() == air_combo,
            // Its press throws an Attack first.
            Act::Move(Move::Heavy) => track.strikes.len() == heavy + 1,
            Act::Move(Move::Slam) => track.strikes.len() == 1 && has(Beat::Strike),
            Act::Move(Move::Dash | Move::Pounce) => has(Beat::Dash),
            Act::Move(Move::AirDash) => has(Beat::Dash) && has(Beat::Air),
            Act::Move(Move::Run) => plays("player_jog"),
            Act::Move(Move::Jump | Move::DoubleJump) => has(Beat::Air),
            Act::Move(Move::WallJump) => plays("player_wall_slide") && plays("player_wall_jump"),
            Act::Move(Move::Ledge) => track
                .moments
                .iter()
                .any(|moment| moment.sheet.starts_with("player_ledge_")),
            Act::Move(Move::Release) => plays("player_release"),
            Act::Move(Move::Grab) => plays("player_grab"),
            Act::Hurt => has(Beat::Hurt) && !track.wounds.is_empty(),
            Act::Die => has(Beat::Down) && plays("player_death_dissolve"),
            Act::Clip(clip) => plays(&format!("player_{clip}")),
            _ => false,
        };
        !done || track.length.is_none_or(|length| length >= 12 * 60)
    });
}

#[test]
fn every_move_of_the_hero_plays() {
    every_move_with("hero", [3, 3, 5]);
}

#[test]
fn every_move_with_the_sword_plays() {
    every_move_with("hero.sword+2", [2, 2, 1]);
}

#[test]
fn every_move_with_the_axe_plays() {
    every_move_with("hero.axe+3", [1, 1, 1]);
}

/// The hero is dressed for their own acts, and bare again for an enemy's.
#[test]
fn an_enemy_after_the_hero_finds_them_as_they_were() {
    let mut game = gallery("hero.sword+2/attack");
    assert!(game.session().has_bonus("grab"));
    assert!(game.session().dust > 0.0);
    let enemy = "blade_unit".parse().expect("an enemy");
    order(&mut game, Order::Pick(Subject::Enemy(enemy)));
    measure(&mut game);
    let session = game.session();
    assert!(session.weapon.is_none() && session.owned_bonuses.is_empty());
    assert_eq!(session.dust, 0.0);
}

/// Every view of a place opens and ends, and only the gate's opens it.
fn every_view_of(place: &str) {
    let mut game = gallery(&format!("{place}/backdrop"));
    for named in on_show(&game).acts.clone() {
        // Those the pool shares are gone through in the first chapter.
        if place != "chapter_1" && named.name.starts_with("room_") {
            continue;
        }
        order(&mut game, Order::Show(named.act.clone()));
        measure(&mut game);
        assert_eq!(game.screen(), GameScreen::Playing, "{}", named.name);
        let sounds = &on_show(&game).track.sounds;
        let opened = sounds.iter().any(|heard| heard.cue == "DoorOpen");
        assert_eq!(opened, named.name == "gate", "{}", named.name);
    }
}

macro_rules! places {
    ($($name:ident: $place:literal),* $(,)?) => {
        $(#[test]
        fn $name() {
            every_view_of($place);
        })*
    };
}

places! {
    every_view_of_the_hub_is_shown: "hub",
    every_view_of_chapter_1_is_shown: "chapter_1",
    every_view_of_chapter_2_is_shown: "chapter_2",
    every_view_of_chapter_3_is_shown: "chapter_3",
    every_view_of_chapter_4_is_shown: "chapter_4",
    every_view_of_chapter_5_is_shown: "chapter_5",
    every_view_of_chapter_6_is_shown: "chapter_6",
    every_view_of_chapter_7_is_shown: "chapter_7",
    every_view_of_chapter_8_is_shown: "chapter_8",
    every_view_of_chapter_9_is_shown: "chapter_9",
}

#[test]
fn every_recording_is_heard_for_as_long_as_it_lasts() {
    every_act("sounds", |_, track| {
        let sounding = track
            .moments
            .iter()
            .filter(|moment| moment.beat == Beat::Sound)
            .count();
        let named = track
            .sounds
            .iter()
            .filter(|heard| heard.recording.is_some())
            .count();
        sounding == 0 || named != 1
    });
}

/// With a window, though none is drawn: the pointer is wherever it is put.
#[test]
fn the_mouse_reads_a_hint_shows_an_act_and_drags_through_the_take() {
    use crate::game::gallery::{orders::Press, panels::Hint, timeline::Line};
    use bevy::{input::mouse::MouseButtonInput, ui::UiGlobalTransform, window::PrimaryWindow};
    let mut game = gallery("foreman/ram");
    let window = game
        .app
        .world_mut()
        .spawn((
            Window {
                resolution: (1280, 720).into(),
                ..default()
            },
            PrimaryWindow,
        ))
        .id();
    for _ in 0..4 {
        game.app.update();
    }
    let point = |game: &mut HeadlessGame, at: Vec2| {
        let mut entity = game.app.world_mut().entity_mut(window);
        entity
            .get_mut::<Window>()
            .expect("the window")
            .set_cursor_position(Some(at));
        game.app.update();
        game.app.update();
    };
    let button = |game: &mut HeadlessGame, state: ButtonState| {
        game.app.world_mut().write_message(MouseButtonInput {
            button: MouseButton::Left,
            state,
            window,
        });
        game.app.update();
    };
    let pressed_at = |game: &mut HeadlessGame, order: &Order| {
        let world = game.app.world_mut();
        world
            .query::<(&Press, &UiGlobalTransform)>()
            .iter(world)
            .find(|(press, _)| press.order == *order)
            .map(|(_, transform)| transform.translation)
            .expect("the panels offer it")
    };

    let copy = pressed_at(&mut game, &Order::Copy);
    point(&mut game, copy);
    let world = game.app.world_mut();
    let hints = world
        .query_filtered::<(&Visibility, &Children), With<Hint>>()
        .iter(world)
        .map(|(visibility, children)| (*visibility, children.to_vec()))
        .collect::<Vec<_>>();
    let (visibility, words) = hints.first().expect("one hint");
    assert_eq!(*visibility, Visibility::Inherited);
    let words = words
        .iter()
        .filter_map(|child| game.app.world().get::<Text>(*child))
        .map(|text| text.0.as_str())
        .collect::<String>();
    assert!(words.starts_with("copy"), "it says what it does: {words:?}");

    let world = game.app.world_mut();
    let (line, middle) = world
        .query_filtered::<(&ComputedNode, &UiGlobalTransform), With<Line>>()
        .iter(world)
        .map(|(node, transform)| (node.size(), transform.translation))
        .next()
        .expect("the timeline");
    point(&mut game, middle);
    button(&mut game, ButtonState::Pressed);
    let quarter = middle - Vec2::X * line.x / 4.0;
    point(&mut game, quarter);
    button(&mut game, ButtonState::Released);
    for _ in 0..30 {
        game.app.update();
    }
    let track = &on_show(&game).track;
    let length = track.length.expect("measured");
    assert!(
        track.at.abs_diff(length / 4) <= 1,
        "dragged to a quarter of {length}: {}",
        track.at
    );
    assert!(!on_show(&game).playing, "and held there");

    let die = pressed_at(&mut game, &Order::Show(Act::Die));
    point(&mut game, die);
    button(&mut game, ButtonState::Pressed);
    button(&mut game, ButtonState::Released);
    assert_eq!(on_show(&game).act, Act::Die);
}

/// The game puts its own view back on every frame: were a picture drawn from
/// that one, the whole stage would blink between two zooms.
#[test]
fn the_view_holds_its_zoom_from_one_picture_to_the_next() {
    let mut game = gallery("blade_unit/attack");
    game.app.world_mut().resource_mut::<Gallery>().playing = true;
    let height_h = game.data().gameplay.viewport.height_h;
    // Twice as near as the game's own view, in the renderer's own terms.
    let nearer = 2.0 * 2.0 / (height_h * H_WORLD_UNITS);
    let from = on_show(&game).track.at;
    let mut moved = false;
    for picture in 0..400 {
        game.app.update();
        let world = game.app.world_mut();
        let drawn = world
            .query_filtered::<&Camera, With<RoomCamera>>()
            .iter(world)
            .next()
            .expect("the room's camera")
            .clip_from_view()
            .y_axis
            .y;
        assert!(
            (drawn / nearer - 1.0).abs() < 1e-3,
            "picture {picture}: {drawn} for {nearer}"
        );
        moved |= on_show(&game).track.at != from;
    }
    assert!(moved, "the take played meanwhile");
}
