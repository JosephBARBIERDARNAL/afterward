//! What a subject can be shown doing, and what each of those is called.

use super::*;
use crate::data::{EnemyAttackConfig, EnemyTypeConfig};

#[derive(Clone, Debug, PartialEq)]
pub(in crate::game) enum Act {
    /// The player's to fight, from this phase on, counted from 0.
    Fight(usize),
    /// One attack, by its place in the type's.
    Attack(usize),
    Appear,
    Hurt,
    Die,
    /// The turn into this phase, counted from 0.
    Turn(usize),
    /// A bare clip, with no one behind it.
    Clip(String),
    /// A move of the hero's.
    Move(Move),
    /// A look at a chapter's scenery.
    View(View),
    /// A recording of a cue, by its place among those it picks from.
    Sound(SoundCue, usize),
}

/// An act and its name in an address.
#[derive(Clone, Debug)]
pub(in crate::game) struct ActName {
    pub(in crate::game) act: Act,
    pub(in crate::game) name: String,
}

/// What a clip's name starts with, which tells it from an attack.
const CLIP: &str = "clip.";
/// The same for a prop's.
const PROP: &str = "prop.";

impl ActName {
    /// The name as a button shows it.
    pub(super) fn label(&self) -> String {
        self.name
            .strip_prefix(CLIP)
            .or_else(|| self.name.strip_prefix(PROP))
            .unwrap_or(&self.name)
            .replace('_', " ")
    }
}

/// The attacks a type is written with, in order.
pub(super) fn attacks(profile: &EnemyTypeConfig) -> Vec<&EnemyAttackConfig> {
    if profile.attacks.is_empty() {
        profile.attack.iter().collect()
    } else {
        profile.attacks.iter().collect()
    }
}

/// Everything `subject` can be shown doing.
pub(super) fn acts_of(
    data: &GameData,
    sheets: &SpriteSheets,
    bank: &audio::SoundBank,
    subject: &Subject,
) -> Vec<ActName> {
    match subject {
        Subject::Enemy(type_id) => of_an_enemy(data, sheets, type_id),
        Subject::Hero(_) => Move::ALL
            .into_iter()
            .map(|(shown, name)| (Act::Move(shown), name.to_owned()))
            .chain([
                (Act::Hurt, "hurt".into()),
                (Act::Die, "die".into()),
                (Act::Fight(0), "play".into()),
            ])
            .chain(
                hero::clips(sheets).map(|clip| (Act::Clip(clip.into()), format!("{CLIP}{clip}"))),
            )
            .map(|(act, name)| ActName { act, name })
            .collect(),
        Subject::Scenery(place) => scenery::views(data, *place),
        Subject::Sounds => sounds::recordings(bank),
    }
}

/// Everything `type_id` can be shown doing: its attacks, what befalls it, its
/// fights, then its clips.
fn of_an_enemy(data: &GameData, sheets: &SpriteSheets, type_id: &EnemyTypeId) -> Vec<ActName> {
    let Some(profile) = data.enemies.types.get(type_id) else {
        return Vec::new();
    };
    let mut acts: Vec<ActName> = Vec::new();
    for (index, attack) in attacks(profile).into_iter().enumerate() {
        let name = attack
            .id
            .as_ref()
            .or(attack.clip.as_ref())
            .unwrap_or(&attack.kind);
        let same = acts
            .iter()
            .filter(|other| {
                other
                    .name
                    .trim_end_matches(|c: char| c.is_ascii_digit() || c == '_')
                    == name
            })
            .count();
        acts.push(ActName {
            act: Act::Attack(index),
            name: if same == 0 {
                name.clone()
            } else {
                format!("{name}_{}", same + 1)
            },
        });
    }
    let mut add = |act, name: String| acts.push(ActName { act, name });
    add(Act::Appear, "appear".into());
    add(Act::Hurt, "hurt".into());
    for phase in 1..=profile.phases.len() {
        add(Act::Turn(phase), format!("phase_{}", phase + 1));
    }
    add(Act::Die, "die".into());
    add(Act::Fight(0), "fight".into());
    for phase in 1..=profile.phases.len() {
        add(Act::Fight(phase), format!("fight_{}", phase + 1));
    }
    let own = format!("{type_id}_");
    for clip in sheets.0.keys().filter_map(|key| key.strip_prefix(&own)) {
        // `mage_cat_idle` would be a clip of `mage_cat`, not of `mage`; the
        // pieces and the shield are no clips.
        let key = format!("{own}{clip}");
        let anothers = data
            .enemies
            .types
            .keys()
            .any(|other| other.len() > type_id.len() && key.starts_with(&format!("{other}_")));
        if !anothers && !matches!(clip, "pieces" | "shield") {
            add(Act::Clip(clip.to_owned()), format!("{CLIP}{clip}"));
        }
    }
    acts
}

/// What a subject is first shown doing: its first attack, or whatever it has.
pub(super) fn first(acts: &[ActName]) -> Act {
    acts.first().map_or(Act::Appear, |named| named.act.clone())
}
