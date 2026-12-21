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
        app.add_message::<combat::EchoedBlow>()
            .add_message::<EnemyEchoed>()
            .add_systems(Update, fade_the_ghosts)
            .add_systems(
                Update,
                (
                    (follow_the_hero, crack_the_glass, combat::land_the_echoes)
                        .chain()
                        .run_if(in_state(GameScreen::Playing)),
                    show_the_reflection,
                    show_the_cracks,
                )
                    .chain()
                    .after(combat::throw_weapon_moves)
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

/// A blow a reflection will throw: where it lands, from where, what it
/// deals enemies (the hero's blows only) and what it costs the hero.
pub(super) struct Echo {
    pub(super) due: f32,
    pub(super) area: Rect,
    pub(super) from_x: f32,
    pub(super) blow: Option<combat::EchoedBlow>,
    pub(super) hero: (f32, Cause),
    pub(super) crack: Entity,
    /// The enemy's reflection, for an enemy's blow.
    pub(super) ghost: Option<Ghost>,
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

/// A blow of an enemy's its reflection throws again (`echo` of its type):
/// `area` is where it lands, turned round already.
#[derive(Message, Clone)]
pub(super) struct EnemyEchoed {
    pub(super) enemy: Entity,
    pub(super) area: Rect,
    pub(super) from_x: f32,
    pub(super) damage: f32,
    pub(super) cause: Cause,
    pub(super) delay_s: f32,
}

/// Every blow the hero throws, and every one an enemy with an echo strikes,
/// cracks the glass where its reflection will throw it again: on the other
/// side of where it was thrown from.
fn crack_the_glass(
    mut commands: Commands,
    (mut thrown, mut struck): (
        MessageReader<combat::EchoedBlow>,
        MessageReader<EnemyEchoed>,
    ),
    mut rooms: Query<&mut MirrorRoom>,
    bodies: Query<(&Sprite, &Anchor, &Transform), With<combat::EnemyBody>>,
) {
    let Ok(mut room) = rooms.single_mut() else {
        thrown.clear();
        struck.clear();
        return;
    };
    let awake = room.awake();
    for blow in thrown.read().filter(|_| awake) {
        let area = blow.area;
        let mirrored = Rect::new(
            2.0 * blow.from_x - area.max.x,
            area.min.y,
            2.0 * blow.from_x - area.min.x,
            area.max.y,
        );
        let due = room.clock + room.config.delay_s;
        let crack = room.crack(&mut commands, mirrored, blow.from_x, due);
        let hero = (room.config.hero_damage, Cause::device("reflection"));
        room.echoes.push(Echo {
            due,
            area: mirrored,
            from_x: blow.from_x,
            blow: Some(blow.turned_to(mirrored)),
            hero,
            crack,
            ghost: None,
        });
    }
    for echoed in struck.read().filter(|_| awake) {
        let due = room.clock + echoed.delay_s;
        let crack = room.crack(&mut commands, echoed.area, echoed.from_x, due);
        let ghost = bodies
            .get(echoed.enemy)
            .ok()
            .map(|(sprite, anchor, transform)| Ghost {
                sprite: sprite.clone(),
                anchor: *anchor,
                transform: *transform,
            });
        room.echoes.push(Echo {
            due,
            area: echoed.area,
            from_x: echoed.from_x,
            blow: None,
            hero: (echoed.damage, echoed.cause.clone()),
            crack,
            ghost,
        });
    }
    room.echoes
        .sort_by(|one, other| one.due.total_cmp(&other.due));
    // Once the room is won, the blows still to come are let go.
    if !awake {
        for echo in room.echoes.drain(..) {
            commands.entity(echo.crack).despawn();
        }
    }
}

impl MirrorRoom {
    /// Cracks the glass over `area`, filling from the side of `from_x`
    /// until `due`.
    fn crack(&self, commands: &mut Commands, area: Rect, from_x: f32, due: f32) -> Entity {
        let from = if area.center().x < from_x { 1.0 } else { -1.0 };
        let warning = Color::from(self.config.warning);
        commands
            .spawn((
                Sprite {
                    color: warning.with_alpha(CRACK_FIRST),
                    custom_size: Some(area.size()),
                    ..default()
                },
                Transform::from_translation(area.center().extend(CRACK_Z)),
                Crack {
                    born: self.clock,
                    due,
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
            .id()
    }
}

/// An enemy's reflection, seen for a moment as it strikes: the enemy as it
/// stood, the other way round, in crimson, fading.
pub(super) struct Ghost {
    sprite: Sprite,
    anchor: Anchor,
    transform: Transform,
}

#[derive(Component)]
struct Fading {
    left_s: f32,
    of_s: f32,
}

/// How long an enemy's reflection is seen as it strikes.
const GHOST_S: f32 = 0.35;

impl Ghost {
    pub(super) fn show(self, commands: &mut Commands, config: &ChapterMirror) {
        commands.spawn((
            Sprite {
                flip_x: !self.sprite.flip_x,
                color: Color::WHITE.with_alpha(config.opacity),
                ..self.sprite
            },
            Anchor(Vec2::new(-self.anchor.0.x, self.anchor.0.y)),
            Transform {
                translation: self.transform.translation.with_z(REFLECTION_Z),
                ..self.transform
            },
            shaders::FlatSilhouette {
                fill: Color::from(config.warning),
                rim: Some(Color::from(config.rim)),
            },
            Fading {
                left_s: GHOST_S,
                of_s: GHOST_S,
            },
            Unlit,
            RoomEntity,
        ));
    }
}

fn fade_the_ghosts(
    mut commands: Commands,
    time: Res<Time>,
    mut ghosts: Query<(Entity, &mut Sprite, &mut Fading)>,
) {
    for (entity, mut sprite, mut fading) in &mut ghosts {
        fading.left_s -= time.delta_secs();
        if fading.left_s <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let alpha = sprite.color.alpha();
        sprite
            .color
            .set_alpha(alpha.min(fading.left_s / fading.of_s));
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
