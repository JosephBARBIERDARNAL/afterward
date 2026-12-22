//! The game's recordings on show: each is played as it was recorded, at the
//! game's own gain, over a drawing of its wave that says how loud it is when.

use super::*;
use bevy::audio::{AudioSource, Decodable, Source};
use lighting::Unlit;

/// How long it is quiet before a recording starts, in frames.
const LEAD: usize = 6;
/// How many bars a wave is drawn in.
const BARS: usize = 150;
/// How large it is drawn, in H.
const WAVE_H: Vec2 = Vec2::new(4.9, 2.4);
/// Quieter than this, there is nothing to hear.
const SILENCE: f32 = 0.003;
const PLAYED: Color = Color::srgb(0.95, 0.27, 0.34);
const TO_COME: Color = Color::srgb(0.78, 0.8, 0.88);

/// What a recording is like.
#[derive(Clone, Debug)]
pub(in crate::game) struct Wave {
    pub(super) cue: SoundCue,
    take: usize,
    /// Its file, under the asset root.
    pub(super) file: String,
    gain: f32,
    length_s: f32,
    /// How loud it gets over each bar of it, from 0 to 1.
    peaks: Vec<f32>,
}

/// `cue` as an address names it: `Damage(MetalArmor)` as `damage_metal_armor`.
/// The hits of a combo are counted from 1.
fn name_of(cue: SoundCue) -> String {
    if let SoundCue::MeleeHit(punch) = cue {
        return format!("melee_hit_{}", punch + 1);
    }
    let mut name = String::new();
    for letter in format!("{cue:?}").chars().filter(|letter| *letter != ')') {
        if (letter.is_ascii_uppercase() || letter == '(')
            && !name.is_empty()
            && !name.ends_with('_')
        {
            name.push('_');
        }
        if letter != '(' {
            name.push(letter.to_ascii_lowercase());
        }
    }
    name
}

/// Every recording there is, by the cue that plays it.
pub(super) fn recordings(bank: &audio::SoundBank) -> Vec<ActName> {
    bank.recordings()
        .map(|(cue, take, ..)| ActName {
            act: Act::Sound(cue, take),
            name: match take {
                0 => name_of(cue),
                _ => format!("{}_take_{}", name_of(cue), take + 1),
            },
        })
        .collect()
}

/// Reads the recording `take` of `cue`, whatever the game has loaded yet.
fn read(data: &GameData, bank: &audio::SoundBank, cue: SoundCue, take: usize) -> Option<Wave> {
    let (_, _, file, gain) = bank
        .recordings()
        .find(|(of, index, ..)| *of == cue && *index == take)?;
    let bytes = std::fs::read(data.asset_root.join(&file)).ok()?;
    let decoder = AudioSource {
        bytes: bytes.into(),
    }
    .decoder();
    let rate = decoder.sample_rate().get() as f32 * f32::from(decoder.channels().get());
    let samples = decoder.map(f32::abs).collect::<Vec<_>>();
    let peaks = samples
        .chunks(samples.len().div_ceil(BARS).max(1))
        .map(|bar| bar.iter().copied().fold(0.0, f32::max))
        .collect();
    Some(Wave {
        cue,
        take,
        file,
        gain,
        length_s: samples.len() as f32 / rate,
        peaks,
    })
}

impl Wave {
    fn frames(&self) -> usize {
        usize::try_from((self.length_s / FRAME_S).ceil() as i64)
            .unwrap_or(1)
            .max(1)
    }

    /// How much of it was heard `at` frames into the take, from 0 to 1.
    fn heard(&self, at: usize) -> f32 {
        (at.saturating_sub(LEAD) as f32 / self.frames() as f32).min(1.0)
    }

    pub(super) fn sounding(&self, at: usize) -> bool {
        (LEAD..LEAD + self.frames()).contains(&at)
    }

    /// What it is like, for whoever cannot hear it.
    pub(super) fn describe(&self, data: &GameData) -> String {
        let peak = self.peaks.iter().copied().fold(0.0, f32::max);
        let bar_s = self.length_s / self.peaks.len().max(1) as f32;
        let when = |found: Option<usize>| found.unwrap_or(0) as f32 * bar_s;
        let starts = when(self.peaks.iter().position(|loud| *loud > SILENCE));
        let loudest = when(self.peaks.iter().position(|loud| *loud >= peak));
        let ends = when(self.peaks.iter().rposition(|loud| *loud > SILENCE)) + bar_s;
        let written = reference::place_in(
            data,
            "config/gameplay.yaml",
            &["  recorded_effects:", &format!("asset: {},", self.file)],
        );
        format!(
            "{:?}: src/assets/{}, {:.2} s, peak {:.1} dB, played at gain {}\n\
             heard from {starts:.2} s to {ends:.2} s, loudest at {loudest:.2} s\n\
             data: {written}",
            self.cue,
            self.file,
            self.length_s,
            20.0 * peak.max(1e-5).log10(),
            self.gain,
        )
    }
}

/// A bar of the wave drawn, by its place in it.
#[derive(Component)]
pub(super) struct Bar(usize);

/// Draws the wave of the recording on show about `middle_h`.
pub(super) fn draw_the_wave(commands: &mut Commands, wave: &Wave, middle_h: Vec2) {
    let middle = middle_h * H_WORLD_UNITS;
    let size = WAVE_H * H_WORLD_UNITS;
    let ground = size + Vec2::splat(0.5 * H_WORLD_UNITS);
    commands.spawn((
        Sprite::from_color(Color::srgba(0.02, 0.024, 0.04, 0.9), ground),
        Transform::from_translation(middle.extend(8.0)),
        Unlit,
        RoomEntity,
    ));
    let loudest = wave.peaks.iter().copied().fold(SILENCE, f32::max);
    let step = size.x / BARS as f32;
    for (index, peak) in wave.peaks.iter().enumerate() {
        // As tall as it is loud beside its own loudest: a quiet one is still
        // to be read.
        let height = (peak / loudest * size.y).max(1.0);
        let x = middle.x - size.x / 2.0 + (index as f32 + 0.5) * step;
        commands.spawn((
            Sprite::from_color(TO_COME, Vec2::new(step * 0.7, height)),
            Transform::from_xyz(x, middle.y, 8.1),
            Unlit,
            RoomEntity,
            Bar(index),
        ));
    }
}

/// Reads the recording on show, once.
pub(super) fn take_up(gallery: &mut Gallery, data: &GameData, bank: &audio::SoundBank) {
    let Act::Sound(cue, take) = gallery.act else {
        gallery.wave = None;
        return;
    };
    let read_already = gallery
        .wave
        .as_ref()
        .is_some_and(|wave| wave.cue == cue && wave.take == take);
    if !read_already {
        gallery.wave = read(data, bank, cue, take);
        if gallery.wave.is_none() {
            error!("the recording of {cue:?} could not be read");
        }
    }
}

/// A recording played by the gallery itself.
#[derive(Component)]
pub(in crate::game) struct Played;

/// Plays the recording as its time comes, and colours what was heard of it.
pub(super) fn play_the_recording(
    mut commands: Commands,
    mut gallery: ResMut<Gallery>,
    bank: Res<audio::SoundBank>,
    settings: Res<PlayerSettings>,
    mut bars: Query<(&mut Sprite, &Bar)>,
) {
    if gallery.subject != Subject::Sounds {
        return;
    }
    let (at, muted) = (gallery.track.at, gallery.muted);
    let Some(wave) = gallery.wave.clone() else {
        // Nothing to play: the take still ends.
        gallery.track.length = Some(1);
        return;
    };
    let heard = wave.heard(at) * wave.peaks.len() as f32;
    for (mut sprite, bar) in &mut bars {
        sprite.color = if (bar.0 as f32) < heard {
            PLAYED
        } else {
            TO_COME
        };
    }
    if at == LEAD {
        if gallery.track.length.is_none() {
            gallery.track.sounds.push(track::Heard {
                frame: LEAD,
                cue: format!("{:?}", wave.cue),
                recording: Some(wave.file.clone()),
            });
        }
        if !muted && let Some(played) = bank.audition(wave.cue, wave.take, &settings) {
            commands.spawn((played, Played));
        }
    }
    let length = LEAD + wave.frames() + stage::TAIL;
    if gallery.track.length.is_none() && at >= length {
        gallery.track.length = Some(length);
    }
}

/// Holds the recording while the take is held.
pub(super) fn hold_the_recording(
    gallery: Res<Gallery>,
    played: Query<&bevy::audio::AudioSink, With<Played>>,
) {
    use bevy::audio::AudioSinkPlayback;
    for sink in &played {
        if gallery.playing == sink.is_paused() {
            if gallery.playing {
                sink.play();
            } else {
                sink.pause();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cue_is_named_in_lowercase_words() {
        assert_eq!(name_of(SoundCue::UiMove), "ui_move");
        assert_eq!(
            name_of(SoundCue::Damage(DamageSound::MetalArmor)),
            "damage_metal_armor"
        );
        assert_eq!(name_of(SoundCue::MeleeHit(0)), "melee_hit_1");
    }
}
