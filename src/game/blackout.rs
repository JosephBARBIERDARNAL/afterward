//! The blackout: a room with no light but what passes through it. Its
//! platforms are drawn like any other's and stand unlit, so `lighting` shows
//! them only round the hero, round a body that glows and along the arcs that
//! jump over their surfaces. Their pale lip alone never quite goes out
//! (`edge_hint`). Far behind, a swell of light now and then passes over
//! something enormous.
//!
//! Tuned from `blackout:` of the chapter's file.

use super::*;
use crate::{
    data::{Blackout, RectH},
    game::{entrances::EnemyEntrance, lighting::Light, room_art::Side, shaders::FlatSilhouette},
};

/// Waits for the next arc, and knows the surfaces one may run along.
#[derive(Component)]
pub(super) struct PulseClock {
    pub(super) timer: Timer,
    pub(super) surfaces: Vec<Surface>,
}

/// Waits for the next glimpse.
#[derive(Component)]
pub(super) struct GlimpseClock(Timer);

/// A bare stretch of a platform's outside, in H, and the way it faces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Surface {
    pub(super) from: Vec2,
    pub(super) to: Vec2,
    pub(super) outward: Vec2,
}

/// An arc running along a surface: its light goes with its head, and an
/// afterglow stays where it went.
#[derive(Component)]
pub(super) struct Spark {
    surface: usize,
    /// From where it set off to where it dies, in H.
    run_h: Vec2,
    age_s: f32,
}

#[derive(Component)]
pub(super) struct Afterglow;

/// A straight piece of an arc, `at` this share of its run.
#[derive(Component)]
pub(super) struct SparkPiece {
    at: f32,
    strength: f32,
}

/// A light passing behind the room.
#[derive(Component)]
pub(super) struct Glimpse {
    life: Timer,
    drift_h_s: f32,
}

/// The pale edge of a floor, the only thing the hint of the edges shows.
#[derive(Component)]
pub(super) struct FloorLip;

/// How hot a body burns: 1 as it strikes, cooling after.
#[derive(Component)]
pub(super) struct Heat(pub(super) f32);

/// Paler than anything of the station's art (`HINTED` of the lighting
/// shader), two art pixels thick, over the platforms and the blocks set into
/// their corners, and under the bodies.
const LIP: &str = "surfaces/textures/power_station/lip.png";
const LIP_PX_PER_H: f32 = 32.0;
const LIP_H: f32 = 2.0 / LIP_PX_PER_H;
const LIP_Z: f32 = 1.2;
/// The share of its burning an arc takes to run its length, and how long a
/// piece takes to light up, so none of it snaps on.
const RUN_SHARE: f32 = 0.4;
const KINDLE_S: f32 = 0.08;
/// How long one piece is, and how thick, in H.
const PIECE_H: f32 = 0.34;
const THICK_H: f32 = 0.034;
/// An arc's light stands this far off its surface, to fall on it.
const LIGHT_OFF_H: f32 = 0.3;
const SPARK_Z: f32 = 1.5;
/// How much of the afterglow is drawn along the arc's own line.
const EMBER: f32 = 0.4;
/// The heat a wind-up starts at, so it shows at once, and how fast it cools.
const FIRST_HEAT: f32 = 0.35;
const COOLING_S: f32 = 0.3;
/// A glimpse lights the backdrop alone: next to no light for the room, of
/// which the backdrop takes a great many times its share.
const GLIMPSE_IN_THE_ROOM: f32 = 0.001;

/// What can be touched of the room's platforms: no seam between two of them,
/// nothing that faces out of the room, and stretches that meet made one.
pub(super) fn bare_surfaces(room: &RoomConfig, data: &GameData) -> Vec<Surface> {
    let (width, height) = (room.size.width_h, room.size.height_h);
    let rect = |x, y, width, height| RectH {
        x,
        y,
        width,
        height,
    };
    let platforms = PlatformSurface::of_room(room, data)
        .into_iter()
        .filter(|surface| surface.tilt.is_none())
        .map(|surface| {
            rect(
                surface.left / H_WORLD_UNITS,
                surface.bottom / H_WORLD_UNITS,
                (surface.right - surface.left) / H_WORLD_UNITS,
                (surface.top - surface.bottom) / H_WORLD_UNITS,
            )
        })
        .collect::<Vec<_>>();
    let mut covers = platforms.clone();
    covers.extend([
        rect(-9.0, -9.0, 9.0, height + 18.0),
        rect(width, -9.0, 9.0, height + 18.0),
        rect(-9.0, -9.0, width + 18.0, 9.0),
        rect(-9.0, height, width + 18.0, 9.0),
    ]);
    let mut bare = Vec::new();
    for (side, outward) in [
        (Side::Top, Vec2::Y),
        (Side::Bottom, Vec2::NEG_Y),
        (Side::Left, Vec2::NEG_X),
        (Side::Right, Vec2::X),
    ] {
        let mut spans = platforms
            .iter()
            .flat_map(|platform| {
                let across = match side {
                    Side::Top => platform.top(),
                    Side::Bottom => platform.y,
                    Side::Left => platform.x,
                    Side::Right => platform.right(),
                };
                side.uncovered(platform, &covers)
                    .into_iter()
                    .map(move |(from, to)| (across, from, to))
            })
            .collect::<Vec<_>>();
        spans.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut joined = Vec::<(f32, f32, f32)>::new();
        for (across, from, to) in spans {
            match joined.last_mut() {
                Some(last) if (last.0 - across).abs() < 0.01 && from <= last.2 + 0.01 => {
                    last.2 = last.2.max(to);
                }
                _ => joined.push((across, from, to)),
            }
        }
        bare.extend(joined.into_iter().map(|(across, from, to)| {
            let place = |along| match side {
                Side::Top | Side::Bottom => Vec2::new(along, across),
                Side::Left | Side::Right => Vec2::new(across, along),
            };
            Surface {
                from: place(from),
                to: place(to),
                outward,
            }
        }));
    }
    bare
}

/// Lays the lip along every floor there is to stand on, and starts the room's
/// clocks.
pub(super) fn lay_the_dark(
    commands: &mut Commands,
    room: &RoomConfig,
    data: &GameData,
    blackout: &Blackout,
    asset_server: &AssetServer,
) {
    let surfaces = bare_surfaces(room, data);
    let lip = room_art::load_texture(asset_server, LIP);
    for floor in surfaces.iter().filter(|surface| surface.outward == Vec2::Y) {
        let size = Vec2::new(floor.to.x - floor.from.x, LIP_H);
        let middle = floor.from + Vec2::new(size.x, -size.y) / 2.0;
        commands.spawn((
            Sprite {
                rect: Some(Rect::new(
                    floor.from.x * LIP_PX_PER_H,
                    0.0,
                    floor.to.x * LIP_PX_PER_H,
                    LIP_H * LIP_PX_PER_H,
                )),
                custom_size: Some(size * H_WORLD_UNITS),
                ..Sprite::from_image(lip.clone())
            },
            Transform::from_translation((middle * H_WORLD_UNITS).extend(LIP_Z)),
            FloorLip,
            RoomEntity,
        ));
    }
    commands.spawn((
        PulseClock {
            timer: Timer::from_seconds(blackout.pulse_interval_s[0], TimerMode::Once),
            surfaces,
        },
        GlimpseClock(Timer::from_seconds(
            blackout.glimpse.interval_s[0] / 2.0,
            TimerMode::Once,
        )),
        RoomEntity,
    ));
}

/// The hero's aura, the line round them and the light they throw on the room.
pub(super) fn light_the_hero(hero: &mut EntityCommands, blackout: &Blackout) {
    hero.insert((
        Glowing {
            color: Color::from(blackout.hero_glow),
            radius_h: blackout.hero_glow_radius_h,
            brightness: blackout.hero_glow_strength,
        },
        shaders::RingColor(Color::from(blackout.hero_outline)),
        soaking(
            Color::from(blackout.hero_glow),
            (blackout.hero_light_radius_h, blackout.hero_light),
            blackout,
        ),
    ));
}

/// A light that platforms stop, but not before it has sunk into them.
fn soaking(color: Color, (radius_h, intensity): (f32, f32), blackout: &Blackout) -> Light {
    Light {
        color: LinearRgba::from(color),
        radius_h,
        intensity,
        shadows: true,
        soak_h: blackout.soak_h,
        offset_h: Vec2::ZERO,
        reach_h: Vec2::ZERO,
        beam_width_h: 0.0,
        backdrop_share: Some(0.0),
        spread_deg: None,
    }
}

/// The blackout of the chapter being played.
#[derive(SystemParam)]
pub(super) struct Dark<'w> {
    data: Res<'w, GameData>,
    session: Res<'w, RunSession>,
    time: Res<'w, Time>,
}

impl Dark<'_> {
    fn blackout(&self) -> Option<&Blackout> {
        self.data.chapter(self.session.chapter_id).blackout.as_ref()
    }
}

/// Now and then sends an arc along a surface in view, never one that has one.
pub(super) fn strike_an_arc(
    mut commands: Commands,
    dark: Dark,
    mut random: Local<RandomState>,
    mut clocks: Query<&mut PulseClock>,
    view: Query<&Transform, With<RoomCamera>>,
    sparks: Query<&Spark>,
) {
    let (Ok(mut clock), Ok(view), Some(blackout)) =
        (clocks.single_mut(), view.single(), dark.blackout())
    else {
        return;
    };
    if !clock.timer.tick(dark.time.delta()).is_finished()
        || sparks.iter().count() >= blackout.arc.at_once
    {
        return;
    }
    let between = |[low, high]: [f32; 2], roll: f32| low + (high - low) * roll;
    clock.timer = Timer::from_seconds(
        between(blackout.pulse_interval_s, random.roll()),
        TimerMode::Once,
    );
    let longest_h = blackout.pulse_length_h;
    let length_h = between(
        [blackout.pulse_min_length_h.unwrap_or(longest_h), longest_h],
        random.roll(),
    );
    let view_h = view.translation.truncate() / H_WORLD_UNITS;
    let half_view_h = Vec2::new(
        dark.data.gameplay.viewport_width_h(),
        dark.data.gameplay.viewport.height_h,
    ) / 2.0;
    // Of each surface, the stretch in view long enough for an arc to read.
    let in_view = clock
        .surfaces
        .iter()
        .enumerate()
        .filter(|(index, _)| sparks.iter().all(|spark| spark.surface != *index))
        .filter_map(|(index, surface)| {
            let (low, high) = (view_h - half_view_h, view_h + half_view_h);
            let (from, to) = (surface.from.clamp(low, high), surface.to.clamp(low, high));
            // Moved across itself by the clamp, it lies out of view.
            let seen = ((from - surface.from) * surface.outward).length() < 0.01;
            (seen && from.distance(to) >= 1.0).then_some((index, from, to, surface.outward))
        })
        .collect::<Vec<_>>();
    if in_view.is_empty() {
        return;
    }
    let Some(&(surface, mut from, mut to, outward)) = in_view.get(random.index(in_view.len()))
    else {
        return;
    };
    if random.roll() < 0.5 {
        std::mem::swap(&mut from, &mut to);
    }
    let along = (to - from).normalize_or_zero();
    let room_h = from.distance(to);
    let length_h = length_h.min(room_h);
    let start = from + along * (room_h - length_h) * random.roll();
    let run_h = along * length_h;

    let arc = &blackout.arc;
    let count = u16::try_from((length_h / PIECE_H).ceil() as i64)
        .unwrap_or(2)
        .max(2);
    let mut points = vec![(Vec2::ZERO, 0.0)];
    for step in 1..=count {
        let at = f32::from(step) / f32::from(count);
        let wander = along * (random.roll() - 0.5) * PIECE_H * 0.5;
        let off = outward * (0.02 + arc.stray_h * random.roll() * random.roll());
        points.push((run_h * at + wander + off, at));
    }
    let mut pieces = points
        .iter()
        .zip(points.iter().skip(1))
        .map(|(&(from, at), &(to, _))| (from, to, at, 1.0))
        .collect::<Vec<_>>();
    for _ in 0..arc.branches {
        let (mut tip, at) = points
            .get(random.index(points.len()))
            .copied()
            .unwrap_or_default();
        let lean = if random.roll() < 0.5 { -1.0 } else { 1.0 };
        for fork in 0..3 {
            let turn = outward * (0.4 + random.roll()) + along * lean * (0.2 + random.roll());
            let next = tip + turn.normalize_or_zero() * PIECE_H * (0.9 - 0.25 * fork as f32);
            pieces.push((tip, next, at, 0.7 - 0.2 * fork as f32));
            tip = next;
        }
    }
    let lit = |color, size| Light {
        offset_h: outward * LIGHT_OFF_H,
        ..soaking(color, size, blackout)
    };
    commands
        .spawn((
            Transform::from_translation((start * H_WORLD_UNITS).extend(SPARK_Z)),
            Visibility::default(),
            Spark {
                surface,
                run_h,
                age_s: 0.0,
            },
            lit(Color::from(blackout.silhouette), (arc.light_radius_h, 0.0)),
            Unlit,
            RoomEntity,
        ))
        .with_children(|spark| {
            let mut glow = lit(
                Color::from(blackout.quiet_color()),
                (arc.light_radius_h, 0.0),
            );
            glow.reach_h = run_h;
            spark.spawn((glow, Afterglow, Transform::default(), Visibility::default()));
            for (from, to, at, strength) in pieces {
                let reach = to - from;
                spark.spawn((
                    Sprite::from_color(
                        Color::NONE,
                        Vec2::new(reach.length() + THICK_H, THICK_H * strength.max(0.6))
                            * H_WORLD_UNITS,
                    ),
                    Transform::from_translation(((from + to) / 2.0 * H_WORLD_UNITS).extend(0.0))
                        .with_rotation(Quat::from_rotation_z(reach.to_angle())),
                    SparkPiece { at, strength },
                ));
            }
        });
}

/// The lights a spark hangs: its own, and its afterglow's.
type SparkLights<'w, 's> = Query<'w, 's, &'static mut Light, (With<Afterglow>, Without<Spark>)>;

/// Runs each arc along its surface, piece by piece: it kindles as the head
/// reaches it, burns down, and what is left is the quiet color, going out.
pub(super) fn run_the_arcs(
    mut commands: Commands,
    dark: Dark,
    mut sparks: Query<(Entity, &mut Spark, &mut Light, &Children)>,
    mut glows: SparkLights,
    mut pieces: Query<(&SparkPiece, &mut Sprite)>,
) {
    let Some(blackout) = dark.blackout() else {
        return;
    };
    let arc = &blackout.arc;
    let burn_s = blackout.pulse_duration_s;
    let run_s = burn_s * RUN_SHARE;
    let hot = LinearRgba::from(Color::from(blackout.silhouette));
    let quiet = LinearRgba::from(Color::from(blackout.quiet_color()));
    let fallen = |since_s: f32, over_s: f32| {
        let left = (1.0 - since_s / over_s).clamp(0.0, 1.0);
        (since_s / KINDLE_S).clamp(0.0, 1.0) * left * left
    };
    for (entity, mut spark, mut light, children) in &mut sparks {
        spark.age_s += dark.time.delta_secs();
        let age_s = spark.age_s;
        if age_s >= burn_s + arc.afterglow_s {
            commands.entity(entity).despawn();
            continue;
        }
        light.reach_h = spark.run_h * (age_s / run_s).clamp(0.0, 1.0);
        light.intensity =
            arc.light * (age_s / run_s).clamp(0.0, 1.0) * (1.0 - age_s / burn_s).max(0.0).sqrt();
        // Swells as the arc itself burns down, then dies.
        let lingering = (age_s / burn_s).min((burn_s + arc.afterglow_s - age_s) / arc.afterglow_s);
        for child in children.iter() {
            if let Ok(mut glow) = glows.get_mut(child) {
                glow.intensity = arc.afterglow_light * lingering.clamp(0.0, 1.0);
            } else if let Ok((piece, mut sprite)) = pieces.get_mut(child) {
                let since_s = age_s - piece.at * run_s;
                let burning = fallen(since_s, burn_s - run_s);
                let ember = EMBER * fallen(since_s, burn_s - run_s + arc.afterglow_s);
                sprite.color = quiet
                    .mix(&hot, (burning * 1.6).min(1.0))
                    .with_alpha(burning.max(ember) * piece.strength)
                    .into();
            }
        }
    }
}

/// The hero waits unseen while the smoke crosses to them, and so does what they
/// shine with.
pub(super) fn keep_the_waiting_hero_dark(
    screen: Res<State<GameScreen>>,
    heroes: Query<&Children, (With<PlayerBody>, With<Glowing>)>,
    mut halos: Query<&mut Visibility, With<shaders::Halo>>,
) {
    let shown = if matches!(screen.get(), GameScreen::RoomLoading | GameScreen::Crossing) {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for children in &heroes {
        for child in children.iter() {
            if let Ok(mut visibility) = halos.get_mut(child) {
                visibility.set_if_neq(shown);
            }
        }
    }
}

/// The bonus item lights its spot in its own color, so it is found from afar.
pub(super) fn light_the_bonus(
    mut commands: Commands,
    dark: Dark,
    laid: Query<Entity, Added<bonus_pickup::BonusPickup>>,
) {
    let Some(blackout) = dark.blackout() else {
        return;
    };
    for item in &laid {
        let color = Color::from(dark.data.gameplay.effects.glow.bonus_color);
        commands.entity(item).insert((
            Glowing {
                color,
                radius_h: blackout.hero_glow_radius_h,
                brightness: blackout.hero_glow_strength,
            },
            soaking(
                color,
                (blackout.hero_light_radius_h, blackout.hero_light),
                blackout,
            ),
        ));
    }
}

/// Now and then lets a light swell and die behind the room, drifting by.
pub(super) fn pass_behind_the_room(
    mut commands: Commands,
    dark: Dark,
    mut random: Local<RandomState>,
    mut clocks: Query<&mut GlimpseClock>,
    view: Query<&Transform, (With<RoomCamera>, Without<Glimpse>)>,
    mut glimpses: Query<(Entity, &mut Glimpse, &mut Light, &mut Transform)>,
) {
    let (Ok(mut clock), Ok(view), Some(blackout)) =
        (clocks.single_mut(), view.single(), dark.blackout())
    else {
        return;
    };
    let config = &blackout.glimpse;
    for (entity, mut glimpse, mut light, mut transform) in &mut glimpses {
        if glimpse.life.tick(dark.time.delta()).is_finished() {
            commands.entity(entity).despawn();
            continue;
        }
        let swell = (glimpse.life.fraction() * std::f32::consts::PI).sin();
        light.backdrop_share = Some(config.light * swell * swell / GLIMPSE_IN_THE_ROOM);
        transform.translation.x += glimpse.drift_h_s * dark.time.delta_secs() * H_WORLD_UNITS;
    }
    if !clock.0.tick(dark.time.delta()).is_finished() {
        return;
    }
    let [soonest, latest] = config.interval_s;
    clock.0 = Timer::from_seconds(
        soonest + (latest - soonest) * random.roll(),
        TimerMode::Once,
    );
    let way = if random.roll() < 0.5 { -1.0 } else { 1.0 };
    let reach_h = Vec2::X * config.radius_h;
    let off_h = Vec2::new(
        -way * 3.0 + (random.roll() - 0.5) * 8.0,
        random.roll() * 2.5,
    );
    commands.spawn((
        Light {
            shadows: false,
            offset_h: -reach_h / 2.0,
            reach_h,
            ..soaking(
                Color::from(blackout.quiet_color()),
                (config.radius_h, GLIMPSE_IN_THE_ROOM),
                blackout,
            )
        },
        Glimpse {
            life: Timer::from_seconds(config.duration_s, TimerMode::Once),
            drift_h_s: way * 1.6,
        },
        Transform::from_translation(
            view.translation.truncate().extend(0.0) + (off_h * H_WORLD_UNITS).extend(0.0),
        ),
        RoomEntity,
    ));
}

/// A body of the dark, as its heat is read and shown.
type BurningBody = (
    &'static EnemyBody,
    &'static Sprite,
    Option<&'static EnemyEntrance>,
    &'static mut Heat,
    &'static mut FlatSilhouette,
    &'static mut Light,
);

/// Every body burns in its own color and lights what is round it. Winding an
/// attack up it heats to the warning's, hottest as it strikes.
pub(super) fn heat_the_bodies(
    data: Res<GameData>,
    shown: Res<lighting::ShownRoom>,
    time: Res<Time>,
    mut bodies: Query<BurningBody>,
) {
    let Some(blackout) = shown
        .0
        .and_then(|room| data.chapter(room.chapter_id).blackout.as_ref())
    else {
        return;
    };
    for (enemy, sprite, entrance, mut heat, mut flat, mut light) in &mut bodies {
        let winding = enemy
            .attacks
            .get(enemy.active_attack)
            .filter(|_| enemy.windup_remaining > 0.0)
            .map_or(0.0, |attack| {
                let come = 1.0 - enemy.windup_remaining / attack.windup_s.max(f32::EPSILON);
                FIRST_HEAT + (1.0 - FIRST_HEAT) * come.clamp(0.0, 1.0)
            });
        heat.0 = winding.max(heat.0 - time.delta_secs() / COOLING_S).max(0.0);
        let (fill, _) = blackout.body(enemy.stronger);
        flat.fill = Color::from(fill).mix(&Color::from(blackout.warning), heat.0);
        if entrance.is_some_and(|entrance| entrance.begun && entrance.appear < 1.0) {
            continue;
        }
        light.color = LinearRgba::from(flat.fill);
        light.radius_h = blackout.enemy_light_radius_h;
        light.intensity = (blackout.enemy_light
            + (blackout.warning_light - blackout.enemy_light) * heat.0)
            * sprite.color.alpha();
        light.shadows = true;
        light.soak_h = blackout.soak_h;
        light.backdrop_share = Some(0.0);
    }
}
