//! The marks standing for the run's build on the bonus screen, in the build
//! window and on the HUD, always the same ones: a small glyph (`art/ui/marks/`)
//! for each move, each weapon and each family of bonuses, tinted in its kind
//! of dust's colour or its family's, and an infusion's level as ticks.

use super::*;
use crate::{data::WeaponId, game::ui_style::load_pixel_art};

/// The glyphs' side, in image pixels: they are drawn at whole multiples.
const GLYPH_PX: f32 = 12.0;

/// Glyphs side by side, drawn again whenever they change.
#[derive(Component, Clone, Default, PartialEq)]
#[require(Node)]
pub(super) struct Marks {
    /// The path of each glyph, and its tint.
    glyphs: Vec<(String, Color)>,
    /// How many times its own pixels each is drawn.
    scale: f32,
}

impl Marks {
    /// The mark of a move, in the colour of what it holds.
    pub(super) fn of_move(slot: MoveSlot, color: Color, scale: f32) -> Self {
        Self {
            glyphs: vec![(format!("ui/marks/{}.png", slot.key()), color)],
            scale,
        }
    }

    pub(super) fn of_weapon(data: &GameData, weapon: &WeaponId, scale: f32) -> Self {
        Self {
            glyphs: vec![(
                format!("ui/marks/weapons/{weapon}.png"),
                data.bonuses.families.weapon.into(),
            )],
            scale,
        }
    }

    /// The mark of a bonus: an infusion's move in its kind's colour, a mote
    /// for a kind's upgrade, one of each kind for a combo, the weapon for
    /// its upgrade, the hero for a trait.
    pub(super) fn of_bonus(data: &GameData, bonus: &BonusConfig, scale: f32) -> Self {
        let mote = |kind: DustKind| {
            (
                String::from("ui/marks/dust.png"),
                Color::from(data.bonuses.infusions.kinds[kind].color),
            )
        };
        let color = Color::from(data.bonuses.color(bonus));
        let glyphs = match &bonus.family {
            BonusFamily::Infusion(_, slot) => return Self::of_move(*slot, color, scale),
            BonusFamily::WeaponUpgrade(weapon) => return Self::of_weapon(data, weapon, scale),
            BonusFamily::Technique => return Self::of_move(MoveSlot::Technique, color, scale),
            BonusFamily::KindUpgrade(kind) => vec![mote(*kind)],
            BonusFamily::Combo(first, second) => vec![mote(*first), mote(*second)],
            BonusFamily::Trait => vec![(String::from("ui/marks/trait.png"), color)],
        };
        Self { glyphs, scale }
    }
}

pub(super) fn draw_the_marks(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut marks: Query<(Entity, &Marks, &mut Node), Changed<Marks>>,
) {
    for (entity, marks, mut node) in &mut marks {
        node.flex_shrink = 0.0;
        commands
            .entity(entity)
            .despawn_children()
            .with_children(|row| {
                for (path, color) in &marks.glyphs {
                    row.spawn((
                        Node {
                            width: px(GLYPH_PX * marks.scale),
                            height: px(GLYPH_PX * marks.scale),
                            ..default()
                        },
                        ImageNode::new(load_pixel_art(&asset_server, path.clone()))
                            .with_color(*color),
                        Pickable::IGNORE,
                    ));
                }
            });
    }
}

/// An infusion's level, a tick for each of the five: those held in its
/// kind's colour, those a card would add to them in white.
#[derive(Component, Clone, Copy, Default, PartialEq)]
#[require(Node)]
pub(super) struct LevelTicks {
    pub(super) held: u8,
    pub(super) gained: u8,
    pub(super) color: Color,
    pub(super) tick_px: Vec2,
}

const TICK_GAP_PX: f32 = 2.0;
const TICK_EMPTY: Color = Color::srgba(0.4, 0.38, 0.5, 0.45);

pub(super) fn draw_the_level_ticks(
    mut commands: Commands,
    mut ticks: Query<(Entity, &LevelTicks, &mut Node), Changed<LevelTicks>>,
) {
    for (entity, ticks, mut node) in &mut ticks {
        node.column_gap = px(TICK_GAP_PX);
        node.flex_shrink = 0.0;
        commands
            .entity(entity)
            .despawn_children()
            .with_children(|row| {
                for level in BonusRarity::ALL.map(BonusRarity::level) {
                    let color = if level <= ticks.held {
                        ticks.color
                    } else if level <= ticks.held + ticks.gained {
                        Color::WHITE
                    } else {
                        TICK_EMPTY
                    };
                    row.spawn((
                        Node {
                            width: px(ticks.tick_px.x),
                            height: px(ticks.tick_px.y),
                            ..default()
                        },
                        BackgroundColor(color),
                        Pickable::IGNORE,
                    ));
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn every_bonus_move_and_weapon_has_its_glyph_drawn() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&assets).expect("the game data should be valid");
        let bonuses = data
            .bonuses
            .bonuses
            .iter()
            .map(|bonus| Marks::of_bonus(&data, bonus, 1.0));
        let weapons = data
            .weapons
            .weapons
            .keys()
            .map(|weapon| Marks::of_weapon(&data, weapon, 1.0));
        for (path, _) in bonuses.chain(weapons).flat_map(|marks| marks.glyphs) {
            assert!(assets.join(&path).is_file(), "{path} is missing");
        }
    }
}
