mod backgrounds;
mod bonuses;
mod chapters;
mod color;
mod colorways;
mod devices;
mod dialogue;
mod enemies;
mod gameplay;
mod lighting;
mod moments;
mod player_animations;
mod props;
mod room_yaml;
mod rooms;
mod surfaces;
mod weapons;

pub use backgrounds::*;
pub use bonuses::*;
pub use chapters::*;
pub use color::*;
pub use colorways::*;
pub use devices::*;
pub use dialogue::*;
pub use enemies::*;
pub use gameplay::*;
pub use lighting::*;
pub use moments::*;
pub use player_animations::*;
pub use props::*;
pub use rooms::*;
pub use surfaces::*;
pub use weapons::*;

use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt::{self, Display, Formatter},
    fs,
    path::{Path, PathBuf},
};

use bevy::prelude::Resource;
use serde::de::DeserializeOwned;

#[derive(Resource, Debug)]
pub struct GameData {
    /// The `src/assets` folder the data was read from; the debug editor saves rooms there.
    pub asset_root: PathBuf,
    pub gameplay: GameplayConfig,
    pub player_animations: PlayerAnimations,
    pub enemies: EnemyTypes,
    pub backgrounds: BackgroundProfiles,
    pub bonuses: BonusesConfig,
    pub weapons: WeaponsConfig,
    pub surfaces: SurfaceMaterials,
    pub colorways: Colorways,
    pub props: PropCatalog,
    pub devices: DeviceArt,
    /// What is said in the Hub.
    pub dialogue: DialogueConfig,
    pub rooms: BTreeMap<u16, RoomConfig>,
    /// The chapters made so far, from chapter 1 on, by their id.
    pub chapters: BTreeMap<u8, ChapterConfig>,
}

impl GameData {
    pub fn load(asset_root: &Path) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let gameplay = read_yaml(&asset_root.join("config/gameplay.yaml"))?;
        let player_animations = read_yaml(&asset_root.join("player/animations.yaml"))?;
        let enemies = read_yaml(&asset_root.join("enemies/enemy_types.yaml"))?;
        let backgrounds = read_yaml(&asset_root.join("background/background_profiles.yaml"))?;
        let bonuses = read_yaml(&asset_root.join("config/bonuses.yaml"))?;
        let weapons = read_yaml(&asset_root.join("config/weapons.yaml"))?;
        let surfaces = read_yaml(&asset_root.join("surfaces/materials.yaml"))?;
        let colorways = read_yaml(&asset_root.join("surfaces/colorways.yaml"))?;
        let props = read_yaml(&asset_root.join("props/props.yaml"))?;
        let devices = read_yaml(&asset_root.join("devices/devices.yaml"))?;
        let dialogue = read_yaml(&asset_root.join("config/dialogue.yaml"))?;
        let mut rooms = BTreeMap::new();
        let mut read_room = |room_id| -> Result<(), Box<dyn Error + Send + Sync>> {
            let room: RoomConfig = read_yaml(&RoomConfig::file_path(asset_root, room_id))?;
            rooms.insert(room.room_id, room);
            Ok(())
        };
        // The Hub, the test room, then the pool numbered from 1 with no gap:
        // the first number missing ends it.
        read_room(RoomConfig::HUB_ID)?;
        read_room(RoomConfig::TEST_ROOM_ID)?;
        for room_id in 1.. {
            if !RoomConfig::file_path(asset_root, room_id).is_file() {
                break;
            }
            read_room(room_id)?;
        }
        // Chapters are made in order: the first one missing ends the list. A
        // chapter's boss room may be made after it; until then the run fights
        // its boss in an earlier chapter's arena.
        let mut chapters = BTreeMap::new();
        for chapter_id in 1..=RoomConfig::CHAPTERS {
            let path = ChapterConfig::file_path(asset_root, chapter_id);
            if !path.is_file() {
                break;
            }
            let chapter: ChapterConfig = read_yaml(&path)?;
            chapters.insert(chapter_id, chapter);
            let boss_room = RoomConfig::boss_room_id(chapter_id);
            if RoomConfig::file_path(asset_root, boss_room).is_file() {
                read_room(boss_room)?;
            }
        }

        let data = Self {
            asset_root: asset_root.to_path_buf(),
            gameplay,
            player_animations,
            enemies,
            backgrounds,
            bonuses,
            weapons,
            surfaces,
            colorways,
            props,
            devices,
            dialogue,
            rooms,
            chapters,
        };
        data.validate()?;
        Ok(data)
    }

    /// Chapter `chapter_id`, or the first for one not made yet.
    pub(crate) fn chapter(&self, chapter_id: u8) -> &ChapterConfig {
        self.chapters
            .get(&chapter_id)
            .or_else(|| self.chapters.values().next())
            .expect("validated data holds chapter 1")
    }

    /// Weapon `id`, or the first weapon for none, or one not made.
    pub(crate) fn weapon(&self, id: Option<&WeaponId>) -> &WeaponConfig {
        let weapons = &self.weapons;
        id.and_then(|id| weapons.weapons.get(id))
            .or_else(|| weapons.weapons.get(&weapons.first))
            .expect("validated data holds the first weapon")
    }

    /// The family of a bonus in words, as its card names it: what kind or
    /// weapon it is about, where its name does not say so.
    pub(crate) fn family_words(&self, family: &BonusFamily) -> String {
        let kind = |kind: DustKind| &self.bonuses.infusions.kinds[kind].name;
        match family {
            BonusFamily::Infusion(..) => String::from("Infusion"),
            BonusFamily::KindUpgrade(of) => format!("{} upgrade", kind(*of)),
            BonusFamily::Combo(first, second) => {
                format!("{} + {} combo", kind(*first), kind(*second))
            }
            BonusFamily::WeaponUpgrade(weapon) => {
                format!("{} upgrade", self.weapon(Some(weapon)).name)
            }
            BonusFamily::Trait => String::from("Trait"),
            BonusFamily::Technique => String::from("Technique"),
        }
    }

    /// How room `room_id` is drawn when played in chapter `chapter_id`: by
    /// its own look (the Hub's), else by the chapter's.
    pub(crate) fn look_of(&self, room_id: u16, chapter_id: u8) -> &Look {
        self.rooms
            .get(&room_id)
            .and_then(|room| room.look.as_ref())
            .unwrap_or(&self.chapter(chapter_id).look)
    }

    /// The rooms of the pool, by id.
    pub(crate) fn pool(&self) -> impl Iterator<Item = &RoomConfig> {
        self.rooms
            .values()
            .filter(|room| RoomConfig::in_the_pool(room.room_id))
    }

    /// Checks the loaded data against the game's rules; the debug editor
    /// re-runs it before saving or playtesting an edited room.
    pub(crate) fn validate(&self) -> Result<(), InvalidGameData> {
        let asset_root = &self.asset_root;
        let viewport = &self.gameplay.viewport;
        if !(viewport.height_h.is_finite() && viewport.height_h > 0.0)
            || !(viewport.backdrop_height_h.is_finite() && viewport.backdrop_height_h > 0.0)
            || viewport.aspect_ratio.width != 16
            || viewport.aspect_ratio.height != 9
        {
            return Err(InvalidGameData::from(
                "the gameplay viewport must be fixed at 16:9 with a positive height and \
                 backdrop height",
            ));
        }
        self.dialogue.validate()?;
        let player = &self.gameplay.player;
        if [player.max_speed_h_s, player.air_max_speed_h_s]
            .iter()
            .any(|speed| !speed.is_finite() || *speed <= 0.0)
        {
            return Err(InvalidGameData::from("player speeds must be positive"));
        }
        let ledge = &player.ledge;
        let spans = [&ledge.step, &ledge.climb, &ledge.pull];
        if spans.iter().any(|span| {
            !(span.fastest_s > 0.0
                && span.fastest_s <= span.slowest_s
                && span.slowest_s.is_finite())
        }) || !(0.0 < ledge.step.up_to_h
            && ledge.step.up_to_h < ledge.climb.up_to_h
            && ledge.climb.up_to_h < ledge.pull.up_to_h)
        {
            return Err(InvalidGameData::from(
                "player.ledge climbs must rise in order from 0, each with 0 < fastest_s <= slowest_s",
            ));
        }
        let ui_scale = &self.gameplay.window.ui_scale;
        if !(ui_scale.reference_height_px > 0.0
            && ui_scale.size > 0.0
            && ui_scale.shrink_exponent >= 0.0
            && ui_scale.grow_exponent >= 0.0
            && ui_scale.min > 0.0
            && ui_scale.min <= ui_scale.max)
        {
            return Err(InvalidGameData::from(
                "window.ui_scale needs a positive reference height, size and minimum, nonnegative \
                 exponents, and a minimum no larger than its maximum",
            ));
        }
        let moments = &self.gameplay.moments;
        let (opening, death) = (&moments.bonus_opening, &moments.death);
        let bonus_item = &self.gameplay.room_flow.bonus_pickup;
        if [
            opening.duration_s,
            opening.zoom,
            opening.settle_s,
            death.zoom,
            death.zoom_s,
            death.iris_s,
            death.black_s,
            death.open_s,
            death.embers.over_s,
            death.embers.rise_h[0],
            death.embers.life_s[0],
            death.enemies_fade_s,
            moments.enemy_entrance.glitch.steps_per_s,
            moments.enemy_exit.drain.drain_s,
            moments.enemy_entrance.heave.pebble_px,
            moments.enemy_exit.shatter.shard_px,
            moments.enemy_exit.shatter.crumble_s,
            moments.enemy_exit.shatter.last_s,
            moments.enemy_entrance.mirage.wavelength_h,
            moments.enemy_exit.erode.sweep_s,
            moments.enemy_exit.erode.mote_life_s,
            moments.enemy_exit.erode.shard_fade_s,
        ]
        .iter()
        .any(|value| !value.is_finite() || *value <= 0.0)
            || !(0.0..=1.0).contains(&opening.pull)
            || !(1..bonus_item.open_frames).contains(&bonus_item.shatter_frame)
            || !(0.0..1.0).contains(&moments.enemy_entrance.glitch.open_fraction)
            || !(0.0..1.0).contains(&moments.enemy_entrance.kindle.core_fraction)
            || moments.enemy_exit.drain.ash_px == 0
            || !(0.0..1.0).contains(&moments.enemy_entrance.heave.tremble_fraction)
            || !(0.0..1.0).contains(&moments.enemy_entrance.mirage.glint_fraction)
            || !(0.0..=1.0).contains(&moments.enemy_entrance.mirage.start_alpha)
            || !(0.0..=1.0).contains(&moments.enemy_exit.erode.ragged)
            || moments.enemy_exit.erode.grain_px == 0
            || moments.enemy_exit.erode.hold_s < 0.0
            || death.iris_from_s < 0.0
            || death.freeze_s < 0.0
            || death.embers.rise_h[0] > death.embers.rise_h[1]
            || death.embers.life_s[0] > death.embers.life_s[1]
        {
            return Err(InvalidGameData::from(
                "moments: the bonus opening and the death scene need positive lengths and zooms \
                 (the death's embers rising and living from a least to a most), a pull from 0 \
                 to 1, the bonus item a shatter frame inside its open clip (not \
                 its first), the glitch entrance an opening share below 1, the kindle entrance a \
                 core share below 1, the heave entrance a trembling share below 1 and pebbles of a \
                 positive size, the shatter positive chunks and lengths, the drain a positive \
                 length and ash, the mirage entrance a positive wavelength, a glinting share \
                 below 1 and a starting opacity from 0 to 1, and the erode positive lengths and \
                 grains, a hold of no less than 0 and a raggedness from 0 to 1",
            ));
        }
        self.validate_the_weapons()?;
        let techniques = &player.techniques;
        if !techniques
            .pounce
            .blow
            .is_valid(&self.player_animations.clips)
        {
            return Err(InvalidGameData::from(
                "Pounce's blow needs positive damage, speed and flinch, a hitbox with a positive \
                 size, and a contact time within its clip",
            ));
        }
        let (grab, pounce) = (&techniques.grab, &techniques.pounce);
        if [
            grab.range_h,
            grab.haul_s,
            grab.damage,
            grab.cooldown_s,
            pounce.range_h,
            pounce.leap_s,
            pounce.cooldown_s,
            techniques.dash_strike.damage,
        ]
        .iter()
        .any(|value| !value.is_finite() || *value <= 0.0)
        {
            return Err(InvalidGameData::from(
                "the techniques need positive ranges, lengths, damage and waits",
            ));
        }
        let kinds = &self.gameplay.dust_kinds;
        if [
            kinds.hit_h,
            kinds.trail_per_s,
            kinds.fast.flinch_s,
            kinds.fast.streak_h,
            kinds.heavy.stars_h,
            kinds.eating.tick_s,
            kinds.eating.grains_per_s,
        ]
        .iter()
        .any(|value| !value.is_finite() || *value <= 0.0)
        {
            return Err(InvalidGameData::from(
                "the kinds of dust need positive flinches, sizes, ticks and grains",
            ));
        }
        let dash = &player.dash;
        if [dash.speed_h_s, dash.duration_s]
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.0)
            || !(dash.cooldown_s.is_finite() && dash.cooldown_s >= 0.0)
            || !(0.0..=dash.invulnerable_to_s).contains(&dash.invulnerable_from_s)
            || dash.invulnerable_to_s > dash.duration_s
        {
            return Err(InvalidGameData::from(
                "the dash needs a positive speed and length, a nonnegative cooldown, \
                 and an invulnerable stretch inside it",
            ));
        }
        let wall = &player.wall;
        if [
            wall.slide_speed_h_s,
            wall.jump_impulse_h_s,
            wall.jump_push_h_s,
        ]
        .iter()
        .any(|value| !value.is_finite() || *value <= 0.0)
            || !(wall.control_lock_s.is_finite() && wall.control_lock_s >= 0.0)
        {
            return Err(InvalidGameData::from(
                "wall sliding and the push off a wall need positive speeds and a \
                 nonnegative control lock",
            ));
        }
        let animations = &self.player_animations;
        if animations.body_height_px <= 0.0
            || !(animations.body_height_h.is_finite() && animations.body_height_h > 0.0)
            || !(animations.body_height_px..=animations.frame_size_px.height as f32)
                .contains(&animations.feet_row_px)
            || !(animations.jog_speed_fraction > 0.0 && animations.jog_speed_fraction <= 1.0)
        {
            return Err(InvalidGameData::from(
                "player sprite body heights, feet row or jog speed fraction are out of range",
            ));
        }
        for (key, clip) in animations.keyed() {
            if clip.frames == 0 || !clip.fps.is_finite() || clip.fps <= 0.0 {
                return Err(InvalidGameData::from(format!(
                    "{key} needs at least one frame and a positive frame rate"
                )));
            }
            if clip.footfalls.iter().any(|&frame| frame >= clip.frames) {
                return Err(InvalidGameData::from(format!(
                    "{key} has a footfall past its last frame"
                )));
            }
            if !asset_root.join(&clip.sheet).is_file() {
                return Err(InvalidGameData::from(format!(
                    "missing player sprite sheet: {}",
                    clip.sheet
                )));
            }
        }
        let expected_jump_impulse =
            (2.0 * self.gameplay.player.gravity_h_s2 * self.gameplay.player.jump_height_h).sqrt();
        if (expected_jump_impulse - self.gameplay.player.jump_impulse_h_s).abs() > 0.05 {
            return Err(InvalidGameData::from(
                "jump height, gravity, and jump impulse must describe the same jump",
            ));
        }
        if !(0.0..=1.0).contains(&self.gameplay.player.jump_release_velocity_multiplier) {
            return Err(InvalidGameData::from(
                "the jump release velocity multiplier must be between 0 and 1",
            ));
        }
        let won = &self.gameplay.moments.room_won;
        if [
            won.freeze_s,
            won.shake_h,
            won.ease_in_s,
            won.slow_s,
            won.ease_out_s,
            won.mote_spread_s,
            won.mote_travel_s,
            won.calm_lift,
            won.calm_ease_s,
        ]
        .iter()
        .any(|value| value.is_nan() || *value < 0.0)
            || !(0.0..=1.0).contains(&won.pace)
            || !(0.0..=1.0).contains(&won.pull)
            || won.zoom < 1.0
            || won.ease_in_s + won.ease_out_s > won.slow_s
        {
            return Err(InvalidGameData::from(
                "moments.room_won needs a pace and pull between 0 and 1, a zoom of at least 1, \
                 no negative times, and room in slow_s to ease in and out",
            ));
        }
        if self.gameplay.room_flow.bonus_reroll_animation_s <= 0.0
            || self.gameplay.room_flow.bonus_chosen_hold_s < 0.0
            || self.gameplay.effects.bonus_pick.ring_px.is_nan()
            || self.gameplay.effects.bonus_pick.ring_px < 0.0
            || self.gameplay.effects.bonus_pick.pulse_scale.is_nan()
            || self.gameplay.effects.bonus_pick.pulse_scale <= 0.0
            || self.gameplay.room_flow.run_end_fade_s <= 0.0
            || self.gameplay.room_flow.chapter_rooms_played == 0
        {
            return Err(InvalidGameData::from(
                "the room flow requires a positive clear animation and a run playing at \
                 least one room of each chapter",
            ));
        }
        let rolls = &self.gameplay.room_flow.enemy_rolls;
        if !(0.0..=1.0).contains(&rolls.stronger)
            || rolls
                .armor
                .iter()
                .any(|chance| !(0.0..=1.0).contains(chance))
            || rolls.armor.iter().sum::<f32>() > 1.0
            || rolls.armor.len() > usize::from(u8::MAX)
        {
            return Err(InvalidGameData::from(
                "the enemy rolls need chances within 0..=1, the armor's adding up to no more \
                 than 1",
            ));
        }
        let RoomFlowConfig {
            enemy_damage,
            enemy_health,
            stronger_enemies,
            ..
        } = &self.gameplay.room_flow;
        if [
            enemy_damage.first_chapter,
            enemy_damage.per_chapter,
            enemy_health.first_chapter,
            enemy_health.per_chapter,
            stronger_enemies.health,
            stronger_enemies.damage,
        ]
        .iter()
        .any(|value| !value.is_finite() || *value <= 0.0)
        {
            return Err(InvalidGameData::from(
                "the enemy damage and health need a positive first chapter and growth per \
                 chapter, and the stronger enemies positive multipliers",
            ));
        }
        let drift = &self.gameplay.room_flow.drift;
        if [
            drift.dissolve_s,
            drift.hug_h,
            drift.dark_s,
            drift.reveal_s,
            drift.motes_per_s,
            drift.trail_s,
            drift.head_glow_h,
            self.gameplay.room_flow.room_intro.player_form_s,
            self.gameplay.room_flow.room_intro.fall_in_h,
            self.gameplay.room_flow.room_intro.fall_in_speed_h_s,
            self.gameplay.room_flow.room_intro.fall_in_veil_s,
        ]
        .iter()
        .any(|value| !value.is_finite() || *value <= 0.0)
            || !(drift.wait_s.is_finite() && drift.wait_s >= 0.0)
            || !drift.arc_h.is_finite()
            || drift.colors.is_empty()
        {
            return Err(InvalidGameData::from(
                "the drift between rooms needs positive timings, a size and at least one colour",
            ));
        }
        let gangway = &self.gameplay.room_flow.gangway;
        if [
            gangway.gate_s,
            gangway.length_h,
            gangway.rise_ahead_h,
            gangway.rise_s,
            gangway.camera_per_s,
            gangway.camera_lead_h,
        ]
        .iter()
        .any(|value| !value.is_finite() || *value <= 0.0)
            || !gangway.rise_h.is_finite()
        {
            return Err(InvalidGameData::from(
                "the gangway needs a positive length, gate time, rise and camera speed",
            ));
        }
        let chapter = &self.gameplay.room_flow.chapter_crossing;
        if [
            chapter.travel_s,
            chapter.open_s,
            chapter.close_s,
            chapter.pull_back_from,
            chapter.title_px,
            chapter.title_fade_s,
        ]
        .iter()
        .any(|value| !value.is_finite() || *value <= 0.0)
            || chapter.open_s + chapter.close_s > chapter.travel_s
            || !chapter.arc_h.is_finite()
        {
            return Err(InvalidGameData::from(
                "the chapter crossing needs positive timings and sizes, its opening and \
                 closing within its travel",
            ));
        }
        let hub = &self.gameplay.room_flow.hub;
        let positive = |value: f32| value.is_finite() && value > 0.0;
        self.validate_the_shop()?;
        let dust = &self.gameplay.dust;
        let most = usize::from(dust.units.most);
        if !positive(dust.unit)
            || dust.units.start == 0
            || dust.units.start > dust.units.most
            || dust.release.radius_h.len() != most
            || dust.release.damage.len() != most
        {
            return Err(InvalidGameData::from(
                "dust needs a positive unit, a start of 1 to `units.most`, \
                 and a Release reach and damage for each unit",
            ));
        }
        let echoes = &hub.echoes;
        if !(0.0..=1.0).contains(&echoes.opacity)
            || echoes.breathe_s <= 0.0
            || echoes.linger_s[0] <= 0.0
            || echoes.linger_s[1] < echoes.linger_s[0]
        {
            return Err(InvalidGameData::from(
                "the Hub's echoes need an opacity from 0 to 1 and positive timings",
            ));
        }
        let switch = &hub.weapon_switch;
        if ![hub.rift.radius_h, switch.reach_h, switch.gather_s]
            .into_iter()
            .all(positive)
        {
            return Err(InvalidGameData::from(
                "the Hub's rift needs a positive glow, and the dust of a weapon switch a \
                 positive reach and time",
            ));
        }
        let audio = &self.gameplay.audio;
        if audio.footstep_interval_s <= 0.0
            || !(0.0..=1.0).contains(&audio.paused_music_volume_multiplier)
            || !(0.0..=1.0).contains(&audio.room_clear_music_volume_multiplier)
            || !(0.0..=1.0).contains(&audio.paused_music_muffle)
            || !(0.0..=1.0).contains(&audio.crossing_music_muffle)
            || !(0.1..=1.0).contains(&audio.room_clear_music_speed)
            || audio.intro_music_fade_out_s <= 0.0
            || audio.ambience_fade_in_s <= 0.0
        {
            return Err(InvalidGameData::from(
                "audio tuning values are out of range",
            ));
        }
        let controls = &self.gameplay.controls;
        let default_bindings = [
            &controls.move_left,
            &controls.move_right,
            &controls.move_down,
            &controls.navigate_up,
            &controls.navigate_down,
            &controls.jump,
            &controls.attack,
            &controls.dash,
            &controls.grab,
            &controls.pounce,
            &controls.interact,
            &controls.pause,
            &controls.toggle_fullscreen,
            &controls.confirm,
            &controls.back,
        ];
        if default_bindings.iter().any(|binding| binding.is_empty()) {
            return Err(InvalidGameData::from(
                "each game action needs a default key binding",
            ));
        }
        if !(0.0..1.0).contains(&controls.gamepad.stick_threshold) {
            return Err(InvalidGameData::from(
                "controls.gamepad.stick_threshold must be between 0 and 1",
            ));
        }
        let gamepad = &controls.gamepad;
        if !(gamepad.stick_threshold..=1.0).contains(&gamepad.walk_below)
            || !(0.0..=1.0).contains(&gamepad.walk_pace)
        {
            return Err(InvalidGameData::from(
                "controls.gamepad.walk_below must be between stick_threshold and 1, walk_pace between 0 and 1",
            ));
        }

        let jumping = &self.enemies.jumping;
        if !jumping.air_speed_h_s.is_finite()
            || jumping.air_speed_h_s <= 0.0
            || !jumping.cooldown_s.is_finite()
            || jumping.cooldown_s < 0.0
            || !jumping.level_change_threshold_h.is_finite()
            || jumping.level_change_threshold_h <= 0.0
            || !(jumping.ledge_margin_h >= 0.0 && jumping.ledge_margin_h.is_finite())
        {
            return Err(InvalidGameData::from(
                "enemy jumping tuning values must be finite and positive",
            ));
        }
        let movement = &self.enemies.movement;
        if !(movement.flight.cruise_height_h >= 0.0 && movement.flight.cruise_height_h.is_finite())
            || !(movement.flight.lull_height_h >= 0.0 && movement.flight.lull_height_h.is_finite())
            || ![
                movement.flight.cell_h,
                movement.flight.lull_s,
                movement.flight.sink_speed_h_s,
                movement.climb.speed_h_s,
                movement.climb.max_height_h,
                movement.climb.pull_over_s,
                movement.wall_walk.turn_s,
            ]
            .into_iter()
            .all(|value| value.is_finite() && value > 0.0)
        {
            return Err(InvalidGameData::from(
                "enemy movement tuning values must be finite and positive (a cruise height may be 0)",
            ));
        }
        let aging = &self.enemies.aging;
        if !(aging.after_s.is_finite() && aging.warn_s > 0.0 && aging.warn_s <= aging.after_s)
            || !(aging.sign.size_h > 0.0 && aging.burst.size_h > 0.0)
        {
            return Err(InvalidGameData::from(
                "enemy aging needs a positive warn_s no longer than after_s, and sized art",
            ));
        }
        let positive = |width: f32, height: f32| {
            width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0
        };
        let hurtbox = &self.gameplay.player.hurtbox_h;
        if !positive(hurtbox.width, hurtbox.height) {
            return Err(InvalidGameData::from(
                "the player hurtbox needs a positive size",
            ));
        }
        for (type_id, enemy) in &self.enemies.types {
            if enemy.phases.iter().any(|phase| {
                !phase.reflection_damage_multiplier.is_finite()
                    || phase.reflection_damage_multiplier <= 0.0
            }) {
                return Err(InvalidGameData::from(format!(
                    "enemy {type_id} needs a positive reflection_damage_multiplier"
                )));
            }
            if enemy
                .echo
                .is_some_and(|echo| !(0.1..=3.0).contains(&echo.delay_s))
            {
                return Err(InvalidGameData::from(format!(
                    "enemy {type_id}'s echo needs a delay_s within 0.1..=3"
                )));
            }
            if !positive(enemy.hurtbox_h.width, enemy.hurtbox_h.height) {
                return Err(InvalidGameData::from(format!(
                    "enemy {type_id} needs a hurtbox with a positive size"
                )));
            }
            if enemy.ambush.is_some_and(|ambush| {
                let [low, high] = ambush.height_h;
                !(low > 1.0 && high >= low && high.is_finite())
                    || ![
                        ambush.search_h,
                        ambush.leap_s,
                        ambush.drop_within_h,
                        ambush.wait_s,
                    ]
                    .into_iter()
                    .all(|value| value.is_finite() && value > 0.0)
            }) {
                return Err(InvalidGameData::from(format!(
                    "enemy {type_id}'s ambush needs a height_h over 1 H, the lowest first, and \
                     positive search_h, leap_s, drop_within_h and wait_s"
                )));
            }
            let finite_positive = |value: f32| value.is_finite() && value > 0.0;
            if enemy.retrace.as_ref().is_some_and(|retrace| {
                !(0.1..=3.0).contains(&retrace.delay_s)
                    || !(retrace.catch_up > 1.0 && retrace.catch_up.is_finite())
                    || !finite_positive(retrace.drop_every_h)
                    || !finite_positive(retrace.rise.size_h)
                    || !finite_positive(retrace.drop.size_h)
            }) || (enemy.retrace.is_some() && enemy.movement.flies())
            {
                return Err(InvalidGameData::from(format!(
                    "enemy {type_id}'s retrace needs a delay_s within 0.1..=3, a catch_up over \
                     1, a positive drop_every_h and sizes, and a body that does not fly"
                )));
            }
            if enemy
                .habit_guard
                .as_ref()
                .is_some_and(|guard| !finite_positive(guard.sign.size_h))
            {
                return Err(InvalidGameData::from(format!(
                    "enemy {type_id}'s habit_guard needs a sign of a positive size"
                )));
            }
            if enemy.lurk.is_some_and(|lurk| {
                !(0.0..1.0).contains(&lurk.alpha) || !finite_positive(lurk.hunt_s)
            }) {
                return Err(InvalidGameData::from(format!(
                    "enemy {type_id}'s lurk needs an alpha within 0..1 and a positive hunt_s"
                )));
            }
            if enemy.death_blast.as_ref().is_some_and(|blast| {
                !finite_positive(blast.fuse_s)
                    || !finite_positive(blast.radius_h)
                    || !finite_positive(blast.damage)
                    || !finite_positive(blast.blast.size_h)
            }) {
                return Err(InvalidGameData::from(format!(
                    "enemy {type_id}'s death_blast needs a positive fuse_s, radius_h, damage \
                     and blast size_h"
                )));
            }
            if enemy.front_guard.is_some_and(|guard| {
                !finite_positive(guard.turn_s)
                    || guard
                        .above_h
                        .is_some_and(|above_h| !finite_positive(above_h))
            }) {
                return Err(InvalidGameData::from(format!(
                    "enemy {type_id}'s front_guard needs a positive turn_s and above_h"
                )));
            }
            if enemy.burrow.is_some_and(|burrow| {
                !finite_positive(burrow.speed_h_s) || !finite_positive(burrow.surface_s)
            }) || (enemy.burrow.is_some()
                && !enemy
                    .attack
                    .iter()
                    .chain(&enemy.attacks)
                    .all(|attack| attack.kind == "melee"))
            {
                return Err(InvalidGameData::from(format!(
                    "enemy {type_id}'s burrow needs a positive speed_h_s and surface_s, and \
                     only melee attacks to come up with"
                )));
            }
            if enemy.fold.is_some_and(|fold| {
                let [least, most] = fold.every_s;
                !finite_positive(least)
                    || !(most >= least && most.is_finite())
                    || !finite_positive(fold.turn_s)
                    || !finite_positive(fold.hold_s)
            }) {
                return Err(InvalidGameData::from(format!(
                    "enemy {type_id}'s fold needs a positive every_s, the shortest first, \
                     turn_s and hold_s"
                )));
            }
            if enemy.remains.as_ref().is_some_and(|remains| {
                !finite_positive(remains.lasts_s) || !finite_positive(remains.pool.size_h)
            }) {
                return Err(InvalidGameData::from(format!(
                    "enemy {type_id}'s remains need a positive lasts_s and pool size_h"
                )));
            }
            if enemy.hearing.is_some_and(|hearing| {
                !finite_positive(hearing.range_h)
                    || !(hearing.hunting_range_h >= hearing.range_h
                        && hearing.hunting_range_h.is_finite())
                    || hearing
                        .forget_s
                        .is_some_and(|forget_s| !finite_positive(forget_s))
            }) {
                return Err(InvalidGameData::from(format!(
                    "enemy {type_id}'s hearing needs a positive range_h, a hunting_range_h no \
                     shorter and a positive forget_s"
                )));
            }
            // A body turns once, into a type that does not turn again.
            if let Some(elder) = &enemy.ages_into
                && self
                    .enemies
                    .types
                    .get(elder)
                    .is_none_or(|elder| elder.ages_into.is_some())
            {
                return Err(InvalidGameData::from(format!(
                    "enemy {type_id} ages into {elder}, which needs to be a type that does not \
                     age itself"
                )));
            }
            if enemy.herd.is_some_and(|herd| {
                herd.comes_in == 0
                    || !(herd.spacing_h >= 0.0 && herd.spacing_h.is_finite())
                    || !finite_positive(herd.range_h)
                    || !finite_positive(herd.scatter_s)
                    || !finite_positive(herd.scatter_speed)
                    || !finite_positive(herd.regroup_s)
                    || !finite_positive(herd.together_h)
            }) {
                return Err(InvalidGameData::from(format!(
                    "enemy {type_id}'s herd needs to come in as one or more, spaced no less \
                     than nothing, and a positive range_h, scatter_s, scatter_speed, \
                     regroup_s and together_h"
                )));
            }
            if enemy.redraw.as_ref().is_some_and(|redraw| {
                !finite_positive(redraw.range_h)
                    || !finite_positive(redraw.channel_s)
                    || !(redraw.cooldown_s >= 0.0 && redraw.cooldown_s.is_finite())
                    || !(redraw.health_fraction > 0.0 && redraw.health_fraction <= 1.0)
                    || !(redraw.brush_h.x_h.is_finite() && redraw.brush_h.y_h.is_finite())
            }) {
                return Err(InvalidGameData::from(format!(
                    "enemy {type_id}'s redraw needs a positive range_h and channel_s, a \
                     cooldown_s of no less than nothing and a health_fraction within 0..=1"
                )));
            }
            for attack in enemy.attack.iter().chain(&enemy.attacks) {
                if (attack.kind == "dive") != attack.dive.is_some()
                    || attack.dive.is_some_and(|dive| {
                        !finite_positive(dive.speed_h_s)
                            || !finite_positive(dive.glide_h_s)
                            || !finite_positive(dive.glide_s)
                            || !(dive.past_h >= 0.0 && dive.past_h.is_finite())
                    })
                    || (attack.kind == "dive" && !enemy.movement.flies())
                {
                    return Err(InvalidGameData::from(format!(
                        "enemy {type_id} needs a flier's dive, with a positive speed_h_s, \
                         glide_h_s and glide_s, on its dive attack, and on nothing else"
                    )));
                }
                if (attack.kind == "beam") != attack.beam.is_some()
                    || attack.beam.is_some_and(|beam| {
                        !finite_positive(beam.sweep_s)
                            || !finite_positive(beam.width_h)
                            || !(beam.from_deg.is_finite() && beam.to_deg.is_finite())
                            || !(beam.muzzle_h.x_h.is_finite() && beam.muzzle_h.y_h.is_finite())
                    })
                {
                    return Err(InvalidGameData::from(format!(
                        "enemy {type_id} needs a beam with a positive sweep_s and width_h on \
                         its beam attack, and on nothing else"
                    )));
                }
                if (attack.kind == "roll") != attack.rolls.is_some()
                    || attack.rolls.is_some_and(|rolls| {
                        !finite_positive(rolls.speed_h_s)
                            || !finite_positive(rolls.last_s)
                            || !(rolls.past_h.is_finite() && rolls.past_h >= 0.0)
                    })
                    || (attack.kind == "roll" && enemy.movement != EnemyMovement::WallWalk)
                {
                    return Err(InvalidGameData::from(format!(
                        "enemy {type_id} needs a wall walker's rolls, with a positive \
                         speed_h_s and last_s, on its roll attack, and on nothing else"
                    )));
                }
                if attack
                    .sticks
                    .is_some_and(|stick| !finite_positive(stick.last_s))
                    || attack
                        .lob_gravity_h_s2
                        .is_some_and(|gravity| !finite_positive(gravity))
                    || ((attack.sticks.is_some() || attack.lob_gravity_h_s2.is_some())
                        && !attack.kind.contains("projectile"))
                {
                    return Err(InvalidGameData::from(format!(
                        "enemy {type_id} gives sticks and lob_gravity_h_s2 only to a shot, \
                         with a positive last_s and gravity"
                    )));
                }
                if attack
                    .open_on_miss
                    .is_some_and(|opening| !finite_positive(opening.open_s))
                    || attack.exposes.is_some_and(|mark| {
                        !finite_positive(mark.last_s)
                            || !finite_positive(mark.damage_multiplier - 1.0)
                    })
                    || attack.pull.is_some_and(|pull| {
                        !finite_positive(pull.duration_s)
                            || !pull.stops_h.is_finite()
                            || pull.stops_h < 0.0
                    })
                {
                    return Err(InvalidGameData::from(format!(
                        "enemy {type_id} needs a positive open_s, a last_s and a \
                         damage_multiplier over 1 to expose, and a positive pull duration_s"
                    )));
                }
                if attack
                    .shot
                    .as_ref()
                    .and_then(|shot| shot.muzzle_h)
                    .is_some_and(|origin| !origin.x_h.is_finite() || !origin.y_h.is_finite())
                {
                    return Err(InvalidGameData::from(format!(
                        "enemy {type_id} needs a finite shot muzzle_h"
                    )));
                }
                let patch_sized = |hazard: &HazardConfig| {
                    positive(hazard.size_h.width, hazard.size_h.height)
                        && positive(hazard.arm_s, hazard.burn_s)
                };
                let rain_sized = |rain: &RainConfig| {
                    rain.drops > 0
                        && positive(rain.size_h.width, rain.size_h.height)
                        && positive(rain.spacing_h, rain.warn_s)
                        && positive(rain.fall_speed_h_s, 1.0)
                        && rain.stagger_s >= 0.0
                        && rain
                            .damage
                            .is_none_or(|damage| damage.is_finite() && damage >= 0.0)
                };
                // What a blow shakes loose is sized as a rain is.
                let sized = attack.rain.as_ref().is_none_or(rain_sized)
                    && if attack.kind == "blink" {
                        attack.hazard.as_ref().is_none_or(patch_sized)
                    } else if attack.kind == "hazard" {
                        attack.hazard.as_ref().is_some_and(patch_sized)
                    } else if attack.kind == "rain" {
                        attack.rain.as_ref().is_some_and(rain_sized)
                    } else if attack.kind == "beam" || attack.kind == "roll" {
                        true
                    } else if attack.kind.contains("projectile") {
                        attack
                            .projectile_size_h
                            .is_some_and(|size| positive(size.width, size.height))
                    } else {
                        attack.hitbox_h.is_some_and(|hitbox| {
                            positive(hitbox.width, hitbox.height)
                                && hitbox.x.is_finite()
                                && hitbox.y.is_finite()
                        })
                    };
                if attack.perch.is_some_and(|perch| {
                    attack.kind != "blink"
                        || !(perch.apart_h >= 0.0 && perch.within_h > perch.apart_h)
                        || !perch.within_h.is_finite()
                }) {
                    return Err(InvalidGameData::from(format!(
                        "enemy {type_id} gives a perch only to a blink, within_h past apart_h"
                    )));
                }
                if !sized {
                    return Err(InvalidGameData::from(format!(
                        "enemy {type_id} attack {} needs a positive {}",
                        attack.kind,
                        if attack.kind.contains("projectile") {
                            "projectile_size_h"
                        } else if attack.kind == "rain" {
                            "rain (drops, size_h, spacing_h, warn_s, fall_speed_h_s)"
                        } else {
                            "hitbox_h"
                        }
                    )));
                }
            }
        }
        for (type_id, enemy) in &self.enemies.types {
            // Two attacks of a type never answer to one name, or a sequence
            // could not say which of them it meant.
            let mut attack_ids = BTreeSet::new();
            for attack in enemy.attack.iter().chain(&enemy.attacks) {
                if let Some(id) = &attack.id
                    && !attack_ids.insert(id.as_str())
                {
                    return Err(InvalidGameData::from(format!(
                        "enemy {type_id} gives two attacks the id {id}"
                    )));
                }
                if attack
                    .recovery_s
                    .is_some_and(|recovery_s| !recovery_s.is_finite() || recovery_s < 0.0)
                {
                    return Err(InvalidGameData::from(format!(
                        "enemy {type_id} attack {} needs a recovery of no less than nothing",
                        attack.kind
                    )));
                }
                let finite_positive = |value: f32| value.is_finite() && value > 0.0;
                if attack.smoke.as_ref().is_some_and(|smoke| {
                    !finite_positive(smoke.radius_h)
                        || !finite_positive(smoke.lasts_s)
                        || !(smoke.fade_s >= 0.0 && smoke.fade_s <= smoke.lasts_s)
                        || !(0.0..=1.0).contains(&smoke.alpha)
                        || !smoke.lift_h.is_finite()
                        || !finite_positive(smoke.cloud.size_h)
                }) || attack
                    .shockwave
                    .as_ref()
                    .and_then(|wave| wave.lingers.as_ref().map(|lingers| (wave, lingers)))
                    .is_some_and(|(wave, lingers)| {
                        wave.art.is_none()
                            || !(lingers.damage >= 0.0 && lingers.damage.is_finite())
                            || !(lingers.arm_s >= 0.0 && lingers.arm_s.is_finite())
                            || !finite_positive(lingers.last_s)
                    })
                {
                    return Err(InvalidGameData::from(format!(
                        "enemy {type_id} attack {} needs smoke with a positive radius_h, \
                         lasts_s and cloud size_h, a fade_s within it and an alpha within \
                         0..=1, and a wave with art to linger, for a positive last_s",
                        attack.kind
                    )));
                }
                if attack
                    .noise_h
                    .is_some_and(|noise_h| !finite_positive(noise_h))
                    || attack.flare.as_ref().is_some_and(|flare| {
                        !finite_positive(flare.burn_s)
                            || !finite_positive(flare.radius_h)
                            || !finite_positive(flare.light)
                    })
                {
                    return Err(InvalidGameData::from(format!(
                        "enemy {type_id} attack {} needs a positive noise_h, and a flare a \
                         positive burn_s, radius_h and light",
                        attack.kind
                    )));
                }
            }
            // Its phases are written from the highest health fraction down,
            // because that is the order it falls through them.
            let mut above = f32::INFINITY;
            for phase in &enemy.phases {
                let threshold = phase.health_fraction_at_or_below;
                if !(threshold > 0.0 && threshold <= 1.0)
                    || threshold >= above
                    || !phase.cooldown_multiplier.is_finite()
                    || phase.cooldown_multiplier <= 0.0
                {
                    return Err(InvalidGameData::from(format!(
                        "enemy {type_id} needs its phases written from the highest health fraction down, each one of (0, 1] and cooling down faster than nothing"
                    )));
                }
                above = threshold;
            }
            for (phase, order) in &enemy.sequences {
                if phase.index() > enemy.phases.len() {
                    return Err(InvalidGameData::from(format!(
                        "enemy {type_id} writes an order for a phase it never reaches"
                    )));
                }
                match order.iter().find(|id| !attack_ids.contains(id.as_str())) {
                    Some(unknown) => {
                        return Err(InvalidGameData::from(format!(
                            "enemy {type_id} calls for {unknown}, which is not one of its attacks"
                        )));
                    }
                    None if order.is_empty() => {
                        return Err(InvalidGameData::from(format!(
                            "enemy {type_id} leaves one of its phases with nothing to throw"
                        )));
                    }
                    None => {}
                }
            }
            let jump_height_h = enemy.jump_height_h.unwrap_or(jumping.jump_height_h);
            if !jump_height_h.is_finite() || jump_height_h <= 0.0 {
                return Err(InvalidGameData::from(
                    "enemy jump heights must be finite and positive",
                ));
            }
        }

        let pool = self.pool().count();
        let boss_rooms = self
            .chapters
            .keys()
            .map(|id| RoomConfig::boss_room_id(*id))
            .filter(|id| self.rooms.contains_key(id));
        let expected = [RoomConfig::HUB_ID]
            .into_iter()
            .chain(1..=u16::try_from(pool).unwrap_or(u16::MAX))
            .chain(boss_rooms)
            .chain([RoomConfig::TEST_ROOM_ID]);
        if !self.rooms.keys().copied().eq(expected) {
            return Err(InvalidGameData::from(format!(
                "the room data must contain the Hub (room 0), the pool's rooms numbered from 1 \
                 with no gap, the boss rooms of chapters made and the test room {}",
                RoomConfig::TEST_ROOM_ID
            )));
        }

        let mut bonus_ids = self
            .bonuses
            .bonuses
            .iter()
            .map(|bonus| bonus.id.as_str())
            .collect::<Vec<_>>();
        bonus_ids.sort_unstable();
        bonus_ids.dedup();
        if bonus_ids.len() != self.bonuses.bonuses.len() {
            return Err(InvalidGameData::from("bonus IDs must be unique"));
        }
        let technique = |id: &str| {
            self.bonuses
                .bonus(id)
                .is_some_and(|bonus| bonus.family == BonusFamily::Technique)
        };
        if self.bonuses.bonuses.iter().any(|bonus| {
            bonus
                .requires
                .iter()
                .any(|named| !technique(named.as_str()))
        }) || MoveSlot::ALL.iter().any(|slot| {
            self.bonuses.infusions.slots[*slot]
                .needs_one_of
                .iter()
                .any(|named| !technique(named.as_str()))
        }) {
            return Err(InvalidGameData::from(
                "a technique requires, or a move needs, a bonus that is no technique",
            ));
        }
        if let Some(weapon) = self
            .bonuses
            .bonuses
            .iter()
            .find_map(|bonus| match &bonus.family {
                BonusFamily::WeaponUpgrade(weapon)
                    if !self.weapons.weapons.contains_key(weapon) =>
                {
                    Some(weapon)
                }
                _ => None,
            })
        {
            return Err(InvalidGameData::from(format!(
                "the weapon upgrades of {weapon} name no weapon of config/weapons.yaml"
            )));
        }
        for bonus in &self.bonuses.bonuses {
            if bonus.rarities.is_empty() {
                return Err(InvalidGameData::from(format!(
                    "the bonus {} needs at least one rarity to be drawn at",
                    bonus.id
                )));
            }
            if let Some((_, missing)) =
                bonus
                    .description
                    .effects()
                    .into_iter()
                    .find(|(gate, effect)| {
                        bonus.rarities.keys().any(|rarity| {
                            gate.is_none_or(|gate| bonus.effect(*rarity, gate).is_some())
                                && bonus.effect(*rarity, effect).is_none()
                        })
                    })
            {
                return Err(InvalidGameData::from(format!(
                    "the description of the bonus {} writes in {missing}, \
                     which one of its rarities lacks",
                    bonus.id
                )));
            }
        }
        if self.bonuses.glossary.iter().any(|term| {
            term.words.is_empty()
                || term
                    .words
                    .iter()
                    .any(|word| word.is_empty() || word.to_lowercase() != *word)
        }) {
            return Err(InvalidGameData::from(
                "every glossary term needs words to be found by, written in lower case",
            ));
        }
        let positive = |value: f32| value.is_finite() && value > 0.0;
        // The demos of the glossary's terms and of the bonuses, by whose
        // they are.
        let mut demos = self
            .bonuses
            .glossary
            .iter()
            .map(|term| (&term.term, &term.demo))
            .chain(
                self.bonuses
                    .bonuses
                    .iter()
                    .map(|bonus| (&bonus.name, &bonus.demo)),
            );
        if let Some((name, _)) = demos.find(|(_, demo)| {
            demo.as_ref().is_some_and(|demo| {
                !positive(demo.loop_s)
                    || !positive(demo.scale)
                    || demo.layers.iter().any(|layer| {
                        !(layer.from_s >= 0.0 && layer.from_s < demo.loop_s)
                            || !layer.scale.is_none_or(positive)
                            || !layer.for_s.is_none_or(positive)
                    })
            })
        }) {
            return Err(InvalidGameData::from(format!(
                "the demo of {name} needs a positive loop and scales, \
                 and every layer coming on within the loop for a positive time",
            )));
        }
        if BonusRarity::ALL
            .iter()
            .any(|rarity| self.bonuses.rarities[*rarity].weight == 0)
        {
            return Err(InvalidGameData::from(
                "every bonus rarity needs a draw weight above zero",
            ));
        }
        let lights = &self.gameplay.effects.city_lights;
        let glow = &self.gameplay.effects.glow;
        if [
            lights.light_threshold,
            lights.light_softness,
            lights.surround_ceiling,
            lights.swing,
            glow.strength,
            glow.pulse,
        ]
        .iter()
        .any(|value| !(0.0..=1.0).contains(value))
            || [lights.period_s, glow.pulse_period_s]
                .iter()
                .any(|value| !value.is_finite() || *value <= 0.0)
        {
            return Err(InvalidGameData::from(
                "shader effect fractions must be within 0..=1, and their periods and radii positive",
            ));
        }
        let pickup = &self.gameplay.room_flow.bonus_pickup;
        if [pickup.height_h, pickup.fps, pickup.reach_h]
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.0)
            || pickup.frames == 0
        {
            return Err(InvalidGameData::from(
                "the bonus pickup needs a positive height, frame rate and reach, and a frame to show",
            ));
        }
        if !asset_root.join(&pickup.sheet).is_file() {
            return Err(InvalidGameData::from(format!(
                "missing bonus pickup art: {}",
                pickup.sheet
            )));
        }
        let interact = &self.gameplay.room_flow.interact;
        if !(interact.prompt_key_px.is_finite() && interact.prompt_key_px > 0.0)
            || !(interact.prompt_margin_px.is_finite() && interact.prompt_margin_px >= 0.0)
        {
            return Err(InvalidGameData::from(
                "the interact prompt needs a positive key size and a margin that is not negative",
            ));
        }

        let viewport_height_h = self.gameplay.viewport.height_h;
        if !(self.gameplay.camera.vertical_dead_zone_h >= 0.0
            && self.gameplay.camera.vertical_dead_zone_h < viewport_height_h / 2.0)
        {
            return Err(InvalidGameData::from(
                "the camera dead zone must fit inside half the viewport",
            ));
        }
        let camera = &self.gameplay.camera;
        if !((0.0..1.0).contains(&camera.dead_zone_width)
            && camera.look_ahead_h >= 0.0
            && camera.look_ahead_h < self.gameplay.viewport_width_h() / 2.0
            && camera.turn_distance_h.is_finite()
            && camera.turn_distance_h > 0.0
            && camera.turn_per_s.is_finite()
            && camera.turn_per_s > 0.0
            && camera.follow_per_s > 0.0)
        {
            return Err(InvalidGameData::from(
                "the camera needs a dead zone narrower than the view, a look-ahead within half \
                 the view, a positive turn distance and positive follow and turn speeds",
            ));
        }
        // Rooms are free-form: only what the game can't run or draw without is
        // checked (consistent IDs, known references, a room at least one
        // viewport in size, blocks with a positive size).
        for (room_id, room) in &self.rooms {
            if room.room_id != *room_id {
                return Err(InvalidGameData::from(format!(
                    "room {room_id} has an inconsistent room_id"
                )));
            }
            if room.size.width_h.is_nan()
                || room.size.width_h < self.gameplay.viewport_width_h()
                || room.size.height_h.is_nan()
                || room.size.height_h < viewport_height_h
            {
                return Err(InvalidGameData::from(format!(
                    "room {room_id} must be at least one viewport wide and tall"
                )));
            }
            if room.look.is_some() != (*room_id == RoomConfig::HUB_ID) {
                return Err(InvalidGameData::from(format!(
                    "room {room_id} must take its chapter's look: only the Hub has a look of \
                     its own, and it must"
                )));
            }
            let is_hub = *room_id == RoomConfig::HUB_ID;
            let rifts = room
                .devices
                .iter()
                .filter(|device| device.kind == DeviceKind::Rift)
                .count();
            if room.bonus.is_some() == is_hub || rifts != usize::from(is_hub) {
                return Err(InvalidGameData::from(format!(
                    "room {room_id} needs a bonus spot, unless it is the Hub, which has one rift \
                     for the runs to start through instead"
                )));
            }
            if let Some(look) = &room.look {
                self.validate_look(&format!("room {room_id}"), look)?;
            }
            let rects = room
                .platforms
                .iter()
                .map(|block| block.rect_h)
                .chain(room.decorations.iter().map(|decoration| decoration.rect_h));
            for rect in rects {
                if rect.width.is_nan()
                    || rect.height.is_nan()
                    || rect.width <= 0.0
                    || rect.height <= 0.0
                {
                    return Err(InvalidGameData::from(format!(
                        "room {room_id} platforms and decorations need a positive size"
                    )));
                }
            }
            let placements = room
                .platforms
                .iter()
                .map(|block| &block.placement)
                .chain(
                    room.decorations
                        .iter()
                        .map(|decoration| &decoration.placement),
                )
                .chain(room.props.iter().map(|placed| &placed.placement))
                .chain(room.devices.iter().map(|device| &device.placement));
            for placement in placements {
                if !(0.0..=1.0).contains(&placement.opacity) {
                    return Err(InvalidGameData::from(format!(
                        "room {room_id} has an item with an opacity outside 0..=1"
                    )));
                }
            }
            let fills = room
                .platforms
                .iter()
                .map(|block| &block.fill)
                .chain(room.decorations.iter().map(|decoration| &decoration.fill));
            for fill in fills {
                if let Fill::Material(material) = fill
                    && !self.surfaces.materials.contains_key(material)
                {
                    return Err(InvalidGameData::from(format!(
                        "room {room_id} references unknown material {material}"
                    )));
                }
            }
            if let Some(placed) = room
                .props
                .iter()
                .find(|placed| !self.props.props.contains_key(&placed.prop))
            {
                return Err(InvalidGameData::from(format!(
                    "room {room_id} references unknown prop {}",
                    placed.prop
                )));
            }
            if room.props.iter().any(|placed| {
                let light = placed.light;
                !(light.brightness.is_finite() && light.brightness >= 0.0)
                    || !(light.reach.is_finite() && light.reach > 0.0)
            }) {
                return Err(InvalidGameData::from(format!(
                    "room {room_id} has a prop whose light needs a brightness of at least 0 \
                     and a reach above 0"
                )));
            }
            if let Some(device) = room.devices.iter().find(|device| {
                !self.devices.kinds.contains_key(&device.kind.tag())
                    || match &device.kind {
                        DeviceKind::HangedHull(hull) => hull.chain_h <= 0.0,
                        DeviceKind::Merchant | DeviceKind::Rift | DeviceKind::SparringPost => false,
                    }
            }) {
                return Err(InvalidGameData::from(format!(
                    "room {room_id} has a {} its kind cannot be: too short",
                    device.kind.tag()
                )));
            }
            // A run leads from any room of the pool to any other, or to a boss
            // room: out through the one's door, in through the other's.
            if room.playable
                && (room.entrance.is_none()
                    || (RoomConfig::in_the_pool(*room_id) && room.exit.is_none()))
            {
                return Err(InvalidGameData::from(format!(
                    "room {room_id} is playable, so it needs an entrance, and an exit unless a \
                     boss is fought there"
                )));
            }
            if room.entrance.is_some() == room.player_spawn.is_some() {
                return Err(InvalidGameData::from(format!(
                    "room {room_id} needs either an entrance, which the hero starts at, or a \
                     player_spawn"
                )));
            }
            for (name, doorway) in [("exit", room.exit_h()), ("entrance", room.entrance_h())] {
                if let Some(why) = doorway.and_then(|doorway| room.blocks_the_doorway(&doorway)) {
                    return Err(InvalidGameData::from(format!(
                        "room {room_id}'s {name} {why}"
                    )));
                }
            }
            // A room of the run stands for any chapter's enemies: it names
            // none outright, and only a boss room places the boss.
            let boss_room = RoomConfig::boss_room_of(*room_id).is_some();
            let in_run = boss_room || RoomConfig::in_the_pool(*room_id);
            for spawn in &room.enemy_spawns {
                match &spawn.enemy {
                    SpawnedEnemy::Slot(EnemySlot::Boss) if !boss_room => {
                        return Err(InvalidGameData::from(format!(
                            "room {room_id} places the boss slot, which only a boss room may"
                        )));
                    }
                    SpawnedEnemy::Slot(_) => {}
                    SpawnedEnemy::TypeId(type_id) if in_run => {
                        return Err(InvalidGameData::from(format!(
                            "room {room_id} names the enemy type {type_id}: a room of the run \
                             places enemy slots, which its chapter fills"
                        )));
                    }
                    SpawnedEnemy::TypeId(type_id) => {
                        if !self.enemies.types.contains_key(type_id) {
                            return Err(InvalidGameData::from(format!(
                                "room {room_id} references unknown enemy type {type_id}"
                            )));
                        }
                    }
                }
            }
        }

        if !self.chapters.contains_key(&1) {
            return Err(InvalidGameData::from(
                "the chapters must start with chapters/chapter_01.yaml",
            ));
        }
        for (chapter_id, chapter) in &self.chapters {
            if let Some(bloom) = chapter.bloom {
                for (field, value) in [
                    ("trail_radius_h", bloom.trail_radius_h),
                    ("kill_radius_h", bloom.kill_radius_h),
                    ("growth_s", bloom.growth_s),
                    ("clear_spread_s", bloom.clear_spread_s),
                ] {
                    if !value.is_finite() || value <= 0.0 {
                        return Err(InvalidGameData::from(format!(
                            "chapter {chapter_id} bloom {field} must be positive and finite"
                        )));
                    }
                }
            }
            if let Some(misfit) = chapter.mirror.as_ref().and_then(ChapterMirror::misfit) {
                return Err(InvalidGameData::from(format!(
                    "chapter {chapter_id}'s mirror: {misfit}"
                )));
            }
            if let Some(misfit) = chapter.blackout.as_ref().and_then(Blackout::misfit) {
                return Err(InvalidGameData::from(format!(
                    "chapter {chapter_id}'s blackout: {misfit}"
                )));
            }
            if chapter.blackout.as_ref().is_some_and(|blackout| {
                !blackout.hero_glow_radius_h.is_finite() || blackout.hero_glow_radius_h <= 0.0
            }) {
                return Err(InvalidGameData::from(format!(
                    "chapter {chapter_id} needs a positive, finite hero glow radius"
                )));
            }
            if chapter.blackout.as_ref().is_some_and(|blackout| {
                let [shortest, longest] = blackout.pulse_interval_s;
                let duration = blackout.pulse_duration_s;
                !(duration.is_finite()
                    && longest.is_finite()
                    && 0.0 < duration
                    && 0.0 < shortest
                    && shortest <= longest)
            }) {
                return Err(InvalidGameData::from(format!(
                    "chapter {chapter_id} needs a positive, finite platform pulse duration and an ordered, positive, finite interval"
                )));
            }
            if chapter.blackout.as_ref().is_some_and(|blackout| {
                !blackout.pulse_length_h.is_finite() || blackout.pulse_length_h <= 0.0
            }) {
                return Err(InvalidGameData::from(format!(
                    "chapter {chapter_id} needs a positive, finite platform pulse length"
                )));
            }
            if chapter.blackout.as_ref().is_some_and(|blackout| {
                blackout.pulse_min_length_h.is_some_and(|minimum| {
                    !minimum.is_finite() || minimum <= 0.0 || minimum > blackout.pulse_length_h
                })
            }) {
                return Err(InvalidGameData::from(format!(
                    "chapter {chapter_id} needs a positive platform pulse minimum length no greater than its maximum"
                )));
            }
            for particles in &chapter.mood.particles {
                if particles.flake.is_some() && particles.paper.is_some() {
                    return Err(InvalidGameData::from(format!(
                        "chapter {chapter_id} particles must choose snowflakes or paper"
                    )));
                }
                for flutter in particles.flake.iter().chain(&particles.paper) {
                    if !flutter.sway_h.is_finite()
                        || flutter.sway_h < 0.0
                        || !flutter.spin_deg_s.is_finite()
                        || flutter.spin_deg_s < 0.0
                        || flutter
                            .sway_s
                            .iter()
                            .any(|period| !period.is_finite() || *period <= 0.0)
                        || flutter.sway_s[0] > flutter.sway_s[1]
                    {
                        return Err(InvalidGameData::from(format!(
                            "chapter {chapter_id} flutter needs positive ordered periods and nonnegative sway and spin"
                        )));
                    }
                }
            }
            if chapter.mood.backdrop_shade.as_ref().is_some_and(|shade| {
                !shade.offset_h.iter().all(|value| value.is_finite())
                    || !shade.reach_h.is_finite()
                    || shade.reach_h <= 0.0
                    || !(0.0..=1.0).contains(&shade.strength)
            }) {
                return Err(InvalidGameData::from(format!(
                    "chapter {chapter_id} needs a backdrop shade with a positive finite reach, a finite offset and a strength within 0..=1"
                )));
            }
            if chapter.mood.floor_mist.as_ref().is_some_and(|mist| {
                !mist.height_h.is_finite()
                    || mist.height_h <= 0.0
                    || !(0.0..=1.0).contains(&mist.opacity)
                    || !mist.drift_h.is_finite()
                    || mist.drift_h < 0.0
            }) {
                return Err(InvalidGameData::from(format!(
                    "chapter {chapter_id} floor mist needs a positive height, opacity from 0 to 1, and nonnegative drift"
                )));
            }
            if chapter.chapter_id != *chapter_id {
                return Err(InvalidGameData::from(format!(
                    "chapter {chapter_id} has an inconsistent chapter_id"
                )));
            }
            self.validate_look(&format!("chapter {chapter_id}"), &chapter.look)?;
            let types = chapter
                .enemy_slots
                .iter()
                .flat_map(|slot| [&slot.base, &slot.stronger])
                .chain([&chapter.boss]);
            for type_id in types {
                if !self.enemies.types.contains_key(type_id) {
                    return Err(InvalidGameData::from(format!(
                        "chapter {chapter_id} references unknown enemy type {type_id}"
                    )));
                }
            }
        }
        let skyline_chapter = self.gameplay.effects.skyline.chapter;
        if !self.chapters.contains_key(&skyline_chapter) {
            return Err(InvalidGameData::from(format!(
                "the skyline draws the backdrop of chapter {skyline_chapter}, which is not made"
            )));
        }
        for profile in self.backgrounds.profiles.values() {
            if profile
                .layers
                .iter()
                .filter_map(|layer| layer.sway)
                .any(|sway| {
                    !sway.period_s.is_finite()
                        || sway.period_s <= 0.0
                        || sway
                            .amplitude_h
                            .iter()
                            .any(|amplitude| !amplitude.is_finite() || *amplitude < 0.0)
                })
            {
                return Err(InvalidGameData::from(
                    "background sway needs a positive period and nonnegative finite amplitudes",
                ));
            }
            if profile
                .layers
                .iter()
                .filter_map(|layer| layer.animation)
                .any(|animation| {
                    let region = animation.region_px;
                    animation.frames == 0
                        || animation
                            .cycles
                            .is_some_and(|cycles| animation.frames % cycles != 0)
                        || animation.columns == 0
                        || !animation.fps.is_finite()
                        || animation.fps <= 0.0
                        || region.width == 0
                        || region.height == 0
                        || region.x >= profile.source_size_px.width
                        || region.width > profile.source_size_px.width
                        || region.y + region.height > profile.source_size_px.height
                })
            {
                return Err(InvalidGameData::from(
                    "an animated background layer needs frames (shared evenly between its cycles), columns, a positive frame rate and a region starting inside its tile and no wider",
                ));
            }
            let mut assets = vec![profile.backdrop.as_str()];
            assets.extend(profile.layers.iter().map(|layer| layer.asset.as_str()));
            for asset in assets {
                if !asset_root.join(asset).is_file() {
                    return Err(InvalidGameData::from(format!(
                        "missing background asset: {asset}"
                    )));
                }
            }
        }

        let surfaces = &self.surfaces;
        let edges = &surfaces.edges;
        let layers = &surfaces.decoration_layers;
        if surfaces.texture_px == 0
            || !(surfaces.texture_tile_h.is_finite() && surfaces.texture_tile_h > 0.0)
            || [edges.outline_px, edges.highlight_px]
                .iter()
                .any(|thickness| !(thickness.is_finite() && *thickness >= 0.0))
            || [
                edges.outline_alpha,
                edges.highlight_alpha,
                layers.background.alpha,
                layers.foreground.alpha,
            ]
            .iter()
            .any(|alpha| !(0.0..=1.0).contains(alpha))
        {
            return Err(InvalidGameData::from(
                "surface textures need a positive size, edges a nonnegative thickness, \
                 and every alpha must be within 0..=1",
            ));
        }
        if let Some((colorway, _)) = self.colorways.colorways.iter().find(|(_, colorway)| {
            colorway.shifts.is_empty() || !colorway.shifts.iter().all(HueShift::is_valid)
        }) {
            return Err(InvalidGameData::from(format!(
                "colorway {colorway} needs shifts with hues within 0..=360, a minimum \
                 saturation within 0..=1, and scales that are not negative"
            )));
        }
        for material in surfaces.materials.values() {
            if !asset_root.join(&material.texture).is_file() {
                return Err(InvalidGameData::from(format!(
                    "missing surface texture: {}",
                    material.texture
                )));
            }
            if material
                .tile_h
                .is_some_and(|tile_h| !(tile_h.is_finite() && tile_h > 0.0))
            {
                return Err(InvalidGameData::from(format!(
                    "surface texture {} needs a positive tile size",
                    material.texture
                )));
            }
        }
        let room_art = surfaces
            .materials
            .values()
            .map(|material| material.texture.as_str())
            .chain(self.props.props.values().map(|prop| prop.sprite.as_str()))
            .chain(self.devices.kinds.values().map(|kind| kind.sheet.as_str()))
            .chain(CROSSING_ART)
            .collect::<BTreeSet<_>>();
        if let Some(missing) = CROSSING_ART
            .iter()
            .find(|path| !asset_root.join(path).is_file())
        {
            return Err(InvalidGameData::from(format!(
                "missing crossing art: {missing}"
            )));
        }
        for (id, colorway) in &self.colorways.colorways {
            for (prop, scale) in &colorway.prop_sheet_scale {
                let Some(sprite) = self.props.props.get(prop) else {
                    return Err(InvalidGameData::from(format!(
                        "colorway {id} needs a known prop for its sheet scale: {prop}"
                    )));
                };
                if !(1..=16).contains(scale)
                    || !sprite.solid_px.is_empty()
                    || !colorway.texture_overrides.contains_key(&sprite.sprite)
                {
                    return Err(InvalidGameData::from(format!(
                        "colorway {id} needs a decorative replacement prop sheet scaled within 1..=16: {prop}"
                    )));
                }
            }
            if let Some(relief) = &colorway.surface_relief
                && (!relief.edge_depth_h.is_finite()
                    || relief.edge_depth_h <= 0.0
                    || [
                        &relief.top_texture,
                        &relief.side_texture,
                        &relief.bottom_texture,
                    ]
                    .iter()
                    .any(|path| !asset_root.join(path).is_file()))
            {
                return Err(InvalidGameData::from(format!(
                    "colorway {id} needs existing relief textures and a positive finite edge depth"
                )));
            }
            if let Some(growth) = &colorway.surface_growth
                && [&growth.standing, &growth.hanging]
                    .iter()
                    .any(|sheet| !sheet.is_valid() || !asset_root.join(&sheet.texture).is_file())
            {
                return Err(InvalidGameData::from(format!(
                    "colorway {id} needs existing growth textures, with cells, variants and spacing above 0"
                )));
            }
            if colorway.surface_props.iter().any(|(prop, material)| {
                !self.props.props.contains_key(prop) || !surfaces.materials.contains_key(material)
            }) {
                return Err(InvalidGameData::from(format!(
                    "colorway {id} needs known props and materials for structural surfaces"
                )));
            }
            if colorway
                .surface_pixels_per_h
                .is_some_and(|density| !density.is_finite() || density <= 0.0)
            {
                return Err(InvalidGameData::from(format!(
                    "colorway {id} needs a positive finite surface pixel density"
                )));
            }
            for (source, replacement) in &colorway.texture_overrides {
                if !room_art.contains(source.as_str()) || !asset_root.join(replacement).is_file() {
                    return Err(InvalidGameData::from(format!(
                        "colorway {id} needs an existing room image and replacement: {source} -> {replacement}"
                    )));
                }
            }
            if let Some(edges) = &colorway.edges
                && ([edges.outline_px, edges.highlight_px]
                    .iter()
                    .any(|value| !value.is_finite() || *value < 0.0)
                    || [edges.outline_alpha, edges.highlight_alpha]
                        .iter()
                        .any(|value| !(0.0..=1.0).contains(value)))
            {
                return Err(InvalidGameData::from(format!(
                    "colorway {id} needs nonnegative edge thicknesses and alpha within 0..=1"
                )));
            }
        }

        let devices = &self.devices;
        for tag in DeviceTag::ALL {
            let Some(kind) = devices.kinds.get(&tag) else {
                return Err(InvalidGameData::from(format!(
                    "devices/devices.yaml has no {tag}"
                )));
            };
            if kind.frames == 0
                || kind.frame_px.contains(&0)
                || !(kind.fps.is_finite() && kind.fps > 0.0)
                || !(devices.px_per_h.is_finite() && devices.px_per_h > 0.0)
            {
                return Err(InvalidGameData::from(format!(
                    "the {tag} device needs frames, a frame size, a pace and a scale"
                )));
            }
            if !asset_root.join(&kind.sheet).is_file() {
                return Err(InvalidGameData::from(format!(
                    "missing device sheet: {}",
                    kind.sheet
                )));
            }
        }

        let props = &self.props;
        if !(props.px_per_h.is_finite() && props.px_per_h > 0.0) {
            return Err(InvalidGameData::from(
                "props need a positive number of pixels per H",
            ));
        }
        for prop in props.props.values() {
            if !asset_root.join(&prop.sprite).is_file() {
                return Err(InvalidGameData::from(format!(
                    "missing prop sprite: {}",
                    prop.sprite
                )));
            }
            let [width, height] = prop.size_px;
            if width == 0
                || height == 0
                || prop.animation.is_some_and(|animation| {
                    animation.frames == 0 || !(animation.fps.is_finite() && animation.fps > 0.0)
                })
                || prop
                    .solid_px
                    .iter()
                    .any(|[x, y, solid_width, solid_height]| {
                        *solid_width == 0
                            || *solid_height == 0
                            || x + solid_width > width
                            || y + solid_height > height
                    })
            {
                return Err(InvalidGameData::from(format!(
                    "prop sprite {} needs a positive size, frames and a pace when animated, \
                     and solid boxes inside its frame",
                    prop.sprite
                )));
            }
        }

        let recorded = &self.gameplay.audio.recorded_effects;
        let sounds = [
            &recorded.door_open,
            &recorded.damage_neutral,
            &recorded.damage_metal,
            &recorded.damage_metal_armor,
            &recorded.bonus_chosen,
            &recorded.bonus_taken,
            &recorded.empowered,
            &recorded.bonus_shatter,
            &recorded.death_vanish,
            &recorded.punch_missed,
            &recorded.jump,
            &recorded.land,
            &recorded.enemy_gunshot,
            &recorded.footstep,
            &recorded.enemies_heaved,
            &recorded.enemies_shimmered,
        ]
        .into_iter()
        .chain(&recorded.punch_hits)
        .chain(&recorded.wreckage)
        .chain(&recorded.shatter)
        .chain(&recorded.damage_stone)
        .chain(&recorded.fire_burst)
        .chain(&self.gameplay.audio.music_tracks)
        .chain([
            &self.gameplay.audio.intro_music,
            &self.gameplay.audio.ambience,
        ]);
        for sound in sounds {
            if !asset_root.join(&sound.asset).is_file() {
                return Err(InvalidGameData::from(format!(
                    "missing sound asset: {}",
                    sound.asset
                )));
            }
        }

        if let Some(font) = self
            .gameplay
            .fonts
            .files()
            .into_iter()
            .find(|font| !asset_root.join(font).is_file())
        {
            return Err(InvalidGameData::from(format!("missing font asset: {font}")));
        }

        Ok(())
    }
}

fn read_yaml<T: DeserializeOwned>(path: &Path) -> Result<T, Box<dyn Error + Send + Sync>> {
    let source = fs::read_to_string(path)?;
    let value = yaml_serde::from_str(&source)?;
    Ok(value)
}

#[derive(Debug)]
pub(crate) struct InvalidGameData(String);

impl From<&str> for InvalidGameData {
    fn from(message: &str) -> Self {
        Self(message.to_string())
    }
}

impl From<String> for InvalidGameData {
    fn from(message: String) -> Self {
        Self(message)
    }
}

impl Display for InvalidGameData {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for InvalidGameData {}

impl GameData {
    /// Every weapon fills every move: a combo of at least one blow with a
    /// positive window, on the ground and in mid-air, a Heavy of at least one
    /// blow with a positive charge (pouring the dust into its last blow for
    /// no less than 0 a unit), a slam with positive numbers, blows that can
    /// be thrown as written, and a crowd share and a parry that mean
    /// something. The first weapon is one every saved game starts with.
    fn validate_the_weapons(&self) -> Result<(), InvalidGameData> {
        let weapons = &self.weapons;
        if !weapons.unlocked.contains(&weapons.first)
            || weapons
                .unlocked
                .iter()
                .any(|id| !weapons.weapons.contains_key(id))
        {
            return Err(InvalidGameData::from(
                "weapons: the unlocked ones need to be among them, and the first weapon among \
                 the unlocked ones",
            ));
        }
        let clips = &self.player_animations.clips;
        for (id, weapon) in &weapons.weapons {
            let slam = &weapon.slam;
            let fills_every_move = [&weapon.attack, &weapon.air_attack]
                .iter()
                .all(|combo| !combo.steps.is_empty() && combo.combo_window_s > 0.0)
                && !weapon.heavy.blows.is_empty()
                && weapon.heavy.charge_s > 0.0
                && weapon.heavy.spends_dust.as_ref().is_none_or(|spend| {
                    spend.damage_per_unit.is_finite() && spend.damage_per_unit >= 0.0
                })
                && [slam.damage, slam.drop_speed_h_s, slam.flinch_s]
                    .iter()
                    .all(|value| value.is_finite() && *value > 0.0)
                && slam.hitbox_h.width > 0.0
                && slam.hitbox_h.height > 0.0
                && [weapon.dust.per_hit, weapon.dust.reach_per_unit_h]
                    .iter()
                    .all(|value| value.is_finite() && *value >= 0.0)
                && (0.0..=1.0).contains(&weapon.crowd_share)
                && weapon.parry.is_none_or(|parry| {
                    [
                        parry.window_s,
                        parry.damage_multiplier,
                        parry.flinch_s,
                        parry.flare_size_h,
                    ]
                    .iter()
                    .all(|value| value.is_finite() && *value > 0.0)
                });
            if weapon.name.is_empty() || weapon.description.is_empty() {
                return Err(InvalidGameData::from(format!(
                    "weapon {id} needs a name and a description"
                )));
            }
            if !fills_every_move {
                return Err(InvalidGameData::from(format!(
                    "weapon {id} needs a combo of at least one blow and a positive window on the \
                     ground and in mid-air, a Heavy of at least one blow and a positive charge \
                     spending no less than 0 a unit of dust, a slam of positive damage, drop \
                     speed, flinch and hitbox, dust and reach of no less than 0, a crowd share \
                     between 0 and 1, and a parry of positive window, multiplier, flinch and flare"
                )));
            }
            let blows = weapon
                .attack
                .steps
                .iter()
                .chain(&weapon.air_attack.steps)
                .chain(&weapon.heavy.blows);
            for blow in blows {
                if !blow.is_valid(clips) {
                    return Err(InvalidGameData::from(format!(
                        "weapon {id}: blow {:?} needs positive damage, speed and flinch, a \
                         hitbox with a positive size, a contact time within its clip, and an \
                         armor break of at least one layer",
                        blow.strike
                    )));
                }
            }
        }
        Ok(())
    }

    /// Checks that the merchant sells every technique, every weapon no saved
    /// game starts with and everything the game reads by name, each once,
    /// each with a price for every level and what a supply is called and
    /// does; and that an afterlife brings the hero back with some of their
    /// health.
    fn validate_the_shop(&self) -> Result<(), InvalidGameData> {
        let shop = &self.gameplay.shop;
        let for_sale = self
            .weapons
            .weapons
            .keys()
            .filter(|id| !self.weapons.unlocked.contains(*id))
            .map(ToString::to_string)
            .collect::<Vec<_>>();
        let mut seen = BTreeSet::new();
        for ware in shop.wares() {
            if !seen.insert(ware.id.as_str()) {
                return Err(InvalidGameData::from(format!(
                    "the merchant sells {} twice",
                    ware.id
                )));
            }
            let technique = self
                .bonuses
                .bonus(&ware.id)
                .is_some_and(|bonus| bonus.family == BonusFamily::Technique);
            let weapon = for_sale.iter().any(|id| **id == ware.id);
            let supply = WareConfig::SUPPLIES.contains(&ware.id.as_str());
            let named = ware.name.is_some() && ware.description.is_some();
            if ware.prices.is_empty()
                || !(technique || weapon || supply)
                || ((technique || weapon) && (named || ware.prices.len() != 1))
                || (supply && !named)
                || !ware.per_level.is_finite()
            {
                return Err(InvalidGameData::from(format!(
                    "the merchant's {} needs to be a technique, or a weapon no \
                     game starts with, with one price, or a \
                     supply ({}) with a name, a description and its prices",
                    ware.id,
                    WareConfig::SUPPLIES.join(", ")
                )));
            }
        }
        let missing = self
            .bonuses
            .bonuses
            .iter()
            .filter(|bonus| bonus.family == BonusFamily::Technique)
            .map(|bonus| bonus.id.as_str())
            .chain(for_sale.iter().map(String::as_str))
            .chain(WareConfig::SUPPLIES)
            .find(|id| !seen.contains(id));
        if let Some(id) = missing {
            return Err(InvalidGameData::from(format!(
                "the merchant needs to sell {id}"
            )));
        }
        let units = &self.gameplay.dust.units;
        if shop.ware("dust_unit").is_some_and(|ware| {
            ware.prices.len() != usize::from(units.most.saturating_sub(units.start))
        }) || shop
            .ware("critical_hits")
            .is_some_and(|ware| ware.prices.len() != 1)
        {
            return Err(InvalidGameData::from(
                "the merchant's dust orb needs a price for each unit between \
                 `dust.units.start` and `dust.units.most`, and critical hits one price",
            ));
        }
        let afterlife = &self.gameplay.afterlife;
        if !(afterlife.restore > 0.0 && afterlife.restore <= 1.0)
            || !(afterlife.invulnerable_s.is_finite() && afterlife.invulnerable_s >= 0.0)
        {
            return Err(InvalidGameData::from(
                "an afterlife needs to restore more than none and at most all of the \
                 health, and a nonnegative invulnerability",
            ));
        }
        Ok(())
    }

    /// Checks that `look`, the look of `owner`, draws known profiles and
    /// colors, and only names layers of the profiles it draws.
    fn validate_look(&self, owner: &str, look: &Look) -> Result<(), InvalidGameData> {
        if look.background_profiles.is_empty() {
            return Err(InvalidGameData::from(format!(
                "{owner} needs at least one background profile"
            )));
        }
        if let Some(unknown) = look.background_profiles.iter().find_map(|backdrop| {
            match backdrop {
                Backdrop::Profile(profile) => Some(profile),
                Backdrop::Color(_) => None,
            }
            .filter(|profile| !self.backgrounds.profiles.contains_key(*profile))
        }) {
            return Err(InvalidGameData::from(format!(
                "{owner} references unknown background profile {unknown}"
            )));
        }
        let named = look
            .hidden_background_layers
            .iter()
            .chain(look.layer_opacity.keys())
            .chain(look.layer_drift.keys());
        if let Some(hidden) = named.into_iter().find(|hidden| {
            let drawn = look.background_profiles.iter().any(|backdrop| {
                matches!(backdrop, Backdrop::Profile(profile) if *profile == hidden.profile)
            });
            let exists = self
                .backgrounds
                .profiles
                .get(&hidden.profile)
                .is_some_and(|profile| match hidden.layer {
                    ProfileLayer::Sky => true,
                    ProfileLayer::Scenery(index) => index < profile.layers.len(),
                });
            !drawn || !exists
        }) {
            return Err(InvalidGameData::from(format!(
                "{owner} names {hidden}, which is not a layer of its background profiles"
            )));
        }
        if look
            .layer_opacity
            .values()
            .any(|opacity| !(0.0..=1.0).contains(opacity))
        {
            return Err(InvalidGameData::from(format!(
                "{owner} fades a background layer outside 0..=1"
            )));
        }
        if look.layer_drift.values().any(|drift| !drift.is_finite()) {
            return Err(InvalidGameData::from(format!(
                "{owner} drifts a background layer at no finite speed"
            )));
        }
        if let Some(colorway) = &look.colorway
            && !self.colorways.colorways.contains_key(colorway)
        {
            return Err(InvalidGameData::from(format!(
                "{owner} references unknown colorway {colorway}"
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ledge_caught_higher_is_climbed_sooner() {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&asset_root).expect("the game data should be valid");
        let ledge = &data.gameplay.player.ledge;
        let climbs: Vec<_> = (1..=28)
            .map(|twentieths| ledge.climb(twentieths as f32 / 20.0))
            .collect();
        let kinds: Vec<_> = climbs.iter().flatten().map(|(kind, _)| *kind).collect();
        assert_eq!(kinds.first(), Some(&LedgeClimbKind::Step));
        assert!(kinds.contains(&LedgeClimbKind::Climb));
        assert_eq!(kinds.last(), Some(&LedgeClimbKind::Pull));
        let durations: Vec<_> = climbs.iter().flatten().map(|(_, s)| *s).collect();
        assert!(
            durations
                .iter()
                .zip(durations.iter().skip(1))
                .all(|(lower, higher)| lower <= higher),
            "a lower top never climbs slower: {durations:?}"
        );
        assert_eq!(
            ledge.climb(ledge.pull.up_to_h + 0.01),
            None,
            "past the reach is a wall"
        );
    }

    #[test]
    fn chapter_one_yaml_loads_and_matches_the_room_graph() {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&asset_root).expect("Chapter 1 YAML should be valid");

        assert_eq!(
            data.rooms.len(),
            data.pool().count()
                + data
                    .rooms
                    .keys()
                    .filter(|id| RoomConfig::boss_room_of(**id).is_some())
                    .count()
                + 2,
            "the Hub, the pool, the boss rooms made and the test room"
        );
        assert_eq!(
            data.surfaces.materials.len(),
            8,
            "the sci-fi pack's eight tiles"
        );
        assert_eq!(
            data.gameplay.player.max_speed_h_s,
            data.gameplay.player.air_max_speed_h_s
        );
    }

    #[test]
    fn every_ware_the_merchant_sells_has_its_icon() {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&asset_root).expect("Chapter 1 YAML should be valid");
        for ware in data.gameplay.shop.wares() {
            assert!(
                asset_root.join(ware.icon()).is_file(),
                "{} has no icon at {}",
                ware.id,
                ware.icon()
            );
        }
    }

    #[test]
    fn a_stronger_type_is_written_with_its_base_types_numbers() {
        // `room_flow.stronger_enemies` is all that sets their health and
        // damage apart.
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&asset_root).expect("Chapter 1 YAML should be valid");
        let numbers = |type_id| {
            let enemy = data.enemies.types.get(type_id).expect("a known type");
            let damage = enemy
                .attack
                .iter()
                .chain(&enemy.attacks)
                .map(|attack| {
                    (
                        attack.damage,
                        attack.damage_per_hit,
                        attack.shockwave.as_ref().map(|wave| wave.damage),
                    )
                })
                // A move that deals nothing (the silvered Lensbearer's
                // blink) may be the stronger type's own.
                .filter(|numbers| *numbers != (None, None, None))
                .collect::<Vec<_>>();
            (enemy.health, damage)
        };
        for slot in data
            .chapters
            .values()
            .flat_map(|chapter| &chapter.enemy_slots)
        {
            assert_eq!(
                numbers(&slot.stronger),
                numbers(&slot.base),
                "{}",
                slot.stronger
            );
        }
    }

    #[test]
    fn the_editor_lists_enemy_types_by_category_then_name() {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&asset_root).expect("Chapter 1 YAML should be valid");
        let listed = data
            .enemies
            .by_category()
            .into_iter()
            .map(|id| {
                let category = data.enemies.types.get(id).expect("listed").category();
                let rank = EnemyTypeConfig::CATEGORIES
                    .iter()
                    .position(|known| *known == category);
                (rank, id)
            })
            .collect::<Vec<_>>();
        // Every type but the training targets, which are placed as devices.
        let training = data
            .enemies
            .types
            .values()
            .filter(|enemy| enemy.behavior == "training")
            .count();
        assert_eq!(listed.len(), data.enemies.types.len() - training);
        assert!(listed.is_sorted(), "{listed:?}");
        assert!(listed.first().is_some_and(|(rank, _)| *rank == Some(0)));
    }
}
