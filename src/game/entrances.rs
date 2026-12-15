//! How an enemy comes into a room, as the room opens (`room_intro`) or with a
//! later wave (`combat::raise_the_arriving`). Each chapter's enemies arrive
//! in a way of their own, selected by their chapter and tuned in
//! `moments.enemy_entrance` of `config/gameplay.yaml`: the robots of Chapter 1
//! glitch on like a screen, the dark things of Chapter 2 rise out of a pool
//! of shadow among its tendrils, the Marsh folk of Chapter 3 are kindled
//! by their glowing core, the golems of Chapter 4 are heaved up out of
//! the floor, and Chapter 5 shimmers in as heat haze.
//!
//! An entrance is a pose, worked out afresh each frame from how far it has
//! come (`EnemyEntrance::pose`), and what it lays down around the body the
//! moment it begins (`dress_the_entrances`).

use super::*;
use crate::data::{EnemyEntranceConfig, EntranceStyle, MirageEntranceConfig};
use bevy::sprite::Anchor;

/// Shadow tint a rising enemy comes up from before settling on its own
/// colours.
const RISE_TINT: Vec3 = Vec3::new(0.42, 0.18, 0.72);
/// Horizontal stretch of a rising enemy at the start of its entrance.
const RISE_STRETCH_X: f32 = 0.5;
/// Overshoot of the enemy's rise ("back out" easing; 1.70158 is the classic ~10%).
const RISE_OVERSHOOT: f32 = 1.70158;
/// How tall a glitching enemy's line of light is, as a share of its body,
/// before it opens.
const GLITCH_LINE: f32 = 0.04;
/// How far into the shadow tendrils' clip they clench, and how far below its
/// middle the pool they rise from lies, as shares of the clip and of its
/// height.
const TENDRILS_CLENCH: f32 = 0.25;
const TENDRILS_POOL_BELOW_MIDDLE: f32 = 19.0 / 56.0;
/// How long a summoned body's flare lasts either side of its peak, as a share
/// of the entrance.
const FLARE_SPAN: f32 = 0.12;
/// How thick the scan running up a glitching enemy is, and how much wider
/// than a body.
const SCAN_THICKNESS_H: f32 = 0.06;
const SCAN_WIDTH_H: f32 = 1.5;

/// How an enemy is to come in, settled when it is spawned.
#[derive(Clone, Copy)]
pub(super) struct Arrival {
    /// With a later wave (or out of a felled body), rather than as the room
    /// opens.
    pub(super) arriving: bool,
    /// How far into the room's appearance sequence it starts.
    pub(super) delay_s: f32,
    pub(super) style: EntranceStyle,
}

/// An enemy's entrance: the scale it settles at, where it stands, how far it
/// has come, and whether what it lays down around itself is laid.
#[derive(Component)]
pub(super) struct EnemyEntrance {
    pub(super) base_scale: Vec3,
    pub(super) delay_s: f32,
    style: EntranceStyle,
    /// How long it lasts, which its flicker is paced by.
    length_s: f32,
    /// The size of the body's frame in its source pixels, and how far up it
    /// the body is drawn about (its `Anchor`): what a body heaved out of the
    /// floor is cut off by.
    frame_px: Vec2,
    anchor_y: f32,
    spot_x: f32,
    /// Seeds its flicker, so no two glitch alike.
    seed: u32,
    /// How far it has come, 0 to 1, as last posed.
    pub(super) appear: f32,
    pub(super) begun: bool,
}

impl EnemyEntrance {
    pub(super) fn new(
        base_scale: Vec3,
        spot_x: f32,
        arrival: Arrival,
        length_s: f32,
        (frame_px, anchor_y): (Vec2, f32),
    ) -> Self {
        Self {
            base_scale,
            delay_s: arrival.delay_s,
            style: arrival.style,
            length_s,
            frame_px,
            anchor_y,
            spot_x,
            seed: (spot_x.to_bits() ^ arrival.delay_s.to_bits().rotate_left(13))
                .wrapping_mul(0x9E37_79B9),
            appear: 0.0,
            begun: false,
        }
    }

    /// Poses an enemy `appear` of the way, from 0 to 1, through its entrance,
    /// its feet kept on the spawn baseline throughout.
    pub(super) fn pose(
        &mut self,
        appear: f32,
        enemy: &EnemyBody,
        transform: &mut Transform,
        (sprite, animation, sheets): (&mut Sprite, &mut AnimatedSprite, &SpriteSheets),
        config: &EnemyEntranceConfig,
    ) {
        self.appear = appear;
        let base = self.base_scale;
        // The feet stay on the baseline however tall the body stands.
        let stand = |transform: &mut Transform, height: f32| {
            transform.translation.y = enemy.home_y - enemy.feet_offset * (1.0 - height);
        };
        match self.style {
            EntranceStyle::Paper => {
                transform.scale = base;
                stand(transform, 1.0);
                // Inkclaws cartwheel in from the side. Scribes drop like
                // a loose page, rocking until the last crease opens.
                let name = enemy
                    .type_id
                    .strip_prefix("vermilion_")
                    .unwrap_or(&enemy.type_id);
                let remaining = 1.0 - appear;
                let flutter = (appear * std::f32::consts::TAU).sin() * remaining;
                if name == "inkclaw" {
                    transform.translation.x =
                        self.spot_x - enemy.facing * H_WORLD_UNITS * remaining * 1.35;
                    transform.translation.y +=
                        H_WORLD_UNITS * (0.8 * remaining + 0.65 * (flutter.max(0.0)));
                    transform.rotation = Quat::from_rotation_z(
                        enemy.facing * std::f32::consts::TAU * remaining.powi(3),
                    );
                } else if name == "scribe" {
                    transform.translation.x = self.spot_x + H_WORLD_UNITS * 0.35 * flutter;
                    transform.translation.y += H_WORLD_UNITS * 1.65 * (1.0 - appear.powi(3));
                    transform.rotation = Quat::from_rotation_z(0.9 * flutter);
                }
                sprite.color = Color::WHITE.with_alpha((appear * 10.0).min(1.0));
                if appear >= 1.0 {
                    combat::set_enemy_animation(sprite, animation, sheets, &enemy.type_id, "idle");
                } else {
                    let key = format!("{}_fold", enemy.type_id);
                    if sheets.0.contains_key(&key) {
                        set_animation(sprite, animation, sheets, &key, false);
                        animation.timer.pause();
                        let last = animation.frames.saturating_sub(1);
                        let frame = ((1.0 - appear) * last as f32).round() as i32;
                        animation.hold_frame(sprite, usize::try_from(frame).unwrap_or(0));
                    }
                }
            }
            EntranceStyle::Kindle => {
                // A dark husk fades in about the core, which came first, and
                // lights into its own colours as the core's light pours in.
                transform.scale = base;
                stand(transform, 1.0);
                if appear >= 1.0 {
                    sprite.color = Color::WHITE;
                    return;
                }
                let husk = Self::kindled(appear, config.kindle.core_fraction);
                let lit = ((husk - 0.3) / 0.7).clamp(0.0, 1.0);
                sprite.color = Color::from(config.kindle.husk_color)
                    .mix(&Color::WHITE, lit * lit * (3.0 - 2.0 * lit))
                    .with_alpha((husk * 3.0).min(1.0));
            }
            EntranceStyle::Rise => {
                let rise = Self::overshoot(appear);
                transform.scale = Vec3::new(
                    base.x * (1.0 + RISE_STRETCH_X * (1.0 - appear)),
                    base.y * rise,
                    base.z,
                );
                stand(transform, rise);
                let tint = RISE_TINT.lerp(Vec3::ONE, appear);
                sprite.color = Color::srgba(tint.x, tint.y, tint.z, appear);
            }
            EntranceStyle::Glitch => {
                let glitch = &config.glitch;
                if appear >= 1.0 {
                    transform.scale = base;
                    transform.translation.x = self.spot_x;
                    stand(transform, 1.0);
                    sprite.color = Color::WHITE;
                    return;
                }
                // A line of light opening into the body, like a screen
                // switched on.
                let open = (appear / glitch.open_fraction).min(1.0);
                let opened = 1.0 - (1.0 - open).powi(3);
                let height = GLITCH_LINE + (1.0 - GLITCH_LINE) * opened;
                transform.scale = Vec3::new(
                    base.x * (1.0 + 0.6 * (1.0 - opened)),
                    base.y * height,
                    base.z,
                );
                stand(transform, height);
                // It jumps sideways and drops out on some steps, less and
                // less as it settles, in one colour of the split or the other.
                let step = u32::try_from((appear * self.length_s * glitch.steps_per_s) as i64)
                    .unwrap_or(0);
                let (jump, drop) = self.noise(step);
                let unrest = (1.0 - appear).powi(2);
                let jitter = if drop < 0.5 * unrest + 0.15 {
                    (jump - 0.5) * 2.0 * glitch.jitter_h * H_WORLD_UNITS * unrest
                } else {
                    0.0
                };
                transform.translation.x = self.spot_x + jitter.round();
                let split = if step.is_multiple_of(2) {
                    glitch.cyan
                } else {
                    glitch.magenta
                };
                let alpha = if drop < 0.3 * unrest { 0.15 } else { 1.0 };
                sprite.color = Color::from(split)
                    .mix(&Color::WHITE, appear.powf(1.5).max(1.0 - open))
                    .with_alpha(alpha * (appear * 6.0).min(1.0));
            }
            EntranceStyle::Heave => {
                let heave = &config.heave;
                transform.scale = base;
                if appear >= 1.0 {
                    sprite.rect = None;
                    transform.translation.x = self.spot_x;
                    stand(transform, 1.0);
                    sprite.color = Color::WHITE;
                    return;
                }
                // Under the floor while it trembles, then pushed up through
                // it, heaved a little past its height and dropped back.
                let rise = ((appear - heave.tremble_fraction) / (1.0 - heave.tremble_fraction))
                    .clamp(0.0, 1.0);
                let eased = 1.0 - (1.0 - rise).powi(3);
                let tall = enemy.feet_offset + enemy.visible_top_offset + enemy.hover;
                let sunk = (1.0 - eased) * tall
                    - heave.overshoot_h
                        * H_WORLD_UNITS
                        * (std::f32::consts::PI * rise).sin()
                        * rise;
                let floor = enemy.home_y - enemy.feet_offset - enemy.hover;
                let frame_h = self.frame_px.y * base.y;
                let at = enemy.home_y - sunk;
                // What stands above the floor is all that is drawn.
                let shown =
                    ((at + (0.5 - self.anchor_y) * frame_h - floor) / frame_h).clamp(0.0, 1.0);
                if shown >= 1.0 {
                    sprite.rect = None;
                    transform.translation.y = at;
                } else {
                    sprite.rect = Some(Rect::new(
                        0.0,
                        0.0,
                        self.frame_px.x,
                        (self.frame_px.y * shown).max(f32::EPSILON),
                    ));
                    transform.translation.y = floor + (self.anchor_y + 0.5) * shown * frame_h;
                }
                // It shakes as it comes, less and less, on whole pixels.
                let step = u32::try_from((appear * self.length_s * 30.0) as i64).unwrap_or(0);
                let (jump, _) = self.noise(step);
                transform.translation.x = self.spot_x
                    + ((jump - 0.5) * 2.0 * heave.shake_h * H_WORLD_UNITS * (1.0 - rise)).round();
                sprite.color = Color::from(heave.dust_color)
                    .mix(&Color::WHITE, eased)
                    .with_alpha(if rise > 0.0 { 1.0 } else { 0.0 });
            }
            EntranceStyle::Mirage => {
                // Its rows draw it while it shimmers (`MirageRow`), stretched
                // a little taller, feet on the baseline; once still, it is
                // drawn whole and solid while its glass glints.
                let unrest = Self::unrest(appear, &config.mirage);
                let tall = 1.0 + config.mirage.stretch * unrest;
                transform.scale = Vec3::new(base.x, base.y * tall, base.z);
                transform.translation.x = self.spot_x;
                stand(transform, tall);
                sprite.color = Color::WHITE.with_alpha(if unrest > 0.0 { 0.0 } else { 1.0 });
            }
            EntranceStyle::Summoning => {
                let summoning = &config.summoning;
                let rise = Self::overshoot(appear);
                transform.scale = Vec3::new(
                    base.x * (1.0 + 0.25 * (1.0 - appear)),
                    base.y * rise,
                    base.z,
                );
                stand(transform, rise);
                // It wavers like smoke as it gathers, and is still once whole.
                transform.rotation = Quat::from_rotation_z(
                    summoning.sway_deg.to_radians()
                        * (appear * std::f32::consts::TAU * 1.5).sin()
                        * (1.0 - appear),
                );
                // A silhouette until the tendrils clench, when it flares
                // awake, then lightening into its own colours.
                let flare_at = (TENDRILS_CLENCH * summoning.tendrils_length).min(0.9);
                let woken = ((appear - flare_at) / (1.0 - flare_at)).clamp(0.0, 1.0);
                let flare = (1.0 - ((appear - flare_at) / FLARE_SPAN).abs()).max(0.0);
                sprite.color = Color::from(summoning.shadow)
                    .mix(&Color::WHITE, woken * woken)
                    .mix(&Color::from(summoning.flare), 0.85 * flare)
                    .with_alpha((appear * 3.0).min(1.0));
            }
        }
    }

    /// How far a kindled husk has come, 0 to 1, once its core has shown
    /// alone for `core_fraction` of the entrance.
    fn kindled(appear: f32, core_fraction: f32) -> f32 {
        ((appear - core_fraction) / (1.0 - core_fraction)).clamp(0.0, 1.0)
    }

    /// How far a mirage is from settling, 1 at its start to 0 once it stands
    /// still and solid, before its glass glints.
    fn unrest(appear: f32, mirage: &MirageEntranceConfig) -> f32 {
        let settled = (appear / (1.0 - mirage.glint_fraction)).min(1.0);
        (1.0 - settled) * (1.0 - settled)
    }

    /// From 0 to just past 1 and back to 1: the rise of a body coming up.
    fn overshoot(appear: f32) -> f32 {
        let remaining = appear - 1.0;
        1.0 + (RISE_OVERSHOOT + 1.0) * remaining.powi(3) + RISE_OVERSHOOT * remaining.powi(2)
    }

    /// Two numbers from 0 to 1 for a step of the flicker, the same every time
    /// it is asked for.
    fn noise(&self, step: u32) -> (f32, f32) {
        let mut hash = self.seed ^ step.wrapping_mul(0x85EB_CA6B);
        hash ^= hash >> 15;
        hash = hash.wrapping_mul(0x2C1B_3C6D);
        hash ^= hash >> 12;
        (
            (hash & 0xFFFF) as f32 / 65_535.0,
            (hash >> 16) as f32 / 65_535.0,
        )
    }
}

/// What a glitching entrance hangs about the body while it lasts: a copy of
/// it split off to one side in one of the two colours, or the scan running up
/// it.
#[derive(Component)]
pub(crate) struct GlitchPiece {
    enemy: Entity,
    /// -1 or 1 for a split copy, the side it stands off to; 0 for the scan.
    side: f32,
}

/// The glowing core a kindled body comes from, drawn over it, alone at
/// first, until the husk about it is lit.
#[derive(Component)]
pub(in crate::game) struct KindledCore {
    enemy: Entity,
}

/// One row of art pixels of a body shimmering in as a mirage, pushed
/// sideways by the heat while it settles.
#[derive(Component)]
pub(super) struct MirageRow {
    enemy: Entity,
    /// Down from the top of the frame.
    row: u16,
}

/// The glowing glass of a mirage, cut out and drawn over it, which glints
/// once as the body turns solid.
#[derive(Component)]
pub(super) struct MirageGlint {
    enemy: Entity,
}

type GlitchPieces<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static GlitchPiece,
        &'static mut Transform,
        &'static mut Sprite,
    ),
    (
        Without<EnemyEntrance>,
        Without<MirageRow>,
        Without<MirageGlint>,
    ),
>;

type MirageRows<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static MirageRow,
        &'static mut Transform,
        &'static mut Sprite,
    ),
    (
        Without<EnemyEntrance>,
        Without<GlitchPiece>,
        Without<KindledCore>,
        Without<MirageGlint>,
    ),
>;

type MirageGlints<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static MirageGlint, &'static mut Sprite),
    (
        Without<EnemyEntrance>,
        Without<GlitchPiece>,
        Without<KindledCore>,
        Without<MirageRow>,
    ),
>;

type KindledCores<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static KindledCore,
        &'static mut Transform,
        &'static mut Sprite,
    ),
    (
        Without<EnemyEntrance>,
        Without<GlitchPiece>,
        Without<MirageRow>,
        Without<MirageGlint>,
    ),
>;

type Entering<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static EnemyBody,
        &'static mut EnemyEntrance,
        &'static Transform,
        &'static Sprite,
        &'static AnimatedSprite,
        &'static Anchor,
    ),
>;

#[derive(SystemParam)]
pub(super) struct EntranceResources<'w> {
    data: Res<'w, GameData>,
    sheets: Res<'w, SpriteSheets>,
    random: ResMut<'w, RandomState>,
    layouts: Res<'w, Assets<TextureAtlasLayout>>,
    images: ResMut<'w, Assets<Image>>,
}

/// Lays down what an entrance brings with it the moment it begins — the
/// split copies and the scan of a glitch, the shadow pool, its tendrils and
/// the smoke of a summoning, the core a body is kindled from — and moves
/// the glitch's pieces with the body until it is whole.
pub(super) fn dress_the_entrances(
    mut commands: Commands,
    resources: EntranceResources,
    mut enemies: Entering,
    mut pieces: GlitchPieces,
    mut cores: KindledCores,
    (mut rows, mut glints): (MirageRows, MirageGlints),
) {
    let EntranceResources {
        data,
        sheets,
        mut random,
        layouts,
        mut images,
    } = resources;
    let config = &data.gameplay.moments.enemy_entrance;
    for (entity, enemy, mut entrance, transform, sprite, animation, anchor) in &mut enemies {
        if entrance.begun || entrance.appear <= 0.0 || entrance.appear >= 1.0 {
            continue;
        }
        entrance.begun = true;
        let feet = Vec2::new(
            entrance.spot_x,
            enemy.home_y - enemy.feet_offset - enemy.hover,
        );
        match entrance.style {
            EntranceStyle::Paper => {}
            EntranceStyle::Kindle => {
                let kindle = &config.kindle;
                let Some(body) = sheets.0.get(&animation.sheet).and_then(|sheet| {
                    combat::read_body(
                        (sprite, sheet, anchor.0),
                        &layouts,
                        &mut images,
                        &data.gameplay.lighting.emissive,
                        data.gameplay.moments.enemy_exit.drain.ash_px,
                    )
                }) else {
                    continue;
                };
                let Some(core) = body.core else {
                    continue;
                };
                commands.spawn((
                    Sprite {
                        image: core.image,
                        flip_x: sprite.flip_x,
                        color: Color::NONE,
                        ..default()
                    },
                    Transform::from_translation(core.middle.extend(0.05)),
                    KindledCore { enemy: entity },
                    ChildOf(entity),
                ));
                // Once it has shown alone, its light pours out into the husk.
                let scale = transform.scale.x;
                let at = transform.translation.truncate();
                let length_s = entrance.length_s * (1.0 - entrance.appear);
                let from = at + core.middle * scale;
                for _ in 0..kindle.motes {
                    let Some((speck, _)) = body.husk.get(random.index(body.husk.len())) else {
                        break;
                    };
                    let timing = (
                        length_s * (kindle.core_fraction + 0.15 * random.roll()),
                        length_s * (1.0 - kindle.core_fraction) * 0.7,
                    );
                    motes::Mote::send(
                        &mut commands,
                        (from, at + *speck * scale),
                        (random.roll() - 0.5) * 1.2,
                        false,
                        timing,
                        core.color,
                    );
                }
            }
            EntranceStyle::Rise => {}
            EntranceStyle::Heave => {
                let heave = &config.heave;
                // The ground trembles, puffs dust to either side and spits
                // pebbles before the body breaks through it.
                commands.spawn(impact::Impact {
                    freeze_s: 0.0,
                    shake_h: heave.camera_shake_h,
                    along: Vec2::ZERO,
                    hold_s: 0.0,
                });
                let length_s = entrance.length_s * (1.0 - entrance.appear);
                let rise_at_s = length_s * heave.tremble_fraction;
                let color = Color::from(heave.dust_color);
                for index in 0..heave.dust {
                    let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                    let from = feet + Vec2::X * side * random.roll() * 0.4 * H_WORLD_UNITS;
                    let to = from
                        + Vec2::new(
                            side * (0.4 + 0.8 * random.roll()),
                            0.15 + 0.5 * random.roll(),
                        ) * H_WORLD_UNITS;
                    let timing = (random.roll() * rise_at_s * 1.4, 0.5 + 0.5 * random.roll());
                    motes::Mote::send(&mut commands, (from, to), side * 0.4, false, timing, color);
                }
                let size = Vec2::splat(heave.pebble_px);
                let scale = entrance.base_scale.x;
                for index in 0..heave.pebbles {
                    let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                    let velocity = Vec2::new(
                        side * (0.4 + 1.6 * random.roll()),
                        3.0 + 3.5 * random.roll(),
                    ) * H_WORLD_UNITS;
                    commands.spawn((
                        Sprite::from_color(Color::from(heave.pebble_color), size),
                        Transform::from_translation(
                            (feet + Vec2::Y * heave.pebble_px * scale)
                                .extend(transform.translation.z + 0.1),
                        )
                        .with_scale(Vec3::splat(scale)),
                        combat::Rubble::new(
                            velocity,
                            (random.roll() - 0.5) * 4.0 * std::f32::consts::TAU,
                            heave.pebble_px * 0.5 * scale,
                            scale,
                        ),
                        RoomEntity,
                    ));
                }
            }
            EntranceStyle::Mirage => {
                // A row of the body for every row of its art, each to be
                // pushed sideways on its own.
                let rows = (0..).take_while(|row| f32::from(*row) < entrance.frame_px.y);
                for row in rows {
                    commands.spawn((
                        Sprite {
                            color: Color::NONE,
                            ..sprite.clone()
                        },
                        Transform::default(),
                        MirageRow { enemy: entity, row },
                        ChildOf(entity),
                    ));
                }
                // Its glass, cut out to glint over it as it turns solid.
                if let Some(core) = sheets.0.get(&animation.sheet).and_then(|sheet| {
                    combat::read_body(
                        (sprite, sheet, anchor.0),
                        &layouts,
                        &mut images,
                        &data.gameplay.lighting.emissive,
                        data.gameplay.moments.enemy_exit.drain.ash_px,
                    )
                    .and_then(|body| body.core)
                }) {
                    commands.spawn((
                        Sprite {
                            image: core.image,
                            flip_x: sprite.flip_x,
                            color: Color::NONE,
                            ..default()
                        },
                        Transform::from_translation(core.middle.extend(0.05)),
                        MirageGlint { enemy: entity },
                        ChildOf(entity),
                    ));
                }
            }
            EntranceStyle::Glitch => {
                for side in [-1.0, 1.0] {
                    commands.entity(entity).with_child((
                        sprite.clone(),
                        Transform::from_xyz(0.0, 0.0, -0.05),
                        GlitchPiece {
                            enemy: entity,
                            side,
                        },
                    ));
                }
                commands.spawn((
                    Sprite::from_color(
                        Color::from(config.glitch.cyan),
                        Vec2::new(SCAN_WIDTH_H, SCAN_THICKNESS_H) * H_WORLD_UNITS,
                    ),
                    Transform::from_translation(feet.extend(transform.translation.z + 0.1)),
                    GlitchPiece {
                        enemy: entity,
                        side: 0.0,
                    },
                    RoomEntity,
                ));
            }
            EntranceStyle::Summoning => {
                let summoning = &config.summoning;
                let length_s = entrance.length_s * (1.0 - entrance.appear);
                // The pool opens under the feet and its tendrils curl up round
                // the body, behind it.
                let size = summoning.tendrils_size_h * H_WORLD_UNITS;
                combat::play_effect_over(
                    &mut commands,
                    &sheets,
                    "vfx_shadow_tendrils",
                    (feet + Vec2::Y * size * TENDRILS_POOL_BELOW_MIDDLE)
                        .extend(transform.translation.z - 0.2),
                    summoning.tendrils_size_h,
                    length_s * summoning.tendrils_length,
                    false,
                );
                // Smoke peels off the body as it forms, all the way up it.
                let height = enemy.feet_offset + enemy.visible_top_offset;
                let color = Color::from(summoning.smoke_color);
                for _ in 0..summoning.smoke {
                    let from = feet
                        + Vec2::new(
                            (random.roll() - 0.5) * 0.8 * H_WORLD_UNITS,
                            random.roll() * height,
                        );
                    let to = from
                        + Vec2::new((random.roll() - 0.5) * 0.8, 1.0 + random.roll())
                            * H_WORLD_UNITS;
                    let swirl = (random.roll() - 0.5) * 1.2;
                    let timing = (random.roll() * length_s * 0.8, 0.6 + 0.6 * random.roll());
                    motes::Mote::send(&mut commands, (from, to), swirl, false, timing, color);
                }
            }
        }
    }

    // A kindled core shows alone, swelling once as it pulses, then fades as
    // the husk about it is lit and shows its own.
    for (entity, core, mut transform, mut sprite) in &mut cores {
        let Ok((_, _, entrance, ..)) = enemies.get(core.enemy) else {
            commands.entity(entity).despawn();
            continue;
        };
        if entrance.appear >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let kindle = &config.kindle;
        let alone = (entrance.appear / kindle.core_fraction).min(1.0);
        let lit = ((EnemyEntrance::kindled(entrance.appear, kindle.core_fraction) - 0.3) / 0.7)
            .clamp(0.0, 1.0);
        transform.scale = Vec3::splat(1.0 + kindle.pulse * (alone * std::f32::consts::PI).sin());
        sprite.color = Color::WHITE.with_alpha((alone * 2.0).min(1.0) * (1.0 - lit));
    }

    // A mirage's rows are pushed sideways by waves of heat running up it,
    // less and less, while it comes up from faint to solid; they go once it
    // stands still.
    let mirage = &config.mirage;
    for (row_entity, row, mut row_transform, mut row_sprite) in &mut rows {
        let Ok((_, _, entrance, transform, sprite, _, anchor)) = enemies.get(row.enemy) else {
            commands.entity(row_entity).despawn();
            continue;
        };
        let unrest = EnemyEntrance::unrest(entrance.appear, mirage);
        if entrance.appear >= 1.0 || unrest <= 0.0 {
            commands.entity(row_entity).despawn();
            continue;
        }
        let size = entrance.frame_px;
        let scale = transform.scale.x.max(f32::EPSILON);
        let row_px = f32::from(row.row);
        let up_h = (size.y - row_px) * transform.scale.y / H_WORLD_UNITS;
        let wave = std::f32::consts::TAU
            * (up_h / mirage.wavelength_h
                - mirage.waves_per_s * entrance.appear * entrance.length_s);
        // On whole art pixels, so the rows stay crisp.
        let shift = (mirage.wave_h * H_WORLD_UNITS * unrest * wave.sin() / scale).round();
        let middle = -anchor.0 * size;
        row_transform.translation = Vec3::new(
            middle.x + shift,
            middle.y + size.y * 0.5 - row_px - 0.5,
            0.0,
        );
        row_sprite.image = sprite.image.clone();
        row_sprite.texture_atlas = sprite.texture_atlas.clone();
        row_sprite.flip_x = sprite.flip_x;
        row_sprite.rect = Some(Rect::new(0.0, row_px, size.x, row_px + 1.0));
        row_sprite.color = Color::WHITE
            .with_alpha(mirage.start_alpha + (1.0 - mirage.start_alpha) * (1.0 - unrest));
    }
    // Its glass glints once as it turns solid: a quick flare, slowly let go.
    for (glint_entity, glint, mut glint_sprite) in &mut glints {
        let Ok((_, _, entrance, ..)) = enemies.get(glint.enemy) else {
            commands.entity(glint_entity).despawn();
            continue;
        };
        if entrance.appear >= 1.0 {
            commands.entity(glint_entity).despawn();
            continue;
        }
        let into = (entrance.appear - (1.0 - mirage.glint_fraction)) / mirage.glint_fraction;
        let flare = (into / 0.25).min((1.0 - into) / 0.75).clamp(0.0, 1.0);
        glint_sprite.color =
            Color::from(LinearRgba::WHITE * (1.0 + mirage.glint)).with_alpha(flare);
    }

    // A glitch's pieces follow the body, fading as it settles, and go once it
    // is whole.
    for (piece_entity, piece, mut piece_transform, mut piece_sprite) in &mut pieces {
        let Ok((_, enemy, entrance, transform, sprite, ..)) = enemies.get(piece.enemy) else {
            commands.entity(piece_entity).despawn();
            continue;
        };
        if entrance.appear >= 1.0 {
            commands.entity(piece_entity).despawn();
            continue;
        }
        let glitch = &config.glitch;
        let unrest = 1.0 - entrance.appear;
        if piece.side == 0.0 {
            // The scan runs from the feet to the head over most of the
            // entrance.
            let scan = (entrance.appear / 0.8).min(1.0);
            let feet_y = enemy.home_y - enemy.feet_offset;
            let top_y = enemy.home_y + enemy.visible_top_offset;
            piece_transform.translation.x = entrance.spot_x;
            piece_transform.translation.y = feet_y + (top_y - feet_y) * scan;
            piece_sprite.color = Color::from(glitch.cyan).with_alpha(0.9 * (1.0 - scan));
            continue;
        }
        // A copy of the body as it is drawn this frame, split off to one side
        // in local units, which the body's own scale stretches.
        piece_sprite.image = sprite.image.clone();
        piece_sprite.texture_atlas = sprite.texture_atlas.clone();
        piece_sprite.flip_x = sprite.flip_x;
        let color = if piece.side < 0.0 {
            glitch.cyan
        } else {
            glitch.magenta
        };
        piece_sprite.color =
            Color::from(color).with_alpha(0.6 * unrest * sprite.color.alpha().max(0.4));
        piece_transform.translation.x = piece.side * glitch.split_h * H_WORLD_UNITS * unrest
            / transform.scale.x.max(f32::EPSILON);
    }
}
