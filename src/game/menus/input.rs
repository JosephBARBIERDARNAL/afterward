//! Walking a menu and pressing its buttons, with the mouse or the keyboard.
//!
//! This decides *which* button the player is on and *that* one was pressed; it
//! does not carry it out. A press leaves a [`MenuPressed`], which
//! `screens::handle_screen_input` performs for mouse and keyboard alike.

use super::*;
use crate::game::{save::PlayerSave, touch::UiPointer};

/// A menu button the player pressed.
#[derive(Message, Clone, Copy)]
pub(in crate::game) struct MenuPressed {
    pub(in crate::game) action: MenuAction,
    /// How far along a volume bar a click landed, 0 to 1. `None` whenever the
    /// press did not aim inside one, which is every press but that.
    pub(in crate::game) along_bar: Option<f32>,
}

#[derive(SystemParam)]
pub(in crate::game) struct MenuInput<'w, 's> {
    screen: Res<'w, State<GameScreen>>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    controls: Res<'w, ControlBindings>,
    focus: ResMut<'w, MenuFocus>,
    settings: ResMut<'w, PlayerSettings>,
    preferences: Res<'w, PreferencesDir>,
    sounds: ResMut<'w, SoundQueue>,
    save: Res<'w, PlayerSave>,
    choice: Res<'w, SlotChoice>,
    session: Res<'w, RunSession>,
    start_room: Res<'w, StartRoom>,
    buttons: Query<'w, 's, (Entity, &'static MenuButton)>,
    bars: Query<
        'w,
        's,
        (
            &'static VolumeBar,
            &'static ComputedNode,
            &'static UiGlobalTransform,
        ),
    >,
    pointer: UiPointer<'w, 's>,
}

pub(in crate::game) fn navigate_menus(
    input: MenuInput,
    mut pointer_overs: MessageReader<PointerOver>,
    mut pointer_clicks: MessageReader<PointerClick>,
    mut presses: MessageWriter<MenuPressed>,
) {
    let MenuInput {
        screen,
        keys,
        controls,
        mut focus,
        mut settings,
        preferences,
        mut sounds,
        save,
        choice,
        session,
        start_room,
        buttons,
        bars,
        pointer,
    } = input;
    let screen = *screen.get();
    let actions = MenuAction::of(screen, &save, &choice, PausedIn::of(&session, *start_room));
    let Some(standing_on) = focus.settle(screen, actions.len()) else {
        return;
    };
    // While the controls screen listens for a key to bind, every key belongs
    // to that, and the mouse must not walk the focus off the row being bound.
    if controls.rebinding.is_some() {
        return;
    }

    // Only a button of the screen on show counts: another screen's may stand
    // laid out but hidden, with an index this menu also has.
    let on_screen = |button: &MenuButton| actions.get(button.index) == Some(&button.action);
    let aimed_at = |entity, at| {
        buttons
            .get(entity)
            .ok()
            .filter(|(_, button)| on_screen(button))
            .map(|(entity, button)| (entity, *button, at))
    };
    let pointed_at = pointer_overs
        .read()
        .filter_map(|over| aimed_at(over.entity, over.pointer.position))
        .last();
    let clicked = pointer_clicks
        .read()
        .filter(|click| click.button == PointerButton::Primary)
        .filter_map(|click| aimed_at(click.entity, click.pointer.position))
        .last();
    // Hover and click move focus without playing a visual effect.
    if let Some((_, button, _)) = pointed_at.filter(|(_, button, _)| button.index != standing_on) {
        focus.point_at(button.index);
        sounds.push(SoundCue::UiMove);
    }
    if let Some((_, button, _)) = clicked {
        focus.point_at(button.index);
    }

    // The arrows walk the list.
    let step = isize::from(controls.just_pressed(GameAction::NavigateDown, &keys))
        - isize::from(controls.just_pressed(GameAction::NavigateUp, &keys));
    if step != 0 {
        focus.walk(step, actions.len());
        sounds.push(SoundCue::UiMove);
    }
    if screen == GameScreen::Saves && choice.deleting.is_none() && choice.overwriting.is_none() {
        let horizontal = isize::from(controls.just_pressed(GameAction::MoveRight, &keys))
            - isize::from(controls.just_pressed(GameAction::MoveLeft, &keys));
        if horizontal != 0 {
            let slot = match actions.get(focus.index) {
                Some(MenuAction::PickSlot(slot) | MenuAction::DeleteSlot(slot)) => *slot,
                _ => return,
            };
            let next = (slot as isize + horizontal).rem_euclid(save::SLOTS as isize) as usize;
            if let Some(index) = actions
                .iter()
                .position(|action| *action == MenuAction::PickSlot(next))
            {
                focus.point_at(index);
                sounds.push(SoundCue::UiMove);
            }
        }
    }
    let standing_on = focus.index;

    // Left and right move the volume the focus is standing on.
    if let Some(MenuAction::Volume(channel)) = actions.get(standing_on) {
        let right = controls.just_pressed(GameAction::MoveRight, &keys);
        if right || controls.just_pressed(GameAction::MoveLeft, &keys) {
            settings.step_volume(*channel, right);
            settings::save_settings(&settings, &preferences);
            sounds.push(SoundCue::UiMove);
        }
    }
    // They flip a switch too, either way.
    if let Some(&MenuAction::Toggle(switch)) = actions.get(standing_on)
        && (controls.just_pressed(GameAction::MoveRight, &keys)
            || controls.just_pressed(GameAction::MoveLeft, &keys))
    {
        settings.flip(switch);
        settings::save_settings(&settings, &preferences);
        sounds.push(SoundCue::UiMove);
    }

    // A click presses the button it landed on, and a click inside a volume bar
    // also says where along it to set that volume. The confirm key presses the
    // button the focus is standing on.
    let pressed = if let Some((_, button, at)) = clicked {
        Some(MenuPressed {
            action: button.action,
            along_bar: match button.action {
                MenuAction::Volume(channel) => bars
                    .iter()
                    .find(|(bar, _, _)| bar.0 == channel)
                    .and_then(|(_, node, transform)| {
                        let width = node.size.x * node.inverse_scale_factor;
                        let middle = transform.translation.x * node.inverse_scale_factor;
                        let along = (pointer.at(at).x - middle) / width.max(f32::EPSILON) + 0.5;
                        (0.0..=1.0).contains(&along).then_some(along)
                    }),
                _ => None,
            },
        })
    } else if controls.just_pressed(GameAction::Interact, &keys)
        || controls.just_pressed(GameAction::Confirm, &keys)
    {
        actions.get(standing_on).map(|action| MenuPressed {
            action: *action,
            along_bar: None,
        })
    } else {
        None
    };
    presses.write_batch(pressed);
}
