//! What the buttons of a menu do, and which one the player is on.
//!
//! Every menu is a list of buttons in the order they are drawn. The same list
//! answers for the keyboard and for the mouse: arrows walk it, the pointer
//! points into it, and either way [`MenuFocus`] holds where the player is.

use super::*;
use crate::game::save::{PlayerSave, SLOTS};

/// What pressing a menu button does. One of these rides on every button, so
/// a click and the confirm key reach the same place.
#[derive(Component, Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::game) enum MenuAction {
    /// Opens the saves screen, to pick a saved game up again.
    ContinueGame,
    /// Starts a fresh game in a free slot, or, all of them taken, on the
    /// saves screen in one the player gives up.
    NewGame,
    /// On the saves screen, the game in this slot.
    PickSlot(usize),
    /// Gives up the game in the slot `SlotChoice::overwriting` holds, for a
    /// fresh one.
    Overwrite,
    /// On the saves screen, asks before throwing the game in this slot away.
    DeleteSlot(usize),
    /// Throws the game in the slot `SlotChoice::deleting` holds away.
    ConfirmDelete,
    /// From the screen a run died on, back to the Hub, where the next
    /// run begins.
    ReturnToHub,
    Continue,
    Restart,
    OpenSettings,
    OpenControls,
    /// Debug builds only; the editor is compiled out of release builds.
    OpenEditor,
    LeaveRun,
    /// Gives up the run, the way `PendingLeave` holds: restarted or left.
    ConfirmLeave,
    /// Debug builds only.
    Quit,
    /// A volume slider, which the left and right keys move.
    Volume(VolumeChannel),
    ToggleFullscreen,
    /// Shows or hides the markers pointing at enemies out of view.
    ToggleEnemyMarkers,
    /// Rebinds one action's key, on the controls screen.
    Rebind(GameAction),
    RestoreDefaultBindings,
    /// Back to whichever menu opened this one.
    Back,
}

/// What the run would be given up for, while `GameScreen::ConfirmLeave`
/// asks: `MenuAction::Restart` or `MenuAction::LeaveRun`.
#[derive(Resource, Default)]
pub(in crate::game) struct PendingLeave(pub(in crate::game) Option<MenuAction>);

/// What the saves screen is choosing a slot for, the slot whose game it asks
/// before giving up for a fresh one, and the slot whose game it asks before
/// throwing away. At most one of the two is ever set.
#[derive(Resource, Default)]
pub(in crate::game) struct SlotChoice {
    pub(in crate::game) purpose: SlotPurpose,
    pub(in crate::game) overwriting: Option<usize>,
    pub(in crate::game) deleting: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(in crate::game) enum SlotPurpose {
    /// A game to pick up again.
    #[default]
    Continue,
    /// A slot to start a fresh game in.
    New,
}

/// The two volume sliders of the settings screen.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::game) enum VolumeChannel {
    Music,
    Sound,
}

impl MenuAction {
    /// The buttons of `screen`, in the order they are drawn. The menu draws
    /// this list and the input walks it, so the two never disagree about which
    /// button is where.
    /// The main menu offers Continue only while a game is saved, and the
    /// saves screen lists the slots `choice` is picking from.
    pub(in crate::game) fn of(
        screen: GameScreen,
        save: &PlayerSave,
        choice: &SlotChoice,
    ) -> Vec<Self> {
        // The editor, and quitting from a menu, are for debug builds only.
        let debug = || {
            cfg!(debug_assertions)
                .then_some([Self::OpenEditor, Self::Quit])
                .into_iter()
                .flatten()
        };
        match screen {
            GameScreen::MainMenu => (!save.games().is_empty())
                .then_some(Self::ContinueGame)
                .into_iter()
                .chain([Self::NewGame, Self::OpenSettings])
                .chain(debug())
                .collect(),
            // The way back first, so a press made by mistake keeps the game.
            GameScreen::Saves if choice.deleting.is_some() => {
                vec![Self::Back, Self::ConfirmDelete]
            }
            GameScreen::Saves if choice.overwriting.is_some() => vec![Self::Back, Self::Overwrite],
            // Every slot, the empty ones too, each game followed by the way
            // to throw it away.
            GameScreen::Saves => (0..SLOTS)
                .flat_map(|index| {
                    [Self::PickSlot(index)]
                        .into_iter()
                        .chain(save.saved(index).map(|_| Self::DeleteSlot(index)))
                })
                .chain([Self::Back])
                .collect(),
            GameScreen::Paused => [
                Self::Continue,
                Self::OpenSettings,
                Self::Restart,
                Self::LeaveRun,
            ]
            .into_iter()
            .chain(debug())
            .collect(),
            GameScreen::Settings => vec![
                Self::Volume(VolumeChannel::Music),
                Self::Volume(VolumeChannel::Sound),
                Self::ToggleEnemyMarkers,
                Self::OpenControls,
                Self::ToggleFullscreen,
                Self::Back,
            ],
            GameScreen::Controls => GameAction::ALL
                .iter()
                .map(|action| Self::Rebind(*action))
                .chain([Self::RestoreDefaultBindings, Self::Back])
                .collect(),
            // The way back first, so a press made by mistake keeps the run.
            GameScreen::ConfirmLeave => vec![Self::Back, Self::ConfirmLeave],
            // Death always leads back to the Hub: there is no way out
            // to the menu from it.
            GameScreen::Dead => vec![Self::ReturnToHub],
            GameScreen::Complete => vec![Self::Back],
            _ => Vec::new(),
        }
    }
}

/// The button the player is on, and the menu it belongs to. Opening a menu
/// starts the player on its first button.
#[derive(Resource, Default)]
pub(in crate::game) struct MenuFocus {
    screen: Option<GameScreen>,
    /// Which button of `screen` the player is on, once [`Self::settle`] has
    /// squared it with the menu now on show.
    pub(in crate::game) index: usize,
}

impl MenuFocus {
    /// The button `screen` is focused on, after settling the focus against the
    /// menu now on show: a new menu starts on its first button, and a menu that lost
    /// buttons never leaves the focus past its last one.
    pub(in crate::game) fn settle(&mut self, screen: GameScreen, buttons: usize) -> Option<usize> {
        if self.screen != Some(screen) {
            self.screen = Some(screen);
            self.index = 0;
        }
        if buttons == 0 {
            return None;
        }
        self.index = self.index.min(buttons - 1);
        Some(self.index)
    }

    /// Walks `steps` buttons on, wrapping around the ends of the menu.
    pub(in crate::game) fn walk(&mut self, steps: isize, buttons: usize) {
        if buttons == 0 {
            return;
        }
        self.index = (self.index as isize + steps).rem_euclid(buttons as isize) as usize;
    }

    /// Points the focus straight at a button, as the mouse does.
    pub(in crate::game) fn point_at(&mut self, index: usize) {
        self.index = index;
    }

    /// Which button of `screen` is lit, for whoever only draws the menu and
    /// leaves the settling to the input.
    pub(in crate::game) fn lit(&self, screen: GameScreen) -> Option<usize> {
        (self.screen == Some(screen)).then_some(self.index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_menu_lists_the_buttons_it_draws() {
        let save = PlayerSave::default();
        let choice = SlotChoice::default();
        assert_eq!(
            MenuAction::of(GameScreen::Settings, &save, &choice).first(),
            Some(&MenuAction::Volume(VolumeChannel::Music))
        );
        assert_eq!(
            MenuAction::of(GameScreen::Settings, &save, &choice).last(),
            Some(&MenuAction::Back)
        );
        assert_eq!(
            MenuAction::of(GameScreen::Controls, &save, &choice).len(),
            GameAction::ALL.len() + 2,
            "every binding, then restore-defaults and back"
        );
        assert_eq!(
            MenuAction::of(GameScreen::Dead, &save, &choice),
            vec![MenuAction::ReturnToHub],
            "death always leads back to the Hub"
        );
        assert!(
            MenuAction::of(GameScreen::Playing, &save, &choice).is_empty(),
            "the game itself has no menu buttons"
        );
        assert_eq!(
            MenuAction::of(GameScreen::MainMenu, &save, &choice).first(),
            Some(&MenuAction::NewGame),
            "no game saved, nothing to continue"
        );
    }

    #[test]
    fn the_focus_starts_a_new_menu_on_its_first_button_and_wraps_around_it() {
        let mut focus = MenuFocus::default();
        assert_eq!(focus.settle(GameScreen::Paused, 5), Some(0));

        focus.walk(1, 5);
        focus.walk(1, 5);
        assert_eq!(focus.settle(GameScreen::Paused, 5), Some(2));
        focus.walk(-3, 5);
        assert_eq!(
            focus.settle(GameScreen::Paused, 5),
            Some(4),
            "wraps backwards"
        );
        focus.walk(1, 5);
        assert_eq!(focus.settle(GameScreen::Paused, 5), Some(0), "and forwards");

        // Another menu starts over, and a shorter one never strands the focus.
        focus.walk(3, 5);
        assert_eq!(focus.settle(GameScreen::Settings, 5), Some(0));
        focus.walk(4, 5);
        assert_eq!(focus.settle(GameScreen::Settings, 2), Some(1));
        assert_eq!(focus.settle(GameScreen::Playing, 0), None);
    }
}
