use std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
    ops::{Index, Range},
};

use serde::{Deserialize, Serialize};

use super::{HexColor, MoveSlot, WeaponId};

/// Every bonus a run may be offered or bought, and what they are drawn and
/// written with. The infusions, a kind of dust on a move, are not written
/// one by one in the data: each kind's numbers are written once, and a bonus
/// is made of them for every move (`BonusesFile`).
#[derive(Debug, Deserialize)]
#[serde(try_from = "BonusesFile")]
pub struct BonusesConfig {
    pub rarities: BonusRarities,
    pub families: FamilyColors,
    pub glossary: Vec<GlossaryTerm>,
    pub commands: Vec<CommandWord>,
    pub infusions: InfusionsConfig,
    pub bonuses: Vec<BonusConfig>,
}

/// `config/bonuses.yaml` as it is written: an infusion for every kind of
/// dust on every move still to be made, and every other bonus under its
/// family.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BonusesFile {
    rarities: BonusRarities,
    families: FamilyColors,
    glossary: Vec<GlossaryTerm>,
    commands: Vec<CommandWord>,
    infusions: InfusionsConfig,
    kind_upgrades: Vec<BonusEntry>,
    combos: Vec<BonusEntry>,
    weapon_upgrades: BTreeMap<WeaponId, Vec<BonusEntry>>,
    traits: Vec<BonusEntry>,
    techniques: Vec<BonusEntry>,
}

/// A bonus as its family's list writes it: what every family shares, and
/// the kinds a kind's upgrade or a combo is about.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BonusEntry {
    id: String,
    name: String,
    #[serde(default)]
    verb: Option<BonusVerb>,
    description: BonusText,
    #[serde(default)]
    effects: BTreeMap<String, BonusEffect>,
    rarities: BTreeMap<BonusRarity, BTreeMap<String, BonusEffect>>,
    #[serde(default)]
    requires: Vec<String>,
    #[serde(default)]
    demo: Option<GlossaryDemo>,
    /// A kind's upgrade: the kind it makes better.
    #[serde(default)]
    kind: Option<DustKind>,
    /// A combo: the two kinds meeting in it.
    #[serde(default)]
    kinds: Vec<DustKind>,
}

impl BonusEntry {
    /// The bonus it is, of `family`, refused if it writes what only another
    /// family's bonuses do.
    fn of(self, family: BonusFamily) -> Result<BonusConfig, String> {
        let kind = self.kind.is_some() == matches!(family, BonusFamily::KindUpgrade(_));
        let kinds = self.kinds.is_empty() != matches!(family, BonusFamily::Combo(..));
        let requires = self.requires.is_empty() || family == BonusFamily::Technique;
        if !(kind && kinds && requires) {
            return Err(format!(
                "the bonus {} writes `kind` only as a kind's upgrade, `kinds` only as a combo \
                 and `requires` only as a technique",
                self.id
            ));
        }
        Ok(BonusConfig {
            id: self.id,
            name: self.name,
            family,
            verb: self.verb,
            description: self.description,
            effects: self.effects,
            rarities: self.rarities,
            requires: self.requires,
            demo: self.demo,
        })
    }
}

impl TryFrom<BonusesFile> for BonusesConfig {
    type Error = String;

    fn try_from(file: BonusesFile) -> Result<Self, Self::Error> {
        let mut bonuses = Vec::new();
        for kind in DustKind::ALL {
            let config = &file.infusions.kinds[kind];
            if config.levels.len() != BonusRarity::ALL.len()
                || config.levels.iter().any(|level| {
                    kind.numbers()
                        .iter()
                        .any(|key| level.get(*key).is_none_or(|number| number.0 < 0.0))
                })
            {
                return Err(format!(
                    "{} needs {} at none below 0 for each of its {} levels",
                    config.name,
                    kind.numbers().join(", "),
                    BonusRarity::ALL.len()
                ));
            }
            for slot in MoveSlot::ALL {
                let words = &file.infusions.slots[slot];
                bonuses.push(BonusConfig {
                    id: format!("{}_{}", kind.key(), slot.key()),
                    name: format!("{}: {}", config.name, words.name),
                    family: BonusFamily::Infusion(kind, slot),
                    verb: Some(config.verb),
                    description: BonusText::try_from(
                        config.description.replace("{hit}", &words.hit),
                    )?,
                    effects: BTreeMap::new(),
                    rarities: BonusRarity::ALL
                        .into_iter()
                        .zip(config.levels.iter().cloned())
                        .collect(),
                    requires: Vec::new(),
                    demo: None,
                });
            }
        }
        for entry in file.kind_upgrades {
            let kind = entry
                .kind
                .ok_or_else(|| format!("the kind's upgrade {} names no `kind`", entry.id))?;
            bonuses.push(entry.of(BonusFamily::KindUpgrade(kind))?);
        }
        for entry in file.combos {
            let [first, second] = <[DustKind; 2]>::try_from(entry.kinds.as_slice())
                .ok()
                .filter(|[first, second]| first != second)
                .ok_or_else(|| format!("the combo {} needs two different `kinds`", entry.id))?;
            bonuses.push(entry.of(BonusFamily::Combo(first, second))?);
        }
        for (weapon, entries) in file.weapon_upgrades {
            for entry in entries {
                bonuses.push(entry.of(BonusFamily::WeaponUpgrade(weapon.clone()))?);
            }
        }
        for entry in file.traits {
            bonuses.push(entry.of(BonusFamily::Trait)?);
        }
        for entry in file.techniques {
            bonuses.push(entry.of(BonusFamily::Technique)?);
        }
        Ok(Self {
            rarities: file.rarities,
            families: file.families,
            glossary: file.glossary,
            commands: file.commands,
            infusions: file.infusions,
            bonuses,
        })
    }
}

/// The five families a room's offers are drawn from, and the techniques
/// the Hub's merchant sells.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum BonusFamily {
    /// A kind of dust on a move: its rarities are the kind's levels.
    Infusion(DustKind, MoveSlot),
    /// Makes a kind better on every move it is on, once the run holds it.
    KindUpgrade(DustKind),
    /// What two kinds do together on one enemy, once the run holds both.
    Combo(DustKind, DustKind),
    /// Deepens a weapon's signature move, for a run holding it.
    WeaponUpgrade(WeaponId),
    /// The hero's own: health, dust held, critical hits, getting about.
    Trait,
    /// Bought from the merchant, never offered.
    Technique,
}

/// The colour each family's cards are drawn in, where it is not a kind's
/// own.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FamilyColors {
    pub combo: HexColor,
    pub weapon: HexColor,
    pub traits: HexColor,
    pub technique: HexColor,
}

/// The three kinds of dust a move can be infused with, each using the dust
/// its own way: Fast spends a little often, Heavy a lot at once, and Eating
/// builds it over time.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DustKind {
    /// A hit jumps on to the enemies nearby.
    Fast,
    /// Knockback, stagger and armor broken.
    Heavy,
    /// Clings to the enemy and erodes it over time.
    Eating,
}

impl DustKind {
    pub(crate) const ALL: [Self; 3] = [Self::Fast, Self::Heavy, Self::Eating];

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Fast => "fast",
            Self::Heavy => "heavy",
            Self::Eating => "eating",
        }
    }

    /// The numbers each of its levels writes (`infusions` of
    /// `config/bonuses.yaml`).
    pub(crate) fn numbers(self) -> &'static [&'static str] {
        match self {
            Self::Fast => &["jumps", "jump_damage", "reach_h", "jump_cost"],
            Self::Heavy => &["cost", "knockback_h_s", "stagger_s", "armor_break"],
            Self::Eating => &["erode_dps", "erode_s", "dust_per_s"],
        }
    }
}

/// The kinds of dust and the moves they go on: what the infusions are made
/// of.
#[derive(Debug, Deserialize)]
pub struct InfusionsConfig {
    pub slots: InfusionSlots,
    pub kinds: DustKinds,
}

/// How each move is named on an infusion's card.
#[derive(Debug, Deserialize)]
pub struct InfusionSlots {
    pub attack: SlotWords,
    pub heavy: SlotWords,
    pub dash: SlotWords,
    pub slam: SlotWords,
    pub technique: SlotWords,
}

impl Index<MoveSlot> for InfusionSlots {
    type Output = SlotWords;

    fn index(&self, slot: MoveSlot) -> &Self::Output {
        match slot {
            MoveSlot::Attack => &self.attack,
            MoveSlot::Heavy => &self.heavy,
            MoveSlot::Dash => &self.dash,
            MoveSlot::Slam => &self.slam,
            MoveSlot::Technique => &self.technique,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SlotWords {
    /// After the kind's in the card's name: Fast Dust: Attack.
    pub name: String,
    /// What lands with the dust, written where a kind's description says
    /// `{hit}`.
    pub hit: String,
    /// The techniques of which the run must hold one before the move is
    /// offered a kind: none, for a move every run has.
    #[serde(default)]
    pub needs_one_of: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct DustKinds {
    pub fast: KindConfig,
    pub heavy: KindConfig,
    pub eating: KindConfig,
}

impl Index<DustKind> for DustKinds {
    type Output = KindConfig;

    fn index(&self, kind: DustKind) -> &Self::Output {
        match kind {
            DustKind::Fast => &self.fast,
            DustKind::Heavy => &self.heavy,
            DustKind::Eating => &self.eating,
        }
    }
}

/// A kind of dust: how its infusions are named and described, and the
/// numbers of each of its levels, 1 to 5.
#[derive(Debug, Deserialize)]
pub struct KindConfig {
    pub name: String,
    /// What its infusions, its upgrades, its damage numbers and its effects
    /// are drawn in.
    pub color: HexColor,
    pub verb: BonusVerb,
    pub description: String,
    pub levels: Vec<BTreeMap<String, BonusEffect>>,
}

impl KindConfig {
    /// A number of the kind at `level`, or 0 where it has none.
    pub(crate) fn effect(&self, level: BonusRarity, key: &str) -> f32 {
        self.levels
            .get(usize::from(level.level() - 1))
            .and_then(|effects| effects.get(key))
            .map_or(0.0, |effect| effect.0)
    }
}

/// A move a text names (Attack, Slam, Dash...), which the screen follows
/// with the keys or buttons that do it.
#[derive(Debug, Deserialize)]
pub struct CommandWord {
    /// What is looked for in a text: whole words, as they are written.
    pub words: Vec<String>,
    /// The actions pressed for it, by their names under `controls` of
    /// `config/gameplay.yaml`: one icon each, in this order.
    pub actions: Vec<String>,
}

/// A word bonus descriptions lean on, and what it means in the game.
#[derive(Debug, Deserialize)]
pub struct GlossaryTerm {
    pub term: String,
    /// What is looked for in a description: whole words, in lower case.
    pub words: Vec<String>,
    pub definition: String,
    /// The little scene played above the definition, showing what it says.
    pub demo: Option<GlossaryDemo>,
}

/// A short scene looping in a panel over a glossary term's box: sprite sheets
/// the game already plays, each shown for a stretch of the loop.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GlossaryDemo {
    /// How long the scene lasts before it starts over.
    pub loop_s: f32,
    /// The panel's pixels to a pixel of a sheet, for a layer giving none.
    pub scale: f32,
    /// Drawn in this order, the last on top.
    pub layers: Vec<DemoLayer>,
}

/// One sheet of a glossary demo.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DemoLayer {
    /// A key of the game's sprite sheets: `player_kick`, `vfx_dust_dash`.
    pub sheet: String,
    /// Where the middle of the frame's bottom edge stands, in the panel's
    /// pixels from the middle of its floor, up being positive.
    #[serde(default)]
    pub at_px: [f32; 2],
    /// How far it travels over its stretch, in the panel's pixels.
    #[serde(default)]
    pub move_px: [f32; 2],
    /// The panel's pixels to a pixel of the sheet; the demo's `scale` when
    /// left out.
    pub scale: Option<f32>,
    /// When in the loop it comes on.
    #[serde(default)]
    pub from_s: f32,
    /// How long it stays on; to the end of the loop when left out. A clip
    /// shorter than that loops, or holds its last frame when `once`.
    pub for_s: Option<f32>,
    #[serde(default)]
    pub once: bool,
    /// The one frame it shows the whole stretch, instead of playing.
    pub frame: Option<usize>,
    #[serde(default)]
    pub mirrored: bool,
    pub tint: Option<HexColor>,
}

/// One box of explanation for a bonus: a glossary term its description
/// uses, or another bonus it names.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Explanation<'a> {
    Term(&'a GlossaryTerm),
    Bonus(&'a BonusConfig),
}

/// Where `word` stands in `text` as a whole word, any case: neither letter
/// nor digit on either side of it. Lower-casing only ASCII keeps every byte
/// where it was, so what is found is where it stands in `text` itself.
struct WholeWord<'a>(&'a str);

impl WholeWord<'_> {
    fn all_in(&self, text: &str) -> Vec<Range<usize>> {
        Self::found(&text.to_ascii_lowercase(), &self.0.to_ascii_lowercase())
    }

    /// Where it stands written exactly as it is: a move named with a
    /// capital (Attack) and not the word in passing (an enemy's attack).
    fn exactly_in(&self, text: &str) -> Vec<Range<usize>> {
        Self::found(text, self.0)
    }

    fn found(text: &str, word: &str) -> Vec<Range<usize>> {
        let alone = |character: Option<char>| character.is_none_or(|c| !c.is_alphanumeric());
        text.match_indices(word)
            .map(|(at, _)| at..at + word.len())
            .filter(|at| {
                alone(
                    text.get(..at.start)
                        .and_then(|before| before.chars().next_back()),
                ) && alone(text.get(at.end..).and_then(|after| after.chars().next()))
            })
            .collect()
    }
}

impl BonusesConfig {
    pub(crate) fn bonus(&self, id: &str) -> Option<&BonusConfig> {
        self.bonuses.iter().find(|bonus| bonus.id == id)
    }

    /// The colour `bonus` is drawn in: its kind's, for an infusion or a
    /// kind's upgrade, else its family's.
    pub(crate) fn color(&self, bonus: &BonusConfig) -> HexColor {
        match bonus.family {
            BonusFamily::Infusion(kind, _) | BonusFamily::KindUpgrade(kind) => {
                self.infusions.kinds[kind].color
            }
            BonusFamily::Combo(..) => self.families.combo,
            BonusFamily::WeaponUpgrade(_) => self.families.weapon,
            BonusFamily::Trait => self.families.traits,
            BonusFamily::Technique => self.families.technique,
        }
    }

    /// The kind of dust the glossary's `term` explains, if it is one's.
    pub(crate) fn kind_of(&self, term: &GlossaryTerm) -> Option<DustKind> {
        DustKind::ALL
            .into_iter()
            .find(|kind| self.infusions.kinds[*kind].name == term.term)
    }

    /// Every place `text` names another bonus than `except`, in order and
    /// never overlapping: what a description writes in bold.
    pub(crate) fn mentions<'a>(
        &'a self,
        text: &str,
        except: &str,
    ) -> Vec<(Range<usize>, &'a BonusConfig)> {
        let mut found = self
            .bonuses
            .iter()
            .filter(|named| named.id != except)
            .flat_map(|named| {
                WholeWord(&named.name)
                    .all_in(text)
                    .into_iter()
                    .map(move |at| (at, named))
            })
            .collect::<Vec<_>>();
        // The longer name wins where two start together.
        found.sort_by_key(|(at, _)| (at.start, usize::MAX - at.end));
        let mut end = 0;
        found.retain(|(at, _)| {
            let clear = at.start >= end;
            if clear {
                end = at.end;
            }
            clear
        });
        found
    }

    /// The moves `text` names, each where it is first named and never
    /// overlapping (the longer wins: Dash Strike over Dash), in order.
    pub(crate) fn commands_in(&self, text: &str) -> Vec<(Range<usize>, &CommandWord)> {
        let mut found = self
            .commands
            .iter()
            .filter_map(|command| {
                command
                    .words
                    .iter()
                    .filter_map(|word| WholeWord(word).exactly_in(text).into_iter().next())
                    .min_by_key(|at| (at.start, usize::MAX - at.end))
                    .map(|at| (at, command))
            })
            .collect::<Vec<_>>();
        found.sort_by_key(|(at, _)| (at.start, usize::MAX - at.end));
        let mut end = 0;
        found.retain(|(at, _)| {
            let clear = at.start >= end;
            if clear {
                end = at.end;
            }
            clear
        });
        found
    }

    /// What the bonus `bonus`, at `rarity`, leans on, in the order it comes up
    /// in its description: the glossary terms it uses, a word belonging to
    /// the longest of them alone (Heavy Dust is neither Heavy nor Dust), then
    /// the other bonuses it names. An infusion is first explained by its own
    /// name: its kind of dust, and its move.
    pub(crate) fn explain(&self, bonus: &BonusConfig, rarity: BonusRarity) -> Vec<Explanation<'_>> {
        let description = bonus.describe(rarity);
        let text = if bonus.infusion().is_some() {
            format!("{}. {description}", bonus.name)
        } else {
            description
        };
        let mut terms = self
            .glossary
            .iter()
            .enumerate()
            .flat_map(|(index, term)| {
                term.words
                    .iter()
                    .flat_map(|word| WholeWord(word).all_in(&text))
                    .map(move |at| (at, index, Explanation::Term(term)))
            })
            .collect::<Vec<_>>();
        terms.sort_by_key(|(at, ..)| (at.start, usize::MAX - at.end));
        let mut end = 0;
        let mut used = Vec::new();
        terms.retain(|(at, index, _)| {
            let clear = at.start >= end;
            if clear {
                end = at.end;
            }
            let first = clear && !used.contains(index);
            if first {
                used.push(*index);
            }
            first
        });
        let mut found = terms
            .into_iter()
            .map(|(at, _, term)| (at.start, term))
            .collect::<Vec<_>>();
        let mut named = Vec::new();
        for (at, other) in self.mentions(&text, &bonus.id) {
            if !named.contains(&other.id) {
                named.push(other.id.clone());
                found.push((at.start, Explanation::Bonus(other)));
            }
        }
        found.sort_by_key(|(at, _)| *at);
        found
            .into_iter()
            .map(|(_, explanation)| explanation)
            .collect()
    }
}

/// What a bonus does with the hero's dust: how it fills, what holding it
/// does, or what spending it does. The bonus screen and the build
/// window tag a bonus with it.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BonusVerb {
    Gain,
    Hold,
    Spend,
}

impl Display for BonusVerb {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Gain => "gain",
            Self::Hold => "hold",
            Self::Spend => "spend",
        })
    }
}

/// What each rarity is worth: the colour the bonus screen paints a bonus of
/// that rarity, and how heavily it weighs in the draw against the others.
#[derive(Debug, Deserialize)]
pub struct BonusRarities {
    pub common: BonusRarityConfig,
    pub uncommon: BonusRarityConfig,
    pub rare: BonusRarityConfig,
    pub epic: BonusRarityConfig,
    pub legendary: BonusRarityConfig,
}

impl Index<BonusRarity> for BonusRarities {
    type Output = BonusRarityConfig;

    fn index(&self, rarity: BonusRarity) -> &Self::Output {
        match rarity {
            BonusRarity::Common => &self.common,
            BonusRarity::Uncommon => &self.uncommon,
            BonusRarity::Rare => &self.rare,
            BonusRarity::Epic => &self.epic,
            BonusRarity::Legendary => &self.legendary,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct BonusRarityConfig {
    pub color: HexColor,
    /// How often a bonus at this rarity is drawn, against the weights of the
    /// other bonuses (and rarities) still on offer.
    pub weight: u32,
}

/// How rare a bonus is drawn, which is what its colour says and what its
/// numbers are: a bonus comes at one or several rarities, each its own
/// version of it.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BonusRarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl BonusRarity {
    pub(crate) const ALL: [Self; 5] = [
        Self::Common,
        Self::Uncommon,
        Self::Rare,
        Self::Epic,
        Self::Legendary,
    ];

    /// The level an infusion of this rarity is, or starts at: 1 for a
    /// common, 5 for a legendary.
    pub(crate) fn level(self) -> u8 {
        self as u8 + 1
    }

    /// The rarity one level up, legendary being the last.
    pub(crate) fn raised(self) -> Self {
        Self::ALL
            .get(usize::from(self.level()))
            .copied()
            .unwrap_or(Self::Legendary)
    }
}

impl Display for BonusRarity {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Common => "common",
            Self::Uncommon => "uncommon",
            Self::Rare => "rare",
            Self::Epic => "epic",
            Self::Legendary => "legendary",
        })
    }
}

/// A bonus of the pool, as the game reads it.
#[derive(Debug)]
pub struct BonusConfig {
    pub id: String,
    pub name: String,
    pub family: BonusFamily,
    /// What it does with the dust, if anything.
    pub verb: Option<BonusVerb>,
    /// What the bonus does, its numbers written in from the version taken
    /// (see `BonusText`).
    pub description: BonusText,
    /// The effects every version of the bonus shares.
    pub effects: BTreeMap<String, BonusEffect>,
    /// Each rarity the bonus can be drawn at, and the effects that version
    /// has on top of (or in place of) the shared ones.
    pub rarities: BTreeMap<BonusRarity, BTreeMap<String, BonusEffect>>,
    /// The techniques the merchant must have sold before this one: what an
    /// upgrade builds on.
    pub requires: Vec<String>,
    /// The little scene played at the bottom right while the bonus is
    /// under the focus, or named by the one that is, showing what it does.
    pub demo: Option<GlossaryDemo>,
}

impl BonusConfig {
    /// The kind of dust it puts on a move, and the move, for an infusion.
    pub(crate) fn infusion(&self) -> Option<(DustKind, MoveSlot)> {
        match self.family {
            BonusFamily::Infusion(kind, slot) => Some((kind, slot)),
            _ => None,
        }
    }

    /// An effect of the version at `rarity`: its own, else the shared one.
    pub(crate) fn effect(&self, rarity: BonusRarity, key: &str) -> Option<f32> {
        self.rarities
            .get(&rarity)
            .and_then(|own| own.get(key))
            .or_else(|| self.effects.get(key))
            .map(|effect| effect.0)
    }

    /// The description of the version at `rarity`, its numbers written in,
    /// and the clauses of effects that version has.
    pub(crate) fn describe(&self, rarity: BonusRarity) -> String {
        self.write(&self.description.0, rarity)
    }

    fn write(&self, pieces: &[TextPiece], rarity: BonusRarity) -> String {
        pieces
            .iter()
            .map(|piece| match piece {
                TextPiece::Words(words) => words.clone(),
                TextPiece::Value { effect, shown } => self
                    .effect(rarity, effect)
                    .map(|value| shown.write(value))
                    .unwrap_or_default(),
                TextPiece::Clause { effect, pieces } => {
                    if self.effect(rarity, effect).is_some() {
                        self.write(pieces, rarity)
                    } else {
                        String::new()
                    }
                }
            })
            .collect()
    }
}

/// A bonus effect's number: finite, whatever it tunes.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(try_from = "f64")]
pub struct BonusEffect(f32);

impl TryFrom<f64> for BonusEffect {
    type Error = &'static str;

    fn try_from(value: f64) -> Result<Self, Self::Error> {
        let number = value as f32;
        if !number.is_finite() {
            return Err("bonus effects must be finite numbers");
        }
        Ok(Self(number))
    }
}

/// A description with the numbers of a version left open: `{effect}` writes
/// the effect as it is, `{effect:%}` as a share (0.04 is 4%), `{effect:+%}`
/// as what a multiplier adds (1.2 is 20%), `{effect:-%}` as what it takes
/// away (0.9 is 10%). `[effect: words]` writes the words only for a version
/// that has `effect`: what a rarer version adds.
#[derive(Debug, Deserialize)]
#[serde(try_from = "String")]
pub struct BonusText(Vec<TextPiece>);

#[derive(Debug)]
enum TextPiece {
    Words(String),
    Value {
        effect: String,
        shown: Shown,
    },
    Clause {
        effect: String,
        pieces: Vec<TextPiece>,
    },
}

#[derive(Debug, Clone, Copy)]
enum Shown {
    Plain,
    Share,
    Increase,
    Decrease,
}

impl Shown {
    fn write(self, value: f32) -> String {
        let (number, unit) = match self {
            Self::Plain => (value, ""),
            Self::Share => (value * 100.0, "%"),
            Self::Increase => ((value - 1.0) * 100.0, "%"),
            Self::Decrease => ((1.0 - value) * 100.0, "%"),
        };
        let written = format!("{number:.2}");
        let written = written.trim_end_matches('0').trim_end_matches('.');
        format!("{written}{unit}")
    }
}

impl TryFrom<String> for BonusText {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let mut pieces = Vec::new();
        let mut rest = text.as_str();
        while let Some((before, opened)) = rest.split_once('[') {
            let (inside, after) = opened
                .split_once(']')
                .ok_or_else(|| format!("an unclosed [ in the bonus description {text:?}"))?;
            let (effect, words) = inside.split_once(':').ok_or_else(|| {
                format!("the clause [{inside}] of {text:?} names no effect before a colon")
            })?;
            if effect.is_empty() || effect.contains(char::is_whitespace) {
                return Err(format!("the clause [{inside}] of {text:?} names no effect"));
            }
            pieces.extend(Self::values(before, &text)?);
            pieces.push(TextPiece::Clause {
                effect: effect.to_owned(),
                pieces: Self::values(words, &text)?,
            });
            rest = after;
        }
        pieces.extend(Self::values(rest, &text)?);
        Ok(Self(pieces))
    }
}

impl BonusText {
    /// The words and numbers of a stretch of `text` with no clause in it.
    fn values(stretch: &str, text: &str) -> Result<Vec<TextPiece>, String> {
        let mut pieces = Vec::new();
        let mut rest = stretch;
        while let Some((words, opened)) = rest.split_once('{') {
            if !words.is_empty() {
                pieces.push(TextPiece::Words(words.to_owned()));
            }
            let (inside, after) = opened
                .split_once('}')
                .ok_or_else(|| format!("an unclosed {{ in the bonus description {text:?}"))?;
            let (effect, shown) = match inside.split_once(':') {
                None => (inside, Shown::Plain),
                Some((effect, "%")) => (effect, Shown::Share),
                Some((effect, "+%")) => (effect, Shown::Increase),
                Some((effect, "-%")) => (effect, Shown::Decrease),
                Some((_, format)) => {
                    return Err(format!(
                        "the bonus description {text:?} writes a number as {format:?}, \
                         which is none of %, +% or -%"
                    ));
                }
            };
            if effect.is_empty() {
                return Err(format!("an empty {{}} in the bonus description {text:?}"));
            }
            pieces.push(TextPiece::Value {
                effect: effect.to_owned(),
                shown,
            });
            rest = after;
        }
        if !rest.is_empty() {
            pieces.push(TextPiece::Words(rest.to_owned()));
        }
        Ok(pieces)
    }

    /// The effects the description writes in, each with the effect of the
    /// clause it stands in, if any: a version has to have it only where it
    /// has that one.
    pub(crate) fn effects(&self) -> Vec<(Option<&str>, &str)> {
        self.0
            .iter()
            .flat_map(|piece| match piece {
                TextPiece::Value { effect, .. } => vec![(None, effect.as_str())],
                TextPiece::Clause { effect, pieces } => pieces
                    .iter()
                    .filter_map(|inner| match inner {
                        TextPiece::Value { effect: value, .. } => {
                            Some((Some(effect.as_str()), value.as_str()))
                        }
                        _ => None,
                    })
                    .collect(),
                TextPiece::Words(_) => Vec::new(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::GameData;
    use std::path::Path;

    #[test]
    fn a_bonus_is_explained_by_the_words_and_bonuses_its_description_names() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let titles = |id: &str| {
            let bonus = data.bonuses.bonus(id).expect("the bonus is in the pool");
            let rarity = *bonus.rarities.keys().next().expect("a version");
            data.bonuses
                .explain(bonus, rarity)
                .into_iter()
                .map(|explanation| match explanation {
                    Explanation::Term(term) => term.term.clone(),
                    Explanation::Bonus(named) => named.name.clone(),
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            titles("eating_attack"),
            ["Eating Dust", "Attack", "Dust", "Erode"],
            "an infusion is explained by its kind and its move first"
        );
        assert_eq!(
            titles("heavy_heavy").get(..2),
            Some(&["Heavy Dust".to_owned(), "Heavy".to_owned()][..]),
            "the kind is not mistaken for the move"
        );
        assert_eq!(
            titles("double_grab"),
            ["Grab"],
            "a technique is explained by its own bonus"
        );
        assert_eq!(
            titles("crumble"),
            ["Combo", "Heavy Dust", "Erode"],
            "a word of a term explains it, where it stands"
        );
    }

    #[test]
    fn an_infusion_is_made_for_every_kind_on_every_move_its_levels_its_rarities() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        for kind in DustKind::ALL {
            for slot in MoveSlot::ALL {
                let id = format!("{}_{}", kind.key(), slot.key());
                let bonus = data.bonuses.bonus(&id).expect("every infusion is made");
                assert_eq!(bonus.family, BonusFamily::Infusion(kind, slot));
                assert_eq!(bonus.rarities.len(), 5, "{id} comes at every level");
            }
        }
        let fast = data.bonuses.bonus("fast_dash").expect("in the pool");
        assert_eq!(fast.name, "Fast Dust: Dash");
        assert_eq!(
            fast.describe(BonusRarity::Common),
            "Each enemy you Dash through jumps on to the enemies nearby, one after another, for \
             5 damage each. Jumps: 1, each spending 2 Dust."
        );
        assert_eq!(
            fast.effect(BonusRarity::Legendary, "jumps"),
            Some(
                data.bonuses
                    .infusions
                    .kinds
                    .fast
                    .effect(BonusRarity::Legendary, "jumps")
            ),
            "a rarity is a level"
        );
    }

    #[test]
    fn every_bonus_is_read_into_the_family_its_list_names() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let family = |id: &str| data.bonuses.bonus(id).expect("in the pool").family.clone();
        assert_eq!(
            family("gnawing"),
            BonusFamily::KindUpgrade(DustKind::Eating)
        );
        assert_eq!(
            family("battering"),
            BonusFamily::Combo(DustKind::Fast, DustKind::Heavy)
        );
        assert_eq!(
            family("riposte"),
            BonusFamily::WeaponUpgrade("sword".parse().expect("a weapon"))
        );
        assert_eq!(family("fleet"), BonusFamily::Trait);
        assert_eq!(family("ricochet"), BonusFamily::Technique);
        for weapon in data.weapons.weapons.keys() {
            assert!(
                data.bonuses
                    .bonuses
                    .iter()
                    .any(|bonus| bonus.family == BonusFamily::WeaponUpgrade(weapon.clone())),
                "every weapon has upgrades: {weapon}"
            );
        }
    }

    #[test]
    fn each_version_writes_its_own_numbers_into_the_description() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let vigor = data.bonuses.bonus("vigor").expect("in the pool");
        assert_eq!(
            vigor.describe(BonusRarity::Common),
            "Gain 5 max health for the rest of the run."
        );
        assert_eq!(
            vigor.describe(BonusRarity::Legendary),
            "Gain 20 max health for the rest of the run."
        );
        let heft = data.bonuses.bonus("heft").expect("in the pool");
        assert_eq!(
            heft.describe(BonusRarity::Rare),
            "Axe: your cleave charges 25% sooner."
        );
        let second_wind = data.bonuses.bonus("second_wind").expect("in the pool");
        assert_eq!(
            second_wind.describe(BonusRarity::Common),
            "Dashing through an attack gives 30% more Dust."
        );
        assert_eq!(
            second_wind.describe(BonusRarity::Rare),
            "Dashing through an attack gives 50% more Dust. It gives your dash back at once."
        );
        let crumble = data.bonuses.bonus("crumble").expect("in the pool");
        assert_eq!(
            crumble.effect(BonusRarity::Epic, "crumble_multiplier"),
            Some(1.5),
            "a shared effect holds for every version"
        );
    }

    #[test]
    fn a_description_marks_every_other_bonus_it_names() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let text = "Quicksilver and Bedrock together: Bedrock shoves.";
        let named = data
            .bonuses
            .mentions(text, "dense")
            .into_iter()
            .map(|(at, bonus)| (text.get(at).unwrap_or_default(), bonus.id.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(
            named,
            [
                ("Quicksilver", "quicksilver"),
                ("Bedrock", "bedrock"),
                ("Bedrock", "bedrock"),
            ]
        );
        assert!(
            data.bonuses.mentions(text, "quicksilver").len() == 2,
            "a bonus is not marked in its own description"
        );
    }
}
