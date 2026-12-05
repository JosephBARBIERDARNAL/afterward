//! The mask heard (`mask.rs`): a loop while it lies waiting in the Hub,
//! louder as the hero nears it; a riser as it is taken up, peaking as it
//! meets the face; there, a burst, the hum of its light running down the
//! body, and the run's music striking up.

use super::*;
use crate::game::{
    mask::{LyingMask, MaskMoment},
    title::TitleMoment,
};
use std::time::Duration;

/// How long the waiting mask takes to rise when the Hub opens, to follow the
/// hero's nearing, and to go once it is taken up; how long the riser takes
/// to come in from the middle of its recording, and to be cut.
const WAITING_RISE_S: f32 = 1.0;
const WAITING_FOLLOW_S: f32 = 0.5;
const WAITING_GONE_S: f32 = 0.6;
const TENSION_IN_S: f32 = 0.15;
const TENSION_CUT_S: f32 = 0.08;
const HUM_IN_S: f32 = 0.15;

/// The waiting mask's loop.
#[derive(Component)]
pub(in crate::game) struct WaitingMaskSound;

/// The riser playing as the mask is brought to the face.
#[derive(Component)]
pub(in crate::game) struct TensionSound;

/// The hum of the mask's light in the body.
#[derive(Component)]
pub(in crate::game) struct EnergyHumSound;

/// Keeps the mask heard while it lies waiting: `audio.mask_waiting_far` of
/// its gain with the hero far off, all of it with them at its feet. Once it
/// is taken up (or left behind with its room) the loop dies away.
pub(in crate::game) fn sound_the_waiting_mask(
    mut commands: Commands,
    (bank, data): (Res<SoundBank>, Res<GameData>),
    masks: Query<&LyingMask>,
    players: Query<&Transform, With<PlayerBody>>,
    mut sounds: Query<(Entity, &mut AudioFade), With<WaitingMaskSound>>,
) {
    let audio = &data.gameplay.audio;
    let reach_h = data.gameplay.room_flow.hub.mask.call.reach_h;
    let Ok(mask) = masks.single() else {
        for (_, mut fade) in &mut sounds {
            fade.ease_to(0.0, WAITING_GONE_S);
        }
        return;
    };
    let near = players.single().map_or(0.0, |hero| {
        let away_h = (hero.translation.truncate() - mask.spot).length() / H_WORLD_UNITS;
        (1.0 - away_h / reach_h).clamp(0.0, 1.0)
    });
    let level = audio.mask_waiting_far + (1.0 - audio.mask_waiting_far) * near;
    match sounds.single_mut() {
        Ok((_, mut fade)) => fade.ease_to(level, WAITING_FOLLOW_S),
        Err(_) => {
            let Some((source, gain)) = bank.mask_waiting.as_ref() else {
                return;
            };
            let mut fade = AudioFade::in_over(WAITING_RISE_S);
            fade.ease_to(level, WAITING_RISE_S);
            commands.spawn((
                AudioPlayer::new(source.clone()),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
                ManagedAudio {
                    class: AudioClass::GameplayEffect,
                    gain: *gain,
                },
                fade,
                WaitingMaskSound,
            ));
        }
    }
}

/// The riser and the hum, the layers the mask's going on turns down, and
/// which of the two each is.
type MaskLayers<'w, 's> = Query<
    'w,
    's,
    (&'static mut AudioFade, Has<TensionSound>),
    Or<(With<TensionSound>, With<EnergyHumSound>)>,
>;

/// Scores the mask going on. Taken up, the riser starts so far into its
/// recording that its peak lands as the mask meets the face; there it is
/// cut, under the burst (`SoundCue::MaskOn`, queued by `mask.rs`), the hum
/// of the light running down the body rises, and the run's music strikes
/// up. Once the hero is let go the hum dies away over
/// `audio.energy_hum_fade_s`.
pub(in crate::game) fn score_the_mask(
    mut commands: Commands,
    (bank, data): (Res<SoundBank>, Res<GameData>),
    mut moments: MessageReader<MaskMoment>,
    // The run's music reads every layer's fade; the riser's and the hum's
    // are turned down here.
    mut layers: ParamSet<(RunMusic, MaskLayers<'static, 'static>)>,
) {
    let audio = &data.gameplay.audio;
    for moment in moments.read() {
        match moment {
            MaskMoment::TakenUp => {
                let Some((source, gain)) = bank.mask_tension.clone() else {
                    continue;
                };
                let animations = &data.player_animations;
                let on_face_s = animations.don_mask.on_face_frame as f32 / animations.clips.don.fps;
                let into_s = (audio.mask_tension_peak_s - on_face_s).max(0.0);
                let mut playback = PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.0));
                playback.start_position = Some(Duration::from_secs_f32(into_s));
                commands.spawn((
                    AudioPlayer::new(source),
                    playback,
                    ManagedAudio {
                        class: AudioClass::GameplayEffect,
                        gain,
                    },
                    AudioFade::in_over(TENSION_IN_S),
                    TensionSound,
                ));
            }
            MaskMoment::On => {
                for (mut fade, tension) in &mut layers.p1() {
                    if tension {
                        fade.ease_to(0.0, TENSION_CUT_S);
                    }
                }
                if let Some((source, gain)) = bank.energy_hum.clone() {
                    commands.spawn((
                        AudioPlayer::new(source),
                        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.0)),
                        ManagedAudio {
                            class: AudioClass::GameplayEffect,
                            gain,
                        },
                        AudioFade::in_over(HUM_IN_S),
                        EnergyHumSound,
                    ));
                }
                layers.p0().strike_up();
            }
            MaskMoment::Settled => {
                for (mut fade, tension) in &mut layers.p1() {
                    if !tension {
                        fade.ease_to(0.0, audio.energy_hum_fade_s);
                    }
                }
            }
        }
    }
}

/// The mask going on over the main menu (`title.rs`), heard as in the Hub:
/// the riser peaking as the mask meets the face, cut there under the burst,
/// and the hum of its light, dying away once the menu is up. No music
/// strikes up, and it is all heard as the interface is, since the main menu
/// mutes the gameplay's sounds. Begin has him jump off the roof, heard too.
pub(in crate::game) fn score_the_title_mask(
    mut commands: Commands,
    (bank, data): (Res<SoundBank>, Res<GameData>),
    settings: Res<PlayerSettings>,
    mut moments: MessageReader<TitleMoment>,
    mut layers: MaskLayers,
) {
    let audio = &data.gameplay.audio;
    let heard = |gain: f32| ManagedAudio {
        class: AudioClass::InterfaceEffect,
        gain,
    };
    for moment in moments.read() {
        match *moment {
            TitleMoment::TakenUp { on_face_s } => {
                let Some((source, gain)) = bank.mask_tension.clone() else {
                    continue;
                };
                let into_s = (audio.mask_tension_peak_s - on_face_s).max(0.0);
                let mut playback = PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.0));
                playback.start_position = Some(Duration::from_secs_f32(into_s));
                commands.spawn((
                    AudioPlayer::new(source),
                    playback,
                    heard(gain),
                    AudioFade::in_over(TENSION_IN_S),
                    TensionSound,
                ));
            }
            TitleMoment::On => {
                for (mut fade, tension) in &mut layers {
                    if tension {
                        fade.ease_to(0.0, TENSION_CUT_S);
                    }
                }
                if let Some((source, gain)) = bank
                    .cues
                    .get(&SoundCue::MaskOn)
                    .and_then(|recordings| recordings.first())
                {
                    commands.spawn((
                        AudioPlayer::new(source.clone()),
                        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(
                            settings.sfx_volume_percent as f32 / 100.0 * gain,
                        )),
                        heard(*gain),
                    ));
                }
                if let Some((source, gain)) = bank.energy_hum.clone() {
                    commands.spawn((
                        AudioPlayer::new(source),
                        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.0)),
                        heard(gain),
                        AudioFade::in_over(HUM_IN_S),
                        EnergyHumSound,
                    ));
                }
            }
            TitleMoment::Settled => {
                for (mut fade, tension) in &mut layers {
                    if !tension {
                        fade.ease_to(0.0, audio.energy_hum_fade_s);
                    }
                }
            }
            // Begin: his feet leaving the roof, heard as a jump.
            TitleMoment::Leapt => {
                if let Some((source, gain)) = bank
                    .cues
                    .get(&SoundCue::Jump)
                    .and_then(|recordings| recordings.first())
                {
                    commands.spawn((
                        AudioPlayer::new(source.clone()),
                        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(
                            settings.sfx_volume_percent as f32 / 100.0 * gain,
                        )),
                        heard(*gain),
                    ));
                }
            }
        }
    }
}
