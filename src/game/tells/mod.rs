//! How a bonus shows it is at work, so that owning one is felt as well as
//! read on the bonus screen. Gameplay code writes a `BonusTell` where a bonus
//! does its thing, and `show_bonus_tells` plays the effect that goes with it:
//! a bonus is never named as it fires, the player reads it off what they see.
//! What holds over time is drawn from the run's state each frame instead: the
//! statuses over the enemies (`overhead.rs`), the fading copies of the player
//! (`afterimages.rs`), and the row of what is in force under the health bar
//! (`tray.rs`). Tuned from `effects.tells` of `config/gameplay.yaml`.

use super::*;
use crate::game::combat::play_effect;

mod afterimages;
mod overhead;
mod tray;

pub(super) use afterimages::{leave_afterimages, update_fading};
pub(super) use overhead::update_overheads;
#[cfg(test)]
pub(super) use overhead::{Overhead, OverheadKind};
pub(super) use tray::{Line, lines, spawn_the_tray, update_the_tray};

/// A bonus has just done its thing: its effect is played where it did.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct BonusTell {
    pub(crate) at: TellAt,
    pub(crate) effect: TellEffect,
}

/// Where a tell is shown.
#[derive(Clone, Copy, Debug)]
pub(crate) enum TellAt {
    /// Over the player, wherever they stand when it is shown.
    Player,
    /// On that spot of the room: the middle of the body it concerns.
    Spot(Vec3),
}

/// A sheet of `effects/vfx/` (`scripts/cut_vfx.py`) played once where a
/// tell is shown.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TellEffect {
    /// Its name in `effects/vfx/`, without the `vfx_` of its sheet's key.
    pub(crate) sheet: &'static str,
    /// How tall it is drawn, in H.
    pub(crate) size_h: f32,
    /// Where its middle stands above the spot, in H: the player's spot is
    /// the middle of their body, half an H over their feet.
    pub(crate) rise_h: f32,
}

impl TellEffect {
    /// `sheet`, `size_h` tall, its middle on the spot.
    pub(crate) fn new(sheet: &'static str, size_h: f32) -> Self {
        Self {
            sheet,
            size_h,
            rise_h: 0.0,
        }
    }

    /// Standing on the floor under the player's spot.
    pub(crate) fn on_the_floor(mut self) -> Self {
        self.rise_h = self.size_h / 2.0 - 0.5;
        self
    }

    /// Lying flat at the player's feet: a ring or a pool seen edge on.
    pub(crate) fn at_the_feet(mut self) -> Self {
        self.rise_h = -0.5;
        self
    }
}

pub(super) fn show_bonus_tells(
    mut commands: Commands,
    mut tells: MessageReader<BonusTell>,
    sheets: Res<SpriteSheets>,
    players: Query<&Transform, With<PlayerBody>>,
) {
    for tell in tells.read() {
        let at = match tell.at {
            TellAt::Player => match players.single() {
                Ok(transform) => transform.translation,
                Err(_) => continue,
            },
            TellAt::Spot(at) => at,
        };
        play_effect(
            &mut commands,
            &sheets,
            &format!("vfx_{}", tell.effect.sheet),
            Vec3::new(at.x, at.y + tell.effect.rise_h * H_WORLD_UNITS, 6.5),
            tell.effect.size_h,
            false,
        );
    }
}
