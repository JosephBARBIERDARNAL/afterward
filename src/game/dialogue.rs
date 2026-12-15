//! Talk in the Hub (`GameScreen::Dialogue`), as a box at the bottom of the
//! screen over the Hub, which goes on moving behind it: a line's letters come
//! out one by one, Interact (or Confirm, or a click) shows the rest at once,
//! then goes on to the next line. The hero's few words come as written, never
//! picked. A line is drawn from its variants, steering clear of the lines said
//! lately.
//!
//! The merchant speaks as the hero selects Trade (`shop.rs`): first of where
//! the last run died, then of a conversation of `config/dialogue.yaml` that
//! is due, or, while the hero has nothing to trade, of that. Each is saved
//! once heard and never said again: with nothing new to say, the merchant
//! says nothing.

use std::collections::VecDeque;

use super::*;
use crate::{
    data::{Line, MerchantTalk, Variants},
    game::{
        save::Slot,
        ui_style::{ACCENT, BODY_PX, PanelFrames, TEXT, TEXT_MUTED, panel_node},
    },
};
use bevy::text::FontSize;

const BOX_WIDTH_PX: f32 = 920.0;
const BOX_MIN_HEIGHT_PX: f32 = 150.0;
const BOX_MARGIN_PX: f32 = 36.0;
const LINE_FONT_PX: f32 = BODY_PX + 10.0;
/// Who is speaking, over the line: the merchant, never the hero, whose few
/// words are greyed instead.
const SPEAKER: &str = "MERCHANT";
const SPEAKER_FONT_PX: f32 = BODY_PX + 2.0;
/// The marker saying the line is all out and Interact goes on, blinking at
/// this pace.
const NEXT_MARK_PX: f32 = 9.0;
const NEXT_BLINK_S: f32 = 0.45;
/// Behind the words, near opaque so the room never reads through them.
const BOX_BACKGROUND: Color = Color::srgba(0.051, 0.059, 0.09, 0.97);

/// The conversation being had, and what the Hub visit has said so far.
#[derive(Resource)]
pub(crate) struct Talk {
    /// What to save as heard once the talk ends.
    heard_as: Option<Heard>,
    /// The lines still to come.
    ahead: VecDeque<Line>,
    /// The line on show, said by the hero or not.
    pub(crate) said: Option<Said>,
    /// How many of its letters are out, and how far the next is along, in
    /// letters.
    revealed: usize,
    toward_next: f32,
    /// The lines said lately, newest last, which variants steer clear of.
    recently: VecDeque<String>,
    /// Draws of its own, so talk never shifts a run's.
    pub(super) random: RandomState,
    /// Trade was selected before this conversation, so open the shelves once
    /// the merchant has finished speaking.
    pub(super) resume_trade: bool,
    /// Seconds the marker has blinked for.
    blink_s: f32,
}

impl Default for Talk {
    fn default() -> Self {
        Self {
            heard_as: None,
            ahead: VecDeque::new(),
            said: None,
            revealed: 0,
            toward_next: 0.0,
            recently: VecDeque::new(),
            random: RandomState::default(),
            resume_trade: false,
            blink_s: 0.0,
        }
    }
}

/// A line on show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Said {
    pub(crate) by_hero: bool,
    pub(crate) words: String,
}

impl Talk {
    /// Starts saying `lines`, saved as heard under `heard_as` once they end.
    pub(super) fn begin(&mut self, data: &GameData, lines: &[Line], heard_as: Option<Heard>) {
        self.heard_as = heard_as;
        self.ahead = lines.iter().cloned().collect();
        self.said = None;
        self.go_on(data);
    }

    /// Stops talking, without saving anything as heard.
    pub(super) fn hush(&mut self) {
        self.heard_as = None;
        self.ahead.clear();
        self.said = None;
    }

    /// Puts the next line on show: false when nothing is left to say.
    fn go_on(&mut self, data: &GameData) -> bool {
        self.blink_s = 0.0;
        let Some(line) = self.ahead.pop_front() else {
            return false;
        };
        let (by_hero, variants) = match line {
            Line::Merchant(variants) => (false, variants),
            Line::Hero(variants) => (true, variants),
        };
        let words = self.pick(&variants);
        self.recently.push_back(words.clone());
        while self.recently.len() > data.dialogue.recent_lines {
            self.recently.pop_front();
        }
        self.said = Some(Said { by_hero, words });
        self.revealed = 0;
        self.toward_next = 0.0;
        true
    }

    /// One of `variants`, drawn among those not said lately, or among all
    /// when every one was.
    fn pick(&mut self, variants: &Variants) -> String {
        let fresh: Vec<&String> = variants
            .0
            .iter()
            .filter(|words| !self.recently.contains(words))
            .collect();
        let from = if fresh.is_empty() {
            variants.0.iter().collect()
        } else {
            fresh
        };
        let drawn = self.random.index(from.len());
        from.get(drawn)
            .map(|words| (*words).clone())
            .unwrap_or_default()
    }

    /// Whether the line on show is out to its last letter.
    fn all_out(&self) -> bool {
        self.said
            .as_ref()
            .is_none_or(|said| self.revealed >= said.words.chars().count())
    }

    /// The letters of the line on show that are out, and those still to come.
    pub(crate) fn split(&self) -> (String, String) {
        let Some(said) = &self.said else {
            return (String::new(), String::new());
        };
        (
            said.words.chars().take(self.revealed).collect(),
            said.words.chars().skip(self.revealed).collect(),
        )
    }
}

/// What a talk said, saved once it ends so it is never said again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Heard {
    /// A conversation, by id.
    Conversation(String),
    /// Where the last run died.
    Loss,
    /// One of the empty-handed conversations, the next in order.
    EmptyHanded,
}

impl Heard {
    fn save_in(self, slot: &mut Slot) {
        match self {
            Self::Conversation(id) => {
                slot.heard.insert(id);
            }
            Self::Loss => {
                if let Some(death) = slot.last_death.as_mut() {
                    death.untold = false;
                }
            }
            Self::EmptyHanded => slot.empty_handed_said += 1,
        }
    }
}

/// What the merchant has to say to `slot` on Trade, if anything: of where
/// the last run died, then the first conversation whose conditions hold and
/// not heard (of those keyed to deaths only the one with the highest count
/// reached), then, with nothing brought back, the next empty-handed one.
pub(super) fn due<'a>(talk: &'a MerchantTalk, slot: &Slot) -> Option<(&'a [Line], Heard)> {
    let loss = slot
        .last_death
        .as_ref()
        .filter(|death| death.untold)
        .and_then(|death| {
            let boss = RoomConfig::boss_room_of(death.room).is_some();
            let losses = if boss {
                &slot.boss_losses
            } else {
                &slot.room_losses
            };
            let count = losses.get(&death.chapter).copied().unwrap_or(0);
            talk.losses.said_of(death.chapter, boss, count)
        });
    if let Some(lines) = loss {
        return Some((lines, Heard::Loss));
    }
    let deaths_reached = talk
        .conversations
        .iter()
        .filter_map(|conversation| conversation.when.deaths)
        .filter(|deaths| *deaths <= slot.deaths)
        .max();
    let conversation = talk.conversations.iter().find(|conversation| {
        let when = &conversation.when;
        !slot.heard.contains(&conversation.id)
            && when
                .deaths
                .is_none_or(|deaths| Some(deaths) == deaths_reached)
            && when
                .chapter_cleared
                .is_none_or(|chapter| slot.chapters_cleared.contains(&chapter))
            && (!when.brought_back || slot.brought_back())
            && (!when.bought || slot.bought_any())
    });
    if let Some(conversation) = conversation {
        return Some((
            &conversation.lines,
            Heard::Conversation(conversation.id.clone()),
        ));
    }
    if slot.brought_back() {
        return None;
    }
    talk.empty_handed
        .get(usize::try_from(slot.empty_handed_said).ok()?)
        .map(|lines| (lines.as_slice(), Heard::EmptyHanded))
}

/// Lets the letters out, and goes on, or ends the talk.
pub(super) fn go_on_talking(
    input: TalkInput,
    (data, preferences): (Res<GameData>, Res<PreferencesDir>),
    mut save: ResMut<PlayerSave>,
    mut talk: ResMut<Talk>,
    mut next_screen: ResMut<NextState<GameScreen>>,
) {
    let TalkInput {
        time,
        keys,
        mouse,
        controls,
    } = input;
    let pressed = |action| controls.just_pressed(action, &keys);
    let onward = pressed(GameAction::Interact)
        || pressed(GameAction::Confirm)
        || mouse.just_pressed(MouseButton::Left);
    talk.blink_s += time.delta_secs();
    if let Some(letters) = talk
        .said
        .as_ref()
        .map(|said| said.words.chars().count())
        .filter(|_| !talk.all_out())
    {
        talk.toward_next += time.delta_secs() * data.dialogue.letters_per_s;
        while talk.toward_next >= 1.0 && talk.revealed < letters {
            talk.toward_next -= 1.0;
            talk.revealed += 1;
        }
        if onward {
            talk.revealed = letters;
        }
        return;
    }
    if !onward || talk.go_on(&data) {
        return;
    }
    talk.said = None;
    if let Some(heard) = talk.heard_as.take() {
        heard.save_in(save.slot_mut());
        save.write(&preferences);
    }
    next_screen.set(if talk.resume_trade {
        talk.resume_trade = false;
        GameScreen::Shop
    } else {
        GameScreen::Playing
    });
}

/// What moves talk on: Interact, Confirm, a click, and the time letting the
/// letters out.
#[derive(SystemParam)]
pub(super) struct TalkInput<'w> {
    time: Res<'w, Time>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    controls: Res<'w, ControlBindings>,
}

/// A piece of the box that shows and hides as talk goes on.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum ChatPiece {
    /// The whole box, at the bottom of the screen.
    Box,
    /// The marker saying the line is all out and Interact goes on.
    Next,
    /// The merchant's name tag, over their lines.
    Speaker,
}

/// The letters of the line on show that are out, and those still to come,
/// laid out already (unseen) so the words never jump to another row as they
/// come out.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum ChatSpan {
    Out,
    ToCome,
}

/// Lays the box out once, hidden.
pub(super) fn spawn_the_chat_box(mut commands: Commands, frames: Res<PanelFrames>) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                bottom: px(BOX_MARGIN_PX),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            GlobalZIndex(1),
            Visibility::Hidden,
            Pickable::IGNORE,
            ChatPiece::Box,
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: px(BOX_WIDTH_PX),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|column| {
                column
                    .spawn((
                        panel_node(Node {
                            width: percent(100),
                            min_height: px(BOX_MIN_HEIGHT_PX),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(8),
                            ..default()
                        }),
                        BackgroundColor(BOX_BACKGROUND),
                    ))
                    .with_children(|panel| {
                        panel.spawn(frames.frame(false));
                        panel.spawn((
                            Text::new(SPEAKER),
                            TextFont {
                                font_size: FontSize::Px(SPEAKER_FONT_PX),
                                ..default()
                            },
                            TextColor(ACCENT),
                            Visibility::Hidden,
                            Pickable::IGNORE,
                            ChatPiece::Speaker,
                        ));
                        panel
                            .spawn((
                                Text::new(""),
                                TextFont {
                                    font_size: FontSize::Px(LINE_FONT_PX),
                                    ..default()
                                },
                                TextColor(TEXT),
                                Pickable::IGNORE,
                            ))
                            .with_children(|line| {
                                // A span is laid out in its own font, not its line's.
                                let font = || TextFont {
                                    font_size: FontSize::Px(LINE_FONT_PX),
                                    ..default()
                                };
                                line.spawn((
                                    TextSpan::new(""),
                                    font(),
                                    TextColor(TEXT),
                                    ChatSpan::Out,
                                ));
                                line.spawn((
                                    TextSpan::new(""),
                                    font(),
                                    TextColor(Color::NONE),
                                    ChatSpan::ToCome,
                                ));
                            });
                        panel.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                right: px(22),
                                bottom: px(18),
                                width: px(NEXT_MARK_PX),
                                height: px(NEXT_MARK_PX),
                                ..default()
                            },
                            UiTransform::from_rotation(Rot2::degrees(45.0)),
                            BackgroundColor(ACCENT),
                            Visibility::Hidden,
                            Pickable::IGNORE,
                            ChatPiece::Next,
                        ));
                    });
            });
        });
}

/// Shows the box while talk goes on, with the letters out so far, and the
/// marker once the line is all out.
pub(super) fn show_the_chat_box(
    (screen, talk): (Res<State<GameScreen>>, Res<Talk>),
    mut pieces: Query<(&mut Visibility, &ChatPiece)>,
    mut spans: Query<(&mut TextSpan, &mut TextColor, &ChatSpan)>,
) {
    let talking = *screen.get() == GameScreen::Dialogue && talk.said.is_some();
    let (said, unsaid) = talk.split();
    let by_hero = talk.said.as_ref().is_some_and(|said| said.by_hero);
    let color = if by_hero { TEXT_MUTED } else { TEXT };
    for (mut span, mut text_color, part) in &mut spans {
        let (words, color) = match part {
            ChatSpan::Out => (&said, color),
            ChatSpan::ToCome => (&unsaid, Color::NONE),
        };
        if span.0 != *words {
            span.0.clone_from(words);
        }
        text_color.set_if_neq(TextColor(color));
    }
    let lit = talk.blink_s % (2.0 * NEXT_BLINK_S) < NEXT_BLINK_S;
    for (mut visibility, piece) in &mut pieces {
        let shows = match piece {
            ChatPiece::Box => talking,
            ChatPiece::Next => talk.all_out() && lit,
            ChatPiece::Speaker => !by_hero,
        };
        visibility.set_if_neq(if shows {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::save::Death;

    #[test]
    fn the_merchant_speaks_of_the_last_loss_first_and_never_twice() {
        let talk: MerchantTalk = yaml_serde::from_str(
            r#"
conversations:
  - { id: cleared, when: { chapter_cleared: 1 }, lines: [merchant: "Oil."] }
  - { id: two, when: { deaths: 2 }, lines: [merchant: "Again."] }
  - { id: five, when: { deaths: 5 }, lines: [merchant: "Still?"] }
empty_handed: [[merchant: "Empty."]]
losses:
  room: { first: [merchant: "Room."], again: [[merchant: "Room again."]] }
  boss: { first: [merchant: "Boss."] }
"#,
        )
        .expect("inline talk");
        let mut slot = Slot::default();
        let hear = |slot: &mut Slot| {
            due(&talk, slot).map(|(lines, heard)| {
                heard.clone().save_in(slot);
                match (lines, heard) {
                    (_, Heard::Conversation(id)) => id,
                    ([Line::Merchant(variants)], _) => variants.0.concat(),
                    _ => String::from("?"),
                }
            })
        };
        // Empty-handed, said once, then nothing.
        assert_eq!(hear(&mut slot).as_deref(), Some("Empty."));
        assert_eq!(hear(&mut slot), None);
        slot.shards = 1;
        assert_eq!(hear(&mut slot), None);

        let die = |slot: &mut Slot, room: u16| {
            let losses = if RoomConfig::boss_room_of(room).is_some() {
                &mut slot.boss_losses
            } else {
                &mut slot.room_losses
            };
            *losses.entry(1).or_default() += 1;
            slot.deaths += 1;
            slot.last_death = Some(Death {
                room,
                killer: String::from("fall"),
                chapter: 1,
                untold: true,
            });
        };
        die(&mut slot, 4);
        assert_eq!(hear(&mut slot).as_deref(), Some("Room."));
        assert_eq!(hear(&mut slot), None, "told already");
        die(&mut slot, 6);
        assert_eq!(hear(&mut slot).as_deref(), Some("Room again."));
        // The loss comes first, then the conversation it made due.
        assert_eq!(hear(&mut slot).as_deref(), Some("two"));
        die(&mut slot, 2);
        assert_eq!(hear(&mut slot), None, "the room lines ran out");
        die(&mut slot, RoomConfig::boss_room_id(1));
        assert_eq!(hear(&mut slot).as_deref(), Some("Boss."));
        // Two deaths more: the old line is let go of, never said late.
        die(&mut slot, RoomConfig::boss_room_id(1));
        assert_eq!(hear(&mut slot).as_deref(), Some("five"));
        // A milestone comes first.
        slot.chapters_cleared.insert(1);
        slot.heard.remove("five");
        assert_eq!(hear(&mut slot).as_deref(), Some("cleared"));
        assert_eq!(hear(&mut slot).as_deref(), Some("five"));
        assert_eq!(hear(&mut slot), None);
    }
}
