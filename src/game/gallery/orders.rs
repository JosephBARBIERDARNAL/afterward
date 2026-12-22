//! What the gallery can be asked, by a key or by the mouse alike.

use super::*;
use bevy::{
    input::{ButtonState, keyboard::KeyboardInput},
    ui::RelativeCursorPosition,
};

#[derive(Clone, Debug, PartialEq)]
pub(in crate::game) enum Order {
    /// Show this enemy, or whatever else.
    Pick(Subject),
    /// Show the one after (1) or before (-1) it in the roster.
    Next(isize),
    Show(Act),
    /// Show the act after (1) or before (-1) the one on show.
    NextAct(isize),
    /// Turn between a type and its stronger one.
    Stronger,
    /// One more layer of armor, or unit of dust, then none.
    Armor,
    Hitboxes,
    /// Nearer, the game's own view, then nearer still.
    Zoom,
    Play,
    Speed,
    /// Move this many frames through the take.
    Step(isize),
    GoTo(usize),
    Copy,
    /// Put the panels away, or back.
    Bare,
    /// Out of a fight, or out of the gallery.
    Leave,
}

/// Something to click, and what it says of itself when pointed at.
#[derive(Component)]
pub(in crate::game) struct Press {
    pub(in crate::game) order: Order,
    pub(super) hint: String,
}

/// Turns keys into orders. While the player fights, the game hears all the
/// others; at any other time it hears none, so the hero stands where the take
/// put them.
pub(super) fn take_the_keys(
    mut gallery: ResMut<Gallery>,
    mut messages: MessageReader<KeyboardInput>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    real: Res<Time<Real>>,
) {
    let live = gallery.live();
    let shifted = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    for message in messages.read() {
        if message.state != ButtonState::Pressed {
            continue;
        }
        // Held down, only what moves along goes on.
        let (order, repeats) = match message.key_code {
            KeyCode::Escape => (Order::Leave, false),
            KeyCode::Tab => (Order::Bare, false),
            KeyCode::KeyB => (Order::Hitboxes, false),
            KeyCode::KeyZ => (Order::Zoom, false),
            key if live => {
                if !message.repeat {
                    gallery.pressed.push(key);
                }
                continue;
            }
            KeyCode::ArrowRight => (Order::Step(1), true),
            KeyCode::ArrowLeft => (Order::Step(-1), true),
            KeyCode::ArrowDown if shifted => (Order::Next(1), true),
            KeyCode::ArrowUp if shifted => (Order::Next(-1), true),
            KeyCode::ArrowDown => (Order::NextAct(1), true),
            KeyCode::ArrowUp => (Order::NextAct(-1), true),
            KeyCode::Space => (Order::Play, false),
            KeyCode::KeyS => (Order::Speed, false),
            KeyCode::KeyA => (Order::Armor, false),
            KeyCode::KeyE => (Order::Stronger, false),
            KeyCode::KeyC => (Order::Copy, false),
            _ => continue,
        };
        if repeats || !message.repeat {
            gallery.orders.push(order);
        }
    }
    if !live {
        // Shift is still to be read as held.
        let held = keys
            .get_pressed()
            .copied()
            .filter(|key| matches!(key, KeyCode::ShiftLeft | KeyCode::ShiftRight))
            .collect::<Vec<_>>();
        keys.reset_all();
        for key in held {
            keys.press(key);
        }
        gallery.pressed.clear();
        return;
    }
    // The panels hear every key first; a frame of the fight is given those
    // pressed since the last one.
    if real.delta_secs() > 0.0 {
        for key in std::mem::take(&mut gallery.pressed) {
            let held = keys.pressed(key);
            keys.release(key);
            keys.press(key);
            if !held {
                keys.release(key);
            }
        }
    }
}

pub(super) fn take_the_clicks(
    mut gallery: ResMut<Gallery>,
    mouse: Res<ButtonInput<MouseButton>>,
    presses: Query<(&RelativeCursorPosition, &Press)>,
    lines: Query<&RelativeCursorPosition, With<timeline::Line>>,
) {
    if mouse.just_pressed(MouseButton::Left)
        && let Some((_, press)) = presses.iter().find(|(cursor, _)| cursor.cursor_over())
    {
        gallery.orders.push(press.order.clone());
    }
    let Ok(cursor) = lines.single() else {
        return;
    };
    if mouse.just_pressed(MouseButton::Left) && cursor.cursor_over() && !gallery.live() {
        gallery.scrubbing = true;
    }
    if !mouse.pressed(MouseButton::Left) {
        gallery.scrubbing = false;
    }
    if gallery.scrubbing
        && let Some(along) = cursor.normalized
    {
        // From the middle of the line: -0.5 at its start, 0.5 at its end.
        let frame = (along.x + 0.5).clamp(0.0, 1.0) * gallery.track.length() as f32;
        let frame = usize::try_from(frame.round() as i64).unwrap_or(0).max(1);
        if frame != gallery.track.at {
            gallery.orders.push(Order::GoTo(frame));
        }
    }
}

/// The one `step` further along `all`, round its end.
fn along<T: PartialEq>(all: &[T], from: &T, step: isize) -> Option<usize> {
    let at = all.iter().position(|one| one == from)?;
    at.checked_add_signed(step.rem_euclid(all.len() as isize))
        .map(|next| next % all.len())
}

pub(super) fn carry_out(
    mut gallery: ResMut<Gallery>,
    data: Res<GameData>,
    (sheets, bank): (Res<SpriteSheets>, Res<audio::SoundBank>),
    mut exit: MessageWriter<bevy::app::AppExit>,
) {
    for order in std::mem::take(&mut gallery.orders) {
        gallery.stale = true;
        match order {
            Order::Pick(subject) => gallery.cast(subject, &data, &sheets, &bank),
            Order::Next(step) => {
                let roster = roster(&data, &gallery.subject);
                let next = along(&roster, &gallery.subject, step).unwrap_or(0);
                if let Some(subject) = roster.get(next) {
                    gallery.cast(subject.clone(), &data, &sheets, &bank);
                }
            }
            Order::Show(act) => {
                gallery.playing = true;
                gallery.show(act);
            }
            Order::NextAct(step) => {
                let acts = gallery
                    .acts
                    .iter()
                    .map(|named| named.act.clone())
                    // A fight takes the keys: it is only ever clicked into.
                    .filter(|act| !matches!(act, Act::Fight(_)))
                    .collect::<Vec<_>>();
                let next = along(&acts, &gallery.act, step).unwrap_or(0);
                if let Some(act) = acts.get(next) {
                    gallery.playing = true;
                    gallery.show(act.clone());
                }
            }
            Order::Stronger => {
                let enemy = gallery.subject.enemy();
                if let Some(other) = enemy.and_then(|enemy| counterpart(&data, enemy)) {
                    // The same act, if the other has it.
                    let name = gallery.act_name().to_owned();
                    gallery.cast(Subject::Enemy(other), &data, &sheets, &bank);
                    let same = gallery.acts.iter().find(|named| named.name == name);
                    if let Some(act) = same.map(|named| named.act.clone()) {
                        gallery.show(act);
                    }
                }
            }
            Order::Armor => {
                if !matches!(gallery.subject, Subject::Enemy(_) | Subject::Hero(_)) {
                    continue;
                }
                gallery.armor = (gallery.armor + 1) % (MOST_ARMOR + 1);
                let act = gallery.act.clone();
                gallery.show(act);
            }
            Order::Hitboxes => gallery.hitboxes = !gallery.hitboxes,
            Order::Zoom => gallery.zoom = (gallery.zoom + 1) % ZOOMS.len(),
            Order::Play => gallery.playing = !gallery.playing,
            Order::Speed => gallery.speed = (gallery.speed + 1) % SPEEDS.len(),
            Order::Step(step) => {
                if !gallery.live() {
                    let frame = gallery.track.at.saturating_add_signed(step);
                    gallery.go_to(frame);
                }
            }
            Order::GoTo(frame) => gallery.go_to(frame),
            Order::Copy => gallery.copied = Some(0),
            Order::Bare => gallery.bare = !gallery.bare,
            Order::Leave if gallery.live() => {
                let first = acts::first(&gallery.acts);
                gallery.playing = true;
                gallery.show(first);
            }
            Order::Leave => {
                exit.write(bevy::app::AppExit::Success);
            }
        }
    }
}

pub(super) fn is_stronger(data: &GameData, enemy: &EnemyTypeId) -> bool {
    data.chapters
        .values()
        .flat_map(|chapter| &chapter.enemy_slots)
        .any(|slot| slot.stronger == *enemy)
}

/// The stronger type of a type, or the one a stronger type is stronger than.
pub(super) fn counterpart(data: &GameData, enemy: &EnemyTypeId) -> Option<EnemyTypeId> {
    data.chapters
        .values()
        .flat_map(|chapter| &chapter.enemy_slots)
        .find_map(|slot| {
            if slot.base == *enemy {
                Some(slot.stronger.clone())
            } else {
                (slot.stronger == *enemy).then(|| slot.base.clone())
            }
        })
}

/// What follows what as the roster is gone along from `subject`: a scenery
/// leads to the next chapter's, and anything else goes through the hero's
/// weapons, the sounds, then every enemy row by row, each slot's stronger one
/// in its place if one is on show.
fn roster(data: &GameData, subject: &Subject) -> Vec<Subject> {
    if matches!(subject, Subject::Scenery(_)) {
        return [HUB]
            .iter()
            .chain(data.chapters.keys())
            .map(|place| Subject::Scenery(*place))
            .collect();
    }
    let stronger = subject
        .enemy()
        .is_some_and(|enemy| is_stronger(data, enemy));
    let enemies = casts(data).into_iter().flat_map(|cast| {
        cast.slots
            .into_iter()
            .flatten()
            .map(move |slot| if stronger { slot.stronger } else { slot.base })
            .chain(cast.boss)
    });
    data.weapons
        .weapons
        .keys()
        .map(|weapon| Subject::hero(data, weapon))
        .chain([Subject::Sounds])
        .chain(enemies.map(Subject::Enemy))
        .collect()
}
