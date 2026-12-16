//! What a `rain` brings down from the ceiling: each drop is marked on the
//! floor where it will land, then falls on that mark from the top of the
//! room, hurting whoever it falls on, and breaks on the floor. Also where a
//! blink that keeps its distance (`lands_apart_h`) or makes for a perch
//! (`perch`) comes back.

use super::*;
use crate::data::{RainConfig, RainPattern};
use bevy::sprite::Anchor;

/// How many spots a blink that keeps its distance tries before it settles
/// for the farthest of them.
const SPOTS_TRIED: usize = 24;

/// One thing a `rain` brings down on `x`: marked on its floor `delay_s`
/// after the rain began, landing `warn_s` after that.
#[derive(Component)]
pub(crate) struct RainDrop {
    delay_s: f32,
    elapsed_s: f32,
    /// How high over its floor it is let go of, in world units.
    drop_height: f32,
    damage: f32,
    cause: Cause,
    rain: RainConfig,
    mark: Option<Entity>,
    body: Option<Entity>,
}

/// Brings `rain` down: its drops marked on the floor in the order its
/// pattern gives, around its mark's `feet` or out from the thrower standing
/// at `thrower_x`, each falling from the top of the `room` (its size, in
/// world units). A drop over no floor is not brought down.
pub(super) fn bring_down(
    commands: &mut Commands,
    rain: &RainConfig,
    (surfaces, room): (&Platforms, Vec2),
    (thrower_x, feet): (f32, Vec2),
    damage: f32,
    cause: Cause,
) {
    let spacing = rain.spacing_h * H_WORLD_UNITS;
    let half_width = rain.size_h.width * H_WORLD_UNITS / 2.0;
    let inside = |x: &f32| (half_width..=room.x - half_width).contains(x);
    // Each spot with its turn: the drops of one turn are marked together.
    let spots: Vec<(f32, u8)> = match rain.pattern {
        // Over the mark, then out to either side of it in turn.
        RainPattern::AroundMark => (0..i32::from(rain.drops) * 2)
            .map(|step| {
                let ring = (step + 1) / 2;
                let side = if step % 2 == 0 { 1.0 } else { -1.0 };
                feet.x + side * ring as f32 * spacing
            })
            .filter(inside)
            .take(usize::from(rain.drops))
            .zip(0..)
            .collect(),
        // Out from under the thrower both ways at once, a pair a turn.
        RainPattern::FromThrower => (0..rain.drops)
            .flat_map(|ring| {
                let offset = f32::from(ring) * spacing;
                [(thrower_x - offset, ring), (thrower_x + offset, ring)]
                    .into_iter()
                    .take(if ring == 0 { 1 } else { 2 })
            })
            .filter(|(x, _)| inside(x))
            .collect(),
    };
    for (x, turn) in spots {
        let Some(floor) = surfaces.floor_below(x, room.y) else {
            continue;
        };
        commands.spawn((
            Transform::from_xyz(x, floor, 3.6),
            Visibility::default(),
            RainDrop {
                delay_s: f32::from(turn) * rain.stagger_s,
                elapsed_s: 0.0,
                drop_height: (room.y - floor).max(0.0),
                damage,
                cause: cause.clone(),
                rain: rain.clone(),
                mark: None,
                body: None,
            },
            RoomEntity,
        ));
    }
}

/// Where a blink that keeps its distance comes back: a spot on a floor
/// between `xs`, at least `apart` from its mark's `mark_x` and half that
/// from its `feet`, drawn at random; the farthest from the mark of those
/// tried when none is far enough.
pub(super) fn spot_apart(
    surfaces: &Platforms,
    random: &mut RandomState,
    (min_x, max_x): (f32, f32),
    feet: Vec2,
    mark_x: f32,
    apart: f32,
) -> Option<Vec2> {
    let spots: Vec<Vec2> = (0..SPOTS_TRIED)
        .filter_map(|_| {
            let x = min_x + random.roll() * (max_x - min_x);
            surfaces
                .floor_below(x, feet.y + H_WORLD_UNITS)
                .map(|floor| Vec2::new(x, floor))
        })
        .collect();
    spots
        .iter()
        .find(|spot| (spot.x - mark_x).abs() >= apart && (spot.x - feet.x).abs() >= apart / 2.0)
        .or_else(|| {
            spots
                .iter()
                .max_by(|a, b| (a.x - mark_x).abs().total_cmp(&(b.x - mark_x).abs()))
        })
        .copied()
}

/// Where a blink to a perch comes back: on top of any platform of the room,
/// with room above for a body `height` tall under the room's `top`, between
/// `apart` and `within` of its mark's middle `mark` across, at least half
/// `apart` from its `feet`, and seeing the mark from `eye` above its own
/// feet. Drawn at random; `None` when no spot tried will do.
pub(super) fn perch(
    surfaces: &Platforms,
    random: &mut RandomState,
    (min_x, max_x, top): (f32, f32, f32),
    (feet, mark): (Vec2, Vec2),
    (apart, within): (f32, f32),
    (eye, height): (f32, f32),
) -> Option<Vec2> {
    (0..SPOTS_TRIED * 2)
        .filter_map(|_| {
            let x = min_x + random.roll() * (max_x - min_x);
            let floors = surfaces
                .0
                .iter()
                .filter_map(|platform| platform.floor_at(x))
                .filter(|floor| {
                    floor + height <= top
                        && !surfaces.overlap(Rect::new(
                            x - HALF_BODY_WIDTH + 1.0,
                            floor + 2.0,
                            x + HALF_BODY_WIDTH - 1.0,
                            floor + height,
                        ))
                })
                .collect::<Vec<_>>();
            if floors.is_empty() {
                return None;
            }
            floors
                .get(random.index(floors.len()))
                .map(|floor| Vec2::new(x, *floor))
        })
        .find(|spot| {
            let across = (spot.x - mark.x).abs();
            (apart..=within).contains(&across)
                && spot.distance(feet) >= apart / 2.0
                && !surfaces.blocks_sight(*spot + Vec2::Y * eye, mark)
        })
}

/// A sprite of `effect`'s sheet `size_h` tall, standing on its anchor.
fn drawn(
    sheets: &SpriteSheets,
    effect: &crate::data::EffectConfig,
    looping: bool,
) -> Option<impl Bundle> {
    let sheet = sheets.0.get(&effect.sheet)?;
    let mut sprite = Sprite::from_atlas_image(
        sheet.image.clone(),
        TextureAtlas {
            layout: sheet.layout.clone(),
            index: 0,
        },
    );
    sprite.custom_size =
        Some(sheet.frame_size * effect.size_h * H_WORLD_UNITS / sheet.frame_size.y);
    Some((
        sprite,
        Anchor::BOTTOM_CENTER,
        AnimatedSprite {
            sheet: effect.sheet.clone(),
            frame: 0,
            frames: sheet.frames,
            timer: Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating),
            looping,
        },
    ))
}

/// A drop's mark or its falling body: where it is and the frame it shows.
type RainPart = (
    &'static mut Transform,
    &'static mut Sprite,
    &'static mut AnimatedSprite,
);

#[derive(SystemParam)]
pub(in crate::game) struct RainResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    sheets: Res<'w, SpriteSheets>,
    session: ResMut<'w, RunSession>,
    sounds: ResMut<'w, SoundQueue>,
}

/// Marks, drops and breaks what every `rain` brings down.
pub(in crate::game) fn bring_down_the_rain(
    mut commands: Commands,
    resources: RainResources,
    mut players: Query<(&Transform, &mut PlayerBody), Without<RainDrop>>,
    mut drops: Query<(Entity, &Transform, &mut RainDrop), Without<PlayerBody>>,
    mut parts: Query<RainPart, (Without<RainDrop>, Without<PlayerBody>)>,
) {
    let RainResources {
        time,
        data,
        sheets,
        mut session,
        mut sounds,
    } = resources;
    let Ok((player_transform, mut player)) = players.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let player_box = player_hurtbox(player_transform.translation, &data);
    for (entity, transform, mut drop) in &mut drops {
        drop.elapsed_s += dt;
        let since_s = drop.elapsed_s - drop.delay_s;
        if since_s < 0.0 {
            continue;
        }
        let rain = drop.rain.clone();
        let spot = transform.translation.truncate();
        if drop.mark.is_none() {
            drop.mark = drawn(&sheets, &rain.mark, false).map(|mark| {
                let mark = commands.spawn((mark, Transform::default())).id();
                commands.entity(entity).add_child(mark);
                mark
            });
        }
        // The warning grows as the drop comes.
        if let Some(Ok((_, mut sprite, mut animation))) = drop.mark.map(|mark| parts.get_mut(mark))
        {
            let progress = (since_s / rain.warn_s).clamp(0.0, 1.0);
            let frame = progress * animation.frames.saturating_sub(1) as f32;
            animation.hold_frame(&mut sprite, usize::try_from(frame as i64).unwrap_or(0));
        }
        // It falls at its speed, so as to land the moment the warning ends.
        let height = rain.fall_speed_h_s * H_WORLD_UNITS * (rain.warn_s - since_s);
        if height <= drop.drop_height && height > 0.0 {
            if drop.body.is_none() {
                drop.body = drawn(&sheets, &rain.drop, true).map(|body| {
                    let body = commands
                        .spawn((body, Transform::from_xyz(0.0, height, 0.1)))
                        .id();
                    commands.entity(entity).add_child(body);
                    body
                });
            }
            if let Some(Ok((mut body, _, _))) = drop.body.map(|body| parts.get_mut(body)) {
                body.translation.y = height;
            }
            let half_width = rain.size_h.width * H_WORLD_UNITS / 2.0;
            let falling = Rect::new(
                spot.x - half_width,
                spot.y + height,
                spot.x + half_width,
                spot.y + height + rain.size_h.height * H_WORLD_UNITS,
            );
            if !falling.intersect(player_box).is_empty() {
                let hurt = apply_player_damage(
                    PlayerDamageResources {
                        commands: &mut commands,
                        data: &data,
                        session: &mut session,
                        sounds: &mut sounds,
                    },
                    PlayerDamageTarget {
                        player: &mut player,
                        transform: player_transform,
                        along: Vec2::NEG_Y,
                    },
                    drop.damage,
                    (None, drop.cause.clone()),
                );
                // One that lands on the hero breaks on them; one dashed
                // through falls on.
                if hurt == Hurt::Taken {
                    play_effect(
                        &mut commands,
                        &sheets,
                        &rain.burst.sheet,
                        falling.center().extend(6.0),
                        rain.burst.size_h,
                        false,
                    );
                    commands.entity(entity).despawn();
                    continue;
                }
            }
        }
        if since_s >= rain.warn_s {
            sounds.push(SoundCue::ProjectileEnvironmentHit);
            play_effect(
                &mut commands,
                &sheets,
                &rain.burst.sheet,
                spot.extend(6.0) + Vec3::Y * rain.burst.size_h * H_WORLD_UNITS / 2.0,
                rain.burst.size_h,
                false,
            );
            commands.entity(entity).despawn();
        }
    }
}
