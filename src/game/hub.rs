//! The Hub, room 0: where death leads back to and every later run is started
//! from. It holds no enemies, so what keeps it alive is laid here as it opens
//! (`room_flow.hub`): faint echoes of the hero, one for each run that died,
//! each on one of the room's `echo_spots` drawn at random, standing about
//! and now and then coming apart to form again elsewhere.
//!
//! One key turns to the next weapon unlocked, anywhere in it, the hero
//! forming again out of their dust; its name and the key stand at the bottom
//! left. A run starts through the rift and no other way: Interact on it says
//! what the run takes (`GameScreen::ConfirmRun`), and confirming sends the
//! hero off as smoke.

use super::*;
use crate::{
    data::{DeviceKind, SpawnPosition},
    game::{
        devices::Device,
        ui_style::{BODY_PX, HEADING_PX, TEXT, key_badge, label, text_shadow},
    },
};
use bevy::sprite::Anchor;

/// A faint copy of the hero, standing for a run that died.
#[derive(Component)]
pub(super) struct Echo {
    /// The spot of the Hub's `echo_spots` it stands on.
    spot: usize,
    stance: EchoStance,
    /// Seconds since it was laid, which its breathing is paced by.
    clock_s: f32,
    /// Where in its breath it started, so the echoes never breathe as one.
    phase: f32,
    /// Its own draws, so the Hub's echoes never shift the run's.
    random: RandomState,
}

enum EchoStance {
    Standing {
        left_s: f32,
    },
    /// Coming apart, then forming on its new spot.
    Fading {
        left_s: f32,
    },
    Forming {
        left_s: f32,
    },
}

/// The hero laid in the Hub, in a run or in the editor.
#[derive(Component)]
pub(super) struct HubHero;

const IDLE: &str = "player_idle";
const DISSOLVE: &str = "player_dissolve";
const MATERIALIZE: &str = "player_materialize";
/// Just behind the hero.
const ECHO_Z: f32 = 3.9;
/// The echoes are the hero's smoke gone cold: its own sheets, drawn paler.
const ECHO_TINT: (f32, f32, f32) = (0.78, 0.74, 1.0);

/// What laying the Hub out reads.
#[derive(SystemParam)]
pub(super) struct HubParts<'w> {
    data: Res<'w, GameData>,
    save: Res<'w, PlayerSave>,
    sheets: Res<'w, SpriteSheets>,
    random: ResMut<'w, RandomState>,
}

/// As the Hub opens (its hero laid), stands its echoes.
pub(super) fn wake_the_hub(
    mut commands: Commands,
    parts: HubParts,
    opened: Query<(), (Added<PlayerBody>, With<HubHero>)>,
) {
    let HubParts {
        data,
        save,
        sheets,
        mut random,
    } = parts;
    if opened.is_empty() {
        return;
    }
    let hub = &data.gameplay.room_flow.hub;
    let slot = save.slot();

    let echoes = &hub.echoes;
    let Some(idle) = sheets.0.get(IDLE) else {
        return;
    };
    let animations = &data.player_animations;
    let size =
        idle.frame_size * animations.body_height_h * H_WORLD_UNITS / animations.body_height_px;
    let px_per_h = animations.body_height_px / animations.body_height_h;
    let anchor = Anchor(Vec2::new(
        0.0,
        (idle.frame_size.y - animations.feet_row_px + px_per_h / 2.0) / idle.frame_size.y - 0.5,
    ));
    let spots = data
        .rooms
        .get(&RoomConfig::HUB_ID)
        .map_or(&[][..], |room| &room.echo_spots);
    // One echo for each run that died, as long as there are spots for them,
    // each on one drawn at random among those still free.
    let deaths = usize::try_from(slot.deaths).unwrap_or(usize::MAX);
    let mut free = (0..spots.len()).collect::<Vec<_>>();
    for _ in 0..deaths.min(spots.len()) {
        let spot = free.swap_remove(random.index(free.len()));
        let Some(&at) = spots.get(spot) else {
            continue;
        };
        let mut own = RandomState(random.next_u64().max(1));
        let mut sprite = Sprite::from_atlas_image(
            idle.image.clone(),
            TextureAtlas {
                layout: idle.layout.clone(),
                index: own.index(idle.frames),
            },
        );
        sprite.custom_size = Some(size);
        sprite.flip_x = own.roll() < 0.5;
        let left_s = own.roll() * echoes.linger_s[1];
        commands.spawn((
            sprite,
            anchor,
            Transform::from_translation(echo_at(at)),
            AnimatedSprite {
                sheet: IDLE.to_owned(),
                frame: 0,
                frames: idle.frames,
                timer: Timer::from_seconds(1.0 / idle.fps, TimerMode::Repeating),
                looping: true,
            },
            Echo {
                spot,
                stance: EchoStance::Standing { left_s },
                clock_s: 0.0,
                phase: own.roll(),
                random: own,
            },
            RoomEntity,
        ));
    }
}

/// Breathes the echoes, and now and then has one come apart and form again
/// on a spot none of the others stands on.
pub(super) fn stir_the_echoes(
    time: Res<Time>,
    data: Res<GameData>,
    sheets: Res<SpriteSheets>,
    mut echoes: Query<(&mut Echo, &mut Sprite, &mut AnimatedSprite, &mut Transform)>,
) {
    let config = &data.gameplay.room_flow.hub.echoes;
    let spots = data
        .rooms
        .get(&RoomConfig::HUB_ID)
        .map_or(&[][..], |room| &room.echo_spots);
    let clip_s = |key: &str| {
        sheets
            .0
            .get(key)
            .map_or(0.0, |sheet| sheet.frames as f32 / sheet.fps)
    };
    let mut taken = echoes
        .iter()
        .map(|(echo, ..)| echo.spot)
        .collect::<Vec<_>>();
    let delta_s = time.delta_secs();
    for (mut echo, mut sprite, mut animation, mut transform) in &mut echoes {
        echo.clock_s += delta_s;
        let breath = (std::f32::consts::TAU * (echo.clock_s / config.breathe_s + echo.phase)).sin();
        let mut alpha = config.opacity;
        let random_spot = |random: &mut RandomState, taken: &[usize]| {
            let free = (0..spots.len())
                .filter(|spot| !taken.contains(spot))
                .collect::<Vec<_>>();
            free.get(random.index(free.len().max(1))).copied()
        };
        echo.stance = match echo.stance {
            EchoStance::Standing { left_s } if left_s > delta_s => {
                alpha *= 0.8 + 0.2 * breath;
                EchoStance::Standing {
                    left_s: left_s - delta_s,
                }
            }
            EchoStance::Standing { .. } => {
                sprites::set_animation(&mut sprite, &mut animation, &sheets, DISSOLVE, false);
                EchoStance::Fading {
                    left_s: clip_s(DISSOLVE),
                }
            }
            EchoStance::Fading { left_s } if left_s > delta_s => EchoStance::Fading {
                left_s: left_s - delta_s,
            },
            EchoStance::Fading { .. } => {
                let echo = &mut *echo;
                if let Some(spot) = random_spot(&mut echo.random, &taken) {
                    taken.retain(|other| *other != echo.spot);
                    taken.push(spot);
                    echo.spot = spot;
                }
                if let Some(&at) = spots.get(echo.spot) {
                    transform.translation = echo_at(at);
                }
                sprite.flip_x = echo.random.roll() < 0.5;
                sprites::set_animation(&mut sprite, &mut animation, &sheets, MATERIALIZE, false);
                EchoStance::Forming {
                    left_s: clip_s(MATERIALIZE),
                }
            }
            EchoStance::Forming { left_s } if left_s > delta_s => EchoStance::Forming {
                left_s: left_s - delta_s,
            },
            EchoStance::Forming { .. } => {
                sprites::set_animation(&mut sprite, &mut animation, &sheets, IDLE, true);
                let [shortest, longest] = config.linger_s;
                EchoStance::Standing {
                    left_s: shortest + echo.random.roll() * (longest - shortest),
                }
            }
        };
        let (red, green, blue) = ECHO_TINT;
        sprite.color = Color::srgba(red, green, blue, alpha);
    }
}

/// Where an echo standing on `spot` is drawn: its body's middle, half an H
/// over the floor.
fn echo_at(spot: SpawnPosition) -> Vec3 {
    Vec3::new(
        spot.x_h * H_WORLD_UNITS,
        (spot.y_h + 0.5) * H_WORLD_UNITS,
        ECHO_Z,
    )
}

/// The hero, and where they stand.
type Hero = (&'static mut PlayerBody, &'static Transform);

/// Turns to the next weapon the saved game has unlocked, wherever the hero
/// stands in the Hub, and remembers it. Whatever they were throwing is cut
/// short, but a slam, which has yet to reach the floor.
pub(super) fn switch_weapon(
    mut commands: Commands,
    (keys, controls): (Res<ButtonInput<KeyCode>>, Res<ControlBindings>),
    (data, preferences): (Res<GameData>, Res<PreferencesDir>),
    (mut save, mut session): (ResMut<PlayerSave>, ResMut<RunSession>),
    mut sounds: ResMut<SoundQueue>,
    mut heroes: Query<Hero, With<HubHero>>,
) {
    if !controls.just_pressed(GameAction::SwitchWeapon, &keys) {
        return;
    }
    let Ok((mut player, transform)) = heroes.single_mut() else {
        return;
    };
    if player.slamming || player.held_still || player.dying_s.is_some() {
        return;
    }
    let held = session.held_weapon(&data);
    let next = save
        .slot()
        .unlocked_weapons(&data)
        .cycle()
        .skip_while(|id| *id != held)
        .nth(1)
        .filter(|id| *id != held)
        .cloned();
    let Some(next) = next else {
        return;
    };
    session.weapon = Some(next.clone());
    session.weapon_asked = None;
    save.slot_mut().weapon = Some(next);
    save.write(&preferences);
    player.strike = None;
    player.combo_step = 0;
    player.combo_window_s = 0.0;
    player.attack_buffer_s = 0.0;
    player.attack_held_s = None;
    player.heavy_buffer_s = 0.0;
    let draw = data.weapon(session.weapon.as_ref()).draw;
    player.start_action(
        PlayerAction::DrawWeapon(draw),
        draw.clip(&data.player_animations.clips).duration_s(),
    );
    combat::draw_the_dust_in(&mut commands, &data, transform.translation.truncate());
    sounds.push(SoundCue::DustGained);
}

/// Interact on the rift asks whether to set off, over the Hub.
pub(super) fn step_up_to_the_rift(
    (mut interact, in_reach): (interact::InteractPress, Res<InReach>),
    devices: Query<&Device>,
    mut sounds: ResMut<SoundQueue>,
    mut next_screen: ResMut<NextState<GameScreen>>,
) {
    if interact.asked()
        && in_reach
            .0
            .and_then(|entity| devices.get(entity).ok())
            .is_some_and(|device| device.config.kind == DeviceKind::Rift)
    {
        next_screen.set(GameScreen::ConfirmRun);
        sounds.push(SoundCue::UiOpen);
    }
}

/// The weapon held and the key that turns to the next, at the bottom left.
#[derive(Component)]
pub(super) struct WeaponHint;

/// The words of it.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum WeaponWords {
    Key,
    Name,
}

/// The side of the hint's key badge, and how far over the screen's bottom it
/// stands: clear of the row of what the run holds.
const HINT_KEY_PX: f32 = 32.0;
const HINT_BOTTOM_PX: f32 = 66.0;

pub(super) fn spawn_the_weapon_hint(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(24),
                bottom: px(HINT_BOTTOM_PX),
                column_gap: px(12),
                align_items: AlignItems::Center,
                ..default()
            },
            Visibility::Hidden,
            WeaponHint,
            Pickable::IGNORE,
        ))
        .with_children(|hint| {
            hint.spawn(key_badge(HINT_KEY_PX))
                .with_child((label("", BODY_PX, TEXT), WeaponWords::Key));
            hint.spawn((
                label("", HEADING_PX, TEXT),
                text_shadow(),
                FontRole::Display,
                WeaponWords::Name,
            ));
        });
}

/// Names the weapon held, in the Hub alone and only while there is another
/// to turn to.
pub(super) fn show_the_weapon(
    (screen, session): (Res<State<GameScreen>>, Res<RunSession>),
    (data, save, controls): (Res<GameData>, Res<PlayerSave>, Res<ControlBindings>),
    mut hints: Query<&mut Visibility, With<WeaponHint>>,
    mut words: Query<(&WeaponWords, &mut Text)>,
) {
    let shown = session.room_id == RoomConfig::HUB_ID
        && screen.get().shows_the_hud()
        && save.slot().unlocked_weapons(&data).nth(1).is_some();
    for mut visibility in &mut hints {
        visibility.set_if_neq(if shown {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
    if !shown {
        return;
    }
    for (word, mut text) in &mut words {
        let reading = match word {
            WeaponWords::Key => controls.primary_label(GameAction::SwitchWeapon),
            WeaponWords::Name => data.weapon(session.weapon.as_ref()).name.to_uppercase(),
        };
        if text.0 != reading {
            text.0 = reading;
        }
    }
}
