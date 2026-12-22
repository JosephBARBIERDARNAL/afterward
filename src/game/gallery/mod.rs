//! The gallery (debug builds only, `just gallery`): every enemy and boss on a
//! stage, one act at a time, to look closely at one thing and to name it. An
//! act is an attack, an entrance, a flinch, a death, a turn into a phase, one
//! bare clip, or a fight the player takes the controls of.
//!
//! What it shows is the game itself, played on the `Playing` screen in place
//! of the test room, and only directed: which attack comes next, where the
//! hero stands. An act is a *take*, played from the same start in even frames
//! (`clock.rs`), so it goes the same way every time: it is played through once
//! unseen to be measured (`track.rs`), and going back in it is playing it
//! again up to there.
//!
//! Everything on show has an address, `type[+armor][/act][@seconds]`, such as
//! `foreman/ram@0.42`: the gallery opens on it, and copies it
//! (`reference.rs`).

use super::*;
use crate::data::{ChapterConfig, SlotEnemies};
use std::str::FromStr;

pub(super) mod acts;
mod clock;
mod icons;
pub(super) mod orders;
pub(super) mod panels;
mod reference;
pub(super) mod stage;
pub(super) mod timeline;
pub(super) mod track;

use acts::{Act, ActName};
use orders::Order;
use track::Track;

/// How long one frame of a take lasts.
const FRAME_S: f32 = 1.0 / 60.0;
/// What a take is slowed to, one step after the other.
const SPEEDS: [(f32, &str); 4] = [(1.0, "1x"), (0.5, ".5x"), (0.25, ".25x"), (0.1, ".1x")];
/// How much nearer than the game's own view the stage is seen, by turns.
const ZOOMS: [f32; 3] = [2.0, 1.0, 3.0];
/// The most armor the toggle puts on.
const MOST_ARMOR: u8 = 3;

/// What the gallery opens on. A part left out is the first there is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Address {
    enemy: Option<EnemyTypeId>,
    armor: u8,
    act: Option<String>,
    at_s: Option<f32>,
}

impl FromStr for Address {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let wrong = || {
            format!(
                "--gallery expects an address such as foreman, foreman/ram or \
                 blade_unit+1/attack@0.35, got {value:?}"
            )
        };
        let (rest, at_s) = match value.split_once('@') {
            Some((rest, at_s)) => {
                let at_s = at_s.parse::<f32>().map_err(|_error| wrong())?;
                if !at_s.is_finite() || at_s < 0.0 {
                    return Err(wrong());
                }
                (rest, Some(at_s))
            }
            None => (value, None),
        };
        let (who, act) = match rest.split_once('/') {
            Some((who, act)) => (who, Some(act.to_owned())),
            None => (rest, None),
        };
        let (type_id, armor) = match who.split_once('+') {
            Some((type_id, armor)) => (type_id, armor.parse().map_err(|_error| wrong())?),
            None => (who, 0),
        };
        Ok(Self {
            enemy: Some(type_id.parse().map_err(|_error| wrong())?),
            armor: Some(armor)
                .filter(|armor| *armor <= MOST_ARMOR)
                .ok_or_else(wrong)?,
            act,
            at_s,
        })
    }
}

/// One chapter's enemies, a type shown only in the first chapter it is met in.
pub(super) struct Cast {
    pub(super) chapter_id: u8,
    pub(super) slots: Vec<Option<SlotEnemies>>,
    pub(super) boss: Option<EnemyTypeId>,
}

/// Every chapter's enemies, as the roster lays them out.
pub(super) fn casts(data: &GameData) -> Vec<Cast> {
    let mut met = BTreeSet::new();
    let mut first_met = |type_id: &EnemyTypeId| met.insert(type_id.clone());
    data.chapters
        .values()
        .map(|chapter| Cast {
            chapter_id: chapter.chapter_id,
            slots: chapter
                .enemy_slots
                .iter()
                .map(|slot| first_met(&slot.base).then(|| slot.clone()))
                .collect(),
            boss: first_met(&chapter.boss).then(|| chapter.boss.clone()),
        })
        .collect()
}

/// The first chapter `type_id` is met in.
fn chapter_of<'a>(data: &'a GameData, type_id: &EnemyTypeId) -> &'a ChapterConfig {
    data.chapters
        .values()
        .find(|chapter| {
            chapter.boss == *type_id
                || chapter
                    .enemy_slots
                    .iter()
                    .any(|slot| slot.base == *type_id || slot.stronger == *type_id)
        })
        .unwrap_or_else(|| data.chapter(1))
}

/// What the gallery shows, and how far through it is.
#[derive(Resource)]
pub(super) struct Gallery {
    /// What it was asked to open on, until it has.
    asked: Option<Address>,
    /// Take pictures of it and quit, rather than show it in a window.
    shots: Option<reference::Shots>,
    pub(super) enemy: EnemyTypeId,
    armor: u8,
    pub(super) act: Act,
    /// The acts of the enemy on show.
    pub(super) acts: Vec<ActName>,
    pub(super) playing: bool,
    /// Which of `SPEEDS` it plays at.
    speed: usize,
    /// Which of `ZOOMS` it is seen at.
    zoom: usize,
    /// The middle of the two bodies as the take starts, in H.
    middle_h: Vec2,
    hitboxes: bool,
    /// The panels are put away.
    bare: bool,
    pub(super) track: Track,
    /// The take has to be set up again before anything else.
    pub(super) reset: bool,
    /// The frame to go to, however far it is.
    pub(super) seek: Option<usize>,
    /// Nothing is heard: the take is being measured, or gone through to get
    /// somewhere in it.
    muted: bool,
    /// What was asked for this frame, by key or by mouse.
    pub(super) orders: Vec<Order>,
    /// The panels no longer say what is on show.
    stale: bool,
    /// How long ago something was copied, in frames drawn.
    copied: Option<u16>,
    /// The mouse holds the playhead.
    scrubbing: bool,
    /// The keys pressed since the fight last went on, which it is to hear.
    pressed: Vec<KeyCode>,
}

impl Gallery {
    fn new(asked: Address, enemy: EnemyTypeId, shots: Option<reference::Shots>) -> Self {
        Self {
            asked: Some(asked),
            shots,
            enemy,
            armor: 0,
            act: Act::Appear,
            acts: Vec::new(),
            playing: true,
            speed: 0,
            zoom: 0,
            middle_h: Vec2::ZERO,
            hitboxes: false,
            bare: false,
            track: Track::default(),
            reset: false,
            seek: None,
            muted: false,
            orders: Vec::new(),
            stale: true,
            copied: None,
            scrubbing: false,
            pressed: Vec::new(),
        }
    }

    /// The player holds the controls, and the take has no end.
    fn live(&self) -> bool {
        matches!(self.act, Act::Fight(_))
    }

    /// Shows `act` of the enemy on show from its start.
    fn show(&mut self, act: Act) {
        self.act = act;
        self.track = Track::default();
        self.reset = true;
        self.seek = None;
        self.scrubbing = false;
        self.stale = true;
    }

    /// Shows another enemy, in its first act.
    fn cast(&mut self, enemy: EnemyTypeId, data: &GameData, sheets: &SpriteSheets) {
        self.acts = acts::acts_of(data, sheets, &enemy);
        self.enemy = enemy;
        let first = acts::first(&self.acts);
        self.show(first);
    }

    /// Goes to `frame` of the take, playing it again from its start when that
    /// is behind.
    fn go_to(&mut self, frame: usize) {
        let frame = frame.clamp(1, self.track.length().max(1));
        if frame < self.track.at {
            self.reset = true;
        }
        self.seek = Some(frame);
        self.playing = false;
        self.stale = true;
    }

    pub(super) fn act_name(&self) -> &str {
        self.acts
            .iter()
            .find(|named| named.act == self.act)
            .map_or("", |named| &named.name)
    }
}

/// Opens the gallery in place of the game's main menu.
pub struct GalleryPlugin {
    pub address: Address,
    /// Take pictures of it and quit.
    pub shots: bool,
    /// Leave the panels in those pictures.
    pub panels: bool,
    /// Open with what hits and what is hit outlined.
    pub hitboxes: bool,
}

impl GalleryPlugin {
    /// Whether the data knows whoever `address` names.
    pub fn check(address: &Address, data: &GameData) -> Result<(), String> {
        match &address.enemy {
            Some(enemy) if !data.enemies.types.contains_key(enemy) => Err(format!(
                "enemy {enemy} is not made; available enemies: {}",
                data.enemies
                    .by_category()
                    .into_iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
            _ => Ok(()),
        }
    }
}

impl Plugin for GalleryPlugin {
    fn build(&self, app: &mut App) {
        let data = app.world().resource::<GameData>();
        let enemy = self.address.enemy.clone().unwrap_or_else(|| {
            data.chapter(1)
                .enemy_on(crate::data::EnemySlot::Regular(0))
                .clone()
        });
        let shots = self.shots.then(|| reference::Shots::new(self.panels));
        app.insert_resource(Gallery {
            hitboxes: self.hitboxes,
            ..Gallery::new(self.address.clone(), enemy, shots)
        });
        clock::run_the_game_by_the_take(app);
        app.add_systems(
            PostStartup,
            (stage::open_the_gallery, reference::aim_at_a_picture).chain(),
        )
        .add_systems(
            PreUpdate,
            orders::take_the_keys.after(bevy::input::InputSystems),
        )
        .add_systems(
            PostUpdate,
            (
                stage::hush_the_music,
                track::hear_the_cues.before(audio::play_sound_queue),
                (stage::frame_the_act, camera::update_background_parallax)
                    .chain()
                    // The game put its own view back in `Update`: a projection
                    // worked out from that one would show for a picture.
                    .before(bevy::camera::CameraUpdateSystems)
                    .before(TransformSystems::Propagate),
            ),
        )
        .add_systems(
            clock::Panels,
            (
                interface::update_letterbox,
                ui_style::fit_the_interface,
                orders::take_the_clicks,
                orders::carry_out,
                reference::copy,
                panels::lay_out,
                panels::light_what_is_pointed_at,
                panels::show_the_hint,
                timeline::draw,
                stage::draw_the_hitboxes,
                // Bevy hands pictures over in `Update`, which a take standing
                // still never runs.
                bevy::render::view::screenshot::trigger_screenshots
                    .run_if(resource_exists::<bevy::render::view::screenshot::CapturedScreenshots>),
                reference::take_the_pictures,
            )
                .chain(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_names_who_what_and_when() {
        let address = |text: &str| text.parse::<Address>();
        let full = address("blade_unit+2/attack@0.35").expect("a full address");
        assert_eq!(full.enemy.as_deref(), Some("blade_unit"));
        assert_eq!(
            (full.armor, full.act.as_deref(), full.at_s),
            (2, Some("attack"), Some(0.35))
        );
        let bare = address("foreman").expect("an enemy alone");
        assert_eq!((bare.armor, bare.act, bare.at_s), (0, None, None));
        for wrong in ["", "Foreman", "foreman@soon", "foreman@-1", "foreman+9"] {
            assert!(address(wrong).is_err(), "{wrong:?} is no address");
        }
    }
}
