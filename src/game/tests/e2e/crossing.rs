use super::*;
use crate::game::{
    collision::PlatformSurface,
    crossing::{ChapterTitle, Iris},
    drift::Smoke,
    interface::HealthBarFrame,
    motes::Mote,
};

/// A room is left as smoke, in the dark, rather than through a door or with
/// the camera sliding across: once its way on is open (here, the Hub's bonus
/// chosen), the room carries the hero on by itself. They come apart where they stand as the dark closes in
/// on them; the next room is stood up in the dark while the smoke drifts over
/// it to the spawn; and the light opens back out from the hero as they form.
/// The camera never travels.
#[test]
fn the_hero_crosses_the_dark_as_smoke_and_the_light_opens_out_from_them() {
    let mut game = HeadlessGame::new();
    game.begin_run();
    game.choose_opening_bonus();
    assert!(game.session().way_open);
    assert_eq!(game.iris_radius(), None, "the room stands in its own light");

    // Nothing is pressed: the room carries the player on by itself.
    game.wait_for_screen(GameScreen::Transitioning, 5.0);
    assert_eq!(game.session().room_id, 0, "from the room they stand in");
    let stood_at = game.player_at();
    game.run_seconds(0.1);
    let closing = game.iris_radius().expect("the dark closes in");
    assert_eq!(
        game.player_clip(),
        "player_dissolve",
        "the hero comes apart"
    );
    assert_eq!(game.player_at(), stood_at, "where they stand");
    assert!(game.motes() > 0, "shedding specks of smoke");
    game.run_seconds(0.2);
    let closer = game.iris_radius().expect("the dark closes in");
    assert!(closer < closing, "on them, from {closing} to {closer}");

    game.wait_for_screen(GameScreen::Crossing, 3.0);
    assert_eq!(
        game.iris_radius(),
        Some(0.0),
        "the screen is dark but for the smoke"
    );
    let first = game
        .session()
        .room_order
        .get(1)
        .expect("the run orders its rooms")
        .room_id;
    assert_eq!(
        game.session().room_id,
        first,
        "the next room stands in the dark"
    );
    let room = game
        .data()
        .rooms
        .get(&first)
        .expect("the room is in the data")
        .with_doorways(&game.data().props);
    let gates = usize::from(room.entrance_h().is_some()) + usize::from(room.exit_h().is_some());
    assert_eq!(
        game.platform_colliders(),
        PlatformSurface::of_room(&room, game.data()).len() + gates,
        "and only it: a platform of the room left would stand in this one as \
         an invisible wall"
    );
    assert_eq!(game.players(), 1, "its player has yet to form");
    assert_eq!(game.player_opacity(), 0.0);
    let smoke_from = game.smoke_at().expect("the smoke drifts over the dark");
    let camera = game.camera_center();
    game.run_seconds(0.2);
    let smoke_on = game.smoke_at().expect("the smoke drifts over the dark");
    assert_ne!(smoke_from, smoke_on, "towards the spawn");
    assert_eq!(game.camera_center(), camera, "the camera does not travel");
    assert_eq!(
        game.hud_shown(),
        Visibility::Visible,
        "crossing into the next room is still being in the run, so the HUD \
         stays up"
    );

    game.wait_for_screen(GameScreen::RoomIntro, 3.0);
    game.run_seconds(0.1);
    assert_eq!(game.smoke_at(), None, "the smoke has landed");
    assert_eq!(
        game.player_clip(),
        "player_materialize",
        "the hero forms out of it"
    );
    assert!(game.player_opacity() > 0.0);
    let opening = game.iris_radius().expect("the light opens out");
    game.run_seconds(0.3);
    let wider = game.iris_radius().expect("the light opens out");
    assert!(wider > opening, "from the hero, from {opening} to {wider}");

    game.wait_for_screen(GameScreen::Playing, 5.0);
    assert_eq!(game.iris_radius(), None, "and the dark is gone");
    assert_eq!(game.players(), 1, "with the hero standing in the room");
}

impl HeadlessGame {
    fn camera_center(&mut self) -> Vec2 {
        let world = self.app.world_mut();
        world
            .query_filtered::<&Transform, With<RoomCamera>>()
            .single(world)
            .expect("the game draws through one camera")
            .translation
            .truncate()
    }

    /// How many platforms the player can walk into, drawn or not.
    fn platform_colliders(&mut self) -> usize {
        let world = self.app.world_mut();
        world
            .query_filtered::<Entity, With<PlatformSurface>>()
            .iter(world)
            .count()
    }

    fn hud_shown(&mut self) -> Visibility {
        let world = self.app.world_mut();
        *world
            .query_filtered::<&Visibility, With<HealthBarFrame>>()
            .single(world)
            .expect("the run draws one health bar")
    }

    /// How visible the player is, from 0 before they have formed to 1 once
    /// they are standing in the room.
    fn player_opacity(&mut self) -> f32 {
        let world = self.app.world_mut();
        world
            .query_filtered::<&Sprite, With<PlayerBody>>()
            .single(world)
            .expect("a room holds one player")
            .color
            .alpha()
    }

    /// The clip the player is drawn from.
    fn player_clip(&mut self) -> String {
        let world = self.app.world_mut();
        world
            .query_filtered::<&AnimatedSprite, With<PlayerBody>>()
            .single(world)
            .expect("a room holds one player")
            .sheet
            .clone()
    }

    /// Where the smoke carrying the hero is, if it is on its way.
    fn smoke_at(&mut self) -> Option<Vec2> {
        let world = self.app.world_mut();
        world
            .query_filtered::<&Transform, With<Smoke>>()
            .iter(world)
            .next()
            .map(|transform| transform.translation.truncate())
    }

    fn player_at(&mut self) -> Vec2 {
        let world = self.app.world_mut();
        world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .single(world)
            .expect("a room holds one player")
            .translation
            .truncate()
    }

    fn motes(&mut self) -> usize {
        let world = self.app.world_mut();
        world.query::<&Mote>().iter(world).count()
    }

    /// How far the hole of light in the dark between two rooms is open, if
    /// the dark stands at all.
    fn iris_radius(&mut self) -> Option<f32> {
        let world = self.app.world_mut();
        world
            .query::<&Iris>()
            .iter(world)
            .next()
            .map(|iris| iris.radius)
    }

    fn players(&mut self) -> usize {
        let world = self.app.world_mut();
        world
            .query_filtered::<Entity, With<PlayerBody>>()
            .iter(world)
            .count()
    }
}

/// Into a new chapter the smoke crosses the city instead of the dark: the
/// dark opens out from it onto the skyline, the chapter's title stands over
/// it, and the dark closes back on it before the new room opens.
#[test]
fn a_new_chapter_is_crossed_into_over_the_city_under_its_title() {
    for chapter_id in 1..=3 {
        let mut game = HeadlessGame::new();
        let boss = RoomConfig::boss_room_id(chapter_id);
        game.app.insert_resource(StartRoom::new(boss));
        game.begin_run();
        assert_eq!(game.session().room_id, boss);
        game.defeat_enemies();
        game.take_bonus();
        game.choose_bonus(0);
        game.wait_for_screen(GameScreen::Crossing, 10.0);
        assert_eq!(
            game.session()
                .room_order
                .get(2)
                .map(|planned| planned.room_id),
            Some(game.session().room_id),
            "into the next chapter’s first drawn room"
        );
        assert_eq!(game.session().chapter_id, chapter_id + 1);
        let crossing_s = game
            .app
            .world()
            .resource::<PhaseTimer>()
            .0
            .duration()
            .as_secs_f32();
        game.run_seconds(crossing_s / 2.0);
        assert_eq!(game.screen(), GameScreen::Crossing);
        assert_eq!(
            game.app.world().resource::<SkylineVeil>().0,
            1.0,
            "the city stands over the new room"
        );
        assert!(
            game.iris_radius().is_some_and(|radius| radius > 1.0e3),
            "with the dark opened out onto it"
        );
        assert!(game.smoke_at().is_some(), "the smoke streaking over it");
        assert_eq!(
            game.chapter_title(),
            Some(String::from(match chapter_id {
                1 => "CHAPTER TWO",
                2 => "CHAPTER THREE",
                _ => "CHAPTER FOUR",
            })),
            "under the chapter's title"
        );

        game.wait_for_screen(GameScreen::RoomIntro, 5.0);
        assert!(
            game.iris_radius()
                .is_some_and(|radius| radius < H_WORLD_UNITS),
            "the dark closed back on it, and opens out from the hero"
        );
        assert_eq!(
            game.app.world().resource::<SkylineVeil>().0,
            0.0,
            "and the city is gone"
        );
        assert_eq!(game.chapter_title(), None, "with the title");
        game.wait_for_screen(GameScreen::Playing, 10.0);
        assert_eq!(game.iris_radius(), None);
    }
}

impl HeadlessGame {
    /// The chapter's title standing over the city, while one does.
    fn chapter_title(&mut self) -> Option<String> {
        let world = self.app.world_mut();
        let children = world
            .query_filtered::<&Children, With<ChapterTitle>>()
            .iter(world)
            .next()?
            .to_vec();
        children
            .first()
            .and_then(|child| world.get::<Text>(*child))
            .map(|text| text.0.clone())
    }
}
