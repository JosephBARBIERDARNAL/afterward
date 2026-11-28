//! The row of what the run's bonuses hold in force, under the health bar:
//! one line per bonus at work, named in its rarity's colour, with what it
//! is worth now and, for one that runs out, a bar emptying: a technique
//! waiting to be used again, Storm's next bolt.

use super::*;
use bevy::text::FontSize;

/// How many lines the tray can show at once.
const ROWS: usize = 12;
const BAR_WIDTH_PX: f32 = 56.0;

#[derive(Component)]
pub(crate) struct TrayRow(usize);

#[derive(Component)]
pub(crate) struct TrayLabel(usize);

#[derive(Component)]
pub(crate) struct TrayValue(usize);

#[derive(Component)]
pub(crate) struct TrayTrough(usize);

#[derive(Component)]
pub(crate) struct TrayFill(usize);

pub(crate) fn spawn_the_tray(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(26),
                top: px(52),
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|tray| {
            for index in 0..ROWS {
                tray.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(8),
                        ..default()
                    },
                    Visibility::Hidden,
                    TrayRow(index),
                    Pickable::IGNORE,
                ))
                .with_children(|row| {
                    let shadow = TextShadow {
                        offset: Vec2::ONE,
                        color: Color::srgba(0.0, 0.0, 0.0, 0.8),
                    };
                    row.spawn((
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                        FontRole::BoldItalic,
                        shadow,
                        TrayLabel(index),
                    ));
                    row.spawn((
                        Node {
                            width: px(BAR_WIDTH_PX),
                            height: px(4),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
                        TrayTrough(index),
                    ))
                    .with_child((
                        Node {
                            height: percent(100),
                            ..default()
                        },
                        BackgroundColor(Color::WHITE),
                        TrayFill(index),
                    ));
                    row.spawn((
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        shadow,
                        TrayValue(index),
                    ));
                });
            }
        });
}

/// One line of the tray: a bonus at work. The build window reads them too,
/// to say what each bonus is doing.
pub(crate) struct Line {
    pub(crate) bonus: &'static str,
    /// What the bonus is worth now, or that it is ready.
    pub(crate) value: String,
    /// What is left of it, for one that runs out.
    pub(crate) left: Option<f32>,
}

/// The lines the run's state calls for, in a fixed order.
pub(crate) fn lines(session: &RunSession, data: &GameData, player: &PlayerBody) -> Vec<Line> {
    let techniques = &data.gameplay.player.techniques;
    let mut lines = Vec::new();
    // A technique waiting to be used again.
    for (bonus, left_s, full_s) in [
        (
            "grab",
            player.grab_cooldown_s,
            techniques.grab.cooldown_s
                * session.bonus_multiplier(data, "double_grab", "grab_cooldown_multiplier"),
        ),
        (
            "pounce",
            player.pounce_cooldown_s,
            techniques.pounce.cooldown_s,
        ),
        (
            "parry",
            player.parry_cooldown_s,
            techniques.parry.cooldown_s,
        ),
    ] {
        if session.has_bonus(bonus) && left_s > 0.0 {
            lines.push(Line {
                bonus,
                value: format!("{left_s:.1}s"),
                left: Some(left_s / full_s.max(f32::EPSILON)),
            });
        }
    }
    if session.has_bonus("storm") {
        let every_s = session.bonus_effect(data, "storm", "storm_interval_s");
        lines.push(Line {
            bonus: "storm",
            value: format!("{:.1}s", player.storm_s.max(0.0)),
            left: Some(player.storm_s.max(0.0) / every_s.max(f32::EPSILON)),
        });
    }
    lines
}

#[derive(SystemParam)]
pub(crate) struct TrayResources<'w, 's> {
    screen: Res<'w, State<GameScreen>>,
    data: Res<'w, GameData>,
    session: Res<'w, RunSession>,
    players: Query<'w, 's, &'static PlayerBody>,
}

pub(crate) fn update_the_tray(
    resources: TrayResources,
    mut rows: Query<(&TrayRow, &mut Visibility)>,
    mut labels: Query<(&TrayLabel, &mut Text, &mut TextColor), Without<TrayValue>>,
    mut values: Query<(&TrayValue, &mut Text), Without<TrayLabel>>,
    mut troughs: Query<(&TrayTrough, &mut Node), Without<TrayFill>>,
    mut fills: Query<(&TrayFill, &mut Node, &mut BackgroundColor), Without<TrayTrough>>,
) {
    let TrayResources {
        screen,
        data,
        session,
        players,
    } = resources;
    let lines = match players.single() {
        Ok(player) if screen.get().shows_the_hud() => lines(&session, &data, player),
        _ => Vec::new(),
    };
    // A bonus is named in the colour of the rarity it was taken at.
    let named = |index: usize| {
        lines.get(index).and_then(|line| {
            session
                .owned(&data)
                .find(|(bonus, _)| bonus.id == line.bonus)
                .map(|(bonus, rarity)| {
                    (
                        line,
                        bonus,
                        Color::from(data.bonuses.rarities[rarity].color),
                    )
                })
        })
    };
    for (row, mut visibility) in &mut rows {
        *visibility = if named(row.0).is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for (label, mut text, mut color) in &mut labels {
        if let Some((_, bonus, rarity_color)) = named(label.0) {
            let name = bonus.name.to_uppercase();
            if text.0 != name {
                text.0 = name;
            }
            color.0 = rarity_color;
        }
    }
    for (value, mut text) in &mut values {
        if let Some((line, ..)) = named(value.0)
            && text.0 != line.value
        {
            text.0.clone_from(&line.value);
        }
    }
    for (trough, mut node) in &mut troughs {
        node.display = match named(trough.0) {
            Some((line, ..)) if line.left.is_some() => Display::Flex,
            _ => Display::None,
        };
    }
    for (fill, mut node, mut background) in &mut fills {
        if let Some((line, _, rarity_color)) = named(fill.0) {
            node.width = percent(line.left.unwrap_or(0.0) * 100.0);
            background.0 = rarity_color;
        }
    }
}
