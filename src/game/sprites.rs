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
            "blade_unit" => "blade_unit_idle",
            "rifle_unit" => "rifle_unit_idle",
            "heavy_unit" => "heavy_unit_idle",
            "welder_unit" => "welder_unit_idle",
            "dark_blade_unit" => "dark_blade_unit_idle",
            "dark_rifle_unit" => "dark_rifle_unit_idle",
            "dark_heavy_unit" => "dark_heavy_unit_idle",
            "dark_welder_unit" => "dark_welder_unit_idle",
            "abomination" => "abomination_idle",
            "belfry" => "belfry_idle",
            "catto" => "catto_idle",
            "mad_ghost" => "mad_ghost_idle",
            "mage" => "mage_idle",
            "dark_abomination" => "dark_abomination_idle",
            "dark_catto" => "dark_catto_idle",
            "dark_mad_ghost" => "dark_mad_ghost_idle",
            "dark_mage" => "dark_mage_idle",
            "foreman" => "foreman_idle",
            "crimson_duelist" => "crimson_duelist_idle",
            "chain_reaper" => "chain_reaper_idle",
            "hooded_warden" => "hooded_warden_idle",
            "reed_stilt" => "reed_stilt_idle",
            "dark_crimson_duelist" => "dark_crimson_duelist_idle",
            "dark_hooded_warden" => "dark_hooded_warden_idle",
            "dark_reed_stilt" => "dark_reed_stilt_idle",
            "dark_chain_reaper" => "dark_chain_reaper_idle",
            "drowned_bell" => "drowned_bell_idle",
            // Chapter 4, the Cobalt Quarry.
            "knapper" => "knapper_idle",
            "anvil" => "anvil_idle",
            "geode" => "geode_idle",
            "splinter" => "splinter_idle",
            "lode" => "lode_idle",
            "ember_knapper" => "ember_knapper_idle",
            "ember_anvil" => "ember_anvil_idle",
            "ember_geode" => "ember_geode_idle",
            "ember_splinter" => "ember_splinter_idle",
            // Chapter 5, the Glass Dunes.
            "burrower" => "burrower_idle",
            "scarab" => "scarab_idle",
            "heliograph" => "heliograph_idle",
            "lancer" => "lancer_idle",
            "glass_serpent" => "glass_serpent_idle",
            "amethyst_burrower" => "amethyst_burrower_idle",
            "amethyst_scarab" => "amethyst_scarab_idle",
            "amethyst_heliograph" => "amethyst_heliograph_idle",
            "amethyst_lancer" => "amethyst_lancer_idle",
            // Chapter 6, paper.
            "inkclaw" => "inkclaw_idle",
            "inkwing" => "inkwing_idle",
            "scribe" => "scribe_idle",
            "vermilion_inkclaw" => "vermilion_inkclaw_idle",
            "vermilion_inkwing" => "vermilion_inkwing_idle",
            "vermilion_scribe" => "vermilion_scribe_idle",
            "coilback" => "coilback_idle",
            "puffskull" => "puffskull_idle",
            "splitjaw" => "splitjaw_idle",
            "bellows_snail" => "bellows_snail_idle",
            "greater_coilback" => "greater_coilback_idle",
            "greater_puffskull" => "greater_puffskull_idle",
            "greater_splitjaw" => "greater_splitjaw_idle",
            "greater_bellows_snail" => "greater_bellows_snail_idle",
            // Chapter 8, Bloom.
            "ash_hare" => "ash_hare_idle",
            "elder_ash_hare" => "elder_ash_hare_idle",
            "ash_censer" => "ash_censer_idle",
            "elder_ash_censer" => "elder_ash_censer_idle",
            "shrineback" => "shrineback_idle",
            "elder_shrineback" => "elder_shrineback_idle",
            "gravebough" => "gravebough_idle",
            "elder_gravebough" => "elder_gravebough_idle",
            // Chapter 9, the Mirror.
            "glint" => "glint_idle",
            "silvered_glint" => "silvered_glint_idle",
            "lensbearer" => "lensbearer_idle",
            "silvered_lensbearer" => "silvered_lensbearer_idle",
            "quickmere" => "quickmere_idle",
            "silvered_quickmere" => "silvered_quickmere_idle",
            "framewarden" => "framewarden_idle",
            "silvered_framewarden" => "silvered_framewarden_idle",
            "sovereign" => "sovereign_idle",
            // The training targets (`training.rs`).
            "sparring_post" => "sparring_post_idle",
            "hanged_hull" => "hanged_hull_idle",
            _ => "blade_unit_idle",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// One left out of the list would come in as a scrap of the blade unit,
    /// standing at its height.
    #[test]
    fn every_enemy_stands_idle_in_its_own_sheet() {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&asset_root).expect("the game data should be valid");
        let borrowed = data
            .enemies
            .types
            .keys()
            .filter(|type_id| type_id.idle_sheet() != format!("{type_id}_idle"))
            .collect::<Vec<_>>();
        assert!(borrowed.is_empty(), "in another's sheet: {borrowed:?}");
    }
}
