//! How a bonus shows it is at work, so that owning one is felt as well as
//! read on the bonus screen. Gameplay code writes a `BonusTell` where a bonus
//! does its thing; `show_bonus_tells` calls the bonus out by name in the
//! colour of the rarity it was taken at and plays what goes with it. What holds over time is
//! drawn from the run's state each frame instead: the statuses over the
//! enemies (`overhead.rs`), the fading copies of the player
//! (`afterimages.rs`), and the row of what is in force under the health bar
//! (`tray.rs`). Tuned from `effects.tells` of `config/gameplay.yaml`.

use super::*;
use crate::game::combat::play_effect;
use bevy::text::FontSize;

mod afterimages;
mod overhead;
mod tray;

pub(super) use afterimages::{leave_afterimages, update_fading};
pub(super) use overhead::update_overheads;
#[cfg(test)]
pub(super) use overhead::{Overhead, OverheadKind};
pub(super) use tray::{Line, lines, spawn_the_tray, update_the_tray};

/// A bonus has just done its thing.
#[derive(Message, Clone, Debug)]
pub(crate) struct BonusTell {
    /// The bonus's id in `config/bonuses.yaml`: its name is what is called
    /// out, in the colour of the rarity it was taken at.
    pub(crate) bonus: String,
    pub(crate) at: TellAt,
    /// Whether its name is called out; a bonus that fires on every jump only
    /// plays its effect.
    pub(crate) callout: bool,
    pub(crate) effect: Option<TellEffect>,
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

impl BonusTell {
    /// The bonus's name called out at `at`.
    pub(crate) fn new(bonus: impl Into<String>, at: TellAt) -> Self {
        Self {
            bonus: bonus.into(),
            at,
            callout: true,
            effect: None,
        }
    }

    /// Plays only its effect, without calling the bonus out.
    pub(crate) fn quiet(mut self) -> Self {
        self.callout = false;
        self
    }

    pub(crate) fn with(mut self, effect: TellEffect) -> Self {
        self.effect = Some(effect);
        self
    }
}

/// A bonus's name rising over the spot it fired on and fading out.
#[derive(Component)]
pub(super) struct Callout {
    timer: Timer,
    color: Color,
}

/// What a tell is read against: the data, and the run that owns the bonus.
#[derive(SystemParam)]
pub(super) struct TellResources<'w> {
    data: Res<'w, GameData>,
    session: Res<'w, RunSession>,
    sheets: Res<'w, SpriteSheets>,
}

pub(super) fn show_bonus_tells(
    mut commands: Commands,
    mut tells: MessageReader<BonusTell>,
    resources: TellResources,
    time: Res<Time<Real>>,
    players: Query<&Transform, With<PlayerBody>>,
    // When each bonus was last called out, so one firing on every blow is
    // not called out on every blow.
    mut called: Local<BTreeMap<String, f32>>,
) {
    let TellResources {
        data,
        session,
        sheets,
    } = resources;
    let config = &data.gameplay.effects.tells;
    let now = time.elapsed_secs();
    // Callouts shown together stand one above the other.
    let mut stacked = 0.0;
    for tell in tells.read() {
        let Some(bonus) = data
            .bonuses
            .bonuses
            .iter()
            .find(|bonus| bonus.id == tell.bonus)
        else {
            continue;
        };
        let color = session
            .owned(&data)
            .find(|(owned, _)| owned.id == bonus.id)
            .map_or(Color::WHITE, |(_, rarity)| {
                Color::from(data.bonuses.rarities[rarity].color)
            });
        let at = match tell.at {
            TellAt::Player => match players.single() {
                Ok(transform) => transform.translation,
                Err(_) => continue,
            },
            TellAt::Spot(at) => at,
        };
        if let Some(effect) = tell.effect {
            play_effect(
                &mut commands,
                &sheets,
                &format!("vfx_{}", effect.sheet),
                Vec3::new(at.x, at.y + effect.rise_h * H_WORLD_UNITS, 6.5),
                effect.size_h,
                false,
            );
        }
        if !tell.callout
            || called
                .get(&tell.bonus)
                .is_some_and(|last| now - last < config.callout_repeat_s)
        {
            continue;
        }
        called.insert(tell.bonus.clone(), now);
        commands.spawn((
            Text2d::new(bonus.name.to_uppercase()),
            TextFont {
                font_size: FontSize::Px(config.callout_px),
                ..default()
            },
            TextColor(color),
            FontRole::BoldItalic,
            Transform::from_translation(Vec3::new(
                at.x,
                at.y + (1.15 + stacked) * H_WORLD_UNITS,
                21.0,
            )),
            Callout {
                timer: Timer::from_seconds(config.callout_s, TimerMode::Once),
                color,
            },
            RoomEntity,
        ));
        stacked += 0.4;
    }
}

/// Lifts each callout and fades it out, after a pop as it appears.
pub(super) fn update_callouts(
    mut commands: Commands,
    time: Res<Time>,
    data: Res<GameData>,
    mut callouts: Query<(Entity, &mut Transform, &mut TextColor, &mut Callout)>,
) {
    let rise = data.gameplay.effects.tells.callout_rise_h_s * H_WORLD_UNITS;
    for (entity, mut transform, mut color, mut callout) in &mut callouts {
        callout.timer.tick(time.delta());
        if callout.timer.is_finished() {
            commands.entity(entity).despawn();
            continue;
        }
        let progress = callout.timer.fraction();
        transform.translation.y += rise * time.delta_secs();
        transform.scale = Vec3::splat(1.0 + 0.45 * (1.0 - progress / 0.15).max(0.0));
        color.0 = callout
            .color
            .with_alpha((1.0 - (progress - 0.6).max(0.0) / 0.4).clamp(0.0, 1.0));
    }
}
