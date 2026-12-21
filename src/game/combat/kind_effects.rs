//! How the kinds of dust are seen at work (`combat/infusions.rs` decides
//! what they do). Each has its own colour and its own way of moving
//! (`art/effects/dust_kinds.py`): Fast snaps in pale streaks from spot to
//! spot, Heavy falls in dense, dark clods, Eating crawls. A move holding a
//! kind throws it along with the weapon, in the shape of the weapon's blow
//! (`throw_along`); each body it lands on wears its hit (`land_on`), and the
//! dash trails it (`trail_the_dash`).

use super::{
    feedback::play_effect,
    flecks::{ART_PX, FLECK_Z, FleckLook, FleckMotion, fleck, scatter},
    infusions::Carried,
    *,
};
use crate::data::BladeSweep;

/// In front of the bodies and the weapon's blade, under the flecks.
const KIND_Z: f32 = 7.2;

/// The shape a move throws its dust in.
#[derive(Clone, Copy, Debug)]
pub(super) enum KindForm {
    /// Along a weapon's blow.
    Swung(BladeSweep),
    /// Out over the floor to both sides.
    Floor,
}

/// Plays the sheet `key` over `area`, stretched to it.
fn play_over(
    commands: &mut Commands,
    sheets: &SpriteSheets,
    key: &str,
    area: Rect,
    (flip_x, flip_y): (bool, bool),
) -> Option<Entity> {
    let at = area.center().extend(KIND_Z);
    let played = play_effect(commands, sheets, key, at, 1.0, flip_x)?;
    commands
        .entity(played)
        .entry::<Sprite>()
        .and_modify(move |mut sprite| {
            sprite.custom_size = Some(area.size());
            sprite.flip_y = flip_y;
        });
    Some(played)
}

/// The dust of `kind` thrown over a blow's `area`, the way it is `facing`.
pub(super) fn throw_along(
    commands: &mut Commands,
    sheets: &SpriteSheets,
    kind: DustKind,
    form: KindForm,
    (area, facing): (Rect, f32),
) {
    let (shape, flip_y) = match form {
        KindForm::Swung(BladeSweep::Down) => ("sweep", false),
        KindForm::Swung(BladeSweep::Up) => ("sweep", true),
        KindForm::Swung(BladeSweep::Thrust) => ("thrust", false),
        KindForm::Floor => ("floor", false),
    };
    let key = format!("dust_{}_{shape}", kind.key());
    play_over(commands, sheets, &key, area, (facing < 0.0, flip_y));
}

/// The dust of `kind` landing on a body at `at`, `size` times its usual
/// size.
pub(super) fn land_on(
    commands: &mut Commands,
    (data, sheets): (&GameData, &SpriteSheets),
    kind: DustKind,
    at: Vec2,
    size: f32,
) {
    play_effect(
        commands,
        sheets,
        &format!("dust_{}_hit", kind.key()),
        at.extend(KIND_Z),
        data.gameplay.dust_kinds.hit_h * size,
        false,
    );
}

/// Lights the room in `kind`'s colour from `at`.
fn light_up(commands: &mut Commands, data: &GameData, kind: DustKind, at: Vec2) {
    lighting::flare(
        commands,
        at,
        &data.gameplay.lighting.lights.hit,
        Some(infusions::kind_color(data, kind)),
    );
}

/// How tall Heavy Dust's hit is drawn, times a kind's usual hit.
const HEAVY_HIT: f32 = 1.25;

/// Heavy Dust landing on `body`, `size` times its usual size: its clods come
/// down where the body stands.
pub(super) fn weigh_on(
    commands: &mut Commands,
    (data, sheets): (&GameData, &SpriteSheets),
    body: Rect,
    size: f32,
) {
    let size = size * HEAVY_HIT;
    let height = data.gameplay.dust_kinds.hit_h * size * H_WORLD_UNITS;
    let at = Vec2::new(body.center().x, body.min.y + height / 2.0);
    land_on(commands, (data, sheets), DustKind::Heavy, at, size);
}

/// A move's Heavy Dust going off on `body`: the room lit by it and the camera
/// thrown.
pub(super) fn slam_on(
    commands: &mut Commands,
    (data, sheets): (&GameData, &SpriteSheets),
    body: Rect,
) {
    weigh_on(commands, (data, sheets), body, 1.0);
    light_up(commands, data, DustKind::Heavy, body.center());
    let impact = &data.gameplay.player.melee.impact;
    commands.spawn(impact::Impact {
        freeze_s: impact.freeze_s,
        shake_h: impact.heavy_shake_h * 1.4,
        along: Vec2::ZERO,
        hold_s: 0.0,
    });
}

/// Fast Dust snapping from one body to the next, lit where it lands; `eating`, erosion rides it
/// over (Contagion).
pub(super) fn snap(
    commands: &mut Commands,
    (data, sheets): (&GameData, &SpriteSheets),
    (from, to): (Vec2, Vec2),
    eating: bool,
    seed: &mut u32,
) {
    let way = to - from;
    let height = data.gameplay.dust_kinds.fast.streak_h * H_WORLD_UNITS;
    let area = Rect::from_center_size(from.midpoint(to), Vec2::new(way.length(), height));
    if let Some(streak) = play_over(commands, sheets, "dust_fast_snap", area, (false, false)) {
        commands.entity(streak).insert(
            Transform::from_translation(area.center().extend(KIND_Z))
                .with_rotation(Quat::from_rotation_z(way.to_angle())),
        );
    }
    light_up(commands, data, DustKind::Fast, to);
    if !eating {
        return;
    }
    let jitter =
        |seed: &mut u32| Vec2::new(scatter(seed) - 0.5, scatter(seed) - 0.5) * 0.35 * H_WORLD_UNITS;
    for _ in 0..26 {
        let start = from.lerp(to, 0.5 * scatter(seed)) + jitter(seed);
        fleck(
            commands,
            start.extend(FLECK_Z),
            FleckLook {
                length: 1.0 + scatter(seed),
                height: 2.0,
                color: grain_color(data, DustKind::Eating, seed),
                alpha: 1.0,
                life_s: 0.25 + 0.2 * scatter(seed),
            },
            FleckMotion::Gather {
                from: start,
                to: to + jitter(seed),
            },
        );
    }
}

/// An eroding body falling apart under Heavy Dust, over where it stands.
pub(super) fn crumble(commands: &mut Commands, sheets: &SpriteSheets, body: Rect) {
    // At its own proportions, large enough for the body, on its feet.
    let size_h = body.size().max_element() * 1.1 / H_WORLD_UNITS;
    let at = Vec2::new(body.center().x, body.min.y + size_h * H_WORLD_UNITS / 2.0);
    play_effect(
        commands,
        sheets,
        "dust_crumble",
        at.extend(KIND_Z),
        size_h,
        false,
    );
}

/// A grain's colour: the kind's, or its other shade.
fn grain_color(data: &GameData, kind: DustKind, seed: &mut u32) -> Color {
    let looks = &data.gameplay.dust_kinds;
    // Heavy is dark, hot only here and there; the others are bright.
    let (shade, share) = match kind {
        DustKind::Fast => (looks.fast.shade, 0.5),
        DustKind::Heavy => (looks.heavy.shade, 0.75),
        DustKind::Eating => (looks.eating.shade, 0.35),
    };
    if scatter(seed) < share {
        Color::from(shade)
    } else {
        infusions::kind_color(data, kind)
    }
}

/// The dash trails the kind it is infused with, as that kind moves: streaks
/// left hanging a blink, clods dropping out of it, grains crawling where it
/// passed.
pub(in crate::game) fn trail_the_dash(
    mut commands: Commands,
    (time, data, session): (Res<Time>, Res<GameData>, Res<RunSession>),
    players: Query<(&PlayerBody, &Transform)>,
    (mut owed, mut seed): (Local<f32>, Local<u32>),
) {
    let Ok((player, transform)) = players.single() else {
        return;
    };
    let kind = Carried::afforded(&session, &data, MoveSlot::Dash);
    let (Some(_), Some(kind)) = (player.dash_s, kind) else {
        *owed = 0.0;
        return;
    };
    let seed = &mut *seed;
    *owed += time.delta_secs().min(0.05) * data.gameplay.dust_kinds.trail_per_s;
    while *owed >= 1.0 {
        *owed -= 1.0;
        let at = transform.translation.truncate()
            + Vec2::new(
                -player.dash_direction * 0.7 * scatter(seed),
                0.8 * scatter(seed) - 0.45,
            ) * H_WORLD_UNITS;
        let color = grain_color(&data, kind, seed);
        let (length, height, life_s, motion) = match kind {
            DustKind::Fast => (
                4.0 + 2.0 * scatter(seed),
                1.0,
                0.1 + 0.08 * scatter(seed),
                FleckMotion::Drift {
                    velocity: Vec2::X * player.dash_direction * 5.0 * H_WORLD_UNITS,
                    drag: 8.0,
                    wind: Vec2::ZERO,
                },
            ),
            DustKind::Heavy => (
                2.0 + scatter(seed),
                2.0,
                0.3 + 0.2 * scatter(seed),
                FleckMotion::Drift {
                    velocity: Vec2::X * player.dash_direction * scatter(seed) * H_WORLD_UNITS,
                    drag: 1.0,
                    wind: Vec2::NEG_Y * 14.0 * H_WORLD_UNITS,
                },
            ),
            DustKind::Eating => (
                1.0 + scatter(seed),
                1.0 + scatter(seed),
                0.6 + 0.4 * scatter(seed),
                FleckMotion::Crawl {
                    on: None,
                    offset: at,
                    within: Rect::from_center_size(at, Vec2::splat(0.3 * H_WORLD_UNITS)),
                    way: Vec2::X,
                    step_in_s: 0.0,
                },
            ),
        };
        let look = FleckLook {
            length,
            height,
            color,
            alpha: 1.0,
            life_s,
        };
        fleck(&mut commands, at.extend(FLECK_Z), look, motion);
    }
}

/// A grain of Eating Dust let loose on the body `on`, whose hurtbox is
/// `body` and which stands at `stands`: it crawls over it, never off it, a
/// dark bite left where it set off.
pub(super) fn set_a_grain_on(
    commands: &mut Commands,
    data: &GameData,
    (on, stands, body): (Entity, Vec2, Rect),
    seed: &mut u32,
) {
    // The body is narrower than its box, the more so at the top.
    let within = Rect::from_center_size(body.center() - stands, body.size() * 0.75);
    let offset = within.min + within.size() * Vec2::new(scatter(seed), scatter(seed));
    let looks = &data.gameplay.dust_kinds.eating;
    let grains = [
        // the bite, lying where it was taken
        (Vec2::ZERO, Color::from(looks.shade), 0.5),
        (
            if scatter(seed) < 0.5 {
                Vec2::X
            } else {
                Vec2::Y
            },
            infusions::kind_color(data, DustKind::Eating),
            0.9,
        ),
    ];
    for (way, color, life_s) in grains {
        fleck(
            commands,
            (stands + offset).extend(FLECK_Z),
            FleckLook {
                length: 2.0,
                height: 2.0,
                color,
                alpha: 1.0,
                life_s: life_s * (0.8 + 0.5 * scatter(seed)),
            },
            FleckMotion::Crawl {
                on: Some(on),
                offset,
                within,
                way,
                step_in_s: 0.0,
            },
        );
    }
}

/// How far a crawling grain goes at a step, in world units.
pub(super) const CRAWL_STEP: f32 = 2.0 * ART_PX;
