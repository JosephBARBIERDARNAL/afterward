//! Briefly trace a stretch of an invisible platform's edge during a blackout.

use super::*;

#[derive(Component)]
pub(super) struct PulseClock(pub(super) Timer);

#[derive(Component)]
pub(super) struct EdgeTrace {
    platform: Entity,
    edge: usize,
    /// The stretch of the edge, measured from its first corner.
    start: f32,
    end: f32,
    trail: f32,
    life: Timer,
}

pub(super) fn send_a_pulse(
    mut commands: Commands,
    time: Res<Time>,
    stage: (Res<GameData>, Res<RunSession>),
    mut random: Local<RandomState>,
    mut clock: Query<&mut PulseClock>,
    view: Query<&Transform, With<RoomCamera>>,
    platforms: Query<(Entity, &PlatformSurface)>,
) {
    let (data, session) = stage;
    let (Ok(mut clock), Ok(view)) = (clock.single_mut(), view.single()) else {
        return;
    };
    let Some(blackout) = &data.chapter(session.chapter_id).blackout else {
        return;
    };
    if !clock.0.tick(time.delta()).is_finished() {
        return;
    }
    let [shortest, longest] = blackout.pulse_interval_s;
    clock.0 = Timer::from_seconds(
        shortest + (longest - shortest) * random.roll(),
        TimerMode::Once,
    );

    let maximum_h = blackout.pulse_length_h;
    let length_h = blackout.pulse_min_length_h.map_or(maximum_h, |minimum| {
        minimum + (maximum_h - minimum) * random.roll()
    });
    let shortest_edge_h = blackout.pulse_min_length_h.unwrap_or(0.35).max(0.35);
    let center = view.translation.truncate();
    let half_view = Vec2::new(
        data.gameplay.viewport_width_h(),
        data.gameplay.viewport.height_h,
    ) * H_WORLD_UNITS
        / 2.0;
    let mut candidates = Vec::new();
    for (platform, surface) in &platforms {
        let corners = surface.corners();
        for (edge, (from, to)) in corners
            .into_iter()
            .zip(corners.into_iter().cycle().skip(1))
            .enumerate()
        {
            let delta = to - from;
            let length = delta.length();
            if length < shortest_edge_h * H_WORLD_UNITS {
                continue;
            }
            let along = (center - from).dot(delta) / delta.length_squared();
            let span = (length_h * H_WORLD_UNITS / length).min(1.0);
            let start = (along - span * 0.5).clamp(0.0, 1.0 - span);
            let middle = from + delta * (start + span * 0.5);
            if (middle - center).abs().cmplt(half_view).all() {
                candidates.push((platform, edge, start, start + span));
            }
        }
    }
    if candidates.is_empty() {
        return;
    }
    let Some(&(platform, edge, mut start, mut end)) =
        candidates.get(random.index(candidates.len()))
    else {
        return;
    };
    if random.roll() < 0.5 {
        std::mem::swap(&mut start, &mut end);
    }
    // A bright stroke followed by two smaller sparks.
    for trail in [0.0, 1.0, 2.0] {
        commands.spawn((
            Sprite::from_color(Color::from(blackout.silhouette).with_alpha(0.0), Vec2::ZERO),
            Transform::default(),
            EdgeTrace {
                platform,
                edge,
                start,
                end,
                trail,
                life: Timer::from_seconds(blackout.pulse_duration_s, TimerMode::Once),
            },
            Unlit,
            RoomEntity,
        ));
    }
}

pub(super) fn trace_platform_edges(
    mut commands: Commands,
    time: Res<Time>,
    platforms: Query<&PlatformSurface>,
    mut traces: Query<(Entity, &mut EdgeTrace, &mut Sprite, &mut Transform)>,
) {
    for (entity, mut trace, mut sprite, mut transform) in &mut traces {
        let surface = platforms.get(trace.platform).ok();
        if trace.life.tick(time.delta()).is_finished() || surface.is_none() {
            commands.entity(entity).despawn();
            continue;
        }
        let Some(corners) = surface.map(PlatformSurface::corners) else {
            continue;
        };
        let (Some(&from), Some(&to)) = (corners.get(trace.edge), corners.get((trace.edge + 1) % 4))
        else {
            continue;
        };
        let phase = trace.life.fraction();
        let delta = to - from;
        let head = (phase * 1.3 - trace.trail * 0.15).clamp(0.0, 1.0);
        let tail = (head - 0.16 / (1.0 + trace.trail)).max(0.0);
        let span = trace.end - trace.start;
        let middle = trace.start + span * (head + tail) / 2.0;
        let length = delta.length() * span.abs() * (head - tail);
        let alpha = (phase * std::f32::consts::PI).sin() * 0.55 / (1.0 + trace.trail);
        sprite.color = sprite.color.with_alpha(alpha);
        sprite.custom_size = Some(Vec2::new(length, 0.033 * H_WORLD_UNITS));
        let bow = (head * std::f32::consts::PI).sin();
        let outward = -delta.perp().normalize_or_zero();
        let lift = (0.03 + 0.045 * trace.trail) * H_WORLD_UNITS;
        transform.translation = (from + delta * middle + outward * lift * bow).extend(1.5);
        transform.rotation =
            Quat::from_rotation_z(delta.to_angle() + 0.18 * span.signum() * (1.0 - 2.0 * head));
    }
}
