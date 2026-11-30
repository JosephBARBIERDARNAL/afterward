//! A bonus description written out on screen: its words in the regular
//! face, every other bonus it names in bold and in white, so a bonus another
//! one builds on stands out of the sentence, and every move it names
//! (`commands:` of `config/bonuses.yaml`) followed by the keys or the pad's
//! buttons that do it, whichever was touched last. The bonus screen, the
//! build window and the glossary's boxes all write theirs this way.
//!
//! An icon cannot stand inside a line of text, so the words are laid out one
//! node each in a wrapping row, the gap between them a space wide.

use super::*;
use crate::game::ui_style::{ACTIVE_BORDER, DESCRIPTION_COLOR, KEY_BACKGROUND, load_pixel_art};
use bevy::text::FontSize;

/// A text written as a bonus description: `text`, written for the bonus
/// `except` (never marked in its own description; `None` marks no bonus at
/// all, as in a glossary term's definition), at `font_px`. Its words are
/// laid out again whenever it changes, so whoever fills it in should only
/// touch it when the words do.
#[derive(Component, Clone, Default, PartialEq)]
#[require(Node)]
pub(super) struct Description {
    pub(super) text: String,
    pub(super) except: Option<String>,
    pub(super) font_px: f32,
}

/// The pad's buttons drawn as icons (`art/ui/pad/`) rather than named, by
/// the name the controls give them.
const PAD_ICONS: [(&str, &str); 8] = [
    ("CROSS", "ui/pad/cross.png"),
    ("CIRCLE", "ui/pad/circle.png"),
    ("SQUARE", "ui/pad/square.png"),
    ("TRIANGLE", "ui/pad/triangle.png"),
    ("PAD UP", "ui/pad/dpad_up.png"),
    ("PAD DOWN", "ui/pad/dpad_down.png"),
    ("PAD LEFT", "ui/pad/dpad_left.png"),
    ("PAD RIGHT", "ui/pad/dpad_right.png"),
];

/// What a description is written against: the bonuses and moves it may
/// name, the keys those moves are on, and the icons.
#[derive(SystemParam)]
pub(super) struct DescriptionResources<'w> {
    data: Res<'w, GameData>,
    controls: Res<'w, ControlBindings>,
    asset_server: Res<'w, AssetServer>,
}

pub(super) fn write_descriptions(
    mut commands: Commands,
    resources: DescriptionResources,
    mut texts: Query<(Entity, Ref<Description>, &mut Node)>,
    // The labels every move was last written with: a key rebound, or the
    // pad picked up, writes every description again.
    mut written_with: Local<Vec<Vec<String>>>,
) {
    let DescriptionResources {
        data,
        controls,
        asset_server,
    } = resources;
    let labels = data
        .bonuses
        .commands
        .iter()
        .map(|command| {
            command
                .actions
                .iter()
                .filter_map(|action| action.parse::<GameAction>().ok())
                .map(|action| controls.primary_label(action))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let relabelled = *written_with != labels;
    if relabelled {
        written_with.clone_from(&labels);
    }
    for (entity, description, mut node) in &mut texts {
        if !relabelled && !description.is_changed() {
            continue;
        }
        let font_px = description.font_px;
        node.flex_direction = FlexDirection::Row;
        node.flex_wrap = FlexWrap::Wrap;
        node.align_items = AlignItems::Center;
        node.column_gap = px(font_px * 0.6);
        node.row_gap = px(font_px * 0.2);
        let text = description.text.as_str();
        let named = description
            .except
            .as_deref()
            .map_or_else(Vec::new, |except| {
                data.bonuses
                    .mentions(text, except)
                    .into_iter()
                    .map(|(at, _)| at)
                    .collect()
            });
        let keys = data
            .bonuses
            .commands_in(text)
            .into_iter()
            .filter_map(|(at, command)| {
                let index = data
                    .bonuses
                    .commands
                    .iter()
                    .position(|listed| std::ptr::eq(listed, command))?;
                Some((at.end, labels.get(index)?))
            })
            .collect::<Vec<_>>();
        commands.entity(entity).despawn_children();
        commands.entity(entity).with_children(|parent| {
            let mut start = 0;
            for word in text.split(' ') {
                let span = start..start + word.len();
                start = span.end + 1;
                if word.is_empty() {
                    continue;
                }
                parent
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|parent| {
                        // The word is cut where a bonus named starts or ends
                        // and where a move named ends, its keys coming in
                        // right there.
                        let mut cuts = vec![span.start, span.end];
                        for at in &named {
                            cuts.extend([at.start, at.end]);
                        }
                        cuts.extend(keys.iter().map(|(end, _)| *end));
                        cuts.retain(|cut| span.contains(cut) || *cut == span.end);
                        cuts.sort_unstable();
                        cuts.dedup();
                        for piece in cuts.windows(2) {
                            let &[from, to] = piece else {
                                continue;
                            };
                            let Some(piece_text) = text.get(from..to) else {
                                continue;
                            };
                            let bold = named.iter().any(|at| at.start <= from && to <= at.end);
                            let mut words = parent.spawn((
                                Text::new(piece_text),
                                TextFont {
                                    font_size: FontSize::Px(font_px),
                                    ..default()
                                },
                                TextColor(if bold {
                                    Color::WHITE
                                } else {
                                    DESCRIPTION_COLOR
                                }),
                                Pickable::IGNORE,
                            ));
                            // A bonus named is left in the default face, the
                            // bold one.
                            if !bold {
                                words.insert(FontRole::Regular);
                            }
                            let pressed = keys
                                .iter()
                                .filter(|(end, _)| *end == to)
                                .flat_map(|(_, labels)| labels.iter());
                            for (index, label) in pressed.enumerate() {
                                if index > 0 {
                                    parent.spawn((
                                        Text::new("+"),
                                        TextFont {
                                            font_size: FontSize::Px(font_px * 0.8),
                                            ..default()
                                        },
                                        TextColor(DESCRIPTION_COLOR),
                                        Node {
                                            margin: UiRect::horizontal(px(2)),
                                            ..default()
                                        },
                                        Pickable::IGNORE,
                                    ));
                                }
                                let margin =
                                    UiRect::left(px(if index == 0 { font_px * 0.3 } else { 0.0 }));
                                // A pad's face button or arrow is its icon,
                                // anything else a keycap with its name.
                                if let Some((_, path)) =
                                    PAD_ICONS.iter().find(|(name, _)| name == label)
                                {
                                    parent.spawn((
                                        ImageNode::new(load_pixel_art(&asset_server, *path)),
                                        Node {
                                            width: px(font_px * 1.2),
                                            height: px(font_px * 1.2),
                                            margin,
                                            ..default()
                                        },
                                        Pickable::IGNORE,
                                    ));
                                    continue;
                                }
                                parent
                                    .spawn((
                                        Node {
                                            min_width: px(font_px * 1.25),
                                            height: px(font_px * 1.25),
                                            padding: UiRect::horizontal(px(font_px * 0.25)),
                                            margin,
                                            border: UiRect::all(px(1)),
                                            border_radius: BorderRadius::all(px(3)),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                        BackgroundColor(KEY_BACKGROUND),
                                        BorderColor::all(ACTIVE_BORDER),
                                        Pickable::IGNORE,
                                    ))
                                    .with_child((
                                        Text::new(label.clone()),
                                        TextFont {
                                            font_size: FontSize::Px(font_px * 0.7),
                                            ..default()
                                        },
                                        TextColor(Color::WHITE),
                                        Pickable::IGNORE,
                                    ));
                            }
                        }
                    });
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_move_a_text_names_is_pressed_with_controls_the_game_knows() {
        let data =
            GameData::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
                .expect("the game data should be valid");
        for command in &data.bonuses.commands {
            assert!(
                !command.actions.is_empty(),
                "{:?} names no control",
                command.words
            );
            for action in &command.actions {
                assert!(
                    action.parse::<GameAction>().is_ok(),
                    "{action:?} of {:?} is no control",
                    command.words
                );
            }
        }
        let named = data
            .bonuses
            .commands_in("Attack poisons, and the 3rd hit of Attack burns.");
        assert_eq!(named.len(), 1, "each move where it is first named");
        let strike = data
            .bonuses
            .commands_in("Dash Strike hits what a dash passes");
        assert_eq!(strike.len(), 1, "the longer name wins, each move once");
        assert_eq!(strike.first().map(|(at, _)| at.clone()), Some(0..11));
        assert!(
            data.bonuses.commands_in("an enemy's attack").is_empty(),
            "a move is named with its capital"
        );
    }
}
