//! What a landed blow does to the moment: the game holds still for a few
//! frames and the camera is thrown off its mark, so a hit is felt rather than
//! only seen. The body hit gives along the blow and trembles, and it and the
//! player stay still a beat after the room moves on. Tuned from
//! `player.melee.impact` of `config/gameplay.yaml`.

use super::{entrances::EnemyEntrance, *};
use bevy::sprite::Anchor;

/// A blow that just landed. Anything that wants the moment marked spawns one;
/// `feel_the_impacts` takes it the next frame.
#[derive(Component)]
pub(crate) struct Impact {
    /// How long the game holds still.
    pub(crate) freeze_s: f32,
    /// How far the camera is thrown, in H.
    pub(crate) shake_h: f32,
    /// The way the blow went, which the camera is thrown along before it
    /// trembles; zero for a tremble alone.
    pub(crate) along: Vec2,
    /// How long the player's clip stays still after the freeze.
    pub(crate) hold_s: f32,
}

/// A body a blow just landed on, the way the blow went and how long the
/// moment holds. `give_under_blows` takes it up.
#[derive(Component)]
pub(crate) struct Struck {
    pub(crate) along: Vec2,
    pub(crate) tremble_s: f32,
}

/// A struck body giving along the blow and springing back, trembling while
/// the moment holds. It is drawn so, its feet kept where they stand; its
/// body, which reads only its translation, goes on unchanged.
#[derive(Component)]
pub(crate) struct Recoil {
    /// The scale and anchor it is drawn with at rest.
    scale: Vec3,
    anchor: Vec2,
    along: Vec2,
    squash: f32,
    /// Real seconds it still trembles for.
    tremble_s: f32,
}

/// A fighter whose clip, and for an enemy whose mind, stands still for a
/// beat after the room moves on from a blow.
#[derive(Component)]
pub(crate) struct Held {
    pub(crate) left_s: f32,
}

/// The camera's tremble, worn by the camera itself. `camera::follow_camera`
/// adds `offset_h` to where the camera would otherwise stand.
#[derive(Component, Default)]
pub(crate) struct Shake {
    strength_h: f32,
    left_s: f32,
    along: Vec2,
    pub(crate) offset_h: Vec2,
}

/// Holds the game still and shakes the camera for every `Impact`.
///
/// The freeze pauses the virtual clock, so everything that reads `Time` stops
/// together while input is still heard: a press made during it is buffered,
/// not lost. The freeze itself and the shake run on the real clock, which is
/// why the camera still trembles over a frozen frame.
pub(super) fn feel_the_impacts(
    mut commands: Commands,
    real: Res<Time<Real>>,
    mut clock: ResMut<Time<Virtual>>,
    data: Res<GameData>,
    impacts: Query<(Entity, &Impact)>,
    // What a blow throws, and who it holds.
    (mut cameras, players): (Query<&mut Shake>, Query<Entity, With<PlayerBody>>),
    mut frozen_s: Local<f32>,
) {
    let shake_s = data.gameplay.player.melee.impact.shake_s;
    for (entity, impact) in &impacts {
        *frozen_s = frozen_s.max(impact.freeze_s);
        if impact.hold_s > 0.0 {
            for player in &players {
                commands.entity(player).insert(Held {
                    left_s: impact.hold_s,
                });
            }
        }
        for mut shake in &mut cameras {
            if impact.shake_h >= shake.strength_h {
                shake.along = impact.along.normalize_or_zero();
            }
            shake.strength_h = shake.strength_h.max(impact.shake_h);
            shake.left_s = shake_s;
        }
        commands.entity(entity).despawn();
    }
    if *frozen_s > 0.0 {
        if clock.is_paused() {
            *frozen_s -= real.delta_secs();
        } else {
            clock.pause();
        }
        if *frozen_s <= 0.0 {
            *frozen_s = 0.0;
            clock.unpause();
        }
    }
    let t = real.elapsed_secs();
    for mut shake in &mut cameras {
        shake.left_s = (shake.left_s - real.delta_secs()).max(0.0);
        if shake.left_s == 0.0 {
            shake.strength_h = 0.0;
            shake.along = Vec2::ZERO;
            shake.offset_h = Vec2::ZERO;
            continue;
        }
        // Two sines that never line up: a tremble with no pattern to read,
        // dying away as it settles. A blow with a way to it first throws
        // the camera against it, so the room is seen shoved along the blow,
        // and trembles half as hard under that.
        let settling = shake.left_s / shake_s.max(f32::EPSILON);
        let tremble = Vec2::new((t * 97.0).sin(), (t * 71.0 + 1.3).sin());
        let (push, tremble) = if shake.along == Vec2::ZERO {
            (Vec2::ZERO, tremble)
        } else {
            (-shake.along * settling * settling, tremble * 0.5)
        };
        shake.offset_h = (push + tremble * settling) * shake.strength_h;
    }
}

/// The bodies a blow has landed on, or that still give under one, as drawn.
type RecoilingBodiesQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static Struck>,
        Option<&'static mut Recoil>,
        &'static EnemyBody,
        &'static mut Transform,
        &'static mut Anchor,
        &'static AnimatedSprite,
        Option<&'static EnemyEntrance>,
    ),
    Or<(With<Struck>, With<Recoil>)>,
>;

/// Squashes every struck polymer body along its blow and springs it back,
/// and trembles any struck body while the moment holds. The squash runs on the game's clock,
/// so it holds through a freeze; the tremble on the real one, so it shows
/// over the frozen frame.
pub(super) fn give_under_blows(
    mut commands: Commands,
    time: Res<Time>,
    real: Res<Time<Real>>,
    data: Res<GameData>,
    sheets: Res<SpriteSheets>,
    mut bodies: RecoilingBodiesQuery,
) {
    let impact = &data.gameplay.player.melee.impact;
    for (entity, struck, recoil, enemy, mut transform, mut anchor, animation, entrance) in
        &mut bodies
    {
        // A body still appearing is posed by its entrance.
        if entrance.is_some_and(|entrance| entrance.appear < 1.0) {
            continue;
        }
        let Some(mut recoil) = recoil else {
            if let Some(struck) = struck {
                commands.entity(entity).remove::<Struck>().insert(Recoil {
                    scale: transform.scale,
                    anchor: anchor.0,
                    along: struck.along,
                    squash: impact.squash,
                    tremble_s: struck.tremble_s,
                });
            }
            continue;
        };
        if let Some(struck) = struck {
            commands.entity(entity).remove::<Struck>();
            recoil.along = struck.along;
            recoil.squash = impact.squash;
            recoil.tremble_s = struck.tremble_s;
        }
        recoil.squash *= (-impact.spring_per_s * time.delta_secs()).exp();
        recoil.tremble_s = (recoil.tremble_s - real.delta_secs()).max(0.0);
        if recoil.squash < 1e-3 && recoil.tremble_s == 0.0 {
            transform.scale = recoil.scale;
            anchor.0 = recoil.anchor;
            commands.entity(entity).remove::<Recoil>();
            continue;
        }
        // Pressed in along the blow and widened across it; metal and stone
        // hold their shape and only tremble.
        let along = recoil.along.abs();
        let squash = if enemy.material == EnemyMaterial::Polymer {
            recoil.squash
        } else {
            0.0
        };
        let give = Vec2::new(
            1.0 - squash * along.x + 0.6 * squash * along.y,
            1.0 - squash * along.y + 0.6 * squash * along.x,
        );
        transform.scale = recoil.scale * give.extend(1.0);
        let Some(frame) = sheets.0.get(&animation.sheet).map(|sheet| sheet.frame_size) else {
            continue;
        };
        let drawn = frame * transform.scale.truncate();
        // Scaled about its origin, `feet_offset` above its feet: the anchor
        // slides so the feet stay on the floor.
        let lift = enemy.feet_offset * (1.0 - give.y);
        let tremble = if recoil.tremble_s > 0.0 {
            (real.elapsed_secs() * 113.0).sin().signum() * impact.tremble_h * H_WORLD_UNITS
        } else {
            0.0
        };
        anchor.0 = recoil.anchor
            + Vec2::new(
                -tremble / drawn.x.max(f32::EPSILON),
                lift / drawn.y.max(f32::EPSILON),
            );
    }
}

/// Lets each held fighter go once its beat has passed on the game's clock,
/// which a freeze stops: the hold begins where the freeze ends.
pub(super) fn let_go_of_the_held(
    mut commands: Commands,
    time: Res<Time>,
    mut held: Query<(Entity, &mut Held)>,
) {
    for (entity, mut hold) in &mut held {
        hold.left_s -= time.delta_secs();
        if hold.left_s <= 0.0 {
            commands.entity(entity).remove::<Held>();
        }
    }
}
