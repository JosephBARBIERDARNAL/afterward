//! What happens over a take, frame by frame: what its subject is at, the frame
//! of the clip it shows, when it strikes, and every sound.

use super::*;
use combat::{Arriving, Burrowed, Stance};

/// What the subject of a take is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::game) enum Beat {
    Idle,
    Move,
    Arrive,
    WindUp,
    Strike,
    Recover,
    Air,
    Hurt,
    Turn,
    Down,
    /// The hero's dash, or their leap.
    Dash,
    /// A recording being heard.
    Sound,
}

impl Beat {
    /// What `enemy` is at, `arriving` still coming in and shown in `sheet`.
    pub(super) fn of(enemy: &EnemyBody, arriving: bool, sheet: &str) -> Self {
        let slamming = enemy.jump.is_some_and(|jump| jump.slam);
        match enemy.stance {
            _ if enemy.health <= 0.0 => Self::Down,
            _ if arriving => Self::Arrive,
            _ if enemy.phase_shift_s.is_some() => Self::Turn,
            _ if enemy.combo_hit_pending.is_some() || slamming => Self::Strike,
            _ if enemy.windup_remaining > 0.0 => Self::WindUp,
            Some((Stance::Rolling { .. } | Stance::Diving { .. }, _)) => Self::Strike,
            Some((Stance::Folded, _)) => Self::Move,
            Some(_) => Self::Recover,
            None if enemy.hurt_timer > 0.0 => Self::Hurt,
            None if !enemy.grounded => Self::Air,
            None if enemy.burrowed != Burrowed::Up || sheet.ends_with("_walk") => Self::Move,
            None => Self::Idle,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Move => "move",
            Self::Arrive => "arrive",
            Self::WindUp => "wind-up",
            Self::Strike => "strike",
            Self::Recover => "recover",
            Self::Air => "air",
            Self::Hurt => "hurt",
            Self::Turn => "turn",
            Self::Down => "down",
            Self::Dash => "dash",
            Self::Sound => "sound",
        }
    }

    pub(super) fn color(self) -> Color {
        match self {
            Self::Idle => Color::srgb(0.2, 0.21, 0.28),
            Self::Move => Color::srgb(0.33, 0.35, 0.46),
            Self::Arrive => Color::srgb(0.48, 0.42, 0.75),
            Self::WindUp => Color::srgb(0.96, 0.69, 0.27),
            Self::Strike => Color::srgb(0.95, 0.27, 0.34),
            Self::Recover => Color::srgb(0.27, 0.6, 0.76),
            Self::Air => Color::srgb(0.42, 0.52, 0.68),
            Self::Hurt => Color::srgb(0.85, 0.47, 0.68),
            Self::Turn => Color::srgb(0.93, 0.86, 0.6),
            Self::Down => Color::srgb(0.28, 0.24, 0.3),
            Self::Dash => Color::srgb(0.3, 0.78, 0.68),
            Self::Sound => Color::srgb(0.55, 0.78, 0.42),
        }
    }
}

/// One frame of a take.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::game) struct Moment {
    pub(in crate::game) beat: Beat,
    /// The clip shown, the frame of it, and how many it has: none for what is
    /// no clip.
    pub(in crate::game) sheet: String,
    pub(in crate::game) frame: usize,
    pub(in crate::game) frames: usize,
}

/// A stretch of a take at one thing, from a frame up to another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Stretch {
    pub(in crate::game) beat: Beat,
    pub(in crate::game) from: usize,
    pub(in crate::game) to: usize,
}

/// A sound cue, and the recording it plays if it has one.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::game) struct Heard {
    pub(in crate::game) frame: usize,
    pub(in crate::game) cue: String,
    pub(in crate::game) recording: Option<String>,
}

#[derive(Default)]
pub(in crate::game) struct Track {
    /// How many frames into the take it stands.
    pub(in crate::game) at: usize,
    /// How many it lasts, once it was played to its end.
    pub(in crate::game) length: Option<usize>,
    pub(in crate::game) moments: Vec<Moment>,
    pub(in crate::game) sounds: Vec<Heard>,
    /// The frames its blows and shots leave on, and those the hero is hurt on.
    pub(in crate::game) strikes: Vec<usize>,
    pub(in crate::game) wounds: Vec<usize>,
    /// As of the frame before: the enemy was winding up, and how long nothing
    /// could hurt the hero yet.
    was_winding: bool,
    was_slamming: bool,
    was_safe_s: f32,
}

impl Track {
    /// Back to the start of the take, what is known of it kept.
    pub(super) fn rewind(&mut self) {
        self.at = 0;
        self.was_winding = false;
        self.was_slamming = false;
        self.was_safe_s = 0.0;
    }

    pub(super) fn length(&self) -> usize {
        self.length.unwrap_or(self.moments.len())
    }

    /// The frame on show, if the take has begun.
    pub(super) fn now(&self) -> Option<&Moment> {
        self.moments.get(self.at.checked_sub(1)?)
    }

    pub(super) fn at_s(&self) -> f32 {
        self.at as f32 * FRAME_S
    }

    pub(super) fn stretches(&self) -> Vec<Stretch> {
        let mut stretches: Vec<Stretch> = Vec::new();
        for (index, moment) in self.moments.iter().enumerate() {
            match stretches.last_mut() {
                Some(last) if last.beat == moment.beat => last.to = index + 1,
                _ => stretches.push(Stretch {
                    beat: moment.beat,
                    from: index,
                    to: index + 1,
                }),
            }
        }
        stretches
    }
}

/// Writes down the cues of the frame just played, before they are heard, and
/// keeps them quiet while the take is only gone through.
pub(super) fn hear_the_cues(
    mut gallery: ResMut<Gallery>,
    mut queue: ResMut<SoundQueue>,
    bank: Res<audio::SoundBank>,
) {
    let track = &mut gallery.track;
    // A frame gone through again was written down the first time.
    let frame = track.at;
    if frame == track.moments.len() {
        track.sounds.extend(queue.0.iter().map(|cue| Heard {
            frame,
            cue: format!("{cue:?}"),
            recording: bank.recording(*cue),
        }));
    }
    if gallery.muted {
        queue.0.clear();
    }
}

/// Reads the frame just played off the subject on show.
pub(super) fn note(
    mut gallery: ResMut<Gallery>,
    enemies: Query<(&EnemyBody, &AnimatedSprite, Has<Arriving>), With<stage::Shown>>,
    players: Query<(&PlayerBody, &AnimatedSprite)>,
) {
    let still = match (&gallery.subject, &gallery.act) {
        (Subject::Scenery(_), Act::View(view)) if scenery::goes_over(view) => Some(Beat::Move),
        (Subject::Scenery(_), _) => Some(Beat::Idle),
        (Subject::Sounds, _) => {
            let wave = gallery.wave.as_ref();
            let sounding = wave.is_some_and(|wave| wave.sounding(gallery.track.at));
            Some(if sounding { Beat::Sound } else { Beat::Idle })
        }
        _ => None,
    };
    let hero = players
        .iter()
        .next()
        .filter(|_| matches!(gallery.subject, Subject::Hero(_)));
    let track = &mut gallery.track;
    let frame = track.at;
    if let Some(beat) = still {
        track.at += 1;
        if frame == track.moments.len() {
            track.moments.push(Moment {
                beat,
                sheet: String::new(),
                frame: 0,
                frames: 0,
            });
        }
        return;
    }
    let shown = enemies.iter().next();
    let winding = match hero {
        Some((player, _)) => player
            .strike
            .is_some_and(|strike| strike.contact_in_s > 0.0),
        None => shown.is_some_and(|(enemy, ..)| enemy.windup_remaining > 0.0),
    };
    let slamming = hero.is_some_and(|(player, _)| player.slamming);
    let struck = track.was_winding
        && !winding
        && match hero {
            // Cut short, a blow lands nowhere.
            Some((player, _)) => player.strike.is_some(),
            None => shown.is_some_and(|(enemy, ..)| enemy.health > 0.0 && enemy.hurt_timer == 0.0),
        }
        || track.was_slamming && !slamming && hero.is_some_and(|(player, _)| player.grounded);
    track.was_winding = winding;
    track.was_slamming = slamming;
    let safe_s = players
        .iter()
        .map(|(player, _)| player.invulnerability_timer)
        .fold(0.0, f32::max);
    let hurt = safe_s > track.was_safe_s;
    track.was_safe_s = safe_s;
    track.at += 1;
    if frame != track.moments.len() {
        return;
    }
    if struck {
        track.strikes.push(frame);
    }
    if hurt {
        track.wounds.push(frame);
    }
    if let Some((player, animation)) = hero {
        track.moments.push(Moment {
            beat: hero::beat(player),
            sheet: animation.sheet.clone(),
            frame: animation.frame,
            frames: animation.frames,
        });
        return;
    }
    let moment = match (shown, track.moments.last()) {
        (Some((enemy, animation, arriving)), _) => Moment {
            beat: Beat::of(enemy, arriving, &animation.sheet),
            sheet: animation.sheet.clone(),
            frame: animation.frame,
            frames: animation.frames,
        },
        // Gone from the room, it is still down.
        (None, Some(last)) => Moment {
            beat: Beat::Down,
            ..last.clone()
        },
        (None, None) => return,
    };
    track.moments.push(moment);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_at_the_same_thing_are_one_stretch() {
        let moment = |beat| Moment {
            beat,
            sheet: "blade_unit_attack".into(),
            frame: 0,
            frames: 1,
        };
        let track = Track {
            moments: [Beat::Idle, Beat::WindUp, Beat::WindUp, Beat::Idle]
                .map(moment)
                .into(),
            ..default()
        };
        let stretch = |beat, from, to| Stretch { beat, from, to };
        assert_eq!(
            track.stretches(),
            [
                stretch(Beat::Idle, 0, 1),
                stretch(Beat::WindUp, 1, 3),
                stretch(Beat::Idle, 3, 4)
            ]
        );
    }
}
