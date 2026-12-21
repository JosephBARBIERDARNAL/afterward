//! The reflection's blows (`mirror.rs`): each of the hero's is thrown again
//! `delay_s` later from where it was, aimed behind them, and lands on every
//! enemy and on the hero it reaches.

use super::{
    blows::{Blow, BlowSource, LandingResources, MeleeEnemiesQuery, land_the_blow},
    statuses::Infliction,
    *,
};
use crate::game::mirror::MirrorRoom;

/// A blow of the hero's the reflection will throw again: as it was thrown,
/// until `mirror.rs` turns its area round.
#[derive(Message, Clone, Copy)]
pub(in crate::game) struct EchoedBlow {
    pub(in crate::game) area: Rect,
    /// Where the hero stood, which the reflection's blow is turned round.
    pub(in crate::game) from_x: f32,
    pub(super) damage: f32,
    pub(super) flinch_s: f32,
    pub(super) inflicts: Infliction,
}

impl EchoedBlow {
    /// The blow `blow` as the reflection will throw it again, if it is one
    /// it repeats: the hero's own hits, not a power's nor Grab's haul.
    pub(super) fn of(blow: &Blow) -> Option<Self> {
        matches!(
            blow.source,
            BlowSource::Attack { .. }
                | BlowSource::Heavy { .. }
                | BlowSource::Slam
                | BlowSource::Pounce
                | BlowSource::DashStrike
        )
        .then_some(Self {
            area: blow.area,
            from_x: blow.from_x,
            damage: blow.damage,
            flinch_s: blow.flinch_s,
            inflicts: blow.inflicts,
        })
    }

    /// The same blow, landing on `area` instead.
    pub(in crate::game) fn turned_to(&self, area: Rect) -> Self {
        Self { area, ..*self }
    }
}

#[derive(SystemParam)]
pub(in crate::game) struct EchoResources<'w> {
    data: Res<'w, GameData>,
    session: ResMut<'w, RunSession>,
    random: ResMut<'w, RandomState>,
    sheets: Res<'w, SpriteSheets>,
    sounds: ResMut<'w, SoundQueue>,
}

/// Lands every blow of the reflection's that is due.
pub(in crate::game) fn land_the_echoes(
    mut commands: Commands,
    resources: EchoResources,
    mut rooms: Query<&mut MirrorRoom>,
    mut players: Query<(&mut PlayerBody, &Transform)>,
    mut enemies: MeleeEnemiesQuery,
) {
    let EchoResources {
        data,
        mut session,
        mut random,
        sheets,
        mut sounds,
    } = resources;
    let (Ok(mut room), Ok((mut player, transform))) = (rooms.single_mut(), players.single_mut())
    else {
        return;
    };
    let clock = room.clock;
    let config = room.config;
    let due = room
        .echoes
        .extract_if(.., |echo| echo.due <= clock)
        .collect::<Vec<_>>();
    for echo in due {
        commands.entity(echo.crack).despawn();
        if let Some(blow) = echo.blow {
            room.flash_s = config.flash_s;
            land_the_blow(
                LandingResources {
                    commands: &mut commands,
                    data: &data,
                    session: &mut session,
                    random: &mut random,
                    sheets: &sheets,
                    sounds: &mut sounds,
                },
                &mut player,
                Blow {
                    area: blow.area,
                    from_x: blow.from_x,
                    source: BlowSource::Echo,
                    damage: blow.damage * config.enemy_damage_share,
                    flinch_s: blow.flinch_s,
                    target: None,
                    inflicts: blow.inflicts,
                    boost: 1.0,
                    armor_break: 1,
                },
                &mut enemies,
            );
        }
        if let Some(ghost) = echo.ghost {
            ghost.show(&mut commands, &config);
            sounds.push_at(SoundCue::MeleeSwing, echo.from_x);
        }
        let (damage, cause) = echo.hero;
        let hero = player_hurtbox(transform.translation, &data);
        if damage > 0.0 && !hero.intersect(echo.area).is_empty() {
            apply_player_damage(
                PlayerDamageResources {
                    commands: &mut commands,
                    data: &data,
                    session: &mut session,
                    sounds: &mut sounds,
                },
                PlayerDamageTarget {
                    player: &mut player,
                    transform,
                    along: Vec2::X * (hero.center().x - echo.from_x).signum(),
                },
                damage,
                (None, cause),
            );
        }
    }
}
