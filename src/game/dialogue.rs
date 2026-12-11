//! Talk in the Hub (`GameScreen::Dialogue`), as a box at the bottom of the
//! screen over the Hub, which goes on moving behind it: a line's letters come
//! out one by one, Interact (or Confirm, or a click) shows the rest at once,
//! then goes on to the next line, and where the hero answers, Up and Down
//! pick the answer. A line is drawn from its variants, steering clear of the
//! lines said lately.
//!
//! The merchant speaks as the hero first comes near on a Hub visit, if a
//! conversation of `config/dialogue.yaml` is due (`talk_on_approach`), and
//! on Interact while the hero has nothing to trade (`shop.rs`). A
//! conversation heard is saved, and never said again unless it repeats.

use std::collections::VecDeque;

use super::*;
use crate::{
    data::{Answer, Conversation, DeviceKind, Line, MerchantTalk, Variants},
    game::{
        devices::Device,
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
    /// The conversation to save as heard once it ends: none for one that
    /// repeats.
    heard_as: Option<String>,
    /// The lines still to come.
    ahead: VecDeque<Line>,
    /// The line on show, said by the hero or not.
    pub(crate) said: Option<Said>,
    /// How many of its letters are out, and how far the next is along, in
    /// letters.
    revealed: usize,
    toward_next: f32,
    /// The answers the hero picks from, once the line before them is out.
    pub(crate) choosing: Option<Vec<Answer>>,
    /// The answer the focus stands on.
    pub(crate) answer: usize,
    /// The lines said lately, newest last, which variants steer clear of.
    recently: VecDeque<String>,
    /// Draws of its own, so talk never shifts a run's.
    random: RandomState,
    /// The merchant has had their say this Hub visit, or found nothing due.
    visited: bool,
    /// Counts every change of what the box shows, so it is laid out anew.
    shown: u32,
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
            choosing: None,
            answer: 0,
            recently: VecDeque::new(),
            random: RandomState::default(),
            visited: false,
            shown: 0,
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
    pub(super) fn begin(&mut self, data: &GameData, lines: &[Line], heard_as: Option<String>) {
        self.heard_as = heard_as;
        self.ahead = lines.iter().cloned().collect();
        self.said = None;
        self.choosing = None;
        self.go_on(data);
    }

    /// Shows the rest of the line on show at once, then goes on: false when
    /// nothing is left to say, or the answers are already on show.
    pub(super) fn go_on_now(&mut self, data: &GameData) -> bool {
        if self.choosing.is_some() {
            return false;
        }
        self.go_on(data)
    }

    /// Stops talking, without saving anything as heard.
    pub(super) fn hush(&mut self) {
        self.heard_as = None;
        self.ahead.clear();
        self.said = None;
        self.choosing = None;
    }

    /// Puts the next line on show, or the answers to pick from: false when
    /// nothing is left to say.
    fn go_on(&mut self, data: &GameData) -> bool {
        self.shown = self.shown.wrapping_add(1);
        self.blink_s = 0.0;
        let Some(line) = self.ahead.pop_front() else {
            return false;
        };
        let (by_hero, variants) = match line {
            Line::Merchant(variants) => (false, variants),
            Line::Hero(variants) => (true, variants),
            Line::Choice(answers) => {
                // The line asking stays on show above the answers.
                self.choosing = Some(answers);
                self.answer = 0;
                return true;
            }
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

/// The merchant's conversation due for `slot`: the first, in order, whose
/// conditions hold, not heard unless it repeats, and of those keyed to
/// deaths only the one with the highest count reached. A repeating one is
/// said by its chance, drawn from `random`.
fn due<'a>(
    talk: &'a MerchantTalk,
    slot: &Slot,
    random: &mut RandomState,
) -> Option<&'a Conversation> {
    let deaths_reached = talk
        .conversations
        .iter()
        .filter_map(|conversation| conversation.when.deaths)
        .filter(|deaths| *deaths <= slot.deaths)
        .max();
    talk.conversations.iter().find(|conversation| {
        let when = &conversation.when;
        (conversation.repeat || !slot.heard.contains(&conversation.id))
            && when
                .deaths
                .is_none_or(|deaths| Some(deaths) == deaths_reached)
            && when
                .chapter_cleared
                .is_none_or(|chapter| slot.chapters_cleared.contains(&chapter))
            && (!when.brought_back || slot.brought_back())
            && (!when.bought || slot.bought_any())
            && (!conversation.repeat || random.roll() < conversation.chance)
    })
}

/// As the hero first comes within reach of the merchant on a Hub visit, the
/// merchant says the conversation due, if any.
pub(super) fn talk_on_approach(
    (data, save, in_reach): (Res<GameData>, Res<PlayerSave>, Res<InReach>),
    arrived: Query<(), (Added<PlayerBody>, With<BareFace>)>,
    devices: Query<&Device>,
    mut talk: ResMut<Talk>,
    mut next_screen: ResMut<NextState<GameScreen>>,
) {
    // The hero laid bare-faced is the Hub opening: a new visit.
    if !arrived.is_empty() {
        talk.visited = false;
    }
    if talk.visited
        || !in_reach.0.is_some_and(|entity| {
            devices
                .get(entity)
                .is_ok_and(|device| device.config.kind == DeviceKind::Merchant)
        })
    {
        return;
    }
    talk.visited = true;
    let talk = &mut *talk;
    let Some(conversation) = due(&data.dialogue.merchant, save.slot(), &mut talk.random) else {
        return;
    };
    let heard_as = (!conversation.repeat).then(|| conversation.id.clone());
    talk.begin(&data, &conversation.lines, heard_as);
    next_screen.set(GameScreen::Dialogue);
}

/// Lets the letters out, and goes on, picks the answer, or ends the talk.
pub(super) fn go_on_talking(
    input: TalkInput,
    (data, preferences): (Res<GameData>, Res<PreferencesDir>),
    mut save: ResMut<PlayerSave>,
    mut talk: ResMut<Talk>,
    mut sounds: ResMut<SoundQueue>,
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
    if let Some(answers) = &talk.choosing {
        let count = answers.len();
        let step = if pressed(GameAction::NavigateUp) || pressed(GameAction::MoveUp) {
            count - 1
        } else if pressed(GameAction::NavigateDown) || pressed(GameAction::MoveDown) {
            1
        } else {
            0
        };
        if step > 0 {
            talk.answer = (talk.answer + step) % count;
            talk.shown = talk.shown.wrapping_add(1);
            sounds.push(SoundCue::UiMove);
        }
        if !onward {
            return;
        }
        let Some(answers) = talk.choosing.take() else {
            return;
        };
        let Some(answer) = answers.into_iter().nth(talk.answer) else {
            return;
        };
        // The hero says the answer, then what follows it.
        talk.ahead = answer.then.into_iter().collect();
        talk.ahead
            .push_front(Line::Hero(Variants(vec![answer.answer])));
        sounds.push(SoundCue::UiConfirm);
        talk.go_on(&data);
        return;
    }
    if !onward || talk.go_on(&data) {
        return;
    }
    talk.said = None;
    if let Some(id) = talk.heard_as.take() {
        save.slot_mut().heard.insert(id);
        save.write(&preferences);
    }
    next_screen.set(GameScreen::Playing);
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
    /// The answers to pick from, above the box's right end.
    Answers,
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
                align_items: AlignItems::FlexEnd,
                ..default()
            })
            .with_children(|column| {
                column.spawn((
                    panel_node(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(6),
                        margin: UiRect::bottom(px(8)),
                        ..default()
                    }),
                    BackgroundColor(BOX_BACKGROUND),
                    Visibility::Hidden,
                    ChatPiece::Answers,
                ));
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

/// Shows the box while talk goes on, with the letters out so far, the
/// marker once the line is all out, and the answers to pick from.
pub(super) fn show_the_chat_box(
    mut commands: Commands,
    (screen, talk, frames): (Res<State<GameScreen>>, Res<Talk>, Res<PanelFrames>),
    mut laid_out: Local<Option<u32>>,
    mut pieces: Query<(Entity, &mut Visibility, &ChatPiece)>,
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
    let waiting = talk.all_out() && talk.choosing.is_none();
    let lit = talk.blink_s % (2.0 * NEXT_BLINK_S) < NEXT_BLINK_S;
    let choosing = talk.choosing.as_ref().filter(|_| talk.all_out());
    let shows = |piece| match piece {
        ChatPiece::Box => talking,
        ChatPiece::Next => waiting && lit,
        ChatPiece::Answers => choosing.is_some(),
        ChatPiece::Speaker => !by_hero,
    };
    for (entity, mut visibility, piece) in &mut pieces {
        visibility.set_if_neq(if shows(*piece) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if *piece != ChatPiece::Answers || *laid_out == Some(talk.shown) {
            continue;
        }
        commands.entity(entity).despawn_children();
        let Some(choices) = choosing else {
            continue;
        };
        commands.entity(entity).with_children(|panel| {
            panel.spawn(frames.frame(false));
            for (index, choice) in choices.iter().enumerate() {
                let focused = index == talk.answer;
                panel.spawn((
                    Text::new(format!(
                        "{} {}",
                        if focused { ">" } else { " " },
                        choice.answer
                    )),
                    TextFont {
                        font_size: FontSize::Px(LINE_FONT_PX),
                        ..default()
                    },
                    TextColor(if focused { TEXT } else { TEXT_MUTED }),
                    Pickable::IGNORE,
                ));
            }
        });
    }
    // Laid out once the answers can show, so they appear with the line out.
    if choosing.is_some() || talk.choosing.is_none() {
        *laid_out = Some(talk.shown);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn of_the_conversations_keyed_to_deaths_only_the_latest_reached_is_due() {
        let talk: MerchantTalk = yaml_serde::from_str(
            r#"
conversations:
  - { id: cleared, when: { chapter_cleared: 1 }, lines: [merchant: "Oil."] }
  - { id: two, when: { deaths: 2 }, lines: [merchant: "Again."] }
  - { id: five, when: { deaths: 5 }, lines: [merchant: "Still?"] }
  - { id: often, when: { deaths: 30 }, repeat: true, lines: [merchant: ["Mm.", "Hm."]] }
empty_handed: [merchant: "Empty."]
"#,
        )
        .expect("inline talk");
        let mut random = RandomState(7);
        let mut slot = Slot::default();
        let mut due_id =
            |slot: &Slot| due(&talk, slot, &mut random).map(|conversation| conversation.id.clone());
        assert_eq!(due_id(&slot), None);
        slot.deaths = 3;
        assert_eq!(due_id(&slot).as_deref(), Some("two"));
        // Two runs more: the old line is let go of, never said late.
        slot.deaths = 6;
        assert_eq!(due_id(&slot).as_deref(), Some("five"));
        slot.heard.insert(String::from("five"));
        assert_eq!(due_id(&slot), None);
        // A milestone comes first.
        slot.chapters_cleared.insert(1);
        assert_eq!(due_id(&slot).as_deref(), Some("cleared"));
        slot.heard.insert(String::from("cleared"));
        // A repeating one is said again and again, heard or not.
        slot.deaths = 31;
        slot.heard.insert(String::from("often"));
        assert_eq!(due_id(&slot).as_deref(), Some("often"));
    }
}
