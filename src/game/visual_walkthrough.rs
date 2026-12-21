use super::*;
use crate::game::{
    build_window::BuildFocus,
    room_won::Won,
    run_end::RunEndTally,
    stats::{PlayerStats, RunSummary},
    title::{Title, TitleStage},
};
use bevy::{
    app::AppExit,
    render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    window::{PrimaryWindow, WindowMode},
};
use std::{fs, path::PathBuf};

/// What a walkthrough is asked to look at. The whole run is a hundred rooms
/// long, so one is never walked from end to end: it is told where to look.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum WalkthroughScope {
    /// The main menu, the stats, and the pause menu with its settings
    /// and controls, over the start room.
    Menus,
    /// The rooms from `first` to `last`, then the way out of `last` up to the
    /// first frame of the room behind it: what a room leaves standing only
    /// shows once it is meant to be gone.
    Rooms { first: u16, last: u16 },
    /// The hero's dust in room 1, staged beat by beat (`DUST_BEATS`): half
    /// full, brimming, let go, knocked out by a wound, drawn in, refused.
    Dust,
    /// The hero's death in room 1, staged beat by beat (`DEATH_SHOTS`), on
    /// into the Hub opening from its starting spot.
    Death,
    /// Begin pressed on the main menu, beat by beat (`BEGIN_SHOTS`): the hero
    /// getting up off the roof's edge, hopping off it, and falling into the
    /// Hub.
    Begin,
}

/// The dust walkthrough's beats: at what second of room 1 each shot is
/// taken, and its name.
const DUST_SHOTS: [(f32, &str); 11] = [
    (1.6, "dust-half"),
    (2.25, "dust-brimming-flare"),
    (2.9, "dust-brimming"),
    (3.38, "dust-release-1"),
    (3.48, "dust-release-2"),
    (3.62, "dust-release-3"),
    (3.85, "dust-release-4"),
    (4.32, "dust-wound"),
    (4.9, "dust-wisps"),
    (5.42, "dust-gain"),
    (6.05, "dust-refused"),
];

/// The death walkthrough's beats: at what second of room 1 each shot is
/// taken (the fatal blow lands just after `DEATH_BLOW_S`; the game's clock,
/// and so this one, holds still through its freeze), and its name.
const DEATH_SHOTS: [(f32, &str); 11] = [
    (1.08, "death-01-blow"),
    (1.6, "death-02-kneel"),
    (2.05, "death-03-burst"),
    (2.45, "death-04-embers"),
    (3.05, "death-05-dissolve"),
    (3.6, "death-06-dissolve"),
    (4.2, "death-07-shut"),
    (4.8, "death-08-hub-dark"),
    (5.3, "death-09-hub-pool"),
    (6.0, "death-10-hub-opening"),
    (7.2, "death-11-hub"),
];
const DEATH_BLOW_S: f32 = 1.0;

/// The begin walkthrough's beats: at what second after Begin each shot is
/// taken, and its name.
const BEGIN_SHOTS: [(f32, &str); 16] = [
    (0.0, "begin-01-seated"),
    (0.3, "begin-02-legs-up"),
    (0.55, "begin-03-squat"),
    (0.85, "begin-04-standing"),
    (1.12, "begin-05-crouch"),
    (1.25, "begin-06-take-off"),
    (1.4, "begin-07-hop"),
    (1.6, "begin-08-off-the-edge"),
    (1.85, "begin-09-falling-away"),
    (2.05, "begin-10-dark"),
    (2.2, "begin-11-hub"),
    (2.35, "begin-12-hub"),
    (2.5, "begin-13-hub"),
    (2.7, "begin-14-hub"),
    (2.95, "begin-15-hub-landed"),
    (3.6, "begin-16-hub"),
];

impl std::str::FromStr for WalkthroughScope {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value == "menus" {
            return Ok(Self::Menus);
        }
        if value == "dust" {
            return Ok(Self::Dust);
        }
        if value == "death" {
            return Ok(Self::Death);
        }
        if value == "begin" {
            return Ok(Self::Begin);
        }
        let (first, last) = value.split_once('-').unwrap_or((value, value));
        match (first.parse(), last.parse()) {
            (Ok(first), Ok(last)) if first <= last => Ok(Self::Rooms { first, last }),
            _ => Err(format!(
                "--visual-walkthrough expects `menus`, `dust`, `death`, `begin`, a room ID such as 3, \
                 or a span of rooms such as 3-5, got {value:?}"
            )),
        }
    }
}

pub struct VisualWalkthroughPlugin {
    pub scope: WalkthroughScope,
}

impl Plugin for VisualWalkthroughPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(VisualWalkthrough {
            scope: self.scope,
            output_dir: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/visual-walkthrough"),
            active_scene: None,
            elapsed_s: 0.0,
            capture_requested: false,
            capture_completed: false,
            action_started: false,
            // The pause menu is only opened when the menus were asked for.
            pause_shown: self.scope != WalkthroughScope::Menus,
            build_shown: false,
            offers_build_shown: false,
            shop_shown: false,
            talk_shown: false,
            saves_shown: self.scope != WalkthroughScope::Menus,
            staged_s: 0.0,
            staged_shots: 0,
        })
        .add_systems(Startup, initialize_visual_walkthrough)
        .add_systems(
            Update,
            drive_visual_walkthrough
                .before(flow::handle_bonus_input)
                .before(menus::navigate_menus)
                .before(interact::mark_what_is_in_reach)
                .before(flow::update_room_transition)
                .before(crossing::update_the_crossing)
                .before(flow::update_room_transition_fade_out),
        );
    }
}

#[derive(Resource)]
struct VisualWalkthrough {
    scope: WalkthroughScope,
    output_dir: PathBuf,
    active_scene: Option<VisualScene>,
    elapsed_s: f32,
    capture_requested: bool,
    capture_completed: bool,
    action_started: bool,
    pause_shown: bool,
    /// The build window has had its shot, on the first door of the walk.
    build_shown: bool,
    /// And once over the first bonus screen, looked at before choosing.
    offers_build_shown: bool,
    /// The merchant's shelves have had their shot, which the Hub gives once.
    shop_shown: bool,
    /// The merchant's talk has had its shot, right after the shelves.
    talk_shown: bool,
    /// The saves Continue lists have had their shot, with the menus.
    saves_shown: bool,
    /// How long the dust or death walkthrough has played since room 1
    /// opened, and how many of its shots are taken.
    staged_s: f32,
    staged_shots: usize,
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct VisualScene {
    screen: GameScreen,
    room_id: u16,
    room_cleared: bool,
    /// The won fight is still being played out (`room_won`): no item yet.
    winning: bool,
    way_open: bool,
    /// The gate out stands open, or how far over the gangway the hero is, in
    /// thirds: each gets a shot.
    leaving: Option<u8>,
    /// Each wave of a room's enemies is a scene of its own: the walkthrough
    /// clears the one standing, and must clear the next when it arrives.
    wave: u8,
    /// The opening screen waiting for a press, waking, and with its menu up
    /// are three scenes.
    title: TitleStage,
    /// How far the screen a run ends on has run out: its numbers counting,
    /// and the whole thing stood still are two scenes, so each gets a shot
    /// of its own.
    run_end: RunEndStage,
}

/// Which of the run-end screen's two shots is being taken.
#[derive(Clone, Copy, Eq, PartialEq)]
enum RunEndStage {
    /// Not on that screen at all.
    Elsewhere,
    Counting,
    Stood,
}

#[derive(SystemParam)]
struct VisualWalkthroughResources<'w, 's> {
    commands: Commands<'w, 's>,
    time: Res<'w, Time>,
    screen: Res<'w, State<GameScreen>>,
    next_screen: ResMut<'w, NextState<GameScreen>>,
    timer: ResMut<'w, PhaseTimer>,
    session: ResMut<'w, RunSession>,
    data: Res<'w, GameData>,
    random: ResMut<'w, RandomState>,
    walkthrough: ResMut<'w, VisualWalkthrough>,
    settings_return: ResMut<'w, SettingsReturn>,
    enemies: Query<'w, 's, Entity, With<EnemyBody>>,
    stats: ResMut<'w, PlayerStats>,
    tally: Res<'w, RunEndTally>,
    winning: Query<'w, 's, (), With<Won>>,
    gates: Query<'w, 's, &'static passage::Gate>,
    players: Query<'w, 's, &'static mut Transform, With<PlayerBody>>,
    keys: ResMut<'w, ButtonInput<KeyCode>>,
    build: ResMut<'w, BuildFocus>,
    shop: ResMut<'w, shop::ShopFocus>,
    talk: ResMut<'w, dialogue::Talk>,
    title: ResMut<'w, Title>,
    save: ResMut<'w, PlayerSave>,
}

/// A run as the walkthrough shows it ending, far enough in to have a table
/// worth reading.
fn staged_run() -> RunSummary {
    let mut run = RunSummary {
        rooms_cleared: 23,
        time_s: 1_284.0,
        died_in: Some(24),
        killed_by: Some(String::from("dark_blade_unit")),
        ..default()
    };
    let fight = &mut run.fight;
    fight.kills.insert(String::from("blade_unit"), 112);
    fight.kills.insert(String::from("dark_blade_unit"), 7);
    fight.dealt.insert(String::from("melee"), 9_480.0);
    fight.taken.insert(String::from("dark_blade_unit"), 640.0);
    (fight.hits, fight.misses, fight.swings) = (431, 48, 479);
    (fight.criticals, fight.best_streak) = (37, 29);
    run
}

fn initialize_visual_walkthrough(
    walkthrough: Res<VisualWalkthrough>,
    mut session: ResMut<RunSession>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    // A stretch of rooms is walked in the order of their ids, not in the
    // order a run would shuffle them into.
    session.playtest.authored_order = true;
    if let Err(error) = fs::create_dir_all(&walkthrough.output_dir) {
        error!(
            "Could not create visual walkthrough output directory {}: {error}",
            walkthrough.output_dir.display()
        );
        return;
    }
    if let Ok(mut window) = windows.single_mut() {
        window.mode = WindowMode::Windowed;
        window.set_maximized(false);
        window.resolution.set(1280.0, 720.0);
    }
}

fn drive_visual_walkthrough(resources: VisualWalkthroughResources) {
    let VisualWalkthroughResources {
        mut commands,
        time,
        screen,
        mut next_screen,
        mut timer,
        mut session,
        data,
        mut random,
        mut walkthrough,
        mut settings_return,
        enemies,
        winning,
        gates,
        mut players,
        mut keys,
        mut build,
        mut shop,
        mut talk,
        mut title,
        mut stats,
        tally,
        mut save,
    } = resources;
    let scene = VisualScene {
        screen: *screen.get(),
        room_id: session.room_id,
        room_cleared: session.room_cleared,
        winning: !winning.is_empty(),
        way_open: session.way_open,
        leaving: match *screen.get() {
            GameScreen::Playing => gates
                .iter()
                .any(|gate| gate.exit && gate.way >= 1.0)
                .then_some(0),
            GameScreen::Passage => players.single().ok().map(|player| {
                let length_h = data.gameplay.room_flow.gangway.length_h;
                let gone = player.translation.x / H_WORLD_UNITS / length_h + 1.0;
                u8::try_from((gone * 3.0) as i64).unwrap_or(0).min(3)
            }),
            _ => None,
        },
        wave: session.wave,
        title: title.stage,
        run_end: match *screen.get() {
            GameScreen::Complete if tally.finished => RunEndStage::Stood,
            GameScreen::Complete => RunEndStage::Counting,
            _ => RunEndStage::Elsewhere,
        },
    };
    if walkthrough.active_scene != Some(scene) {
        walkthrough.active_scene = Some(scene);
        walkthrough.elapsed_s = 0.0;
        walkthrough.capture_requested = false;
        walkthrough.capture_completed = false;
        walkthrough.action_started = false;
        timer.0.unpause();
    }
    walkthrough.elapsed_s += time.delta_secs().min(0.05);

    // The dust is staged on room 1 by its own clock, its shots taken as
    // they come rather than as screens change.
    if walkthrough.scope == WalkthroughScope::Dust
        && scene.screen == GameScreen::Playing
        && scene.room_id == 1
    {
        stage_the_dust(
            &mut commands,
            &time,
            (&mut session, &data, &mut walkthrough),
            &mut players,
            &mut keys,
        );
        return;
    }
    // Begin is pressed as soon as the menu is up, the run left to open as the
    // leap opens it, into the Hub (as once the Hub has been met), and the
    // shots taken by the leap's own clock.
    if walkthrough.scope == WalkthroughScope::Begin {
        match title.stage {
            TitleStage::Waiting if walkthrough.staged_s == 0.0 => title.wake(&time),
            // Once the morning has come up behind the menu.
            TitleStage::Awake if walkthrough.staged_s == 0.0 && walkthrough.elapsed_s >= 1.5 => {
                save.slot_mut().hub_unmet = false;
                title.leap(&time);
                walkthrough.staged_s = f32::EPSILON;
            }
            _ => {}
        }
        // By the game's own clock, which the leap is timed on, however
        // slowly the frames come.
        if walkthrough.staged_s > 0.0 {
            walkthrough.staged_s += time.delta_secs();
            take_the_beat(&mut commands, &mut walkthrough, &BEGIN_SHOTS);
        }
        return;
    }
    // The death is staged on room 1 too, and goes on into the Hub.
    if walkthrough.scope == WalkthroughScope::Death
        && (walkthrough.staged_s > 0.0
            || (scene.screen == GameScreen::Playing && scene.room_id == 1))
    {
        stage_the_death(&mut commands, &time, &mut walkthrough, &mut players);
        return;
    }

    // Stand within reach of whatever the shot is about, so the camera has
    // settled on it, and it wears its key, by the time the screenshot is taken.
    if scene.screen == GameScreen::Playing
        && scene.room_cleared
        && !scene.way_open
        && !scene.winning
        && !walkthrough.capture_completed
        && let (Some(spot), Ok(mut player)) = (way_on(&data, scene.room_id), players.single_mut())
    {
        player.translation.x = (spot.x_h - 0.5) * H_WORLD_UNITS;
        player.translation.y = (spot.y_h + 0.5) * H_WORLD_UNITS;
    }

    if scene.screen == GameScreen::RoomIntro {
        keys.release(KeyCode::KeyD);
    }

    let capture_delay_s = match scene.screen {
        GameScreen::Passage => 0.0,
        GameScreen::Playing if scene.leaving.is_some() => 0.5,
        // The prompt at its brightest, a blink in.
        GameScreen::MainMenu if scene.title == TitleStage::Waiting => 2.6,
        // Just as the opening choice takes effect, light bursts from the hero.
        GameScreen::MainMenu if scene.title == TitleStage::Waking => 1.05,
        // Begin pressed: off the roof, in the air over the street.
        GameScreen::MainMenu if scene.title == TitleStage::Leaping => 0.62,
        // Once the menu has eased in.
        GameScreen::MainMenu => 1.2,
        // In the thick of the drag, the camera closed on the last body.
        GameScreen::Playing if scene.winning => 0.2,
        GameScreen::Playing if scene.way_open => 0.35,
        // The camera has the Hub to cross, to the rift.
        GameScreen::Playing if scene.room_id == RoomConfig::HUB_ID => 2.0,
        GameScreen::Playing if scene.room_cleared => 0.35,
        GameScreen::Playing => 0.75,
        GameScreen::Paused
        | GameScreen::ConfirmLeave
        | GameScreen::ConfirmRun
        | GameScreen::Settings
        | GameScreen::Controls
        | GameScreen::Saves => 0.35,
        GameScreen::Bonus | GameScreen::Build | GameScreen::Shop => 0.5,
        // The line all out.
        GameScreen::Dialogue => 1.5,
        GameScreen::Transitioning | GameScreen::TransitioningOut => 0.15,
        // Halfway over the dark, the smoke on its way. How long the crossing
        // takes is the crossing's own business, so this asks it.
        GameScreen::Crossing => timer.0.duration().as_secs_f32() / 2.0,
        // The screen a run ends on, caught twice: its numbers
        // mid-count, and the whole thing stood still.
        GameScreen::Complete => match scene.run_end {
            RunEndStage::Counting => 0.6,
            _ => 0.3,
        },
        _ => return,
    };
    if !walkthrough.capture_requested && walkthrough.elapsed_s >= capture_delay_s {
        let screenshot_name = match scene.screen {
            GameScreen::Passage => format!(
                "room_{:03}_passage-{}",
                scene.room_id,
                scene.leaving.unwrap_or(0)
            ),
            GameScreen::Playing if scene.leaving.is_some() => {
                format!("room_{:03}_way-out", scene.room_id)
            }
            GameScreen::MainMenu if scene.title == TitleStage::Waiting => String::from("title"),
            GameScreen::MainMenu if scene.title == TitleStage::Waking => {
                String::from("title-waking")
            }
            GameScreen::MainMenu if scene.title == TitleStage::Leaping => {
                String::from("title-leap")
            }
            GameScreen::MainMenu => String::from("main-menu"),
            GameScreen::Playing if scene.winning => format!("room_{:03}_clear", scene.room_id),
            GameScreen::Playing if scene.way_open => {
                format!("room_{:03}_moving-on", scene.room_id)
            }
            GameScreen::Playing if scene.room_id == RoomConfig::HUB_ID => {
                String::from("room_000_rift")
            }
            GameScreen::Playing if scene.room_cleared => {
                format!("room_{:03}_bonus-item", scene.room_id)
            }
            // Each wave keeps its own shot rather than drawing over the last.
            GameScreen::Playing if scene.wave > 0 => {
                format!("room_{:03}_combat-wave-{}", scene.room_id, scene.wave)
            }
            GameScreen::Playing => format!("room_{:03}_combat", scene.room_id),
            GameScreen::Paused => String::from("paused-overlay"),
            GameScreen::ConfirmLeave => String::from("confirm-leave"),
            GameScreen::ConfirmRun => String::from("confirm-run"),
            GameScreen::Settings => String::from("settings"),
            GameScreen::Controls => String::from("controls"),
            GameScreen::Saves => String::from("saves"),
            GameScreen::Bonus => format!("room_{:03}_bonus", scene.room_id),
            GameScreen::Build if build.over_the_offers => {
                format!("room_{:03}_bonus-build", scene.room_id)
            }
            GameScreen::Build => String::from("build"),
            GameScreen::Shop => String::from("shop"),
            GameScreen::Dialogue => String::from("talk"),
            GameScreen::Transitioning => format!("room_{:03}_transition", scene.room_id),
            GameScreen::Crossing => format!("room_{:03}_crossing", scene.room_id),
            GameScreen::TransitioningOut => {
                format!("room_{:03}_transition-out", scene.room_id)
            }
            GameScreen::Complete => String::from(match scene.run_end {
                RunEndStage::Counting => "run-ended-counting",
                _ => "run-ended",
            }),
            // Every other screen was left above, as it is never shot.
            _ => return,
        };
        let path = walkthrough
            .output_dir
            .join(format!("{screenshot_name}.png"));
        commands.spawn(Screenshot::primary_window()).observe(
            move |captured: On<ScreenshotCaptured>,
                  mut walkthrough: ResMut<VisualWalkthrough>,
                  mut app_exit: MessageWriter<AppExit>| {
                save_to_disk(&path)(captured);
                walkthrough.capture_completed = true;
                // The shot that closes what was asked for: the last menu, or
                // the first frame of the room behind the last one asked for.
                let seen = match walkthrough.scope {
                    WalkthroughScope::Menus
                    | WalkthroughScope::Dust
                    | WalkthroughScope::Death
                    | WalkthroughScope::Begin => false,
                    WalkthroughScope::Rooms { last, .. } => {
                        scene.screen == GameScreen::Playing && scene.room_id > last
                    }
                };
                let stood =
                    scene.screen == GameScreen::Complete && scene.run_end == RunEndStage::Stood;
                if seen || stood {
                    app_exit.write(AppExit::Success);
                }
            },
        );
        walkthrough.capture_requested = true;
        timer.0.pause();
        return;
    }
    if walkthrough.capture_requested && !walkthrough.capture_completed {
        timer.0.pause();
    } else {
        timer.0.unpause();
    }
    // A wave comes in body by body: those still on their way as it was
    // cleared go as they arrive.
    if walkthrough.action_started && scene.screen == GameScreen::Playing && !scene.room_cleared {
        for entity in &enemies {
            commands.entity(entity).despawn();
        }
    }
    if !walkthrough.capture_completed || walkthrough.action_started {
        return;
    }

    walkthrough.action_started = true;
    match scene.screen {
        // The run opens holding what `--bonuses` asked for, as a real one
        // begun from the main menu would.
        // A press wakes the opening screen; its menu comes up by itself.
        GameScreen::MainMenu if scene.title == TitleStage::Waiting => title.wake(&time),
        GameScreen::MainMenu if scene.title == TitleStage::Waking => {}
        // Once, with the menus: the saves Continue lists, then back.
        GameScreen::MainMenu if scene.title == TitleStage::Awake && !walkthrough.saves_shown => {
            walkthrough.saves_shown = true;
            next_screen.set(GameScreen::Saves);
        }
        GameScreen::Saves => next_screen.set(GameScreen::MainMenu),
        // Begin has him leap; the walkthrough opens its own run rather than
        // the one the leap would.
        GameScreen::MainMenu if scene.title == TitleStage::Awake => title.leap(&time),
        GameScreen::MainMenu => {
            session.grant_starting_bonuses(&data, &mut random);
            next_screen.set(GameScreen::Playing);
        }
        // Once, in the Hub: the list the merchant sells from.
        GameScreen::Playing if scene.room_id == RoomConfig::HUB_ID && !walkthrough.shop_shown => {
            walkthrough.shop_shown = true;
            shop.index = 0;
            next_screen.set(GameScreen::Shop);
        }
        GameScreen::Shop => next_screen.set(GameScreen::Playing),
        // Then the merchant's first words.
        GameScreen::Playing if scene.room_id == RoomConfig::HUB_ID && !walkthrough.talk_shown => {
            walkthrough.talk_shown = true;
            // In front of the merchant, so the one talking is in sight.
            let merchant = data.rooms.get(&RoomConfig::HUB_ID).and_then(|hub| {
                hub.devices
                    .iter()
                    .find(|device| device.kind == crate::data::DeviceKind::Merchant)
            });
            if let (Some(merchant), Ok(mut player)) = (merchant, players.single_mut()) {
                player.translation.x = (merchant.position_h.x_h - 1.5) * H_WORLD_UNITS;
                player.translation.y = (merchant.position_h.y_h + 0.5) * H_WORLD_UNITS;
            }
            if let Some(conversation) = data.dialogue.merchant.conversations.first() {
                talk.begin(&data, &conversation.lines, None);
                next_screen.set(GameScreen::Dialogue);
            }
        }
        GameScreen::Dialogue => {
            talk.hush();
            next_screen.set(GameScreen::Playing);
        }
        // Once, with the first bonus owned: the window listing the build.
        GameScreen::Playing
            if scene.way_open && !walkthrough.build_shown && !session.owned_bonuses.is_empty() =>
        {
            walkthrough.build_shown = true;
            build.index = 0;
            build.over_the_offers = false;
            next_screen.set(GameScreen::Build);
        }
        GameScreen::Build => next_screen.set(build.opened_from()),
        // Out through the gate, from just inside it.
        GameScreen::Playing if scene.leaving.is_some() => {
            if let (Some(exit), Ok(mut player)) = (
                data.rooms.get(&scene.room_id).and_then(RoomConfig::exit_h),
                players.single_mut(),
            ) {
                player.translation.x = (exit.x - 1.5) * H_WORLD_UNITS;
                player.translation.y = (exit.y + 0.5) * H_WORLD_UNITS;
            }
            keys.press(KeyCode::KeyD);
        }
        // The gate is on its way open, or the smoke carries the player on
        // by itself (`drift`).
        GameScreen::Playing if scene.way_open => {}
        // The win plays itself out; the item stands once it is over.
        GameScreen::Playing if scene.winning => {}
        // The cleared room's bonus item waits to be taken, or the Hub's rift
        // to be entered.
        GameScreen::Playing if scene.room_cleared => {
            if let (Some(spot), Ok(mut player)) =
                (way_on(&data, scene.room_id), players.single_mut())
            {
                player.translation.x = spot.x_h * H_WORLD_UNITS;
                player.translation.y = (spot.y_h + 0.5) * H_WORLD_UNITS;
            }
            keys.release_all();
            keys.clear();
            keys.press(KeyCode::KeyE);
        }
        GameScreen::Playing if !walkthrough.pause_shown => {
            walkthrough.pause_shown = true;
            next_screen.set(GameScreen::Paused);
        }
        // Its first button starts the run.
        GameScreen::ConfirmRun => {
            keys.release_all();
            keys.clear();
            keys.press(KeyCode::Enter);
        }
        GameScreen::Paused => next_screen.set(GameScreen::ConfirmLeave),
        GameScreen::ConfirmLeave => {
            // The walkthrough steps between screens rather than pressing the
            // menu's buttons, so it says for itself where the settings were
            // opened from: that is what decides the backdrop behind them.
            *settings_return = SettingsReturn(GameScreen::Paused);
            next_screen.set(GameScreen::Settings);
        }
        GameScreen::Settings => next_screen.set(GameScreen::Controls),
        // Last of the menus: the screen a run ends on, over a run staged
        // for it rather than one played out to reach it.
        GameScreen::Controls if walkthrough.scope == WalkthroughScope::Menus => {
            // The run is staged, not played: it must not be paid into the
            // player's saved game, so from here nothing is written at all.
            commands.insert_resource(PreferencesDir(None));
            stats.stage_an_ended_run(staged_run());
            next_screen.set(GameScreen::Complete);
        }
        GameScreen::Controls => next_screen.set(GameScreen::Playing),
        // Each of its shots is a scene of its own; the last one ends the
        // walkthrough, so there is nothing to do on this screen.
        GameScreen::Complete => {}
        GameScreen::Playing => {
            for entity in &enemies {
                commands.entity(entity).despawn();
            }
        }
        GameScreen::Bonus if !walkthrough.offers_build_shown => {
            walkthrough.offers_build_shown = true;
            build.index = 0;
            build.over_the_offers = true;
            next_screen.set(GameScreen::Build);
        }
        GameScreen::Bonus => {
            keys.release_all();
            keys.clear();
            keys.press(KeyCode::Enter);
        }
        _ => {}
    }
}

/// One frame of the dust walkthrough: the dust set to what each beat asks,
/// Attack held to let it go, a shot fired into the hero, and the beat's
/// screenshot taken.
fn stage_the_dust(
    commands: &mut Commands,
    time: &Time,
    (session, data, walkthrough): (&mut RunSession, &GameData, &mut VisualWalkthrough),
    players: &mut Query<&mut Transform, With<PlayerBody>>,
    keys: &mut ButtonInput<KeyCode>,
) {
    let before = walkthrough.staged_s;
    walkthrough.staged_s += time.delta_secs().min(0.05);
    let now = walkthrough.staged_s;
    let crossed = |at: f32| before < at && now >= at;
    session.playtest.infinite_health = true;
    let hero = players
        .single()
        .map(|transform| transform.translation)
        .unwrap_or_default();
    if crossed(1.0) {
        session.dust = 45.0;
    }
    // Every unit there is, brimming.
    if crossed(2.0) {
        session.dust_units = data.gameplay.dust.units.most;
        session.dust = session.dust_capacity(data);
    }
    // Release pressed, then let up.
    if crossed(3.3) || crossed(5.9) {
        keys.press(KeyCode::KeyK);
    } else if keys.pressed(KeyCode::KeyK) {
        keys.release(KeyCode::KeyK);
    }
    if crossed(4.2) {
        session.dust = 80.0;
        commands.spawn((
            Transform::from_translation(hero + Vec3::X * 10.0),
            combat::CombatProjectile {
                velocity_x: -H_WORLD_UNITS,
                velocity_y: 0.0,
                damage: 1.0,
                life_s: 1.0,
                remaining_range: H_WORLD_UNITS,
                half_size: Vec2::splat(4.0),
                cause: Cause::default(),
            },
        ));
    }
    if crossed(5.3) {
        let at = hero.truncate() + Vec2::new(3.0, 0.5) * H_WORLD_UNITS;
        session.dust = (session.dust + 10.0).min(session.dust_capacity(data));
        commands.write_message(combat::DustMoment::Gained { amount: 10.0, at });
    }
    // Too little to let go, however the fight pays meanwhile.
    if (5.6..6.0).contains(&now) {
        session.dust = 3.0;
    }
    take_the_beat(commands, walkthrough, &DUST_SHOTS);
}

/// One frame of the death walkthrough: a lethal shot fired into the hero,
/// and the beat's screenshot taken, from the room on into the Hub.
fn stage_the_death(
    commands: &mut Commands,
    time: &Time,
    walkthrough: &mut VisualWalkthrough,
    players: &mut Query<&mut Transform, With<PlayerBody>>,
) {
    let before = walkthrough.staged_s;
    walkthrough.staged_s += time.delta_secs().min(0.05);
    if before < DEATH_BLOW_S && walkthrough.staged_s >= DEATH_BLOW_S {
        let hero = players
            .single()
            .map(|transform| transform.translation)
            .unwrap_or_default();
        commands.spawn((
            Transform::from_translation(hero + Vec3::X * 10.0),
            combat::CombatProjectile {
                velocity_x: -H_WORLD_UNITS,
                velocity_y: 0.0,
                damage: 10_000.0,
                life_s: 1.0,
                remaining_range: H_WORLD_UNITS,
                half_size: Vec2::splat(4.0),
                cause: Cause::default(),
            },
        ));
    }
    take_the_beat(commands, walkthrough, &DEATH_SHOTS);
}

/// Takes the next of `shots` once its second has come, closing the
/// walkthrough with the last.
fn take_the_beat(
    commands: &mut Commands,
    walkthrough: &mut VisualWalkthrough,
    shots: &[(f32, &str)],
) {
    let Some(&(at_s, name)) = shots.get(walkthrough.staged_shots) else {
        return;
    };
    if walkthrough.staged_s < at_s {
        return;
    }
    walkthrough.staged_shots += 1;
    let path = walkthrough.output_dir.join(format!("{name}.png"));
    let last = walkthrough.staged_shots == shots.len();
    commands.spawn(Screenshot::primary_window()).observe(
        move |captured: On<ScreenshotCaptured>, mut app_exit: MessageWriter<AppExit>| {
            save_to_disk(&path)(captured);
            if last {
                app_exit.write(AppExit::Success);
            }
        },
    );
}

/// Where the hero stands to move on from a cleared room: its bonus item, or
/// the Hub's rift.
fn way_on(data: &GameData, room_id: u16) -> Option<crate::data::SpawnPosition> {
    let room = data.rooms.get(&room_id)?;
    room.bonus.or_else(|| {
        room.devices
            .iter()
            .find(|device| device.kind == crate::data::DeviceKind::Rift)
            .map(|device| device.position_h)
    })
}
