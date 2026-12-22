//! Time in the gallery. The game runs in even frames, as many as the take
//! asks for between two pictures: none while it is paused, one after the
//! other as it plays, and hundreds at once to get somewhere in it.
//!
//! Each picture first runs the frame's ends alone (input, layout, drawing)
//! with the panels between them and the game left out, so they answer while
//! the take stands still, and the take itself never sees those frames.

use super::*;
use bevy::{
    app::{MainScheduleOrder, RunFixedMainLoop, SpawnScene},
    ecs::{
        message::{MessageRegistry, ShouldUpdateMessages},
        schedule::{InternedScheduleLabel, ScheduleLabel},
    },
    time::{TimeReceiver, TimeUpdateStrategy},
};
use std::time::{Duration, Instant};

/// What runs between two pictures.
#[derive(ScheduleLabel, Clone, Debug, Eq, Hash, PartialEq)]
struct Picture;

/// The gallery's own systems, run once a picture.
#[derive(ScheduleLabel, Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Panels;

/// How long the game may be played on between two pictures, so the window
/// goes on answering while a long take is gone through.
const LONGEST: Duration = Duration::from_millis(60);
/// Longer than this between two pictures is a hitch, not time to catch up on.
const HITCH_S: f32 = 0.1;

/// What `Main` runs, for a frame of the take and for the panels'.
#[derive(Resource)]
struct Frames {
    take: Vec<InternedScheduleLabel>,
    panels: Vec<InternedScheduleLabel>,
    /// A frame of the take was played since the last picture.
    played: bool,
}

/// The renderer's own clock, which the game would follow, one tick a picture:
/// the take keeps its own, and lets those ticks go.
#[derive(Resource)]
struct Unheeded(TimeReceiver);

pub(super) fn run_the_game_by_the_take(app: &mut App) {
    let take = app.world().resource::<MainScheduleOrder>().labels.clone();
    let still = [
        RunFixedMainLoop.intern(),
        Update.intern(),
        SpawnScene.intern(),
        StateTransition.intern(),
    ];
    let mut panels = Vec::new();
    for label in &take {
        if *label == PostUpdate.intern() {
            panels.push(Panels.intern());
        }
        if !still.contains(label) {
            panels.push(*label);
        }
    }
    app.insert_resource(Frames {
        take,
        panels,
        played: false,
    })
    .init_schedule(Panels)
    .add_systems(Picture, run_a_picture);
    app.main_mut().update_schedule = Some(Picture.intern());
}

fn run_a_picture(world: &mut World, mut last: Local<Option<Instant>>, mut owed: Local<f32>) {
    let since_s = last
        .replace(Instant::now())
        .map_or(0.0, |last| last.elapsed().as_secs_f32().min(HITCH_S));
    if let Some(ticks) = world.remove_resource::<TimeReceiver>() {
        world.insert_resource(Unheeded(ticks));
    }
    if let Some(ticks) = world.get_resource::<Unheeded>() {
        while ticks.0.0.try_recv().is_ok() {}
    }
    // The first frame starts the game up.
    if world.resource::<Gallery>().asked.is_some() {
        run_a_frame(world, true);
        return;
    }
    run_a_frame(world, false);
    let started = Instant::now();
    if world.resource::<Gallery>().reset {
        stage::set_the_stage(world);
        *owed = 0.0;
    }
    loop {
        let gallery = world.resource::<Gallery>();
        let measuring = gallery.track.length.is_none() && !gallery.live();
        if !measuring && gallery.seek.is_none() {
            break;
        }
        let there = |frame: usize| gallery.track.at >= frame.min(gallery.track.length());
        if !measuring && gallery.seek.is_some_and(there) {
            world.resource_mut::<Gallery>().seek = None;
            break;
        }
        if started.elapsed() > LONGEST {
            return;
        }
        play_a_frame(world, true);
        // Measured: it opens where it was asked to, or plays from its start.
        if measuring && world.resource::<Gallery>().track.length.is_some() {
            stage::set_the_stage(world);
            world.resource_mut::<Gallery>().stale = true;
        }
    }
    let gallery = world.resource::<Gallery>();
    if !gallery.playing {
        return;
    }
    let speed = SPEEDS.get(gallery.speed).map_or(1.0, |(speed, _)| *speed);
    *owed += since_s * speed / FRAME_S;
    while *owed >= 1.0 {
        *owed -= 1.0;
        let gallery = world.resource::<Gallery>();
        if gallery
            .track
            .length
            .is_some_and(|length| gallery.track.at >= length)
        {
            // Over: it starts again.
            stage::set_the_stage(world);
        }
        play_a_frame(world, false);
    }
}

/// Plays the take one frame on.
pub(super) fn play_a_frame(world: &mut World, muted: bool) {
    world.resource_mut::<Gallery>().muted = muted;
    if world.run_system_cached(hero::ready_the_hands).is_err() {
        error!("the hero could not be directed");
    }
    run_a_frame(world, true);
    stage::direct(world);
}

/// Runs `Main` once: a frame of the game, or the panels' with no time gone by.
pub(super) fn run_a_frame(world: &mut World, take: bool) {
    // What changed is told to the renderer frame by frame, and it only hears
    // of the last before a picture: with several, everything is told again, or
    // what changed in one before would go on being drawn with art let go of.
    let mut frames = world.resource_mut::<Frames>();
    if std::mem::replace(&mut frames.played, take) && take {
        for mut mesh in world.query::<&mut Mesh2d>().iter_mut(world) {
            mesh.set_changed();
        }
    }
    let labels = {
        let frames = world.resource::<Frames>();
        if take {
            frames.take.clone()
        } else {
            frames.panels.clone()
        }
    };
    world.resource_mut::<MainScheduleOrder>().labels = labels;
    world.insert_resource(TimeUpdateStrategy::ManualDuration(if take {
        Duration::from_secs_f32(FRAME_S)
    } else {
        Duration::ZERO
    }));
    // Messages last two frames, and the renderer reads them once a picture:
    // they are only let go of on the frame that opens one.
    if let Some(mut messages) = world.get_resource_mut::<MessageRegistry>() {
        messages.should_update = if take {
            ShouldUpdateMessages::Waiting
        } else {
            ShouldUpdateMessages::Ready
        };
    }
    world.run_schedule(Main);
}
