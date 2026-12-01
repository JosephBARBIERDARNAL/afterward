use super::*;
use crate::game::{
    collision::PlatformSurface, drift::Smoke, interface::HealthBarFrame, motes::Mote,
    room_pan::DepartingRoom,
};

/// A room is left as smoke rather than through a door: once its bonus has
/// opened, the room carries the hero on by itself. They come apart where they
/// stand, the room being left stays on screen while the camera slides right
/// into the next one, the smoke streams across the gap, and the hero forms
/// out of it on the far side.
#[test]
fn the_hero_drifts_as_smoke_into_the_next_room_while_the_camera_slides() {
    let mut game = HeadlessGame::new();
    game.begin_run();
    game.defeat_enemies();
    game.take_bonus();
    game.tap(KeyCode::Digit1);
    game.wait_for_screen(GameScreen::Playing, 3.0);
    assert!(game.session().way_open);

    // Nothing is pressed: the room carries the player on by itself.
    game.wait_for_screen(GameScreen::Transitioning, 5.0);
    assert_eq!(game.session().room_id, 0, "from the room they stand in");
    let stood_at = game.player_at();
    game.run_seconds(0.1);
    assert_eq!(
        game.player_clip(),
        "player_dissolve",
        "the hero comes apart"
    );
    assert_eq!(game.player_at(), stood_at, "where they stand");
    assert_eq!(game.player_opacity(), 1.0, "rather than fading out");
    assert!(game.motes() > 0, "shedding specks of smoke");
    game.skip_any_prologue();

    game.wait_for_screen(GameScreen::Panning, 3.0);
    assert!(
        game.departing_room_pieces() > 0,
        "the room being left is still drawn while the camera crosses"
    );
    assert_eq!(
        game.players(),
        1,
        "the player it left behind is gone, and the one waiting in the next \
         room has yet to form"
    );
    assert_eq!(
        game.player_opacity(),
        0.0,
        "so nobody is on show while the camera travels"
    );
    let smoke_from = game.smoke_at().expect("the smoke sets off");
    let started_at = game.camera_center().x;
    // How long the crossing takes is its own business: it runs at a steady
    // speed, so a wide room takes longer than a narrow one.
    let crossing_s = game
        .app
        .world()
        .resource::<PhaseTimer>()
        .0
        .duration()
        .as_secs_f32();
    game.run_seconds(crossing_s / 2.0);
    let halfway = game.camera_center().x;
    assert!(
        halfway > started_at,
        "the camera travels right, from {started_at} to {halfway}"
    );
    let smoke_halfway = game.smoke_at().expect("the smoke is on its way");
    assert!(
        smoke_halfway.x > smoke_from.x,
        "and the smoke streams along with it, from {smoke_from} to {smoke_halfway}"
    );
    assert_eq!(
        game.hud_shown(),
        Visibility::Visible,
        "crossing into the next room is still being in the run, so the HUD \
         stays up"
    );

    // The room is entered before the camera has landed: with the last of the
    // crossing left to run, the smoke has come down on the spawn and the hero
    // is forming out of it.
    let early_start_s = game.data().gameplay.room_flow.room_intro.early_start_s;
    while game.screen() == GameScreen::Panning && game.crossing_left_s() > early_start_s * 0.9 {
        game.app.update();
    }
    assert_eq!(
        game.screen(),
        GameScreen::Panning,
        "the camera is still on its way"
    );
    assert_eq!(game.smoke_at(), None, "the smoke has landed");
    assert!(
        game.player_opacity() > 0.0,
        "with the player forming to meet the camera"
    );
    assert_eq!(game.player_clip(), "player_materialize");

    game.wait_for_screen(GameScreen::RoomIntro, 3.0);
    assert_eq!(game.session().room_id, 1);
    assert_eq!(
        game.departing_room_pieces(),
        0,
        "the room behind is let go the moment the camera lands"
    );
    assert!(
        game.camera_center().x > halfway,
        "with the camera in the room it crossed into"
    );

    game.wait_for_screen(GameScreen::Playing, 5.0);
    assert_eq!(
        game.platform_colliders(),
        PlatformSurface::of_room(
            game.data().rooms.get(&1).expect("the room is in the data"),
            game.data()
        )
        .len(),
        "the room being played is the only one the player can walk into: a \
         platform of the room left behind would stand in this one as an \
         invisible wall"
    );
    assert_eq!(game.players(), 1, "and they are the one standing there");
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

    fn departing_room_pieces(&mut self) -> usize {
        let world = self.app.world_mut();
        world
            .query_filtered::<Entity, With<DepartingRoom>>()
            .iter(world)
            .count()
    }

    /// How many platforms the player can walk into, drawn or not.
    fn platform_colliders(&mut self) -> usize {
        let world = self.app.world_mut();
        world
            .query_filtered::<Entity, With<PlatformSurface>>()
            .iter(world)
            .count()
    }

    /// How much of the crossing is left to run.
    fn crossing_left_s(&self) -> f32 {
        self.app.world().resource::<PhaseTimer>().0.remaining_secs()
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

    fn players(&mut self) -> usize {
        let world = self.app.world_mut();
        world
            .query_filtered::<Entity, With<PlayerBody>>()
            .iter(world)
            .count()
    }
}
