//! What an enemy's attack puts into the world beside its hitbox, read from
//! its entry in `enemies/enemy_types.yaml`: the effect played over a strike
//! as it lands (`strike_effect`), the one left where a leap, a lunge or a
//! blink sets off (`trail_effect`), a shot drawn as a sheet of its own
//! (`shot`), and what a wave leaves rising out of the floor along its way
//! (`shockwave.art`), standing there a while when it `lingers`.

use super::*;
use crate::data::{EffectConfig, LingerConfig, ShotArt, WaveArt};

impl EnemyAttack {
    /// The effects it shows its blow with, each where it is played from
    /// `feet` the way the enemy faces, standing on the floor: the
    /// `strike_effect` over its hitbox, the `impact_effect` at the far edge
    /// of its strike.
    fn shown(&self, feet: Vec2, facing: f32) -> impl Iterator<Item = (&EffectConfig, Vec3)> {
        let standing = move |effect: &EffectConfig, x_h: f32| {
            Vec3::new(
                feet.x + facing * x_h * H_WORLD_UNITS,
                feet.y + effect.size_h * H_WORLD_UNITS / 2.0,
                6.0,
            )
        };
        self.strike_effect
            .iter()
            .zip(self.hitbox)
            .map(move |(effect, hitbox)| {
                (effect, standing(effect, hitbox.center().x / H_WORLD_UNITS))
            })
            .chain(
                self.impact_effect
                    .iter()
                    .map(move |effect| (effect, standing(effect, self.reach_h))),
            )
    }

    /// Plays the effects its blow is shown with as it lands, but those
    /// started early to land with it (`start_the_swing`).
    pub(super) fn show_the_strike(
        &self,
        commands: &mut Commands,
        sheets: &SpriteSheets,
        feet: Vec2,
        facing: f32,
    ) {
        for (effect, at) in self.shown(feet, facing) {
            if effect.lands_on_frame == 0 {
                play_effect(
                    commands,
                    sheets,
                    &effect.sheet,
                    at,
                    effect.size_h,
                    facing < 0.0,
                );
            }
        }
    }

    /// Starts each effect drawn with its blow `lands_on_frame` frames in, as
    /// the wind-up, going from `before` to `after` seconds left, comes to
    /// that many frames of its end: the swing drawn in the sheet then comes
    /// down as the blow does. A wind-up too short for it starts it at once.
    pub(super) fn start_the_swing(
        &self,
        commands: &mut Commands,
        sheets: &SpriteSheets,
        (feet, facing): (Vec2, f32),
        (before, after): (f32, f32),
    ) {
        for (effect, at) in self.shown(feet, facing) {
            let Some(sheet) = sheets.0.get(&effect.sheet) else {
                continue;
            };
            let lead_s = effect.lands_on_frame as f32 / sheet.fps;
            if effect.lands_on_frame > 0
                && after <= lead_s
                && (before > lead_s || before >= self.windup_s)
            {
                play_effect(
                    commands,
                    sheets,
                    &effect.sheet,
                    at,
                    effect.size_h,
                    facing < 0.0,
                );
            }
        }
    }
}

/// Plays `effect` where a body sets off from `feet`, standing on the floor
/// and reaching the way it goes.
pub(super) fn leave_a_trail(
    commands: &mut Commands,
    sheets: &SpriteSheets,
    effect: &EffectConfig,
    feet: Vec2,
    direction: f32,
) {
    let Some(sheet) = sheets.0.get(&effect.sheet) else {
        return;
    };
    // The sheet is drawn `size_h` tall: half its width further on, it
    // starts where the body does.
    let half_width = sheet.frame_size.x / sheet.frame_size.y * effect.size_h * H_WORLD_UNITS / 2.0;
    play_effect(
        commands,
        sheets,
        &effect.sheet,
        Vec3::new(
            feet.x + direction * half_width,
            feet.y + effect.size_h * H_WORLD_UNITS / 2.0,
            6.0,
        ),
        effect.size_h,
        direction < 0.0,
    );
}

/// What a shot drawn as a sheet of its own leaves where it ends.
#[derive(Component)]
pub(crate) struct ShotBurst {
    pub(crate) sheet: String,
    pub(crate) size_h: f32,
}

/// Dresses the shot `projectile` in `art`: its loop, sized to `size_h`, the
/// sheet it starts with played at `muzzle`, and the burst it ends in.
pub(super) fn draw_the_shot(
    commands: &mut Commands,
    sheets: &SpriteSheets,
    projectile: Entity,
    art: &ShotArt,
    muzzle: Vec3,
    direction: f32,
) {
    if let Some(start) = &art.start {
        play_effect(
            commands,
            sheets,
            start,
            muzzle.with_z(6.0),
            art.size_h,
            direction < 0.0,
        );
    }
    let mut shot = commands.entity(projectile);
    if let Some(burst) = &art.burst {
        shot.insert(ShotBurst {
            sheet: burst.clone(),
            size_h: art.size_h,
        });
    }
    let Some(sheet) = sheets.0.get(&art.sheet) else {
        shot.insert((
            Visibility::default(),
            Bolt {
                size: Vec2::splat(art.size_h * H_WORLD_UNITS),
                direction,
            },
        ));
        return;
    };
    shot.insert((
        Sprite {
            flip_x: direction < 0.0,
            custom_size: Some(sheet.frame_size * art.size_h * H_WORLD_UNITS / sheet.frame_size.y),
            ..Sprite::from_atlas_image(
                sheet.image.clone(),
                TextureAtlas {
                    layout: sheet.layout.clone(),
                    index: 0,
                },
            )
        },
        AnimatedSprite {
            sheet: art.sheet.clone(),
            frame: 0,
            frames: sheet.frames,
            timer: Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating),
            looping: true,
        },
    ));
}

/// A wave drawn as what rises out of the floor along its way: `art.sheet`
/// every `art.every_h`, the first where it sets off; or, when it `lingers`,
/// a patch there that stands a while.
#[derive(Component)]
pub(crate) struct WaveTrail {
    pub(crate) art: WaveArt,
    pub(crate) lingers: Option<LingerConfig>,
    /// How far it has run since it last raised one, in world units.
    pub(crate) run: f32,
    /// Where it was last frame.
    pub(crate) last_x: f32,
}

impl WaveTrail {
    pub(crate) fn new(art: WaveArt, lingers: Option<LingerConfig>, x: f32) -> Self {
        let run = art.every_h * H_WORLD_UNITS;
        Self {
            art,
            lingers,
            run,
            last_x: x,
        }
    }
}

/// Raises what a wave leaves on the floor as it runs: a patch that stands a
/// while where it lingers on a floor, and a flourish of its art otherwise.
pub(in crate::game) fn raise_the_wave_trails(
    mut commands: Commands,
    sheets: Res<SpriteSheets>,
    mut waves: Query<(&Transform, &CombatProjectile, &mut WaveTrail)>,
    platforms: Query<&PlatformSurface>,
) {
    for (transform, wave, mut trail) in &mut waves {
        let x = transform.translation.x;
        trail.run += (x - trail.last_x).abs();
        trail.last_x = x;
        let every = trail.art.every_h * H_WORLD_UNITS;
        if trail.run < every {
            continue;
        }
        trail.run -= every;
        // The wave runs just clear of its floor (`enemy_ai`), 2 units up.
        let floor = transform.translation.y - wave.half_size.y - 2.0;
        let on_a_floor = || {
            Platforms(platforms.iter().collect())
                .standing_on(x, floor, 2.0)
                .is_some()
        };
        if let Some(lingers) = trail.lingers.as_ref().filter(|_| on_a_floor()) {
            Hazard {
                area: Rect::new(
                    x - every / 2.0,
                    floor,
                    x + every / 2.0,
                    floor + 2.0 * wave.half_size.y,
                ),
                damage: lingers.damage,
                arm_s: lingers.arm_s,
                burn_s: lingers.last_s,
                elapsed_s: 0.0,
                cause: wave.cause.clone(),
            }
            .lay_as(&mut commands, &sheets, Some(&lingers.art));
            continue;
        }
        play_effect(
            &mut commands,
            &sheets,
            &trail.art.sheet,
            Vec3::new(x, floor + trail.art.size_h * H_WORLD_UNITS / 2.0, 3.6),
            trail.art.size_h,
            wave.velocity_x < 0.0,
        );
    }
}
