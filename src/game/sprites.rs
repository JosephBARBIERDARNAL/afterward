//! Sprite-sheet animation shared by the player, enemies, and the boss.

use super::*;

#[derive(Resource, Default)]
pub(crate) struct SpriteSheets(pub(crate) BTreeMap<String, SpriteSheet>);

#[derive(Clone)]
pub(crate) struct SpriteSheet {
    pub(crate) image: Handle<Image>,
    pub(crate) layout: Handle<TextureAtlasLayout>,
    pub(crate) frame_size: Vec2,
    pub(crate) frames: usize,
    pub(crate) fps: f32,
}

#[derive(Component)]
pub(crate) struct AnimatedSprite {
    pub(crate) sheet: String,
    pub(crate) frame: usize,
    pub(crate) frames: usize,
    pub(crate) timer: Timer,
    pub(crate) looping: bool,
}

impl AnimatedSprite {
    /// Shows `frame` of the clip in hand and holds it there, for a clip
    /// whose frames are spread over a window rather than played at the
    /// sheet's own pace. Left alone afterwards, the clip plays on from it.
    pub(crate) fn hold_frame(&mut self, sprite: &mut Sprite, frame: usize) {
        self.frame = frame.min(self.frames.saturating_sub(1));
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = self.frame;
        }
        self.timer.reset();
    }
}

#[derive(Debug)]
pub(crate) struct SpriteSheetSpec {
    pub(crate) key: String,
    pub(crate) path: String,
    pub(crate) frame_width: u32,
    pub(crate) frame_height: u32,
    pub(crate) frames: usize,
    pub(crate) fps: f32,
    /// Grid cell (column, row) of the clip's first frame within its sheet.
    pub(crate) first_cell: UVec2,
}

pub(crate) fn set_animation(
    sprite: &mut Sprite,
    animation: &mut AnimatedSprite,
    sheets: &SpriteSheets,
    key: &str,
    looping: bool,
) {
    if animation.sheet == key {
        return;
    }
    let Some(sheet) = sheets.0.get(key) else {
        return;
    };
    sprite.image = sheet.image.clone();
    sprite.texture_atlas = Some(TextureAtlas {
        layout: sheet.layout.clone(),
        index: 0,
    });
    animation.sheet = key.to_string();
    animation.frame = 0;
    animation.frames = sheet.frames;
    animation.looping = looping;
    animation.timer = Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating);
}

impl EnemyTypeId {
    pub(crate) fn idle_sheet(&self) -> &'static str {
        match &**self {
            "blade_unit" => "enemy_swordsman_idle",
            "rifle_unit" => "enemy_infantry_idle",
            "heavy_unit" => "enemy_destroyer_idle",
            "dark_blade_unit" => "enemy_dark_swordsman_idle",
            "dark_rifle_unit" => "enemy_dark_infantry_idle",
            "dark_heavy_unit" => "enemy_dark_destroyer_idle",
            // How it stands before it has noticed anyone, its sword not yet
            // drawn; once it has, it idles in `black_knight_idle`.
            "black_knight" => "black_knight_unarmed_idle",
            "abomination" => "abomination_idle",
            "catto" => "catto_idle",
            "mad_ghost" => "mad_ghost_idle",
            "mage" => "mage_idle",
            "abomination_rust" => "abomination_rust_idle",
            "abomination_gold" => "abomination_gold_idle",
            "abomination_purple" => "abomination_purple_idle",
            "mage_rust" => "mage_rust_idle",
            "mage_gold" => "mage_gold_idle",
            "mage_purple" => "mage_purple_idle",
            "catto_rust" => "catto_rust_idle",
            "catto_gold" => "catto_gold_idle",
            "catto_purple" => "catto_purple_idle",
            "mad_ghost_rust" => "mad_ghost_rust_idle",
            "mad_ghost_gold" => "mad_ghost_gold_idle",
            "mad_ghost_purple" => "mad_ghost_purple_idle",
            "eye_beast" => "eye_beast_idle",
            "sci_fi_walker" => "sci_fi_walker_idle",
            "sci_fi_orb" => "sci_fi_orb_idle",
            "sci_fi_drone" => "sci_fi_drone_idle",
            "foreman" => "foreman_idle",
            "horned_brute" => "horned_brute_idle",
            "wetlands_boss" => "wetlands_boss_idle",
            "hallokin" => "hallokin_idle",
            "blind_huntress" => "blind_huntress_idle",
            // Its sword trailing until it notices someone.
            "crimson_duelist" => "crimson_duelist_unarmed_idle",
            "glyph_gunner" => "glyph_gunner_idle",
            "moon_blade" => "moon_blade_idle",
            "antler_wisp" => "antler_wisp_idle",
            // Its sword put away until it notices someone, as the knight's.
            "jade_swordsman" => "jade_swordsman_unarmed_idle",
            "shadeflit" => "shadeflit_idle",
            "hooded_warden" => "hooded_warden_idle",
            _ => "enemy_swordsman_idle",
        }
    }
}
