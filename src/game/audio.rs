use super::*;
use crate::data::{
    CueVariations, EnemyMaterial, EntranceStyle, FootstepSound, ShotSound, Variation,
};
use bevy::audio::{
    AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource, Decodable, PlaybackSettings, Source,
    SpatialListener, SpatialScale, Volume,
};

mod mask_sounds;
mod mixing;
mod music;

pub(super) use mask_sounds::{score_the_mask, score_the_title_mask, sound_the_waiting_mask};

use mixing::gameplay_effects_muted;
pub(super) use mixing::{AudioFade, update_audio_volume};
use music::MusicStreamSettings;
pub(super) use music::{MusicStream, MusicStreamLoader};

impl From<ShotSound> for SoundCue {
    fn from(sound: ShotSound) -> Self {
        match sound {
            ShotSound::Gunshot => Self::EnemyGunshot,
            ShotSound::Electricity => Self::Electricity,
        }
    }
}

/// The cues to play this frame, each once, and where in the room those
/// placed there came from.
#[derive(Resource, Default)]
pub(super) struct SoundQueue(pub(super) Vec<SoundCue>, BTreeMap<SoundCue, Placement>);

/// Where in the room a cue came from, and how much higher it is pitched than
/// its recording for what it says (lower when negative).
#[derive(Clone, Copy, Default)]
struct Placement {
    x: Option<f32>,
    pitch: f32,
}

impl SoundQueue {
    pub fn push(&mut self, cue: SoundCue) {
        self.push_placed(cue, None, 0.0);
    }

    /// `cue`, heard from `x` in the room.
    pub fn push_at(&mut self, cue: SoundCue, x: f32) {
        self.push_placed(cue, Some(x), 0.0);
    }

    pub fn push_placed(&mut self, cue: SoundCue, x: Option<f32>, pitch: f32) {
        if !self.0.contains(&cue) {
            self.0.push(cue);
            self.1.insert(cue, Placement { x, pitch });
        }
    }
}

/// Something that happened and wants to be heard. A cue plays the recording
/// `audio.recorded_effects` lists for it and is silent otherwise, so most of
/// these wait on sound design rather than on code.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum SoundCue {
    UiMove,
    UiConfirm,
    UiCancel,
    UiInvalid,
    /// A menu opening over the game: the pause menu, the build window.
    UiOpen,
    /// That menu closing back onto the game.
    UiClose,
    Jump,
    Landing,
    /// A dash setting off along the floor.
    Dash,
    Footstep(FootstepSound),
    /// A blow of the melee chain being thrown.
    MeleeSwing,
    /// A blow connecting, by which of `recorded_effects.punch_hits` it plays.
    MeleeHit(usize),
    /// A blow arriving on nobody.
    MeleeMiss,
    ProjectileEnvironmentHit,
    /// A hit landing, on the player or an enemy, by what it lands on.
    Damage(DamageSound),
    Pickup,
    EnemyIdle(EnemySoundStyle),
    EnemyMovement(EnemySoundStyle),
    EnemyTelegraph(EnemySoundStyle),
    EnemyAttack(EnemySoundStyle),
    EnemyGunshot,
    EnemiesAppear,
    /// Enemies coming in by the `summoning` entrance.
    EnemiesSummoned,
    /// Enemies coming in by the `glitch` entrance.
    EnemiesMaterialized,
    /// Enemies coming in by the `heave` entrance.
    EnemiesHeaved,
    /// Enemies coming in by the `mirage` entrance.
    EnemiesShimmered,
    /// Electricity going off: a Shock arc, bolt or burst.
    Electricity,
    /// Slow Fuse catching fire, as a Release lays its flames.
    FireTrailLit,
    /// The hero's dust (`combat/dust.rs`): drawn in, a unit filled, let go
    /// (the whoosh, the low blow under it, and the heavier blow of a full
    /// gauge), and too little for what was asked.
    DustGained,
    DustUnitFilled,
    DustRelease,
    DustReleaseBoom,
    DustReleaseFull,
    DustRefused,
    /// Any other fire going off: a fire power's blast, a patch erupting.
    FireBurst,
    EnemyDeath(EnemySoundStyle),
    /// A body breaking into pieces as it dies.
    Wreckage,
    /// A body of stone shattering as it dies.
    Shatter,
    BossPhase,
    /// A staged phase turn letting go in its burst.
    BossPhaseBurst,
    /// One step of a heavy type's walk.
    BossStep,
    /// A boss coming apart.
    BossDeath,
    /// A boss's heavy blow landing on the player.
    BossBlow,
    RoomClear,
    /// The bonus item landing on a cleared room's bonus spot.
    BonusAppear,
    /// The hero coming apart into smoke, carried on to the next room.
    Drift,
    /// A door device opening at its button.
    DoorOpen,
    /// A bonus chosen on the bonus screen, heard on the press.
    BonusSelected,
    BonusRerolled,
    /// The bonus item taken, drawing the air in as it opens.
    BonusTaken,
    /// The player taking in what the bonus item held, as it shatters.
    Empowered,
    /// The mask meeting the face, as the hero puts it back on.
    MaskOn,
    /// The bonus item's glass shattering.
    BonusShatter,
    /// The fallen body fading away.
    DeathVanish,
    RunEnded,
    RunRestarted,
    Victory,
}

/// What a hit sounds like, by what it lands on.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum DamageSound {
    /// The player, and enemies of polymer.
    Neutral,
    /// The body of a metal enemy.
    Metal,
    /// A layer of armor, as the hit breaks it, whatever is underneath.
    MetalArmor,
    /// The body of a stone enemy.
    Stone,
}

impl DamageSound {
    pub(super) fn of(material: EnemyMaterial, armored: bool) -> Self {
        match (material, armored) {
            (_, true) => Self::MetalArmor,
            (EnemyMaterial::Metal, false) => Self::Metal,
            (EnemyMaterial::Polymer, false) => Self::Neutral,
            (EnemyMaterial::Stone, false) => Self::Stone,
        }
    }
}

/// Which enemy a cue came from, kept so enemy sounds can differ once they are
/// recorded; no cue of a style has a recording yet.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum EnemySoundStyle {
    Generic,
    BladeUnit,
    RifleUnit,
    HeavyUnit,
    WelderUnit,
}

impl From<&EnemyTypeId> for EnemySoundStyle {
    fn from(type_id: &EnemyTypeId) -> Self {
        match &**type_id {
            "blade_unit" | "dark_blade_unit" => Self::BladeUnit,
            "rifle_unit" | "dark_rifle_unit" => Self::RifleUnit,
            "heavy_unit" | "dark_heavy_unit" => Self::HeavyUnit,
            "welder_unit" | "dark_welder_unit" => Self::WelderUnit,
            _ => Self::Generic,
        }
    }
}

impl SoundCue {
    fn is_interface(self) -> bool {
        matches!(
            self,
            Self::UiMove
                | Self::UiConfirm
                | Self::UiCancel
                | Self::UiInvalid
                | Self::UiOpen
                | Self::UiClose
        )
    }

    fn is_terminal(self) -> bool {
        matches!(self, Self::RunEnded | Self::RunRestarted | Self::Victory)
    }

    /// How far the cue strays at random from its recording: none for the
    /// interface and the one-off stings.
    fn variation(self, cues: &CueVariations) -> Variation {
        match self {
            Self::Footstep(_) => cues.footstep,
            Self::Jump => cues.jump,
            Self::Landing => cues.landing,
            Self::Dash => cues.dash,
            Self::MeleeHit(_) => cues.melee_hit,
            Self::MeleeMiss => cues.melee_miss,
            Self::Damage(_) => cues.damage,
            Self::EnemyAttack(_) => cues.enemy_attack,
            Self::EnemyGunshot => cues.enemy_gunshot,
            Self::Electricity => cues.electricity,
            Self::FireBurst => cues.fire_burst,
            Self::EnemyDeath(_) => cues.enemy_death,
            Self::Wreckage => cues.wreckage,
            Self::Shatter => cues.shatter,
            Self::Pickup => cues.pickup,
            Self::DustGained => cues.dust_gained,
            _ => Variation::default(),
        }
    }

    /// Enemies coming into a room of `chapter`, heard by the way they come
    /// in there (its `enemy_entrance`).
    pub(super) fn enemies_appear(chapter: &crate::data::ChapterConfig) -> Self {
        match chapter.enemy_entrance {
            EntranceStyle::Summoning => Self::EnemiesSummoned,
            EntranceStyle::Glitch => Self::EnemiesMaterialized,
            EntranceStyle::Heave => Self::EnemiesHeaved,
            EntranceStyle::Mirage => Self::EnemiesShimmered,
            EntranceStyle::Rise | EntranceStyle::Kindle => Self::EnemiesAppear,
        }
    }

    pub(super) fn enemy_idle(type_id: &EnemyTypeId) -> Self {
        Self::EnemyIdle(EnemySoundStyle::from(type_id))
    }
}

#[derive(Resource, Default)]
pub(super) struct SoundBank {
    /// The recordings of each cue, one picked at random when it plays.
    cues: BTreeMap<SoundCue, Vec<(Handle<AudioSource>, f32)>>,
    /// The background tracks a run picks from, with their gains.
    music_tracks: Vec<Layer>,
    /// The music the game opens on, and the city under the whole run.
    intro_music: Option<Layer>,
    ambience: Option<Layer>,
    /// The typing heard while a terminal writes its words out.
    typing: Option<(Handle<AudioSource>, f32)>,
    /// Slow Fuse's fire burning on the floor.
    fire_trail: Option<(Handle<AudioSource>, f32)>,
    /// The charge a boss wears once it has turned.
    boss_charge: Option<(Handle<AudioSource>, f32)>,
    /// The mask waiting in the Hub, the riser as it is taken up, and the hum
    /// of its light running down the body.
    mask_waiting: Option<(Handle<AudioSource>, f32)>,
    mask_tension: Option<(Handle<AudioSource>, f32)>,
    energy_hum: Option<(Handle<AudioSource>, f32)>,
}

/// A looping background layer: the file it plays and how loud it plays it.
type Layer = (Handle<MusicStream>, f32);

#[derive(Component, Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum AudioClass {
    /// The music the game opens on, from launch until a run leaves room 0.
    IntroMusic,
    /// The background track picked for the run.
    Music,
    /// The city heard under a run from end to end.
    Ambience,
    GameplayEffect,
    InterfaceEffect,
    TerminalEffect,
}

#[derive(Component)]
pub(super) struct ManagedAudio {
    pub(super) class: AudioClass,
    gain: f32,
}

pub(super) fn initialize_sound_bank(
    mut bank: ResMut<SoundBank>,
    asset_server: Res<AssetServer>,
    data: Res<GameData>,
) {
    let recorded = &data.gameplay.audio.recorded_effects;
    for (cue, effect) in [
        (SoundCue::UiMove, &recorded.ui_move),
        (SoundCue::UiConfirm, &recorded.ui_confirm),
        (SoundCue::UiCancel, &recorded.ui_cancel),
        (SoundCue::UiInvalid, &recorded.ui_invalid),
        (SoundCue::UiOpen, &recorded.ui_open),
        (SoundCue::UiClose, &recorded.ui_close),
        (SoundCue::DoorOpen, &recorded.door_open),
        (
            SoundCue::Damage(DamageSound::Neutral),
            &recorded.damage_neutral,
        ),
        (SoundCue::Damage(DamageSound::Metal), &recorded.damage_metal),
        (
            SoundCue::Damage(DamageSound::MetalArmor),
            &recorded.damage_metal_armor,
        ),
        (SoundCue::BonusSelected, &recorded.bonus_chosen),
        (SoundCue::BonusTaken, &recorded.bonus_taken),
        (SoundCue::Empowered, &recorded.empowered),
        (SoundCue::MaskOn, &recorded.mask_on),
        (SoundCue::BonusShatter, &recorded.bonus_shatter),
        (SoundCue::DeathVanish, &recorded.death_vanish),
        (SoundCue::MeleeMiss, &recorded.punch_missed),
        (SoundCue::Jump, &recorded.jump),
        (SoundCue::Landing, &recorded.land),
        (SoundCue::EnemyGunshot, &recorded.enemy_gunshot),
        (SoundCue::Dash, &recorded.dash),
        (SoundCue::BossPhase, &recorded.boss_phase),
        (SoundCue::BossPhaseBurst, &recorded.boss_phase_burst),
        (SoundCue::BossStep, &recorded.boss_step),
        (SoundCue::BossDeath, &recorded.boss_death),
        (SoundCue::BossBlow, &recorded.boss_blow),
        (SoundCue::Footstep(FootstepSound::Stone), &recorded.footstep),
        (SoundCue::Footstep(FootstepSound::Wood), &recorded.footstep),
        (SoundCue::EnemiesSummoned, &recorded.enemies_summoned),
        (SoundCue::FireTrailLit, &recorded.fire_trail_lit),
        (SoundCue::DustGained, &recorded.dust_gained),
        (SoundCue::DustUnitFilled, &recorded.dust_unit_filled),
        (SoundCue::DustRelease, &recorded.dust_release),
        (SoundCue::DustReleaseBoom, &recorded.dust_release_boom),
        (SoundCue::DustReleaseFull, &recorded.dust_release_full),
        (SoundCue::DustRefused, &recorded.dust_refused),
        (
            SoundCue::EnemiesMaterialized,
            &recorded.enemies_materialized,
        ),
        (SoundCue::EnemiesHeaved, &recorded.enemies_heaved),
        (SoundCue::EnemiesShimmered, &recorded.enemies_shimmered),
    ]
    .into_iter()
    .chain(
        recorded
            .punch_hits
            .iter()
            .enumerate()
            .map(|(punch, effect)| (SoundCue::MeleeHit(punch), effect)),
    )
    .chain(
        recorded
            .electricity
            .iter()
            .map(|effect| (SoundCue::Electricity, effect)),
    )
    .chain(
        recorded
            .wreckage
            .iter()
            .map(|effect| (SoundCue::Wreckage, effect)),
    )
    .chain(
        recorded
            .damage_stone
            .iter()
            .map(|effect| (SoundCue::Damage(DamageSound::Stone), effect)),
    )
    .chain(
        recorded
            .shatter
            .iter()
            .map(|effect| (SoundCue::Shatter, effect)),
    )
    .chain(
        recorded
            .fire_burst
            .iter()
            .map(|effect| (SoundCue::FireBurst, effect)),
    ) {
        bank.cues
            .entry(cue)
            .or_default()
            .push((asset_server.load(effect.asset.clone()), effect.gain));
    }
    let audio = &data.gameplay.audio;
    let layer =
        |sound: &crate::data::AudioAsset| (asset_server.load(sound.asset.clone()), sound.gain);
    // A chapter track plays once, and another follows it
    // (`play_the_next_track`).
    bank.music_tracks = audio
        .music_tracks
        .iter()
        .map(|track| {
            let source = asset_server
                .load_builder()
                .with_settings(|settings: &mut MusicStreamSettings| settings.loops = false)
                .load(track.asset.clone());
            (source, track.gain)
        })
        .collect();
    bank.intro_music = Some(layer(&audio.intro_music));
    bank.ambience = Some(layer(&audio.ambience));
    let typing = &data.gameplay.terminals.typing_sound;
    bank.typing = Some((asset_server.load(typing.asset.clone()), typing.gain));
    let fire = &recorded.fire_trail;
    bank.fire_trail = Some((asset_server.load(fire.asset.clone()), fire.gain));
    let charge = &recorded.boss_charge;
    bank.boss_charge = Some((asset_server.load(charge.asset.clone()), charge.gain));
    let effect = |sound: &crate::data::AudioAsset| {
        Some((asset_server.load(sound.asset.clone()), sound.gain))
    };
    bank.mask_waiting = effect(&recorded.mask_waiting);
    bank.mask_tension = effect(&recorded.mask_tension);
    bank.energy_hum = effect(&recorded.energy_hum);
}

/// The fire Slow Fuse leaves on the floor, heard burning.
#[derive(Component)]
pub(super) struct FireTrailSound;

/// Keeps Slow Fuse's fire heard for as long as any of it lies on the
/// floor: the loop rises over `audio.fire_trail_fade_s` under the fire
/// catching (`SoundCue::FireTrailLit`), and dies away over as long once the
/// last flame is out, coming back up if more is laid meanwhile.
pub(super) fn sound_the_fire_trail(
    mut commands: Commands,
    bank: Res<SoundBank>,
    data: Res<GameData>,
    grounds: Query<&combat::Ground>,
    mut sounds: Query<(Entity, Option<&mut AudioFade>), With<FireTrailSound>>,
) {
    let fade_s = data.gameplay.audio.fire_trail_fade_s;
    let burning = grounds.iter().any(|ground| ground.burn_dps > 0.0);
    match (burning, sounds.single_mut()) {
        (true, Ok((_, Some(mut fade)))) if fade.bowing_out() => fade.rise_again(fade_s),
        (false, Ok((entity, fade))) if !fade.as_ref().is_some_and(|fade| fade.bowing_out()) => {
            commands.entity(entity).insert(AudioFade::out_over(fade_s));
        }
        (true, Err(_)) => {
            let Some((source, gain)) = bank.fire_trail.as_ref() else {
                return;
            };
            commands.spawn((
                AudioPlayer::new(source.clone()),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
                ManagedAudio {
                    class: AudioClass::GameplayEffect,
                    gain: *gain,
                },
                AudioFade::in_over(fade_s),
                FireTrailSound,
            ));
        }
        _ => {}
    }
}

/// The charge a boss carries once it has turned, heard under the fight.
#[derive(Component)]
pub(super) struct BossChargeSound;

/// Keeps that charge heard for as long as a turned boss is standing: the
/// loop rises over `audio.boss_charge_fade_s` as it turns, and dies away
/// over as long once the thing is down or the room is left.
pub(super) fn sound_the_boss_charge(
    mut commands: Commands,
    bank: Res<SoundBank>,
    data: Res<GameData>,
    screen: Res<State<GameScreen>>,
    bosses: Query<&combat::EnemyBody, Without<combat::DeadEnemy>>,
    mut sounds: Query<(Entity, Option<&mut AudioFade>), With<BossChargeSound>>,
) {
    let fade_s = data.gameplay.audio.boss_charge_fade_s;
    let charged = screen.get().shows_the_hud()
        && bosses
            .iter()
            .any(|enemy| enemy.behavior == "boss" && enemy.phases_announced > 0);
    match (charged, sounds.single_mut()) {
        (true, Ok((_, Some(mut fade)))) if fade.bowing_out() => fade.rise_again(fade_s),
        (false, Ok((entity, fade))) if !fade.as_ref().is_some_and(|fade| fade.bowing_out()) => {
            commands.entity(entity).insert(AudioFade::out_over(fade_s));
        }
        (true, Err(_)) => {
            let Some((source, gain)) = bank.boss_charge.as_ref() else {
                return;
            };
            commands.spawn((
                AudioPlayer::new(source.clone()),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
                ManagedAudio {
                    class: AudioClass::GameplayEffect,
                    gain: *gain,
                },
                AudioFade::in_over(fade_s),
                BossChargeSound,
            ));
        }
        _ => {}
    }
}

/// The typing heard while a terminal writes its words out.
#[derive(Component)]
pub(super) struct TypingSound;

/// Starts that typing: a loop that runs for as long as the words take, rather
/// than a cue fired once.
pub(super) fn start_typing(commands: &mut Commands, bank: &SoundBank, settings: &PlayerSettings) {
    let Some((source, gain)) = bank.typing.as_ref() else {
        return;
    };
    commands.spawn((
        AudioPlayer::new(source.clone()),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(
            settings.sfx_volume_percent as f32 / 100.0 * gain,
        )),
        ManagedAudio {
            class: AudioClass::GameplayEffect,
            gain: *gain,
        },
        TypingSound,
    ));
}

/// Lays down a background layer. A looping `MusicStream` loops itself, so
/// that the filter the mixer runs it through keeps working past the first
/// play-through; Bevy's own looping would buffer the decoded source and freeze
/// it.
fn play_layer<'a>(
    commands: &'a mut Commands,
    (source, gain): &Layer,
    class: AudioClass,
    settings: &PlayerSettings,
    fade: Option<AudioFade>,
) -> EntityCommands<'a> {
    let mut layer = commands.spawn((
        AudioPlayer(source.clone()),
        PlaybackSettings::ONCE.with_volume(Volume::Linear(
            settings.music_volume_percent as f32 / 100.0 * gain,
        )),
        ManagedAudio { class, gain: *gain },
    ));
    if let Some(fade) = fade {
        layer.insert(fade);
    }
    layer
}

/// Starts the music the game opens on: it plays from launch, through the main
/// menu and the opening room, until a run crosses into room 1 and a chapter
/// track takes over. Returning to the main menu starts it again.
pub(super) fn start_intro_music(
    mut commands: Commands,
    bank: Res<SoundBank>,
    settings: Res<PlayerSettings>,
    active_audio: Query<(&ManagedAudio, Option<&AudioFade>)>,
) {
    let Some(intro) = bank.intro_music.as_ref() else {
        return;
    };
    // One dying away is no longer playing: `stop_run_audio` takes it.
    if active_audio.iter().any(|(audio, fade)| {
        audio.class == AudioClass::IntroMusic && !fade.is_some_and(AudioFade::is_going)
    }) {
        return;
    }
    play_layer(
        &mut commands,
        intro,
        AudioClass::IntroMusic,
        &settings,
        None,
    );
}

/// Opens the city under the run, on the first room it enters: it rises over
/// `audio.ambience_fade_in_s` and stays until the run ends.
pub(super) fn start_run_ambience(
    mut commands: Commands,
    bank: Res<SoundBank>,
    data: Res<GameData>,
    settings: Res<PlayerSettings>,
    active_audio: Query<&ManagedAudio>,
) {
    let Some(ambience) = bank.ambience.as_ref() else {
        return;
    };
    if active_audio
        .iter()
        .any(|audio| audio.class == AudioClass::Ambience)
    {
        return;
    }
    play_layer(
        &mut commands,
        ambience,
        AudioClass::Ambience,
        &settings,
        Some(AudioFade::in_over(data.gameplay.audio.ambience_fade_in_s)),
    );
}

/// Sends the opening music away over `audio.intro_music_fade_out_s`: the run
/// is leaving the opening room behind, and a chapter track is about to stand
/// in its place.
pub(super) fn fade_out_intro_music(
    mut commands: Commands,
    data: Res<GameData>,
    session: Res<RunSession>,
    active_audio: Query<(Entity, &ManagedAudio, Option<&AudioFade>)>,
) {
    // Only the opening room hands over to a chapter track this way; every
    // other door leads from one chapter track to the same one.
    if session.room_id != 0 {
        return;
    }
    fade_intro_music_out(&mut commands, &data, &active_audio);
}

fn fade_intro_music_out(
    commands: &mut Commands,
    data: &GameData,
    active_audio: &Query<(Entity, &ManagedAudio, Option<&AudioFade>)>,
) {
    for (entity, audio, fade) in active_audio {
        // Already on its way out (the mask put on in the Hub sent it): left
        // to finish rather than turned back up to begin again.
        if audio.class == AudioClass::IntroMusic && !fade.is_some_and(AudioFade::is_going) {
            commands.entity(entity).insert(AudioFade::out_over(
                data.gameplay.audio.intro_music_fade_out_s,
            ));
        }
    }
}

pub(super) fn queue_victory_cue(mut queue: ResMut<SoundQueue>) {
    queue.push(SoundCue::Victory);
}

/// The chapter track playing: which of `audio.music_tracks` it is.
#[derive(Component)]
pub(super) struct ChapterTrack(usize);

/// Picks one of `count` at random, never `last` again while there is
/// another.
fn pick_another(count: usize, random: &mut RandomState, last: Option<usize>) -> usize {
    match last {
        Some(last) if count > 1 => (last + 1 + random.index(count - 1)) % count,
        _ => random.index(count),
    }
}

/// What starting a run's music takes.
#[derive(SystemParam)]
pub(super) struct RunMusic<'w, 's> {
    commands: Commands<'w, 's>,
    bank: Res<'w, SoundBank>,
    data: Res<'w, GameData>,
    settings: Res<'w, PlayerSettings>,
    random: ResMut<'w, RandomState>,
    active_audio: Query<'w, 's, (Entity, &'static ManagedAudio, Option<&'static AudioFade>)>,
}

impl RunMusic<'_, '_> {
    /// Starts a chapter track, unless one is playing already, and sends the
    /// opening music away.
    fn strike_up(&mut self) {
        if self
            .active_audio
            .iter()
            .any(|(_, audio, _)| audio.class == AudioClass::Music)
            || self.bank.music_tracks.is_empty()
        {
            return;
        }
        let index = pick_another(self.bank.music_tracks.len(), &mut self.random, None);
        let Some(track) = self.bank.music_tracks.get(index) else {
            return;
        };
        play_layer(
            &mut self.commands,
            track,
            AudioClass::Music,
            &self.settings,
            None,
        )
        .insert(ChapterTrack(index));
        fade_intro_music_out(&mut self.commands, &self.data, &self.active_audio);
    }
}

/// Starts the music of a run, on the first room it enters that belongs to a
/// chapter, if putting the mask on in the Hub has not already
/// (`mask_sounds::score_the_mask`). Room 0 is left to the opening music until
/// then; later rooms find a track already playing and leave it alone. A
/// track plays once, then `play_the_next_track` follows it with another, to
/// the end of the run. A run started past the opening room (`--room 7`)
/// sends the opening music away here.
pub(super) fn start_chapter_music(session: Res<RunSession>, mut music: RunMusic) {
    if session.room_id != RoomConfig::HUB_ID {
        music.strike_up();
    }
}

/// Follows a chapter track that has played to its end with another one.
pub(super) fn play_the_next_track(
    mut commands: Commands,
    bank: Res<SoundBank>,
    settings: Res<PlayerSettings>,
    mut random: ResMut<RandomState>,
    tracks: Query<(Entity, &ChapterTrack, &AudioSink)>,
    #[cfg(debug_assertions)] screen: Res<State<GameScreen>>,
) {
    #[cfg(debug_assertions)]
    if *screen.get() == GameScreen::Editor {
        return;
    }
    for (entity, ChapterTrack(last), sink) in &tracks {
        if !sink.empty() {
            continue;
        }
        commands.entity(entity).despawn();
        let index = pick_another(bank.music_tracks.len(), &mut random, Some(*last));
        if let Some(track) = bank.music_tracks.get(index) {
            play_layer(&mut commands, track, AudioClass::Music, &settings, None)
                .insert(ChapterTrack(index));
        }
    }
}

/// Hands the music over the moment the player falls: the run's track sinks
/// away over `audio.death_music_fade_s` while the opening music rises over
/// `audio.death_intro_rise_s`, so the screen the run ends on finds it
/// already playing.
pub(super) fn mourn_the_fallen(
    mut commands: Commands,
    bank: Res<SoundBank>,
    data: Res<GameData>,
    settings: Res<PlayerSettings>,
    players: Query<&PlayerBody>,
    mut active_audio: Query<(Entity, &ManagedAudio, Option<&mut AudioFade>)>,
) {
    if !players.iter().any(|player| player.dying_s.is_some()) {
        return;
    }
    let audio = &data.gameplay.audio;
    let mut opening_music = false;
    for (entity, managed, fade) in &mut active_audio {
        match (managed.class, fade) {
            (AudioClass::Music, None) => {
                commands
                    .entity(entity)
                    .insert(AudioFade::out_over(audio.death_music_fade_s));
            }
            // Fell just after the opening room: the opening music, still on
            // its way out, comes back up instead.
            (AudioClass::IntroMusic, Some(mut fade)) => {
                fade.rise_again(audio.death_intro_rise_s);
                opening_music = true;
            }
            (AudioClass::IntroMusic, None) => opening_music = true,
            _ => {}
        }
    }
    if let Some(intro) = bank.intro_music.as_ref()
        && !opening_music
    {
        play_layer(
            &mut commands,
            intro,
            AudioClass::IntroMusic,
            &settings,
            Some(AudioFade::in_over(audio.death_intro_rise_s)),
        );
    }
}

/// Takes down what a run was playing: its chapter track and the city under
/// it. The opening music is not a run's to stop.
pub(super) fn stop_run_audio(
    mut commands: Commands,
    active_audio: Query<(Entity, &ManagedAudio, Option<&AudioFade>)>,
) {
    for (entity, audio, fade) in &active_audio {
        // The opening music the run was letting go of goes with it, so a new
        // run can open on it again rather than finding it still dying away.
        let let_go = audio.class == AudioClass::IntroMusic && fade.is_some_and(AudioFade::is_going);
        if matches!(audio.class, AudioClass::Music | AudioClass::Ambience) || let_go {
            commands.entity(entity).despawn();
        }
    }
}

/// What playing the sound queue remembers from one frame to the next, so a
/// sound heard over and over does not come out the same each time.
#[derive(Default)]
pub(super) struct Heard {
    /// The recording each cue played last, and when, in real seconds.
    last: BTreeMap<SoundCue, (usize, f64)>,
    /// How many dust gains have followed one another, and when the last was.
    dust_streak: (u32, f64),
    /// How many channels each recording has, as a placed sound is mixed
    /// down to one.
    channels: BTreeMap<AssetId<AudioSource>, u16>,
}

/// The gap between the listener's ears, scaled so every placed sound sits
/// well within one unit of both and is never quieted for distance: only the
/// difference between the ears is heard.
const EAR_SCALE: f32 = 0.05;
/// How loud a centred placed sound comes out of each ear, as a share of the
/// sound itself.
const CENTRED_EAR: f32 = 0.75;

/// What tells whether a sound is heard, how loud, when and from where.
#[derive(SystemParam)]
pub(super) struct Hearing<'w, 's> {
    settings: Res<'w, PlayerSettings>,
    screen: Res<'w, State<GameScreen>>,
    time: Res<'w, Time>,
    camera: Query<'w, 's, &'static Transform, With<RoomCamera>>,
    sources: Res<'w, Assets<AudioSource>>,
}

pub(super) fn play_sound_queue(
    mut commands: Commands,
    mut queue: ResMut<SoundQueue>,
    bank: Res<SoundBank>,
    data: Res<GameData>,
    hearing: Hearing,
    // Its own, so picking a recording never shifts the run's random rolls.
    mut random: Local<RandomState>,
    mut heard: Local<Heard>,
) {
    #[cfg(debug_assertions)]
    if *hearing.screen.get() == GameScreen::Editor {
        queue.0.clear();
        return;
    }
    let now = hearing.time.elapsed_secs_f64();
    let variety = &data.gameplay.audio.variety;
    let half_view = data.gameplay.viewport_width_h() / 2.0 * H_WORLD_UNITS;
    let camera_x = hearing
        .camera
        .iter()
        .next()
        .map_or(0.0, |camera| camera.translation.x);
    let SoundQueue(cues, placements) = &mut *queue;
    for cue in cues.drain(..) {
        let placement = placements.remove(&cue).unwrap_or_default();
        let Some(recordings) = bank.cues.get(&cue) else {
            continue;
        };
        let class = if cue.is_interface() {
            AudioClass::InterfaceEffect
        } else if cue.is_terminal() {
            AudioClass::TerminalEffect
        } else {
            AudioClass::GameplayEffect
        };
        if class == AudioClass::GameplayEffect && gameplay_effects_muted(*hearing.screen.get()) {
            continue;
        }
        let last = heard.last.get(&cue).copied();
        // The same sound again on top of itself only piles up and phases.
        if class == AudioClass::GameplayEffect
            && last.is_some_and(|(_, at)| now - at < f64::from(variety.stacked_s))
        {
            continue;
        }
        let index = pick_another(recordings.len(), &mut random, last.map(|(index, _)| index));
        let Some((source, gain)) = recordings.get(index) else {
            continue;
        };
        heard.last.insert(cue, (index, now));
        let mut pitch = placement.pitch;
        match cue {
            // Higher the further into the combo the hit lands.
            SoundCue::MeleeHit(punch) => pitch += variety.combo_pitch_step * punch as f32,
            // Dust coming in one gain after another climbs.
            SoundCue::DustGained => {
                let (streak, at) = heard.dust_streak;
                let streak = if now - at < f64::from(variety.dust_streak.reset_s) {
                    streak + 1
                } else {
                    0
                };
                heard.dust_streak = (streak, now);
                pitch += (variety.dust_streak.step * streak as f32).min(variety.dust_streak.most);
            }
            _ => {}
        }
        let variation = cue.variation(&variety.cues);
        let speed = (1.0 + pitch + variation.pitch * (random.roll() * 2.0 - 1.0)).max(0.25);
        let mut gain = gain * 10f32.powf(variation.volume_db * (random.roll() * 2.0 - 1.0) / 20.0);
        let mut playback = PlaybackSettings::DESPAWN.with_speed(speed);
        let mut emitter = Transform::default();
        // A sound placed in the room leans towards its side of the screen. The
        // ears hear it mixed down to one channel and turned up by as many,
        // and the side further from it louder, so it stands mirrored.
        let channels = placement.x.and_then(|_| {
            let channels = heard.channels.get(&source.id()).copied().or_else(|| {
                let channels = hearing.sources.get(source)?.decoder().channels().get();
                heard.channels.insert(source.id(), channels);
                Some(channels)
            })?;
            Some(f32::from(channels))
        });
        if let (Some(x), Some(channels)) = (placement.x, channels) {
            let lean = ((x - camera_x) / half_view).clamp(-1.0, 1.0) * variety.pan;
            emitter.translation.x = -lean * SpatialListener::default().right_ear_offset.x;
            playback = playback
                .with_spatial(true)
                .with_spatial_scale(SpatialScale::new(EAR_SCALE));
            gain /= CENTRED_EAR * channels;
        }
        commands.spawn((
            AudioPlayer::new(source.clone()),
            playback.with_volume(Volume::Linear(
                hearing.settings.sfx_volume_percent as f32 / 100.0 * gain,
            )),
            emitter,
            ManagedAudio { class, gain },
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recording_never_plays_twice_in_a_row_while_there_is_another() {
        let mut random = RandomState(7);
        let mut last = None;
        for _ in 0..200 {
            let next = pick_another(3, &mut random, last);
            assert!(next < 3 && Some(next) != last);
            last = Some(next);
        }
        assert_eq!(pick_another(1, &mut random, Some(0)), 0);
    }

    #[test]
    fn interface_and_terminal_cues_keep_their_own_audio_class() {
        assert!(SoundCue::UiMove.is_interface());
        assert!(SoundCue::RunEnded.is_terminal());
        assert!(SoundCue::RunRestarted.is_terminal());
        assert!(!SoundCue::Jump.is_interface());
        assert!(!SoundCue::Victory.is_interface());
    }
}
