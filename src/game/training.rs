//! Targets to try blows on: the Sparring Post and the Hanged Hull, placed in
//! any room as devices (`sparring_post`, `hanged_hull` of a room's
//! `devices:`) and the Hub's above all, where the techniques bought are
//! first tried.
//!
//! Each is a body the hero strikes as they would an enemy, so every blow,
//! technique, power and critical hit lands on it as it would in a fight:
//! its damage number, its flare, its hold. But it is no foe
//! (`EnemyBody::training`): it never fights or moves by itself, never falls,
//! keeps no room from clearing and counts in no stats, and its health fills
//! again the moment a blow has taken some. What it does is answer the blow
//! it took (`EnemyBody::last_blow`): the post rocks on its spring in the clip
//! of that kind of blow, and the hull is swung, tossed, turned and bounced
//! on its chain (`room_flow.training.hull`).

use super::*;
use crate::data::{
    ChapterConfig, DeviceConfig, DeviceKind, EnemySpawnConfig, Facing, RoomConfig, SpawnedEnemy,
};
use combat::{BlowSource, LandedBlow};
use std::f32::consts::TAU;

/// The hull's pin, the point of its shackle the chain holds, above the
/// middle it turns about: in its sheet's pixels (`art/robots/training.py`).
const HULL_PIN_PX: f32 = 35.0;
/// Its sheets' pixels in world units, as `enemy_types.yaml` scales them.
const HULL_PX: f32 = H_WORLD_UNITS / 68.0;
/// How far apart the chain's sprites stand along it: each is two links.
const LINK_STEP: f32 = 12.0 * HULL_PX;
/// Just behind the hull.
const CHAIN_Z: f32 = 2.9;

pub(super) struct TrainingPlugin;

impl Plugin for TrainingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (answer_the_blows, swing_the_hulls, hang_the_chains)
                .chain()
                .after(combat::update_enemy_platform_physics)
                .run_if(in_state(GameScreen::Playing)),
        );
    }
}

/// A training target, and what it is doing.
#[derive(Component)]
pub(super) struct Training {
    target: Target,
    /// What is left of the clip a blow started, before it idles again.
    clip_left_s: f32,
}

enum Target {
    Post,
    Hull(Swing),
}

/// The hull on its chain: its middle, where the chain is fixed and how far
/// that is from its middle with the chain taut, its speed, and how far it
/// has turned about the chain and how fast.
#[derive(Clone, Copy)]
pub(super) struct Swing {
    anchor: Vec2,
    reach: f32,
    at: Vec2,
    velocity: Vec2,
    turn: f32,
    turn_speed: f32,
}

impl Swing {
    /// The angle of the chain from hanging straight down, counter-clockwise.
    fn angle(&self) -> f32 {
        let hang = self.at - self.anchor;
        hang.x.atan2(-hang.y)
    }

    /// Where the shackle's pin is, the chain's lower end.
    fn pin(&self) -> Vec2 {
        self.at + Vec2::from_angle(self.angle()).rotate(Vec2::Y) * HULL_PIN_PX * HULL_PX
    }
}

/// One sprite of a hull's chain: two links, laid `index` steps down it.
#[derive(Component)]
pub(super) struct ChainLink {
    hull: Entity,
    index: usize,
}

/// Raises the training targets `room` places, as it opens.
pub(super) fn raise_targets(
    commands: &mut Commands,
    room: &RoomConfig,
    chapter: &ChapterConfig,
    data: &GameData,
    sheets: &SpriteSheets,
) {
    for device in &room.devices {
        let (type_id, chain_h) = match &device.kind {
            DeviceKind::SparringPost => ("sparring_post", None),
            DeviceKind::HangedHull(hull) => ("hanged_hull", Some(hull.chain_h)),
            _ => continue,
        };
        raise(
            commands,
            device,
            (type_id, chain_h),
            chapter,
            (data, sheets),
        );
    }
}

fn raise(
    commands: &mut Commands,
    device: &DeviceConfig,
    (type_id, chain_h): (&str, Option<f32>),
    chapter: &ChapterConfig,
    (data, sheets): (&GameData, &SpriteSheets),
) {
    let Ok(type_id) = type_id.parse::<crate::data::EnemyTypeId>() else {
        return;
    };
    let Some(body) = world::spawn_enemy(
        commands,
        &EnemySpawnConfig {
            enemy: SpawnedEnemy::TypeId(type_id.clone()),
            position_h: device.position_h,
            // Drawn facing right; mirrored in the editor, it faces left.
            facing: if device.placement.mirrored {
                Facing::Left
            } else {
                Facing::Right
            },
            wave: 0,
        },
        world::Rolled {
            type_id: &type_id,
            stronger: false,
            chapter_id: chapter.chapter_id,
            armor: 0,
            dark: chapter.blackout.as_ref(),
        },
        data,
        sheets,
        entrances::Arrival {
            arriving: false,
            delay_s: 0.0,
            style: chapter.enemy_entrance,
        },
        None,
    ) else {
        return;
    };
    // It stands there from the first, never entering as a foe does: an
    // entrance is played out by the room's intro, which the Hub's own opening
    // cuts short, leaving it stuck halfway (a glitch's scan line hung on it).
    commands.entity(body).remove::<entrances::EnemyEntrance>();
    let Some(chain_h) = chain_h else {
        commands.entity(body).insert(Training {
            target: Target::Post,
            clip_left_s: 0.0,
        });
        return;
    };
    let middle_above_feet = data
        .enemies
        .types
        .get(&type_id)
        .and_then(|profile| profile.sprite.as_ref())
        .map_or(0.0, |sprite| sprite.origin_above_feet_px * sprite.scale);
    let at = Vec2::new(
        device.position_h.x_h * H_WORLD_UNITS,
        device.position_h.y_h * H_WORLD_UNITS + middle_above_feet,
    );
    let reach = HULL_PIN_PX * HULL_PX + chain_h * H_WORLD_UNITS;
    commands.entity(body).insert(Training {
        target: Target::Hull(Swing {
            anchor: at + Vec2::Y * reach,
            reach,
            at,
            velocity: Vec2::ZERO,
            turn: 0.0,
            turn_speed: 0.0,
        }),
        clip_left_s: 0.0,
    });
    let Some(link) = sheets.0.get("hanged_hull_chain") else {
        return;
    };
    let links =
        usize::try_from((chain_h * H_WORLD_UNITS / LINK_STEP).ceil() as i64).unwrap_or(0) + 1;
    for index in 0..links {
        commands.spawn((
            Sprite {
                image: link.image.clone(),
                custom_size: Some(link.frame_size * HULL_PX),
                ..default()
            },
            Transform::from_translation(at.extend(CHAIN_Z)),
            ChainLink { hull: body, index },
            RoomEntity,
        ));
    }
}

/// A blow that lands hard: the combo's last hit and every technique.
fn heavy(source: BlowSource) -> bool {
    !matches!(
        source,
        BlowSource::Attack { last: false, .. }
            | BlowSource::Echo
            | BlowSource::Power(_)
            | BlowSource::Tick(_)
    )
}

/// Plays `clip` of the target's own from its first frame, however much of
/// it was playing.
fn play(
    (sprite, animation): (&mut Sprite, &mut AnimatedSprite),
    sheets: &SpriteSheets,
    enemy: &EnemyBody,
    clip: &str,
) -> f32 {
    let key = format!("{}_{clip}", enemy.type_id);
    let Some(sheet) = sheets.0.get(&key) else {
        return 0.0;
    };
    animation.sheet.clear();
    set_animation(sprite, animation, sheets, &key, false);
    sheet.frames as f32 / sheet.fps
}

/// Fills each target's health again, keeps it out of the fight, puts out
/// the flare a blow left on it, and answers the blow it last took.
fn answer_the_blows(
    time: Res<Time>,
    (data, sheets): (Res<GameData>, Res<SpriteSheets>),
    mut sounds: ResMut<SoundQueue>,
    mut targets: Query<(
        &mut Training,
        &mut EnemyBody,
        &mut Sprite,
        &mut AnimatedSprite,
    )>,
) {
    let dt = time.delta_secs().min(0.05);
    let impact = &data.gameplay.player.melee.impact;
    let tuning = &data.gameplay.room_flow.training.hull;
    for (training, mut enemy, mut sprite, mut animation) in &mut targets {
        let training = training.into_inner();
        enemy.health = enemy.max_health;
        enemy.engaged = false;
        enemy.knockback_velocity = 0.0;
        enemy.hurt_timer = 0.0;
        if enemy.flash_s > 0.0 {
            enemy.flash_s = (enemy.flash_s - dt).max(0.0);
            let glow = 1.0
                + (impact.flash_brightness - 1.0) * enemy.flash_s
                    / impact.flash_s.max(f32::EPSILON);
            sprite.color = Color::srgb(glow, glow, glow);
        }
        training.clip_left_s = (training.clip_left_s - dt).max(0.0);
        if training.clip_left_s == 0.0 && !animation.looping {
            set_animation(
                &mut sprite,
                &mut animation,
                &sheets,
                enemy.type_id.idle_sheet(),
                true,
            );
        }
        let Some(LandedBlow {
            source,
            critical,
            damage,
            along,
        }) = enemy.last_blow.take()
        else {
            continue;
        };
        // A burn's tick only tints it.
        if matches!(source, BlowSource::Tick(_)) {
            continue;
        }
        let parts = (&mut *sprite, &mut *animation);
        match &mut training.target {
            Target::Post => {
                // It leans away from the blow, its face to whoever threw it.
                if along.x.abs() > f32::EPSILON {
                    enemy.facing = -along.x.signum();
                    parts.0.flip_x = enemy.facing < 0.0;
                }
                let clip = if critical {
                    "hurt_crit"
                } else if along.y > 0.5 {
                    "hurt_up"
                } else if heavy(source) {
                    "hurt_heavy"
                } else {
                    "hurt"
                };
                training.clip_left_s = play(parts, &sheets, &enemy, clip);
            }
            Target::Hull(swing) => {
                let mut speed =
                    (tuning.push_h_s + damage * tuning.push_per_damage_h_s) * H_WORLD_UNITS;
                if heavy(source) {
                    speed *= tuning.heavy_multiplier;
                }
                if critical {
                    speed *= tuning.critical_multiplier;
                }
                let push = if source == BlowSource::Grab {
                    // The hook pulls it toward the hero rather than away.
                    Vec2::new(-along.x, 0.4).normalize_or_zero()
                        * tuning.grab_pull_h_s
                        * H_WORLD_UNITS
                } else {
                    along * speed
                };
                swing.velocity += push;
                // Struck from the side it turns about the chain; the
                // uppercut sends it tumbling up.
                let side = if along.x.abs() > f32::EPSILON {
                    along.x.signum()
                } else {
                    enemy.facing
                };
                swing.turn_speed +=
                    side * push.length() / H_WORLD_UNITS * tuning.spin_turns_per_push * TAU;
                let x = swing.at.x;
                training.clip_left_s = play(parts, &sheets, &enemy, "hurt");
                sounds.push_at(SoundCue::Damage(DamageSound::of(enemy.material, true)), x);
            }
        }
    }
}

/// Swings each hull on its chain: it falls, the chain holds it from
/// going further than its length, floors bounce it, and it turns about the
/// chain until it comes to face the room again. A hard jolt jars its plates.
fn swing_the_hulls(
    time: Res<Time>,
    (data, sheets): (Res<GameData>, Res<SpriteSheets>),
    mut sounds: ResMut<SoundQueue>,
    mut hulls: Query<(
        &mut Training,
        &mut EnemyBody,
        &mut Transform,
        &mut Sprite,
        &mut AnimatedSprite,
    )>,
    platforms: Query<&PlatformSurface, Without<EnemyBody>>,
) {
    let dt = time.delta_secs().min(0.05);
    let tuning = &data.gameplay.room_flow.training.hull;
    let gravity = data.gameplay.player.gravity_h_s2 * H_WORLD_UNITS;
    let surfaces = Platforms(platforms.iter().collect());
    for (mut training, mut enemy, mut transform, mut sprite, mut animation) in &mut hulls {
        let clip_left_s = training.clip_left_s;
        let Target::Hull(swing) = &mut training.target else {
            continue;
        };
        let half = enemy.hurtbox_size / 2.0;
        swing.velocity.y -= gravity * dt;
        swing.velocity *= (1.0 - tuning.drag * dt).max(0.0);
        let before = swing.at;
        swing.at += swing.velocity * dt;
        let mut jolt = 0.0_f32;
        // The chain holds it no further from where it is fixed than its
        // length, and takes the speed it had away from there.
        let hang = swing.at - swing.anchor;
        if hang.length() > swing.reach {
            let out = hang.normalize_or_zero();
            swing.at = swing.anchor + out * swing.reach;
            let away = swing.velocity.dot(out);
            if away > 0.0 {
                swing.velocity -= out * away;
                jolt = jolt.max(away);
            }
        }
        // A floor under it bounces it back up.
        let bottom = before.y - half.y;
        if let Some((_, floor)) =
            surfaces.landing(swing.at.x, bottom, swing.at.y - half.y, 0.0, false)
            && swing.velocity.y < 0.0
        {
            swing.at.y = floor + half.y;
            jolt = jolt.max(-swing.velocity.y);
            swing.velocity.y *= -tuning.bounce;
        }
        // Turning slows, and once slow it turns back to face the room.
        swing.turn_speed *= (1.0 - tuning.spin_drag * dt).max(0.0);
        let rest = (swing.turn / TAU).round() * TAU;
        if swing.turn_speed.abs() < 0.5 * TAU {
            swing.turn_speed += (rest - swing.turn) * 6.0 * dt;
            swing.turn_speed *= (1.0 - 4.0 * dt).max(0.0);
        }
        swing.turn += swing.turn_speed * dt;
        transform.translation.x = swing.at.x;
        transform.translation.y = swing.at.y;
        transform.rotation = Quat::from_rotation_z(swing.angle());
        enemy.home_y = swing.at.y;
        if jolt >= tuning.rattle_h_s * H_WORLD_UNITS && clip_left_s == 0.0 {
            training.clip_left_s = play((&mut sprite, &mut animation), &sheets, &enemy, "rattle");
            sounds.push_at(
                SoundCue::Damage(DamageSound::of(enemy.material, true)),
                transform.translation.x,
            );
            continue;
        }
        if clip_left_s > 0.0 {
            continue;
        }
        // Turned away from the room, it shows the eighth of a turn it is at.
        let Target::Hull(swing) = &training.target else {
            continue;
        };
        let eighth = (swing.turn / (TAU / 8.0)).round() as i64;
        if (swing.turn - rest).abs() > TAU / 16.0 {
            let key = format!("{}_spin", enemy.type_id);
            set_animation(&mut sprite, &mut animation, &sheets, &key, false);
            animation.hold_frame(
                &mut sprite,
                usize::try_from(eighth.rem_euclid(8)).unwrap_or(0),
            );
        } else {
            set_animation(
                &mut sprite,
                &mut animation,
                &sheets,
                enemy.type_id.idle_sheet(),
                true,
            );
        }
    }
}

/// Lays each hull's chain from where it is fixed down to its shackle: taut,
/// a straight line; slack, sagging under its own weight.
fn hang_the_chains(
    hulls: Query<&Training>,
    mut links: Query<(&ChainLink, &mut Transform, &mut Visibility)>,
) {
    for (link, mut transform, mut visibility) in &mut links {
        let Ok(Training {
            target: Target::Hull(swing),
            ..
        }) = hulls.get(link.hull)
        else {
            *visibility = Visibility::Hidden;
            continue;
        };
        let (start, end) = (swing.anchor, swing.pin());
        let length = (swing.reach - HULL_PIN_PX * HULL_PX).max(LINK_STEP);
        let sag = (length - start.distance(end)).max(0.0);
        let bend = (start + end) / 2.0 - Vec2::Y * sag * 0.6;
        // Along the curve from the fixed end, a step a link.
        let t = (link.index as f32 * LINK_STEP / length).min(1.0);
        let point = start.lerp(bend, t).lerp(bend.lerp(end, t), t);
        let tangent = (bend - start).lerp(end - bend, t);
        *visibility = Visibility::Inherited;
        transform.translation.x = point.x;
        transform.translation.y = point.y;
        transform.rotation = Quat::from_rotation_z(tangent.x.atan2(-tangent.y));
    }
}
