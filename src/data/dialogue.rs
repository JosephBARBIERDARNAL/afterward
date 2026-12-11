//! What is said in the Hub (`config/dialogue.yaml`): the merchant's
//! conversations, the hero's few words, and how fast a line comes out
//! (`game/dialogue.rs` plays them).

use std::collections::BTreeSet;

use serde::Deserialize;

use super::{InvalidGameData, RoomConfig};

#[derive(Debug, Deserialize)]
pub struct DialogueConfig {
    /// How many letters of a line come out a second.
    pub letters_per_s: f32,
    /// The most lines one conversation says, on any path through its
    /// answers, the hero's included.
    pub max_lines: usize,
    /// The only words the hero ever says.
    pub hero_words: Vec<String>,
    /// How many lines said lately a line's variants steer clear of.
    pub recent_lines: usize,
    pub merchant: MerchantTalk,
}

#[derive(Debug, Deserialize)]
pub struct MerchantTalk {
    /// Said as the hero comes near, one a Hub visit at most: the first, in
    /// order, whose `when` holds and that has not been heard (unless it
    /// repeats).
    pub conversations: Vec<Conversation>,
    /// Said on Interact while the hero has brought nothing back, so has
    /// nothing to trade.
    pub empty_handed: Vec<Line>,
}

#[derive(Debug, Deserialize)]
pub struct Conversation {
    /// Saved once it is heard, so it is never said again.
    pub id: String,
    #[serde(default)]
    pub when: When,
    /// Said whenever it is due, rather than once.
    #[serde(default)]
    pub repeat: bool,
    /// How likely a repeating conversation is to be said on a visit it is
    /// due.
    #[serde(default = "always")]
    pub chance: f32,
    pub lines: Vec<Line>,
}

fn always() -> f32 {
    1.0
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

/// One line, or the hero's choice of answer: written as a map of one key,
/// `merchant`, `hero` or `choice`.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "LineKeys")]
pub enum Line {
    Merchant(Variants),
    Hero(Variants),
    /// The hero answers by picking one: the answer is said, then its `then`.
    /// Ends the lines it stands in.
    Choice(Vec<Answer>),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LineKeys {
    merchant: Option<Variants>,
    hero: Option<Variants>,
    choice: Option<Vec<Answer>>,
}

impl TryFrom<LineKeys> for Line {
    type Error = &'static str;

    fn try_from(keys: LineKeys) -> Result<Self, Self::Error> {
        match keys {
            LineKeys {
                merchant: Some(variants),
                hero: None,
                choice: None,
            } => Ok(Self::Merchant(variants)),
            LineKeys {
                merchant: None,
                hero: Some(variants),
                choice: None,
            } => Ok(Self::Hero(variants)),
            LineKeys {
                merchant: None,
                hero: None,
                choice: Some(answers),
            } => Ok(Self::Choice(answers)),
            _ => Err("a line is one of merchant, hero or choice"),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Answer {
    pub answer: String,
    #[serde(default)]
    pub then: Vec<Line>,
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
            if !(conversation.chance > 0.0 && conversation.chance <= 1.0) {
                return Err(InvalidGameData::from(format!(
                    "dialogue: conversation {id} needs a chance above 0, at most 1"
                )));
            }
            self.validate_lines(id, &conversation.lines)?;
        }
        self.validate_lines("empty_handed", &talk.empty_handed)
    }

    /// Checks `lines` and the answers they branch into: never empty, a
    /// choice last and of two answers or more, the hero saying only their
    /// words, and no path longer than `max_lines`.
    fn validate_lines(&self, owner: &str, lines: &[Line]) -> Result<(), InvalidGameData> {
        fn longest(lines: &[Line]) -> usize {
            lines
                .iter()
                .map(|line| match line {
                    Line::Merchant(_) | Line::Hero(_) => 1,
                    Line::Choice(answers) => {
                        1 + answers
                            .iter()
                            .map(|answer| longest(&answer.then))
                            .max()
                            .unwrap_or(0)
                    }
                })
                .sum()
        }
        let hero_says = |words: &str| self.hero_words.iter().any(|word| word == words);
        if lines.is_empty() {
            return Err(InvalidGameData::from(format!(
                "dialogue: {owner} says nothing"
            )));
        }
        let mut pending = vec![lines];
        while let Some(lines) = pending.pop() {
            for (index, line) in lines.iter().enumerate() {
                match line {
                    Line::Merchant(_) => {}
                    Line::Hero(variants) => {
                        if let Some(word) = variants.0.iter().find(|word| !hero_says(word)) {
                            return Err(InvalidGameData::from(format!(
                                "dialogue: in {owner} the hero says {word:?}, not one of \
                                 hero_words"
                            )));
                        }
                    }
                    Line::Choice(answers) => {
                        if index + 1 != lines.len() || answers.len() < 2 {
                            return Err(InvalidGameData::from(format!(
                                "dialogue: a choice in {owner} must end its lines and offer \
                                 two answers or more"
                            )));
                        }
                        if let Some(answer) =
                            answers.iter().find(|answer| !hero_says(&answer.answer))
                        {
                            return Err(InvalidGameData::from(format!(
                                "dialogue: in {owner} the hero answers {:?}, not one of \
                                 hero_words",
                                answer.answer
                            )));
                        }
                        pending.extend(answers.iter().map(|answer| answer.then.as_slice()));
                    }
                }
            }
        }
        if longest(lines) > self.max_lines {
            return Err(InvalidGameData::from(format!(
                "dialogue: {owner} says more than {} lines",
                self.max_lines
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hero_says_only_their_words_and_a_choice_ends_its_lines() {
        let config = |merchant: &str| -> DialogueConfig {
            yaml_serde::from_str(&format!(
                "{{ letters_per_s: 40, max_lines: 3, hero_words: ['?'], recent_lines: 4, \
                 merchant: {{ conversations: [{{ id: a, lines: {merchant} }}], \
                 empty_handed: [merchant: x] }} }}"
            ))
            .expect("inline dialogue")
        };
        config("[merchant: Hi, hero: '?']")
            .validate()
            .expect("the hero answers with their word");
        assert!(config("[hero: Hello]").validate().is_err());
        assert!(
            config("[choice: [{ answer: '?' }, { answer: '?' }], merchant: Hi]")
                .validate()
                .is_err()
        );
        assert!(
            config("[merchant: a, merchant: b, merchant: c, merchant: d]")
                .validate()
                .is_err()
        );
    }
}
