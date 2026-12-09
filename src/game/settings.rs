use super::*;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

/// How far one press of an arrow key moves a volume.
const VOLUME_STEP_PERCENT: u8 = 5;

/// What the settings screen sets, saved to `settings.yaml` as it changes.
#[derive(Resource, Serialize)]
pub(super) struct PlayerSettings {
    pub music_volume_percent: u8,
    pub sfx_volume_percent: u8,
    /// Whether the enemies of the wave out of view are pointed at from the
    /// edge of the screen (`enemy_markers.rs`).
    pub enemy_markers: bool,
    /// Whether the run's clock stands in the bottom right corner
    /// (`run_timer.rs`).
    pub run_timer: bool,
}

/// A setting that is on or off, flipped from its row of the settings screen.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Switch {
    EnemyMarkers,
    RunTimer,
}

impl Default for PlayerSettings {
    fn default() -> Self {
        Self {
            music_volume_percent: 100,
            sfx_volume_percent: 100,
            enemy_markers: true,
            run_timer: false,
        }
    }
}

/// `settings.yaml` as read back: a file saved before a setting existed leaves
/// that one at its default rather than losing the others.
#[derive(Deserialize)]
struct SavedSettings {
    music_volume_percent: Option<u8>,
    sfx_volume_percent: Option<u8>,
    enemy_markers: Option<bool>,
    run_timer: Option<bool>,
}

impl PlayerSettings {
    pub(super) fn volume_of(&self, channel: VolumeChannel) -> u8 {
        match channel {
            VolumeChannel::Music => self.music_volume_percent,
            VolumeChannel::Sound => self.sfx_volume_percent,
        }
    }

    fn volume_mut(&mut self, channel: VolumeChannel) -> &mut u8 {
        match channel {
            VolumeChannel::Music => &mut self.music_volume_percent,
            VolumeChannel::Sound => &mut self.sfx_volume_percent,
        }
    }

    pub(super) fn switch(&self, switch: Switch) -> bool {
        match switch {
            Switch::EnemyMarkers => self.enemy_markers,
            Switch::RunTimer => self.run_timer,
        }
    }

    pub(super) fn flip(&mut self, switch: Switch) {
        let on = match switch {
            Switch::EnemyMarkers => &mut self.enemy_markers,
            Switch::RunTimer => &mut self.run_timer,
        };
        *on = !*on;
    }

    /// Moves a volume one step, the way an arrow key does.
    pub(super) fn step_volume(&mut self, channel: VolumeChannel, up: bool) {
        let volume = self.volume_mut(channel);
        *volume = if up {
            volume.saturating_add(VOLUME_STEP_PERCENT).min(100)
        } else {
            volume.saturating_sub(VOLUME_STEP_PERCENT)
        };
    }

    /// Sets a volume to how far along its bar a click landed, 0 to 1.
    pub(super) fn set_volume(&mut self, channel: VolumeChannel, along_bar: f32) {
        *self.volume_mut(channel) =
            u8::try_from((along_bar.clamp(0.0, 1.0) * 100.0).round() as i32).unwrap_or(100);
    }
}

/// The menu the settings screen goes back to, and so whether it and the
/// controls screen stand over the main menu or over a paused run.
#[derive(Resource, Clone, Copy, Default)]
pub(super) struct SettingsReturn(pub(super) GameScreen);

impl SettingsReturn {
    /// Whether `screen` is drawn over the skyline rather than over a room:
    /// the main menu, the screen a run ends on, and the settings and
    /// controls screens when the main menu opened them.
    pub(super) fn over_the_skyline(self, screen: GameScreen) -> bool {
        screen == GameScreen::Dead || self.over_the_title(screen)
    }

    /// Whether `screen` is drawn under the main menu's scene too (`title`):
    /// the main menu, its saves, and the settings and controls it opened.
    pub(super) fn over_the_title(self, screen: GameScreen) -> bool {
        match screen {
            GameScreen::MainMenu | GameScreen::Saves => true,
            GameScreen::Settings | GameScreen::Controls => self.0 == GameScreen::MainMenu,
            _ => false,
        }
    }
}

pub(super) fn initialize_settings(
    data: Res<GameData>,
    preferences: Res<PreferencesDir>,
    mut settings: ResMut<PlayerSettings>,
) {
    settings.music_volume_percent = data.gameplay.window.music_volume_percent;
    settings.sfx_volume_percent = data.gameplay.window.sfx_volume_percent;
    settings.enemy_markers = data.gameplay.enemy_markers.on_by_default;
    let Some(path) = preferences.file("settings.yaml") else {
        return;
    };
    let Ok(serialized) = fs::read_to_string(path) else {
        return;
    };
    let Ok(saved) = yaml_serde::from_str::<SavedSettings>(&serialized) else {
        return;
    };
    if let Some(volume) = saved.music_volume_percent {
        settings.music_volume_percent = volume.min(100);
    }
    if let Some(volume) = saved.sfx_volume_percent {
        settings.sfx_volume_percent = volume.min(100);
    }
    if let Some(on) = saved.enemy_markers {
        settings.enemy_markers = on;
    }
    if let Some(on) = saved.run_timer {
        settings.run_timer = on;
    }
}

pub(super) fn save_settings(settings: &PlayerSettings, preferences: &PreferencesDir) {
    let Some(path) = preferences.file("settings.yaml") else {
        return;
    };
    let Some(parent) = path.parent() else {
        return;
    };
    let Ok(serialized) = yaml_serde::to_string(settings) else {
        return;
    };
    if fs::create_dir_all(parent).is_ok()
        && let Err(error) = fs::write(&path, serialized)
    {
        warn!(
            "the settings could not be saved to {}: {error}",
            path.display()
        );
    }
}

/// The folder the player's settings and key bindings persist in. `None`
/// keeps them in memory only, so tests never read or overwrite the player's.
#[derive(Resource)]
pub(crate) struct PreferencesDir(pub(crate) Option<PathBuf>);

impl Default for PreferencesDir {
    fn default() -> Self {
        let directory = || -> Option<PathBuf> {
            #[cfg(target_os = "windows")]
            let directory = PathBuf::from(std::env::var_os("APPDATA")?).join("Afterward");

            #[cfg(target_os = "macos")]
            let directory = PathBuf::from(std::env::var_os("HOME")?)
                .join("Library")
                .join("Application Support")
                .join("Afterward");

            #[cfg(target_os = "linux")]
            let directory = std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| {
                    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config"))
                })?
                .join("afterward");

            #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
            let directory = PathBuf::from(std::env::var_os("HOME")?).join(".afterward");
            Some(directory)
        };
        Self(directory())
    }
}

impl PreferencesDir {
    pub(crate) fn file(&self, file_name: &str) -> Option<PathBuf> {
        self.0.as_ref().map(|directory| directory.join(file_name))
    }
}
