use super::*;
use crate::game::{build_window::BuildFocus, interface::ScreenLabel, menus::MenuPressed};
use bevy::{
    app::AppExit,
    window::{MonitorSelection, PrimaryWindow, WindowMode},
};

pub(super) fn update_screen_text(
    screen: Res<State<GameScreen>>,
    session: Res<RunSession>,
    data: Res<GameData>,
    mut labels: Query<&mut Text, With<ScreenLabel>>,
) {
    let message = match screen.get() {
        // Drifting into another room says nothing: the camera carries the
        // player there in the open. Leaving the run is the one crossing worth
        // announcing.
        GameScreen::Transitioning | GameScreen::TransitioningOut => data
            .rooms
            .get(&session.room_id)
            .filter(|_| {
                session
                    .next_room_id()
                    .is_some_and(|next| data.rooms.contains_key(&next))
            })
            .map_or_else(|| String::from("CHAPTER ONE COMPLETE"), |_| String::new()),
        // Menus are drawn as cards by `menus::update_menu`.
        GameScreen::MainMenu
        | GameScreen::Paused
        | GameScreen::ConfirmLeave
        | GameScreen::Settings
        | GameScreen::Controls
        | GameScreen::Saves
        | GameScreen::Dead
        | GameScreen::Complete
        | GameScreen::RoomIntro
        | GameScreen::Playing
        | GameScreen::RoomLoading
        | GameScreen::Crossing
        | GameScreen::Passage
        | GameScreen::Bonus
        | GameScreen::Build
        | GameScreen::Shop
        | GameScreen::Dialogue
        | GameScreen::ConfirmRun => String::new(),
        #[cfg(debug_assertions)]
        GameScreen::Editor => String::new(),
    };
    for mut text in &mut labels {
        text.0 = message.clone();
    }
}

#[derive(SystemParam)]
pub(super) struct ScreenInputResources<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    screen: Res<'w, State<GameScreen>>,
    next_screen: ResMut<'w, NextState<GameScreen>>,
    data: Res<'w, GameData>,
    start_room: Res<'w, StartRoom>,
    session: ResMut<'w, RunSession>,
    random: ResMut<'w, RandomState>,
    settings: ResMut<'w, PlayerSettings>,
    preferences: Res<'w, PreferencesDir>,
    controls: ResMut<'w, ControlBindings>,
    settings_return: ResMut<'w, SettingsReturn>,
    pending_leave: ResMut<'w, PendingLeave>,
    build: ResMut<'w, BuildFocus>,
    save: ResMut<'w, PlayerSave>,
    choice: ResMut<'w, SlotChoice>,
    focus: ResMut<'w, MenuFocus>,
    sounds: ResMut<'w, SoundQueue>,
    /// Begin on the main menu has the hero leap off its roof first.
    leap: (ResMut<'w, title::Title>, Res<'w, Time>),
    timer: ResMut<'w, PhaseTimer>,
}

/// Carries out what the player asked for: a button they pressed, with the
/// mouse or the confirm key. Both arrive here as a [`MenuAction`].
pub(super) fn handle_screen_input(
    resources: ScreenInputResources,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut presses: MessageReader<MenuPressed>,
    mut exit: MessageWriter<AppExit>,
) {
    let ScreenInputResources {
        keys,
        screen,
        mut next_screen,
        data,
        start_room,
        mut session,
        mut random,
        mut settings,
        preferences,
        mut controls,
        mut settings_return,
        mut pending_leave,
        mut build,
        mut save,
        mut choice,
        mut focus,
        mut sounds,
        leap: (mut title, time),
        mut timer,
    } = resources;
    let screen = *screen.get();
    let pausing = controls.just_pressed(GameAction::Pause, &keys);
    // Leaving a menu: Pause, or Back (Escape, or the pad's Circle).
    let leaving = pausing || controls.just_pressed(GameAction::Back, &keys);

    // The controls screen, while it listens, belongs to the key being bound.
    if screen == GameScreen::Controls && controls.rebinding.is_some() {
        if controls.just_pressed(GameAction::Back, &keys) {
            controls.rebinding = None;
            sounds.push(SoundCue::UiCancel);
        } else if controls.capture_key(&keys) {
            controls::save_bindings(&controls, &preferences);
            sounds.push(SoundCue::UiConfirm);
        }
        return;
    }

    // Pausing and resuming belong to no button, and neither does the build
    // window, which its own key opens and closes (and Escape closes too). It
    // opens from the fight and from the bonus screen, until a bonus has been
    // chosen there, and closes back to whichever it was.
    let showing_build = controls.just_pressed(GameAction::ShowBuild, &keys);
    match screen {
        GameScreen::Playing | GameScreen::Bonus
            if showing_build && session.bonus_chosen_hold_remaining_s <= 0.0 =>
        {
            build.index = 0;
            build.over_the_offers = screen == GameScreen::Bonus;
            next_screen.set(GameScreen::Build);
            sounds.push(SoundCue::UiOpen);
            return;
        }
        GameScreen::Build if showing_build || leaving => {
            next_screen.set(build.opened_from());
            sounds.push(SoundCue::UiClose);
            return;
        }
        GameScreen::Playing if pausing => {
            next_screen.set(GameScreen::Paused);
            sounds.push(SoundCue::UiOpen);
            return;
        }
        GameScreen::Paused if leaving => {
            next_screen.set(GameScreen::Playing);
            sounds.push(SoundCue::UiClose);
            return;
        }
        _ => {}
    }

    // Back remains available without a visible button on the saves screen.
    let shortcut = match screen {
        GameScreen::Settings
        | GameScreen::Controls
        | GameScreen::ConfirmLeave
        | GameScreen::Saves
        | GameScreen::ConfirmRun
            if leaving =>
        {
            Some(MenuAction::Back)
        }
        GameScreen::Complete if controls.just_pressed(GameAction::Back, &keys) => {
            Some(MenuAction::ReturnToHub)
        }
        _ => None,
    };

    for press in presses
        .read()
        .copied()
        .chain(shortcut.map(|action| MenuPressed {
            action,
            along_bar: None,
        }))
    {
        // Confirming carries out what was asked for on the pause menu.
        let action = match press.action {
            MenuAction::ConfirmLeave => match pending_leave.0.take() {
                Some(action) => action,
                None => continue,
            },
            action => action,
        };
        match action {
            // Restarting or leaving gives the run up, so the pause menu asks
            // first.
            MenuAction::Restart | MenuAction::GiveUp if screen == GameScreen::Paused => {
                pending_leave.0 = Some(action);
                next_screen.set(GameScreen::ConfirmLeave);
                sounds.push(SoundCue::UiConfirm);
            }
            // A game picked, the hero leaps off the roof, and the run opens
            // once he is gone (`title::land_the_leap`). Continue always asks
            // which, and New asks only once no slot is free to start in.
            MenuAction::ContinueGame => {
                *choice = SlotChoice {
                    purpose: SlotPurpose::Continue,
                    ..default()
                };
                next_screen.set(GameScreen::Saves);
                sounds.push(SoundCue::UiConfirm);
            }
            MenuAction::NewGame => {
                if let Some(free) = save.free_slot() {
                    save.start_over_in(free);
                    save.write(&preferences);
                    leap_into(screen, &mut next_screen, &mut title, &time);
                } else {
                    *choice = SlotChoice {
                        purpose: SlotPurpose::New,
                        ..default()
                    };
                    next_screen.set(GameScreen::Saves);
                }
                sounds.push(SoundCue::UiConfirm);
            }
            MenuAction::PickSlot(index) => {
                match choice.purpose {
                    SlotPurpose::Continue if save.saved(index).is_some() => {
                        save.continue_in(index);
                        save.write(&preferences);
                        leap_into(screen, &mut next_screen, &mut title, &time);
                    }
                    // A game given up is asked about first, from its Keep it.
                    SlotPurpose::New if save.saved(index).is_some() => {
                        choice.overwriting = Some(index);
                        focus.point_at(0);
                    }
                    // An empty slot starts a fresh game, whichever way the
                    // screen was opened.
                    SlotPurpose::Continue | SlotPurpose::New => {
                        save.start_over_in(index);
                        save.write(&preferences);
                        leap_into(screen, &mut next_screen, &mut title, &time);
                    }
                }
                sounds.push(SoundCue::UiConfirm);
            }
            MenuAction::Overwrite => {
                if let Some(index) = choice.overwriting.take() {
                    save.start_over_in(index);
                    save.write(&preferences);
                    leap_into(screen, &mut next_screen, &mut title, &time);
                    sounds.push(SoundCue::UiConfirm);
                }
            }
            // A game thrown away is asked about first, from its Keep it.
            MenuAction::DeleteSlot(index) => {
                if save.saved(index).is_some() {
                    choice.deleting = Some(index);
                    focus.point_at(0);
                    sounds.push(SoundCue::UiConfirm);
                }
            }
            MenuAction::ConfirmDelete => {
                if let Some(index) = choice.deleting.take() {
                    save.delete(index);
                    save.write(&preferences);
                    focus.point_at(0);
                    sounds.push(SoundCue::UiConfirm);
                }
            }
            // Backing out of giving a game up, or of throwing one away, goes
            // back to the list.
            MenuAction::Back
                if screen == GameScreen::Saves
                    && (choice.overwriting.take().is_some()
                        || choice.deleting.take().is_some()) =>
            {
                focus.point_at(0);
                sounds.push(SoundCue::UiCancel);
            }
            // A won run and a run given up lead back to the Hub (a death
            // does on its own, `death::back_to_the_hub`).
            MenuAction::ReturnToHub | MenuAction::GiveUp => {
                next_screen.set(return_to_the_hub(
                    &mut save,
                    &preferences,
                    &mut session,
                    &data,
                    &mut random,
                ));
                sounds.push(SoundCue::UiConfirm);
            }
            // Through the rift: the run leaves the Hub as smoke.
            MenuAction::StartRun => drift::leave_as_smoke(
                &data.gameplay.room_flow.drift,
                &mut timer,
                &mut sounds,
                &mut next_screen,
            ),
            MenuAction::Continue => {
                next_screen.set(GameScreen::Playing);
                sounds.push(SoundCue::UiConfirm);
            }
            MenuAction::Restart => {
                // The room and the run's music are taken down on the way out
                // of `ConfirmLeave` (see `GamePlugin`).
                next_screen.set(reset_run(
                    &mut session,
                    &data,
                    *start_room,
                    &mut random,
                    save.slot(),
                ));
                sounds.push(SoundCue::RunRestarted);
            }
            MenuAction::OpenSettings => {
                // Settings goes back to whichever menu opened it.
                *settings_return = SettingsReturn(screen);
                next_screen.set(GameScreen::Settings);
                sounds.push(SoundCue::UiConfirm);
            }
            MenuAction::OpenControls => {
                next_screen.set(GameScreen::Controls);
                sounds.push(SoundCue::UiConfirm);
            }
            #[cfg(debug_assertions)]
            MenuAction::OpenEditor => {
                // From the main menu the editor opens the room runs start in;
                // from the pause menu, the room being played.
                if screen == GameScreen::MainMenu {
                    session.room_id = start_room.room_id;
                    session.chapter_id = start_room.chapter_id;
                }
                next_screen.set(GameScreen::Editor);
                sounds.push(SoundCue::UiConfirm);
            }
            #[cfg(not(debug_assertions))]
            MenuAction::OpenEditor => {}
            MenuAction::MainMenu => {
                next_screen.set(GameScreen::MainMenu);
                sounds.push(SoundCue::UiCancel);
            }
            MenuAction::Quit => {
                exit.write(AppExit::Success);
            }
            // Turned into what it confirms above.
            MenuAction::ConfirmLeave => {}
            MenuAction::Volume(channel) => {
                // Only a click that landed inside the bar moves it; one on the
                // row's name just walks the focus there.
                if let Some(along_bar) = press.along_bar {
                    settings.set_volume(channel, along_bar);
                    settings::save_settings(&settings, &preferences);
                    sounds.push(SoundCue::UiMove);
                }
            }
            MenuAction::Toggle(switch) => {
                settings.flip(switch);
                settings::save_settings(&settings, &preferences);
                sounds.push(SoundCue::UiConfirm);
            }
            MenuAction::ToggleFullscreen => {
                if let Ok(mut window) = windows.single_mut() {
                    if matches!(window.mode, WindowMode::BorderlessFullscreen(_)) {
                        window.mode = WindowMode::Windowed;
                        window.resizable = data.gameplay.window.resizable_windowed;
                    } else {
                        window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
                    }
                }
                sounds.push(SoundCue::UiConfirm);
            }
            MenuAction::Rebind(action) => {
                controls.rebinding = Some(action);
                sounds.push(SoundCue::UiConfirm);
            }
            MenuAction::RestoreDefaultBindings => {
                controls.restore_defaults(&preferences);
                sounds.push(SoundCue::UiConfirm);
            }
            MenuAction::Back => {
                next_screen.set(match screen {
                    GameScreen::Settings => settings_return.0,
                    GameScreen::Controls => GameScreen::Settings,
                    GameScreen::ConfirmLeave => GameScreen::Paused,
                    GameScreen::ConfirmRun => GameScreen::Playing,
                    _ => GameScreen::MainMenu,
                });
                sounds.push(SoundCue::UiCancel);
            }
        }
    }
}

/// Has the hero leap off the main menu's roof into the game just picked,
/// from the saves screen too, which stands over that roof.
fn leap_into(
    screen: GameScreen,
    next_screen: &mut NextState<GameScreen>,
    title: &mut title::Title,
    time: &Time,
) {
    if screen != GameScreen::MainMenu {
        next_screen.set(GameScreen::MainMenu);
    }
    title.leap(time);
}

/// A run ended or given up leads back to the Hub, whatever room runs were
/// started in, and the next run begins there. The first game's first run
/// skipped it, and from now on none does. Gives the screen it opens on.
pub(super) fn return_to_the_hub(
    save: &mut PlayerSave,
    preferences: &PreferencesDir,
    session: &mut RunSession,
    data: &GameData,
    random: &mut RandomState,
) -> GameScreen {
    save.reach_the_hub(preferences);
    reset_run(session, data, StartRoom::default(), random, save.slot())
}

/// Resets the run to `start_room` and returns the screen that opens it: the
/// room entrance, like arriving there from another room. A run of a game
/// that has never led back to the Hub opens past it, in its first room.
/// Everything the run held is dropped — only the editor's playtest and a
/// weapon asked for outside the Hub carry over — so nothing of the run given
/// up follows the player in. What `slot` holds does come in: the weapon last
/// picked, and the techniques and supplies bought at the merchant.
pub(super) fn reset_run(
    session: &mut RunSession,
    data: &GameData,
    start_room: StartRoom,
    random: &mut RandomState,
    slot: &save::Slot,
) -> GameScreen {
    let weapon_asked = session.weapon_asked.take();
    *session = RunSession {
        room_id: start_room.room_id,
        chapter_id: start_room.chapter_id,
        playtest: session.playtest,
        weapon: weapon_asked.clone().or_else(|| slot.picked_weapon(data)),
        weapon_asked,
        max_health: data.gameplay.player.max_health + slot.supplied(data, "max_health"),
        rerolls: slot.supplied_count(data, "reroll"),
        afterlives: slot.supplied_count(data, "afterlife"),
        critical_hits: slot.supply_level("critical_hits") > 0,
        dust_units: data
            .gameplay
            .dust
            .units
            .start
            .saturating_add(slot.supplied_count(data, "dust_unit"))
            .min(data.gameplay.dust.units.most),
        ..default()
    };
    session.draw_room_order(data, random);
    if start_room.room_id == RoomConfig::HUB_ID
        && slot.hub_unmet
        && let Some(first) = session.next_room()
    {
        session.enter(first);
    }
    // What was bought at the Hub is held before anything the run earns.
    session.grant_bought_bonuses(data, &slot.bought);
    session.grant_starting_bonuses(data, random);
    GameScreen::RoomIntro
}
