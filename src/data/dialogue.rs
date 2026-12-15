//! What is said in the Hub (`config/dialogue.yaml`): the merchant's
//! conversations, the hero's few words, and how fast a line comes out
//! (`game/dialogue.rs` plays them).

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use super::{InvalidGameData, RoomConfig};

#[derive(Debug, Deserialize)]
pub struct DialogueConfig {
    /// How many letters of a line come out a second.
    pub letters_per_s: f32,
    /// The most lines one conversation says, the hero's included.
    pub max_lines: usize,
    /// The only words the hero ever says.
    pub hero_words: Vec<String>,
    /// How many lines said lately a line's variants steer clear of.
    pub recent_lines: usize,
    pub merchant: MerchantTalk,
}

#[derive(Debug, Deserialize)]
pub struct MerchantTalk {
    /// Said as the hero selects Trade: the first, in order, whose `when`
    /// holds and that has not been heard.
    pub conversations: Vec<Conversation>,
    /// Said on Interact while the hero has brought nothing back, so has
    /// nothing to trade: one conversation a time, in order, each once.
    pub empty_handed: Vec<Vec<Line>>,
    /// Said of where the last run died, before anything else.
    pub losses: Losses,
}

/// What the merchant says of a run that died: in a boss room or another
/// room, of the chapter it died in. A chapter without its own lines takes
/// the shared ones.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Losses {
    pub room: LossTalk,
    pub boss: LossTalk,
    #[serde(default)]
    pub chapters: BTreeMap<u8, ChapterLosses>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ChapterLosses {
    pub room: Option<LossTalk>,
    pub boss: Option<LossTalk>,
}

/// The lines for one place to die: `first` the first time, then each of
/// `again` once, in order, then nothing.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LossTalk {
    pub first: Vec<Line>,
    #[serde(default)]
    pub again: Vec<Vec<Line>>,
}

impl Losses {
    /// What is said of the `count`th death, counted from 1, in chapter
    /// `chapter`'s boss room or in another of its rooms.
    pub(crate) fn said_of(&self, chapter: u8, boss: bool, count: u32) -> Option<&[Line]> {
        let own = self.chapters.get(&chapter);
        let talk = if boss {
            own.and_then(|own| own.boss.as_ref()).unwrap_or(&self.boss)
        } else {
            own.and_then(|own| own.room.as_ref()).unwrap_or(&self.room)
        };
        match count {
            0 => None,
            1 => Some(&talk.first),
            _ => talk
                .again
                .get(usize::try_from(count - 2).ok()?)
                .map(Vec::as_slice),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Conversation {
    /// Saved once it is heard, so it is never said again.
    pub id: String,
    #[serde(default)]
    pub when: When,
    pub lines: Vec<Line>,
}

/// What must hold for a conversation to be due: every condition given.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct When {
    /// At least this many runs have died. Of the conversations keyed to
    /// deaths, only the one with the highest count reached is due, so an
    /// old one never comes late.
    pub deaths: Option<u32>,
    /// This chapter's boss has gone down.
    pub chapter_cleared: Option<u16>,
    /// The hero has brought something back: a shard, a dust orb, or what
    /// was bought with them.
    pub brought_back: bool,
    /// Something was bought from the merchant.
    pub bought: bool,
}

/// One line, written as a map of one key: who says it, `merchant` or `hero`.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "LineKeys")]
pub enum Line {
    Merchant(Variants),
    Hero(Variants),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LineKeys {
    merchant: Option<Variants>,
    hero: Option<Variants>,
}

impl TryFrom<LineKeys> for Line {
    type Error = &'static str;

    fn try_from(keys: LineKeys) -> Result<Self, Self::Error> {
        match (keys.merchant, keys.hero) {
            (Some(variants), None) => Ok(Self::Merchant(variants)),
            (None, Some(variants)) => Ok(Self::Hero(variants)),
            _ => Err("a line is said by one of merchant or hero"),
        }
    }
}

/// The ways a line may be worded, one drawn each time it is said.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "OneOrMore")]
pub struct Variants(pub(crate) Vec<String>);

#[derive(Deserialize)]
#[serde(untagged)]
enum OneOrMore {
    One(String),
    More(Vec<String>),
}

impl TryFrom<OneOrMore> for Variants {
    type Error = String;

    fn try_from(words: OneOrMore) -> Result<Self, Self::Error> {
        let variants = match words {
            OneOrMore::One(line) => vec![line],
            OneOrMore::More(lines) => lines,
        };
        if variants.is_empty() || variants.iter().any(|line| line.trim().is_empty()) {
            return Err(String::from(
                "a line needs at least one wording, none blank",
            ));
        }
        Ok(Self(variants))
    }
}

impl DialogueConfig {
    pub(crate) fn validate(&self) -> Result<(), InvalidGameData> {
        if !(self.letters_per_s.is_finite() && self.letters_per_s > 0.0) || self.max_lines == 0 {
            return Err(InvalidGameData::from(
                "dialogue needs letters coming out at a positive pace and room for a line",
            ));
        }
        let talk = &self.merchant;
        let mut ids = BTreeSet::new();
        for conversation in &talk.conversations {
            let id = &conversation.id;
            if !ids.insert(id) {
                return Err(InvalidGameData::from(format!(
                    "dialogue: conversation {id} is named twice"
                )));
            }
            if conversation
                .when
                .chapter_cleared
                .is_some_and(|chapter| !(1..=u16::from(RoomConfig::CHAPTERS)).contains(&chapter))
            {
                return Err(InvalidGameData::from(format!(
                    "dialogue: conversation {id} waits on a chapter that is not in a run"
                )));
            }
            self.validate_lines(id, &conversation.lines)?;
        }
        for lines in &talk.empty_handed {
            self.validate_lines("empty_handed", lines)?;
        }
        let losses = &talk.losses;
        self.validate_loss("losses.room", &losses.room)?;
        self.validate_loss("losses.boss", &losses.boss)?;
        for (chapter, own) in &losses.chapters {
            if !(1..=RoomConfig::CHAPTERS).contains(chapter) {
                return Err(InvalidGameData::from(format!(
                    "dialogue: losses of chapter {chapter}, which is not in a run"
                )));
            }
            for (place, loss) in [("room", &own.room), ("boss", &own.boss)] {
                if let Some(loss) = loss {
                    self.validate_loss(&format!("losses of chapter {chapter} {place}"), loss)?;
                }
            }
        }
        Ok(())
    }

    fn validate_loss(&self, owner: &str, loss: &LossTalk) -> Result<(), InvalidGameData> {
        self.validate_lines(owner, &loss.first)?;
        for lines in &loss.again {
            self.validate_lines(owner, lines)?;
        }
        Ok(())
    }

    /// Checks `lines`: some, no more than `max_lines`, and the hero saying
    /// only their words.
    fn validate_lines(&self, owner: &str, lines: &[Line]) -> Result<(), InvalidGameData> {
        if lines.is_empty() || lines.len() > self.max_lines {
            return Err(InvalidGameData::from(format!(
                "dialogue: {owner} needs from 1 to {} lines",
                self.max_lines
            )));
        }
        if let Some(word) = lines
            .iter()
            .filter_map(|line| match line {
                Line::Hero(variants) => Some(variants),
                Line::Merchant(_) => None,
            })
            .flat_map(|variants| &variants.0)
            .find(|words| !self.hero_words.contains(words))
        {
            return Err(InvalidGameData::from(format!(
                "dialogue: in {owner} the hero says {word:?}, not one of hero_words"
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hero_says_only_their_words_and_a_conversation_stays_short() {
        let config = |merchant: &str| -> DialogueConfig {
            yaml_serde::from_str(&format!(
                "{{ letters_per_s: 40, max_lines: 3, hero_words: ['?'], recent_lines: 4, \
                 merchant: {{ conversations: [{{ id: a, lines: {merchant} }}], \
                 empty_handed: [[merchant: x]], \
                 losses: {{ room: {{ first: [merchant: r] }}, boss: {{ first: [merchant: b] }} }} }} }}"
            ))
            .expect("inline dialogue")
        };
        config("[merchant: Hi, hero: '?']")
            .validate()
            .expect("the hero says their word");
        assert!(config("[hero: Hello]").validate().is_err());
        assert!(
            config("[merchant: a, merchant: b, merchant: c, merchant: d]")
                .validate()
                .is_err()
        );
    }

    #[test]
    fn a_loss_is_spoken_of_first_then_each_again_once_then_never() {
        let losses: Losses = yaml_serde::from_str(
            "{ room: { first: [merchant: r1], again: [[merchant: r2]] }, \
             boss: { first: [merchant: b1] }, \
             chapters: { 3: { boss: { first: [merchant: c1], again: [[merchant: c2], [merchant: c3]] } } } }",
        )
        .expect("inline losses");
        let said = |chapter, boss, count| {
            losses
                .said_of(chapter, boss, count)
                .map(|lines| match lines {
                    [Line::Merchant(variants)] => variants.0.concat(),
                    _ => String::from("?"),
                })
        };
        assert_eq!(
            said(3, false, 1).as_deref(),
            Some("r1"),
            "shared room lines"
        );
        assert_eq!(said(3, false, 2).as_deref(), Some("r2"));
        assert_eq!(said(3, false, 3), None, "nothing to say, nothing said");
        assert_eq!(said(3, true, 1).as_deref(), Some("c1"), "the chapter's own");
        assert_eq!(said(3, true, 3).as_deref(), Some("c3"));
        assert_eq!(said(3, true, 4), None);
        assert_eq!(said(2, true, 1).as_deref(), Some("b1"));
        assert_eq!(said(2, true, 0), None);
    }
}
