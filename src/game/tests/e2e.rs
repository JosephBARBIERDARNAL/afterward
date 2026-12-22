//! End-to-end scenarios: the real `GamePlugin` inside Bevy's default plugins,
//! headless (no window, GPU, or audio device), driven by keyboard events at a
//! fixed frame rate with a fixed random seed.
//!
//! Scenarios press keys as a player would. Three steps take a shortcut so
//! room layout edits never break them: `defeat_enemies` finishes a room's
//! enemies, `take_bonus` steps onto the bonus item it leaves behind and takes
//! it, and `enter_the_rift` steps up to the Hub's rift and starts the run.
//! The player is then carried on to the next room by itself (`drift_on`).

use super::super::*;
use crate::game::{
    audio::{AudioClass, ManagedAudio},
    bonus_pickup::BonusPickup,
    bonus_screen::{BonusChoice, BuildPrompt},
    build_window::{BuildChip, BuildFocus},
    combat::{CombatProjectile, DamageNumber},
    glossary::Glossary,
    interact::{InteractPrompt, InteractVerb},
    menus::PausedIn,
    menus::{MenuAction, MenuButton, MenuRoot},
    shaders::GlowAttached,
    skyline::Skyline,
    title::{Title, TitleBackdrop, TitleDark, TitlePrompt, TitleStage},
    wash::Wash,
};
use bevy::{
    audio::{AudioPlugin, AudioSource},
    gilrs::GilrsPlugin,
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput, NativeKey},
    },
    log::LogPlugin,
    picking::{
        backend::HitData,
        pointer::{Location, PointerId},
    },
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    window::{ExitCondition, WindowRef},
    winit::WinitPlugin,
};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

mod audio;
mod bodies;
mod bonus;
mod boss_bar;
mod camera_follow;
mod death;
mod dialogue;
mod dissolve;
mod dunes;
// The editor and the hitbox overlay are compiled out of release builds.
mod belfry;
mod blackout;
mod blackout_bodies;
mod bloom;
mod crossing;
mod dust;
#[cfg(debug_assertions)]
mod editor;
mod enemy_markers;
#[cfg(debug_assertions)]
mod gallery;
mod gamepad;
mod gates;
mod haunted;
#[cfg(debug_assertions)]
mod hitboxes;
mod impact;
mod infusions;
mod jumps;
mod ledges;
mod main_menu;
mod marsh;
mod menus;
mod mirror;
mod mirror_bodies;
mod new_game;
mod offers;
mod outline;
mod paper;
mod paper_bodies;

mod pause;
mod quarry;
mod rift;
mod rolls;
mod run;
mod run_timer;
mod saves;
mod shop;
mod silhouettes;
mod stats;
mod techniques;
mod tells;
mod training;
mod valley_bodies;
mod wall_jumps;
mod waves;
mod weapons;
mod welder;
mod wreckage;

const FRAME_S: f32 = 1.0 / 60.0;

/// The game running headless, with helpers to play it.
struct HeadlessGame {
    app: App,
    /// Temporary copy of the YAML data that saves go to, removed on drop.
    data_copy: Option<PathBuf>,
}

impl HeadlessGame {
    /// The game at its main menu, reading the real `src/assets` data.
    fn new() -> Self {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        Self::with_data_root(asset_root, None)
    }

    /// The game reading a temporary copy of the YAML data (and the art and
    /// sounds the data validation checks), so editor saves never touch `src/assets`.
    #[cfg(debug_assertions)]
    fn with_copied_data() -> Self {
        use std::{
            sync::atomic::{AtomicUsize, Ordering},
            time::{SystemTime, UNIX_EPOCH},
        };
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        // Tests run side by side, and the clock may not tell apart two that
        // start together: the count does, so none shares another's copy.
        static COPIES: AtomicUsize = AtomicUsize::new(0);
        let count = COPIES.fetch_add(1, Ordering::Relaxed);
        let copy = std::env::temp_dir().join(format!(
            "afterward-e2e-{}-{nanos}-{count}",
            std::process::id()
        ));
        let mut pending = vec![
            PathBuf::from("config"),
            PathBuf::from("rooms"),
            PathBuf::from("chapters"),
        ];
        pending.extend(
            [
                "player",
                "background",
                "audio",
                "surfaces",
                "props",
                "foreground",
                "devices",
                "pickups",
                "fonts",
                // The training targets' devices are drawn by their own
                // sheets.
                "enemies/sparring_post",
                "enemies/hanged_hull",
            ]
            .map(PathBuf::from),
        );
        while let Some(relative) = pending.pop() {
            fs::create_dir_all(copy.join(&relative)).expect("the temp folder is writable");
            let entries = fs::read_dir(asset_root.join(&relative)).expect("assets are readable");
            for entry in entries.flatten() {
                let child = relative.join(entry.file_name());
                if entry.path().is_dir() {
                    pending.push(child);
                } else {
                    fs::copy(entry.path(), copy.join(&child)).expect("assets copy");
                }
            }
        }
        fs::create_dir_all(copy.join("enemies")).expect("the temp folder is writable");
        fs::copy(
            asset_root.join("enemies/enemy_types.yaml"),
            copy.join("enemies/enemy_types.yaml"),
        )
        .expect("enemy types copy");
        Self::with_data_root(copy.clone(), Some(copy))
    }

    fn with_data_root(data_root: PathBuf, data_copy: Option<PathBuf>) -> Self {
        Self::with_plugins(data_root, data_copy, |_app| {})
    }

    /// The same, `add` putting its own over the game's before it starts.
    fn with_plugins(
        data_root: PathBuf,
        data_copy: Option<PathBuf>,
        add: impl FnOnce(&mut App),
    ) -> Self {
        let art_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let mut data = GameData::load(&data_root).expect("Chapter 1 data should load");
        // Enemies walk in bare unless a scenario asks for armor: the roll
        // comes off the run's shared random draw, which every room or boss
        // arena added to the plan shifts.
        data.gameplay.room_flow.enemy_rolls.armor.clear();
        let mut app = App::new();
        app.add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: art_root.to_string_lossy().into_owned(),
                    ..default()
                })
                // nextest runs one scenario per core, each in its own
                // process: a pool of worker threads in each would only
                // fight the others for the cores.
                .set(TaskPoolPlugin {
                    task_pool_options: TaskPoolOptions::with_num_threads(1),
                })
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                .set(RenderPlugin {
                    render_creation: WgpuSettings {
                        backends: None,
                        ..default()
                    }
                    .into(),
                    ..default()
                })
                .disable::<WinitPlugin>()
                // A pad plugged into this machine, and whoever is playing on
                // it, must not reach the scenarios.
                .disable::<GilrsPlugin>()
                .disable::<LogPlugin>()
                .disable::<AudioPlugin>(),
        )
        .init_asset::<AudioSource>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            FRAME_S,
        )))
        .insert_resource(data)
        .insert_resource(PreferencesDir(None))
        .insert_resource(RandomState(0x6166_7465_7277_6172))
        .add_plugins(GamePlugin);
        add(&mut app);
        // Scenarios open on the main menu's buttons; the press that wakes the
        // opening screen has a scenario of its own.
        app.world_mut().resource_mut::<Title>().stage = TitleStage::Awake;
        app.update();
        Self { app, data_copy }
    }

    fn screen(&self) -> GameScreen {
        *self.app.world().resource::<State<GameScreen>>().get()
    }

    fn session(&self) -> &RunSession {
        self.app.world().resource::<RunSession>()
    }

    fn data(&self) -> &GameData {
        self.app.world().resource::<GameData>()
    }

    fn save(&self) -> &PlayerSave {
        self.app.world().resource::<PlayerSave>()
    }

    fn run_seconds(&mut self, seconds: f32) {
        for _ in 0..usize::try_from((seconds / FRAME_S).ceil() as i64).unwrap_or(0) {
            self.app.update();
        }
    }

    /// Runs until the game shows `screen`, failing after `timeout_s`.
    fn wait_for_screen(&mut self, screen: GameScreen, timeout_s: f32) {
        let mut waited_s = 0.0;
        while self.screen() != screen {
            assert!(
                waited_s < timeout_s,
                "expected {screen:?} within {timeout_s} s, still on {:?}",
                self.screen()
            );
            self.app.update();
            waited_s += FRAME_S;
        }
    }

    /// Runs until the room's fight is won, failing after `timeout_s`. The win
    /// is played out in the room, on the `Playing` screen.
    fn wait_for_the_clear(&mut self, timeout_s: f32) {
        let mut waited_s = 0.0;
        while !self.session().room_cleared {
            assert!(
                waited_s < timeout_s,
                "expected the room cleared within {timeout_s} s, still on {:?}",
                self.screen()
            );
            self.app.update();
            waited_s += FRAME_S;
        }
        assert_eq!(
            self.screen(),
            GameScreen::Playing,
            "no screen stands over the win"
        );
    }

    /// Sends a key event the way a QWERTY keyboard types it.
    fn key(&mut self, code: KeyCode, state: ButtonState) {
        let typed = format!("{code:?}")
            .strip_prefix("Key")
            .map(str::to_ascii_lowercase);
        let logical_key = typed.map_or(Key::Unidentified(NativeKey::Unidentified), |letter| {
            Key::Character(letter.into())
        });
        self.typed_key(code, logical_key, state);
    }

    fn typed_key(&mut self, key_code: KeyCode, logical_key: Key, state: ButtonState) {
        self.app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key,
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    }

    /// The button a menu draws for `action`, the way the mouse finds it.
    fn menu_button(&mut self, action: MenuAction) -> Entity {
        let world = self.app.world_mut();
        let button = world
            .query::<(Entity, &MenuButton)>()
            .iter(world)
            .find(|(_, button)| button.action == action)
            .map(|(entity, _)| entity);
        assert!(
            button.is_some(),
            "the menu on show draws a button for {action:?}"
        );
        button.expect("the button was found")
    }

    /// Where the mouse is, as the picking backend reports it. A window-less
    /// test has no real pointer, so the scenarios write the events the
    /// backend would have written.
    fn mouse_at(&self, at: Vec2) -> bevy::picking::events::Pointer {
        let target = WindowRef::Entity(Entity::PLACEHOLDER)
            .normalize(None)
            .expect("a named window normalizes without a primary one");
        bevy::picking::events::Pointer::new(
            PointerId::Mouse,
            Location {
                target: bevy::camera::NormalizedRenderTarget::Window(target),
                position: at,
            },
        )
    }

    /// Moves the mouse onto a button, at `at` in window pixels. Like `tap`,
    /// it runs a second frame, so a screen the touch asked for has landed.
    fn point_mouse_at(&mut self, button: Entity, at: Vec2) {
        let pointer = self.mouse_at(at);
        self.app.world_mut().write_message(PointerOver {
            entity: button,
            pointer,
            hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
        });
        self.app.update();
        self.app.update();
    }

    /// Clicks a button, at `at` in window pixels.
    fn click_mouse_on(&mut self, button: Entity, at: Vec2) {
        let pointer = self.mouse_at(at);
        self.app.world_mut().write_message(PointerClick {
            entity: button,
            pointer,
            button: PointerButton::Primary,
            hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
            duration: Duration::from_millis(40),
            count: 1,
        });
        self.app.update();
        self.app.update();
    }

    /// How many sounds of `class` are playing: the background layers are one
    /// entity each, so this is 1 while a layer is up and 0 once it is gone.
    fn layers(&mut self, class: AudioClass) -> usize {
        let world = self.app.world_mut();
        world
            .query::<&ManagedAudio>()
            .iter(world)
            .filter(|audio| audio.class == class)
            .count()
    }

    fn press_menu(&mut self, action: MenuAction) {
        let actions = MenuAction::of(
            self.screen(),
            self.save(),
            self.app.world().resource::<SlotChoice>(),
            PausedIn::of(self.session(), *self.app.world().resource::<StartRoom>()),
        );
        assert!(
            actions.contains(&action),
            "{action:?} is offered on {:?}",
            self.screen()
        );
        for _ in 0..actions.len() {
            if actions.get(self.app.world().resource::<MenuFocus>().index) == Some(&action) {
                break;
            }
            self.tap(KeyCode::ArrowDown);
        }
        assert_eq!(
            actions.get(self.app.world().resource::<MenuFocus>().index),
            Some(&action)
        );
        self.tap(KeyCode::Enter);
    }

    fn choose_bonus(&mut self, index: usize) {
        let target = BonusChoice::Offer(index);
        for _ in 0..BonusChoice::OFFERS + 1 {
            if self.session().selected_choice == target {
                break;
            }
            self.tap(if matches!(self.session().selected_choice, BonusChoice::Offer(current) if current < index) { KeyCode::ArrowDown } else { KeyCode::ArrowUp });
        }
        assert_eq!(self.session().selected_choice, target);
        self.tap(KeyCode::Enter);
    }

    /// Presses and releases `code` over two frames.
    fn tap(&mut self, code: KeyCode) {
        self.key(code, ButtonState::Pressed);
        self.app.update();
        self.key(code, ButtonState::Released);
        self.app.update();
    }

    /// From the main menu, opens a run in room 0: in a new game, or, a game
    /// saved, in the one in the first slot. The game is taken as one that
    /// has led back to the Hub already, as a new game's first run skips it
    /// (`new_game.rs`).
    fn begin_run(&mut self) {
        assert_eq!(self.screen(), GameScreen::MainMenu);
        self.app
            .world_mut()
            .resource_mut::<PlayerSave>()
            .slot_mut()
            .hub_unmet = false;
        self.tap(KeyCode::Enter);
        if self.screen() == GameScreen::Saves {
            self.tap(KeyCode::Enter);
        }
        self.app
            .world_mut()
            .resource_mut::<PlayerSave>()
            .slot_mut()
            .hub_unmet = false;
        // Every conversation heard already, so the merchant only speaks in
        // the scenarios about talk (`dialogue.rs`).
        let heard = self
            .data()
            .dialogue
            .merchant
            .conversations
            .iter()
            .map(|conversation| conversation.id.clone())
            .collect();
        self.app
            .world_mut()
            .resource_mut::<PlayerSave>()
            .slot_mut()
            .heard = heard;
        self.wait_for_screen(GameScreen::Playing, 10.0);
    }

    /// From the main menu, starts a run through the Hub's rift and plays it
    /// to room 1.
    /// Room 1 is put first among the rooms the run drew, so a scenario's
    /// inline room 1 is the one played, even when it is not marked playable.
    /// It takes the first drawn room's place, so the boss room keeps its own.
    fn start_run(&mut self) {
        self.begin_run();
        assert_eq!(self.session().room_id, RoomConfig::HUB_ID);
        let mut session = self.app.world_mut().resource_mut::<RunSession>();
        let chapter_id = session.chapter_id;
        let room_1 = PlannedRoom {
            room_id: 1,
            chapter_id,
        };
        match session
            .room_order
            .iter()
            .position(|planned| planned.room_id == 1)
        {
            // Only the rooms trade places: each place keeps its chapter.
            Some(at) => {
                let order = &mut session.room_order;
                let first = order.get(1).expect("a first drawn room").room_id;
                order.get_mut(at).expect("room 1's place").room_id = first;
                order.get_mut(1).expect("a first drawn room").room_id = 1;
            }
            None => match session.room_order.get_mut(1) {
                Some(first) => *first = room_1,
                None => session.room_order.push(room_1),
            },
        }
        self.enter_the_rift();
        self.drift_on();
        self.wait_for_screen(GameScreen::Playing, 10.0);
    }

    /// Puts the hero down at `x_h`, their feet at `y_h`, standing still.
    fn stand_at(&mut self, x_h: f32, y_h: f32) {
        let world = self.app.world_mut();
        for (mut transform, mut body) in world
            .query::<(&mut Transform, &mut PlayerBody)>()
            .iter_mut(world)
        {
            transform.translation.x = x_h * H_WORLD_UNITS;
            transform.translation.y = (y_h + 0.5) * H_WORLD_UNITS;
            body.velocity = Vec2::ZERO;
            body.grounded = true;
        }
    }

    /// Where the Hub's current layout stands its rift.
    fn rift_at(&self) -> crate::data::SpawnPosition {
        self.data()
            .rooms
            .get(&RoomConfig::HUB_ID)
            .expect("the Hub is in the data")
            .devices
            .iter()
            .find(|device| device.kind == crate::data::DeviceKind::Rift)
            .expect("the Hub has its rift")
            .position_h
    }

    /// Steps up to the Hub's rift, enters it with Interact and confirms: the
    /// run is on its way.
    fn enter_the_rift(&mut self) {
        let rift = self.rift_at();
        self.stand_at(rift.x_h, rift.y_h);
        // A frame for the rift to be the thing in reach: whatever was in
        // reach before (the merchant, say) is still named until it is read
        // again.
        self.app.update();
        self.tap(KeyCode::KeyE);
        self.wait_for_screen(GameScreen::ConfirmRun, 1.0);
        self.tap(KeyCode::KeyE);
        self.wait_for_screen(GameScreen::Transitioning, 1.0);
    }

    /// Gives back every bonus the run holds.
    fn give_up_every_bonus(&mut self) {
        self.app
            .world_mut()
            .resource_scope(|world, mut session: Mut<RunSession>| {
                let data = world.resource::<GameData>();
                for pick in session.owned_bonuses.clone() {
                    session.give_up(data, &pick.id);
                }
            });
    }

    /// Waits for the room, its way on open, to carry the player on as dust,
    /// and for the next room; a room left on foot is walked out of, from just
    /// inside its gate.
    fn drift_on(&mut self) {
        self.pick_up_boss_drops();
        if passage::way_out(self.data(), self.session()).is_some() {
            self.walk_out();
            return;
        }
        self.wait_for_screen(GameScreen::Transitioning, 5.0);
        for _ in 0..600 {
            if self.screen() != GameScreen::Transitioning {
                break;
            }
            self.app.update();
        }
        assert_ne!(
            self.screen(),
            GameScreen::Transitioning,
            "the room should carry the player on"
        );
    }

    /// Shortcut: steps up to the room's open gate, then walks out through it
    /// and into the next room.
    fn walk_out(&mut self) {
        let left = self.session().room_place();
        let exit = self
            .data()
            .rooms
            .get(&self.session().room_id)
            .and_then(RoomConfig::exit_h)
            .expect("the room has an exit");
        let mut waited_s = 0.0;
        loop {
            let world = self.app.world_mut();
            let open = world
                .query::<&passage::Gate>()
                .iter(world)
                .any(|gate| gate.exit && gate.way >= 1.0);
            if open {
                break;
            }
            assert!(waited_s < 5.0, "the gate should open");
            self.app.update();
            waited_s += FRAME_S;
        }
        let world = self.app.world_mut();
        for (mut transform, mut body) in world
            .query::<(&mut Transform, &mut PlayerBody)>()
            .iter_mut(world)
        {
            transform.translation.x = (exit.x - 0.5) * H_WORLD_UNITS;
            transform.translation.y = (exit.y + 0.5) * H_WORLD_UNITS;
            body.velocity = Vec2::ZERO;
            body.grounded = true;
        }
        self.key(KeyCode::KeyD, ButtonState::Pressed);
        self.wait_for_screen(GameScreen::RoomIntro, 10.0);
        self.key(KeyCode::KeyD, ButtonState::Released);
        assert_eq!(self.session().room_place(), left + 1);
    }

    /// The room's foes: not the training targets it may place.
    fn enemies(&mut self) -> Vec<(f32, f32)> {
        let world = self.app.world_mut();
        world
            .query::<&EnemyBody>()
            .iter(world)
            .filter(|enemy| !enemy.training())
            .map(|enemy| (enemy.health, enemy.max_health))
            .collect()
    }

    /// Shortcut: waits for the cleared room's bonus item, steps onto it, and
    /// waits for the bonus screen it opens. Where the item lies is the room's
    /// business, so the scenarios never name the spot.
    fn take_bonus(&mut self) {
        self.pick_up_boss_drops();
        let mut waited_s = 0.0;
        while self
            .app
            .world_mut()
            .query_filtered::<Entity, With<BonusPickup>>()
            .iter(self.app.world())
            .next()
            .is_none()
        {
            assert!(
                waited_s < 3.0,
                "expected a bonus item in the cleared room, still on {:?}",
                self.screen()
            );
            self.app.update();
            waited_s += FRAME_S;
        }
        // Stand on the spot the item hovers over, rather than inside it: the
        // item is smaller than a body and floats clear of the ground.
        let room = self
            .data()
            .rooms
            .get(&self.session().room_id)
            .expect("the room is in the data");
        let spot = room.bonus.expect("the room has a bonus spot");
        let position = Vec3::new(
            spot.x_h * H_WORLD_UNITS,
            (spot.y_h + 0.5) * H_WORLD_UNITS,
            4.0,
        );
        let world = self.app.world_mut();
        for (mut transform, mut body) in world
            .query::<(&mut Transform, &mut PlayerBody)>()
            .iter_mut(world)
        {
            transform.translation = position;
            body.velocity = Vec2::ZERO;
            body.grounded = true;
        }
        self.tap(KeyCode::KeyE);
        self.wait_for_screen(GameScreen::Bonus, 3.0);
    }

    /// Shortcut: in a boss room, steps onto what the boss dropped and takes
    /// it with Interact until it is all picked up, which the room's bonus waits for.
    fn pick_up_boss_drops(&mut self) {
        let mut waited_s = 0.0;
        while !self.session().room_cleared
            || (self.session().awaits_boss_drops() && self.screen() == GameScreen::Playing)
        {
            assert!(waited_s < 4.0, "what the boss dropped should be picked up");
            let world = self.app.world_mut();
            let lying = world
                .query_filtered::<&Transform, With<boss_drops::BossDrop>>()
                .iter(world)
                .next()
                .map(|transform| transform.translation);
            if let Some(at) = lying {
                for mut transform in world
                    .query_filtered::<&mut Transform, With<PlayerBody>>()
                    .iter_mut(world)
                {
                    transform.translation = at;
                }
                // It is only taken with Interact.
                self.tap(KeyCode::KeyE);
                waited_s += 2.0 * FRAME_S;
            } else {
                self.app.update();
                waited_s += FRAME_S;
            }
        }
    }

    /// Shortcut: brings every enemy to 0 health, as if shot dead.
    fn defeat_enemies(&mut self) {
        // Wave after wave, until the room's last one is down.
        loop {
            let world = self.app.world_mut();
            for mut enemy in world.query::<&mut EnemyBody>().iter_mut(world) {
                enemy.health = 0.0;
            }
            // The rest of a wave still coming in is waited for, and put
            // down in turn.
            if !self.session().arrivals.is_empty() {
                let last_s = self
                    .session()
                    .arrivals
                    .iter()
                    .map(|(_, at_s)| *at_s)
                    .fold(0.0, f32::max);
                let mut waited_s = 0.0;
                while !self.session().arrivals.is_empty() {
                    assert!(waited_s < last_s + 2.0, "the wave should have come in");
                    self.app.update();
                    waited_s += FRAME_S;
                }
                continue;
            }
            let wave = self.session().wave;
            let more_to_come = self.session().has_enemies(self.data())
                && self
                    .data()
                    .rooms
                    .get(&self.session().room_id)
                    .expect("the room is in the data")
                    .enemy_spawns
                    .iter()
                    .any(|spawn| spawn.wave > wave);
            if !more_to_come {
                break;
            }
            let mut waited_s = 0.0;
            while self.session().wave == wave {
                assert!(waited_s < 5.0, "the next wave should have arrived");
                self.app.update();
                waited_s += FRAME_S;
            }
        }
    }

    /// Fires an enemy projectile carrying `damage` into the player.
    fn hit_player(&mut self, damage: f32) {
        let world = self.app.world_mut();
        let Some(position) = world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .iter(world)
            .next()
            .map(|transform| transform.translation)
        else {
            return;
        };
        world.spawn((
            Transform::from_translation(position + Vec3::X * 10.0),
            CombatProjectile {
                velocity_x: -H_WORLD_UNITS,
                velocity_y: 0.0,
                damage,
                life_s: 1.0,
                remaining_range: H_WORLD_UNITS,
                half_size: Vec2::splat(4.0),
                cause: Cause::default(),
            },
        ));
        self.app.update();
    }
}

impl Drop for HeadlessGame {
    fn drop(&mut self) {
        if let Some(copy) = self.data_copy.take() {
            // Best effort: a leftover temp folder is harmless.
            drop(fs::remove_dir_all(copy));
        }
    }
}
