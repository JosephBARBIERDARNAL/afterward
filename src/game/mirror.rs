//! Chapter 9, the Mirror (`mirror:` of its file): the hero's reflection
//! walks where they walked `delay_s` later, faced the other way, and throws
//! each of their blows again from where it was thrown, aimed behind them. A
//! crack in the glass marks where such a blow will land from the moment the
//! hero throws it, and fills until it does. The blow reaches enemies and the
//! hero alike (`combat::land_the_echoes`). The reflection is an image: nothing
//! touches it. It shows only inside the room, rising from the glass as the
//! hero walks in, and fades once the room is won.

use super::*;
use crate::data::{ChapterMirror, RoomConfig};
use bevy::sprite::Anchor;

/// Behind the hero, before the bodies' bars.
const REFLECTION_Z: f32 = 3.9;
const CRACK_Z: f32 = 3.8;
/// How faint a crack starts, and how strong it stands as its blow lands.
const CRACK_FIRST: f32 = 0.12;
const CRACK_LAST: f32 = 0.42;
/// The bright line running through a crack, in H.
const CRACK_LINE_H: f32 = 0.07;

pub(super) struct MirrorPlugin;

impl Plugin for MirrorPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<combat::EchoedBlow>().add_systems(
            Update,
            (
                (follow_the_hero, crack_the_glass, combat::land_the_echoes)
                    .chain()
                    .run_if(in_state(GameScreen::Playing)),
                show_the_reflection,
                show_the_cracks,
            )
                .chain()
                .after(combat::player_melee)
                .run_if(any_with_component::<MirrorRoom>),
        );
    }
}

/// The room's glass: what the hero did, kept long enough to be done again.
#[derive(Component)]
pub(super) struct MirrorRoom {
    pub(super) config: ChapterMirror,
    width: f32,
    /// Seconds of play in the room, the clock everything here keeps.
    pub(super) clock: f32,
    /// The hero as they were drawn, oldest first.
    frames: std::collections::VecDeque<Shown>,
    /// For how long the reflection has stood in the room, for its rise.
    inside_s: f32,
    /// For how long the room has been won, for its fade.
    fading_s: f32,
    /// What is left of its flash as it lands a blow.
    pub(super) flash_s: f32,
    /// Blows thrown and waiting to be thrown again, soonest first.
    pub(super) echoes: Vec<Echo>,
    reflection: Entity,
}

impl MirrorRoom {
    /// Whether the reflection is still at the glass, not yet faded.
    pub(super) fn awake(&self) -> bool {
        self.fading_s == 0.0
    }
}

/// The hero as drawn on one frame.
struct Shown {
    at: f32,
    sprite: Sprite,
    anchor: Anchor,
    translation: Vec3,
}

/// A blow the reflection will throw.
pub(super) struct Echo {
    pub(super) due: f32,
    pub(super) blow: combat::EchoedBlow,
    pub(super) crack: Entity,
}

/// Marks where a blow of the reflection's will land.
#[derive(Component)]
struct Crack {
    born: f32,
    due: f32,
    /// The side of the area the blow comes from: -1 for its left.
    from: f32,
}

/// The bright line running through a crack as it fills.
#[derive(Component)]
struct CrackLine;

/// The reflection's body.
#[derive(Component)]
pub(super) struct Reflection;

/// Stands the glass of `room` up: its reflection waits, unseen, for the
/// hero to walk in.
pub(super) fn raise(commands: &mut Commands, room: &RoomConfig, config: ChapterMirror) {
    let reflection = commands
        .spawn((
            Sprite::default(),
            Anchor::CENTER,
            Transform::from_xyz(0.0, 0.0, REFLECTION_Z),
            Visibility::Hidden,
            shaders::FlatSilhouette {
                fill: Color::from(config.body),
                rim: Some(Color::from(config.rim)),
            },
            Unlit,
            Reflection,
            RoomEntity,
        ))
        .id();
    commands.spawn((
        MirrorRoom {
            config,
            width: room.size.width_h * H_WORLD_UNITS,
            clock: 0.0,
            frames: default(),
            inside_s: 0.0,
            fading_s: 0.0,
            flash_s: 0.0,
            echoes: Vec::new(),
            reflection,
        },
        RoomEntity,
    ));
}

/// Keeps what the hero looks like and where they stand, frame by frame.
fn follow_the_hero(
    time: Res<Time>,
    (data, session): (Res<GameData>, Res<RunSession>),
    mut rooms: Query<&mut MirrorRoom>,
    hero: Query<(&Sprite, &Anchor, &Transform, &PlayerBody)>,
) {
    let (Ok(mut room), Ok((sprite, anchor, transform, player))) =
        (rooms.single_mut(), hero.single())
    else {
        return;
    };
    let dt = time.delta_secs();
    room.clock += dt;
    room.flash_s = (room.flash_s - dt).max(0.0);
    if session.fight_won(&data) || player.dying_s.is_some() {
        room.fading_s += dt;
    }
    let at = room.clock;
    room.frames.push_back(Shown {
        at,
        sprite: sprite.clone(),
        anchor: *anchor,
        translation: transform.translation,
    });
    // The newest frame old enough to be shown, and what came after it.
    let shown_at = at - room.config.delay_s;
    while room.frames.get(1).is_some_and(|next| next.at <= shown_at) {
        room.frames.pop_front();
    }
}

/// Every blow the hero throws cracks the glass where the reflection will
/// throw it again: on the other side of where they stood.
fn crack_the_glass(
    mut commands: Commands,
    mut thrown: MessageReader<combat::EchoedBlow>,
    mut rooms: Query<&mut MirrorRoom>,
) {
    let Ok(mut room) = rooms.single_mut() else {
        thrown.clear();
        return;
    };
    for blow in thrown.read() {
        if !room.awake() {
            continue;
        }
        let area = blow.area;
        let mirrored = Rect::new(
            2.0 * blow.from_x - area.max.x,
            area.min.y,
            2.0 * blow.from_x - area.min.x,
            area.max.y,
        );
        let from = if mirrored.center().x < blow.from_x {
            1.0
        } else {
            -1.0
        };
        let warning = Color::from(room.config.warning);
        let crack = commands
            .spawn((
                Sprite {
                    color: warning.with_alpha(CRACK_FIRST),
                    custom_size: Some(mirrored.size()),
                    ..default()
                },
                Transform::from_translation(mirrored.center().extend(CRACK_Z)),
                Crack {
                    born: room.clock,
                    due: room.clock + room.config.delay_s,
                    from,
                },
                Unlit,
                RoomEntity,
                children![(
                    Sprite {
                        color: warning,
                        custom_size: Some(Vec2::ZERO),
                        ..default()
                    },
                    Transform::from_xyz(0.0, 0.0, 0.01),
                    CrackLine,
                    Unlit,
                )],
            ))
            .id();
        let due = room.clock + room.config.delay_s;
        room.echoes.push(Echo {
            due,
            blow: blow.turned_to(mirrored),
            crack,
        });
    }
    // Once the room is won, the blows still to come are let go.
    if !room.awake() {
        for echo in room.echoes.drain(..) {
            commands.entity(echo.crack).despawn();
        }
    }
}

/// What of the reflection is redrawn each frame.
type ReflectionBody = (
    &'static mut Sprite,
    &'static mut Anchor,
    &'static mut Transform,
    &'static mut Visibility,
    &'static mut shaders::FlatSilhouette,
);

/// Draws the reflection as the hero stood `delay_s` ago, faced the other
/// way, in the room only.
fn show_the_reflection(
    time: Res<Time>,
    screen: Res<State<GameScreen>>,
    mut rooms: Query<&mut MirrorRoom>,
    mut reflections: Query<ReflectionBody, With<Reflection>>,
) {
    let Ok(mut room) = rooms.single_mut() else {
        return;
    };
    let Ok((mut sprite, mut anchor, mut transform, mut visibility, mut flat)) =
        reflections.get_mut(room.reflection)
    else {
        return;
    };
    let shown_at = room.clock - room.config.delay_s;
    let Some(shown) = room.frames.front().filter(|frame| frame.at <= shown_at) else {
        *visibility = Visibility::Hidden;
        return;
    };
    let inside = (0.0..=room.width).contains(&shown.translation.x);
    let (shown_sprite, shown_anchor, shown_translation) =
        (shown.sprite.clone(), shown.anchor, shown.translation);
    if *screen.get() == GameScreen::Playing {
        room.inside_s = if inside {
            room.inside_s + time.delta_secs()
        } else {
            0.0
        };
    }
    let config = room.config;
    let rise = (room.inside_s / config.rise_s).min(1.0);
    let fade = 1.0 - (room.fading_s / config.fade_s).min(1.0);
    let alpha = config.opacity * rise * fade;
    if !inside || alpha <= 0.0 {
        *visibility = Visibility::Hidden;
        return;
    }
    *visibility = Visibility::Inherited;
    *sprite = Sprite {
        flip_x: !shown_sprite.flip_x,
        color: Color::WHITE.with_alpha(alpha),
        ..shown_sprite
    };
    *anchor = Anchor(Vec2::new(-shown_anchor.0.x, shown_anchor.0.y));
    transform.translation = shown_translation.truncate().extend(REFLECTION_Z);
    let flash = room.flash_s / config.flash_s;
    flat.fill = Color::from(config.body).mix(&Color::from(config.warning), flash.clamp(0.0, 1.0));
}

/// A crack fills from the reflection's side as its blow comes.
fn show_the_cracks(
    rooms: Query<&MirrorRoom>,
    mut cracks: Query<(&Crack, &mut Sprite, &Children), Without<CrackLine>>,
    mut lines: Query<(&mut Sprite, &mut Transform), With<CrackLine>>,
) {
    let Ok(room) = rooms.single() else {
        return;
    };
    for (crack, mut sprite, children) in &mut cracks {
        let come = ((room.clock - crack.born) / (crack.due - crack.born).max(f32::EPSILON))
            .clamp(0.0, 1.0);
        sprite
            .color
            .set_alpha(CRACK_FIRST + (CRACK_LAST - CRACK_FIRST) * come);
        let width = sprite.custom_size.unwrap_or_default().x;
        for &child in children {
            if let Ok((mut line, mut transform)) = lines.get_mut(child) {
                let length = width * come;
                line.custom_size = Some(Vec2::new(length, CRACK_LINE_H * H_WORLD_UNITS));
                transform.translation.x = crack.from * (width - length) / 2.0;
            }
        }
    }
}
