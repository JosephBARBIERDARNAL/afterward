//! What the Interact key acts on. The bonus item, the merchant and the rift
//! carry `Interactable`; `mark_what_is_in_reach` names the
//! nearest one the player stands within reach of, the systems owning those
//! things act on it when Interact is pressed, and `show_the_interact_prompt`
//! names the key, and what it does, at the bottom of the screen.

use super::*;
use crate::game::ui_style::{TEXT_BODY, key_badge};
use bevy::text::{FontSize, FontWeight};

/// Something used with Interact rather than by walking into it.
#[derive(Component)]
pub(super) struct Interactable {
    /// How far from its middle the player may stand, on each axis, in H.
    pub(super) reach_h: Vec2,
    /// What Interact does to it, written beside the key ("take", "read").
    pub(super) verb: &'static str,
}

/// The `Interactable` the player stands within reach of, the nearest when
/// there are several.
#[derive(Resource, Default)]
pub(super) struct InReach(pub(super) Option<Entity>);

/// The prompt at the bottom of the screen, shown while something is in reach.
#[derive(Component)]
pub(super) struct InteractPrompt;

/// The prompt's key badge, clickable when a device (the merchant, the rift)
/// or a boss's shard is in reach.
#[derive(Component)]
pub(super) struct InteractButton;

/// The name of the key Interact is bound to, in the prompt's badge.
#[derive(Component)]
pub(super) struct InteractKey;

/// What Interact does to the thing in reach, beside the key.
#[derive(Component)]
pub(super) struct InteractVerb;

pub(super) fn mark_what_is_in_reach(
    mut in_reach: ResMut<InReach>,
    player: Query<&Transform, With<PlayerBody>>,
    things: Query<(Entity, &Transform, &Interactable)>,
) {
    let nearest = player.single().ok().and_then(|player| {
        things
            .iter()
            .filter_map(|(entity, transform, thing)| {
                let offset = (transform.translation - player.translation).truncate();
                let reach = thing.reach_h * H_WORLD_UNITS;
                (offset.x.abs() <= reach.x && offset.y.abs() <= reach.y)
                    .then(|| (entity, offset.length_squared()))
            })
            .min_by(|(_, first), (_, second)| first.total_cmp(second))
            .map(|(entity, _)| entity)
    });
    // Written only when it changes, so nothing watching it wakes for nothing.
    if in_reach.0 != nearest {
        in_reach.0 = nearest;
    }
}

/// Interact asked for: its key pressed, or the prompt's badge clicked.
#[derive(SystemParam)]
pub(super) struct InteractPress<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    controls: Res<'w, ControlBindings>,
    clicks: MessageReader<'w, 's, PointerClick>,
    buttons: Query<'w, 's, (), With<InteractButton>>,
}

impl InteractPress<'_, '_> {
    pub(super) fn asked(&mut self) -> bool {
        let clicked = self.clicks.read().any(|click| {
            click.button == PointerButton::Primary && self.buttons.contains(click.entity)
        });
        clicked || self.controls.just_pressed(GameAction::Interact, &self.keys)
    }
}

/// Lays the prompt out once, hidden, at the bottom middle of the screen.
pub(super) fn spawn_interact_prompt(mut commands: Commands, data: Res<GameData>) {
    let config = &data.gameplay.room_flow.interact;
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                bottom: px(config.prompt_margin_px),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: px(config.prompt_key_px / 3.0),
                ..default()
            },
            Visibility::Hidden,
            Pickable::IGNORE,
            InteractPrompt,
        ))
        .with_children(|prompt| {
            prompt
                .spawn((key_badge(config.prompt_key_px), InteractButton))
                .with_child((
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(config.prompt_key_px * 0.5),
                        weight: FontWeight::BOLD,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    Pickable::IGNORE,
                    InteractKey,
                ));
            prompt.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(config.prompt_key_px * 0.5),
                    ..default()
                },
                TextColor(TEXT_BODY),
                Pickable::IGNORE,
                InteractVerb,
            ));
        });
}

/// Shows the prompt while something stands in reach during play, naming the
/// key Interact is bound to (so a rebind shows) and what it does there.
pub(super) fn show_the_interact_prompt(
    (screen, controls, in_reach): (Res<State<GameScreen>>, Res<ControlBindings>, Res<InReach>),
    things: Query<(
        &Interactable,
        Has<devices::Device>,
        Has<boss_drops::BossDrop>,
    )>,
    mut prompts: Query<&mut Visibility, With<InteractPrompt>>,
    mut buttons: Query<&mut Pickable, With<InteractButton>>,
    mut keys: Query<&mut Text, With<InteractKey>>,
    mut verbs: Query<&mut Text, (With<InteractVerb>, Without<InteractKey>)>,
) {
    let thing = in_reach
        .0
        .filter(|_| *screen.get() == GameScreen::Playing)
        .and_then(|target| things.get(target).ok());
    for mut visibility in &mut prompts {
        visibility.set_if_neq(if thing.is_some() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
    for mut pickable in &mut buttons {
        pickable.set_if_neq(if thing.is_some_and(|(_, device, shard)| shard || device) {
            Pickable::default()
        } else {
            Pickable::IGNORE
        });
    }
    let Some((thing, _, _)) = thing else {
        return;
    };
    let label = controls.primary_label(GameAction::Interact);
    for mut text in &mut keys {
        if text.0 != label {
            text.0.clone_from(&label);
        }
    }
    for mut text in &mut verbs {
        if text.0 != thing.verb {
            text.0 = thing.verb.to_string();
        }
    }
}
