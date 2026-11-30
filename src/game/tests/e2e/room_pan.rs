use super::*;
use crate::game::{
    collision::PlatformSurface,
    interface::HealthBarFrame,
    room_pan::{CrossingPortal, DepartingRoom},
};

/// A door is crossed in the open: the player dissolves into the portal that
/// turns over the door they walk into, the room being left stays on screen
/// while the camera slides right into the next one, and they form back out of
/// the portal over the door they came in through before it closes behind them.
#[test]
fn the_camera_slides_into_the_next_room_and_the_entry_door_goes_once_it_lands() {
    let mut game = HeadlessGame::new();
    game.begin_run();
    game.defeat_enemies();
    game.take_bonus();
    game.tap(KeyCode::Digit1);

    // The door is walked into by hand rather than through
    // `leave_through_the_door`, so the leaving itself can be watched.
    game.step_toward_exit();
    game.tap(KeyCode::KeyE);
    game.wait_for_screen(GameScreen::Transitioning, 3.0);
    game.run_seconds(0.1);
    assert_eq!(
        game.portals(),
        1,
        "walking into the door turns a portal over it"
    );
    assert_eq!(
        game.player_clip(),
        "player_dissolve",
        "and the hero comes apart into its swirls"
    );
    assert_eq!(
        game.player_opacity(),
        1.0,
        "rather than fading out of the room"
    );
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
         room has yet to walk in"
    );
    assert_eq!(
        game.player_opacity(),
        0.0,
        "so nobody is on show while the camera travels"
    );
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

    assert_eq!(
        game.hud_shown(),
        Visibility::Visible,
        "crossing a door is still being in the run, so the HUD stays up"
    );

    // The room is entered before the camera has landed: with the last of the
    // crossing left to run, the door is already open and the player already on
    // their way out of it.
    let early_start_s = game.data().gameplay.room_flow.room_intro.early_start_s;
    while game.screen() == GameScreen::Panning && game.crossing_left_s() > early_start_s * 0.9 {
        game.app.update();
    }
    assert_eq!(
        game.screen(),
        GameScreen::Panning,
        "the camera is still on its way"
    );
    assert!(
        game.player_opacity() > 0.0,
        "with the player stepping out of the door to meet it"
    );
    assert_eq!(
        game.player_clip(),
        "player_materialize",
        "forming out of the portal's swirls rather than fading in"
    );
    assert_eq!(
        game.portals(),
        2,
        "one portal turning over each doorway: the one walked into, carried \
         off with the room behind, and the one being stepped out of"
    );
    assert!(
        game.entry_door_frames()
            .first()
            .is_some_and(|frame| *frame >= 2),
        "which has been opening for them"
    );

    game.wait_for_screen(GameScreen::RoomIntro, 3.0);
    assert_eq!(game.session().room_id, 1);
    assert_eq!(
        game.departing_room_pieces(),
        0,
        "the room behind is let go the moment the camera lands"
    );
    assert_eq!(
        game.portals(),
        1,
        "and the portal it was left through goes with it"
    );
    assert_eq!(
        game.entry_door_frames().len(),
        1,
        "and the door the player came in through stands in the new room"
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
    assert_eq!(
        game.entry_door_frames().len(),
        0,
        "once the player is in, the door they came through is gone"
    );
    assert_eq!(
        game.portals(),
        0,
        "and the portal over it has closed and gone with it"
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

    /// The frame each entry door on show is drawn on: 0 shut, 2 and up
    /// opening.
    fn entry_door_frames(&mut self) -> Vec<usize> {
        let world = self.app.world_mut();
        world
            .query_filtered::<&Sprite, With<EntryDoor>>()
            .iter(world)
            .filter_map(|sprite| sprite.texture_atlas.as_ref())
            .map(|atlas| atlas.index)
            .collect()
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

    /// How visible the player is, from 0 before they have walked in to 1 once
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

    /// How many portals are turning over doorways.
    fn portals(&mut self) -> usize {
        let world = self.app.world_mut();
        world
            .query_filtered::<Entity, With<CrossingPortal>>()
            .iter(world)
            .count()
    }

    fn players(&mut self) -> usize {
        let world = self.app.world_mut();
        world
            .query_filtered::<Entity, With<PlayerBody>>()
            .iter(world)
            .count()
    }
}
