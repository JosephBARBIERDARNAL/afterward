//! What a type that hunts by sound hears (its type's `hearing`): blind, it
//! hears the hero's dashes, blows and landings, never their steps, and makes
//! for where it last heard them. It throws its attack there once, and not
//! again before it hears them anew, so a hero who slips away quietly leaves
//! it striking at nothing. Some go back to waiting when they hear nothing
//! for long enough. An attack may be heard too (its `noise_h`), and a flare
//! gives the hero away to them all while it burns.

use super::*;
use crate::data::FlareConfig;

/// Something heard, where `at` stands: as far as each listener's hearing
/// reaches, or `carries_h` when it says. `from` does not hear itself.
#[derive(Message, Clone, Copy)]
pub(crate) struct Noise {
    pub(super) at: Mark,
    pub(super) carries_h: Option<f32>,
    pub(super) from: Option<Entity>,
    /// Rings out where it was made, for the hero to see it was heard.
    pub(super) shown: bool,
}

/// Where a listener last heard the player, how long ago, and whether it has
/// already thrown its attack there.
#[derive(Clone, Copy)]
pub(crate) struct Heard {
    pub(super) mark: Mark,
    pub(super) since_s: f32,
    pub(super) struck: bool,
}

/// What the hero was doing last frame, so a dash, a blow or a landing is
/// heard as it starts.
#[derive(Default)]
pub(in crate::game) struct HeroWas {
    dashing: bool,
    striking: bool,
    air_s: f32,
}

/// A landing after less time in the air than this is a step down, not heard.
const HEARD_FALL_S: f32 = 0.2;

/// Carried by a shot that bursts in a flare.
#[derive(Component)]
pub(crate) struct Flares(pub(crate) FlareConfig);

/// A flare burning down where its shot burst.
#[derive(Component)]
pub(crate) struct Burning {
    flare: FlareConfig,
    left_s: f32,
}

impl Burning {
    /// Lights the flare a shot carried where it burst.
    pub(super) fn light(
        commands: &mut Commands,
        sheets: &SpriteSheets,
        flare: FlareConfig,
        at: Vec2,
    ) {
        play_effect(
            commands,
            sheets,
            &flare.burst.sheet,
            at.extend(6.0),
            flare.burst.size_h,
            false,
        );
        commands.spawn((
            Burning {
                left_s: flare.burn_s,
                flare: flare.clone(),
            },
            lighting::Light {
                color: LinearRgba::from(Color::from(flare.color)),
                radius_h: flare.radius_h,
                intensity: flare.light,
                shadows: false,
                soak_h: 0.0,
                offset_h: Vec2::ZERO,
                reach_h: Vec2::ZERO,
                beam_width_h: 0.0,
                backdrop_share: Some(0.0),
                spread_deg: None,
            },
            Transform::from_translation(at.extend(0.0)),
            RoomEntity,
        ));
    }
}

type Listeners<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut EnemyBody,
        &'static Transform,
        &'static mut EnemyMind,
    ),
    Without<DeadEnemy>,
>;

/// Hears what was made since last frame: the hero's dashes, blows and
/// landings, and whatever else made a noise. A listener waiting wakes to it,
/// with the alert over its head; one hunting turns to it. Each keeps where it
/// heard the player last.
pub(in crate::game) fn listen(
    mut commands: Commands,
    (data, sheets, time): (Res<GameData>, Res<SpriteSheets>, Res<Time>),
    mut sounds: ResMut<SoundQueue>,
    players: Query<(&Transform, &PlayerBody)>,
    mut was: Local<HeroWas>,
    mut noises: MessageReader<Noise>,
    mut listeners: Listeners,
) {
    let mut heard = noises.read().copied().collect::<Vec<_>>();
    let dt = time.delta_secs().min(0.05);
    if let Ok((transform, player)) = players.single() {
        let dashing = player.dash_s.is_some();
        let striking = player.strike.is_some();
        let landed = player.grounded && was.air_s >= HEARD_FALL_S;
        if player.dying_s.is_none()
            && ((dashing && !was.dashing) || (striking && !was.striking) || landed)
        {
            heard.push(Noise {
                at: Mark {
                    hurtbox: player_hurtbox(transform.translation, &data),
                    feet: transform.translation.truncate() - Vec2::Y * 0.5 * H_WORLD_UNITS,
                    grounded: player.grounded,
                },
                carries_h: None,
                from: None,
                shown: true,
            });
        }
        *was = HeroWas {
            dashing,
            striking,
            air_s: if player.grounded { 0.0 } else { was.air_s + dt },
        };
    }
    for (_, enemy, _, mut mind) in &mut listeners {
        // An attack thrown at where it heard them spends what it heard.
        let winding = enemy.windup_remaining > 0.0;
        let began = winding && !mind.was_winding;
        if let Some(heard) = &mut mind.heard {
            heard.since_s += dt;
            heard.struck |= began;
        }
        mind.was_winding = winding;
    }
    for noise in heard {
        let mut rang = false;
        for (entity, mut enemy, transform, mut mind) in &mut listeners {
            let Some(hearing) = enemy.hearing else {
                continue;
            };
            if Some(entity) == noise.from || enemy.health <= 0.0 || enemy.training() {
                continue;
            }
            let reach_h = noise.carries_h.unwrap_or(if enemy.engaged {
                hearing.hunting_range_h
            } else {
                hearing.range_h
            });
            let ear = enemy.hurtbox(transform).center();
            if ear.distance(noise.at.hurtbox.center()) > reach_h * H_WORLD_UNITS {
                continue;
            }
            mind.heard = Some(Heard {
                mark: noise.at,
                since_s: 0.0,
                struck: false,
            });
            rang = true;
            if !enemy.engaged {
                enemy.engaged = true;
                sounds.push(SoundCue::enemy_idle(&enemy.type_id));
                idle_life::startle(&mut commands, &data, &sheets, &mut enemy, transform);
            }
        }
        if rang && noise.shown {
            let ring = &data.enemies.idle_life.heard_effect;
            play_effect(
                &mut commands,
                &sheets,
                &ring.sheet,
                noise.at.hurtbox.center().extend(6.0),
                ring.size_h,
                false,
            );
        }
    }
}

/// Burns each flare down, and while it burns gives the hero away to every
/// listener in the room.
pub(in crate::game) fn burn_the_flares(
    mut commands: Commands,
    (data, time): (Res<GameData>, Res<Time>),
    players: Query<(&Transform, &PlayerBody)>,
    mut flares: Query<(Entity, &mut Burning, &mut lighting::Light)>,
) {
    let dt = time.delta_secs();
    let hero = players.single().ok();
    for (entity, mut burning, mut light) in &mut flares {
        burning.left_s -= dt;
        if burning.left_s <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let left = burning.left_s / burning.flare.burn_s;
        light.intensity = burning.flare.light * left.sqrt();
        if let Some((transform, player)) = hero.filter(|(_, player)| player.dying_s.is_none()) {
            commands.write_message(Noise {
                at: Mark {
                    hurtbox: player_hurtbox(transform.translation, &data),
                    feet: transform.translation.truncate() - Vec2::Y * 0.5 * H_WORLD_UNITS,
                    grounded: player.grounded,
                },
                carries_h: Some(f32::INFINITY),
                from: None,
                shown: false,
            });
        }
    }
}

impl EnemyBody {
    /// Hunting by sound, it has heard nothing for as long as it keeps track
    /// (its `hearing.forget_s`) and is free to stop: it loses the player.
    pub(super) fn loses_track(&self, mind: &EnemyMind) -> bool {
        self.engaged
            && self
                .hearing
                .and_then(|hearing| hearing.forget_s)
                .zip(mind.heard)
                .is_some_and(|(forget_s, heard)| heard.since_s >= forget_s)
            && !self.busy()
            && self.hurt_timer <= 0.0
            && self.grounded
    }
}
