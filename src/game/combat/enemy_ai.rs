use super::*;
use crate::data::EnemyMovement;

/// How far an enemy may have stepped along a slope between two frames, in
/// world units: its walk and its feet are moved by different systems, so the
/// slope is given this much room to have carried it up or down.
const SLOPE_STRIDE: f32 = HALF_BODY_WIDTH;
/// How far a burrower's mound travels between the puffs of sand it throws.
const MOUND_SAND_EVERY_H: f32 = 0.6;

type EnemyAiPlayerQuery<'w, 's> = Query<
    'w,
    's,
    (&'static Transform, &'static mut PlayerBody),
    (With<PlayerBody>, Without<EnemyBody>),
>;
type EnemyAiEnemiesQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut EnemyBody,
        &'static mut Transform,
        &'static mut Sprite,
        &'static mut AnimatedSprite,
        &'static mut EnemyMind,
        Has<impact::Held>,
    ),
    (Without<PlayerBody>, Without<DeadEnemy>),
>;

#[derive(SystemParam)]
pub(in crate::game) struct EnemyAiResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    sheets: Res<'w, SpriteSheets>,
    session: ResMut<'w, RunSession>,
    sounds: ResMut<'w, SoundQueue>,
    random: ResMut<'w, RandomState>,
}

/// How long an enemy stands open once its blow has landed: the `recovery_s`
/// its attack asks for, or else however many frames its clip has left to
/// play. A stated recovery replaces those leftovers rather than adding to
/// them, so the opening is the one its type asked for and not the one its
/// art happened to leave.
fn opening_s(attack: &EnemyAttack, animation: &AnimatedSprite) -> f32 {
    attack.recovery_s.unwrap_or_else(|| {
        animation.frames.saturating_sub(animation.frame + 1) as f32
            * animation.timer.duration().as_secs_f32()
    })
}

pub(in crate::game) fn update_enemy_ai(
    mut commands: Commands,
    resources: EnemyAiResources,
    mut player_query: EnemyAiPlayerQuery,
    mut enemies: EnemyAiEnemiesQuery,
    platforms: Query<&PlatformSurface>,
    (mut skies, mut rails): (Local<flight::Skies>, Local<wall_walk::RailsCache>),
) {
    let EnemyAiResources {
        time,
        data,
        sheets,
        mut session,
        mut sounds,
        mut random,
    } = resources;
    let Ok((player_transform, mut player)) = player_query.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let Some(room) = data
        .rooms
        .get(&session.room_id)
        .map(|room| Vec2::new(room.size.width_h, room.size.height_h) * H_WORLD_UNITS)
    else {
        return;
    };
    let room_width = room.x;
    let tactics = &data.enemies.tactics;
    let getting_about = &data.enemies.movement;
    let gravity = data.gameplay.player.gravity_h_s2 * H_WORLD_UNITS;
    let jumping = &data.enemies.jumping;
    let surfaces = Platforms(platforms.iter().collect());
    // The ways about the room, worked out once a frame for each reach.
    let mut routes: Vec<Routes> = Vec::new();
    let level_change_threshold = jumping.level_change_threshold_h * H_WORLD_UNITS;
    // Attacks start once the player's hurtbox edge enters their hitbox.
    let player_half_width_h = data.gameplay.player.hurtbox_h.width / 2.0;
    let player_box = player_hurtbox(player_transform.translation, &data);
    let player_mark = Mark {
        hurtbox: player_box,
        feet: Vec2::new(
            player_transform.translation.x,
            player_transform.translation.y - 0.5 * H_WORLD_UNITS,
        ),
        grounded: player.grounded,
    };
    player.invulnerability_timer = (player.invulnerability_timer - dt).max(0.0);

    let impact = &data.gameplay.player.melee.impact;
    for (entity, mut enemy, mut transform, mut sprite, mut animation, mut mind, held) in
        &mut enemies
    {
        // The flare a wound left fades out by itself, on the dead as well.
        if enemy.flash_s > 0.0 {
            enemy.flash_s = (enemy.flash_s - dt).max(0.0);
            let glow = 1.0
                + (impact.flash_brightness - 1.0) * enemy.flash_s
                    / impact.flash_s.max(f32::EPSILON);
            sprite.color = Color::srgb(glow, glow, glow);
        }
        // The player fallen, the fight is over: `death::leave_the_fallen`
        // walks the living off instead. A body held after a blow stands
        // still for its beat, shove and all.
        // A training target is moved by `training.rs` alone.
        if enemy.health <= 0.0
            || player.dying_s.is_some()
            || enemy.hauled.is_some()
            || held
            || enemy.training()
        {
            continue;
        }
        // Halfway up a ledge's side, it carries on up whatever else happens.
        if enemy.climb.is_some() {
            climbing::climb_on(
                &mut enemy,
                &mut transform,
                &mut sprite,
                &mut animation,
                &sheets,
                dt,
            );
            continue;
        }
        // Springing up onto an underside, it carries on up as a climber does.
        if let Some(ambush) = enemy.ambush
            && enemy.hang.is_some()
            && !enemy.hanging()
        {
            ambush::spring_on(
                &mut enemy,
                &mut transform,
                (&mut sprite, &mut animation, &sheets),
                ambush.leap_s,
                dt,
            );
            continue;
        }
        let blow_started = player.strike.is_some() && !mind.saw_a_blow;
        mind.saw_a_blow = player.strike.is_some();
        mind.dodge_cooldown_s = (mind.dodge_cooldown_s - dt).max(0.0);
        let middle = enemy.hurtbox(&transform).center();
        reactions::turn_berserk(&mut commands, &data, &sheets, &mut enemy, &mut mind, middle);
        enemy.attack_cooldown = (enemy.attack_cooldown - dt).max(0.0);
        // Its attack thrown at where it heard the player, it throws no other
        // before it hears them anew.
        if mind.heard.is_some_and(|heard| heard.struck) {
            enemy.attack_cooldown = enemy.attack_cooldown.max(f32::EPSILON);
        }
        enemy.hurt_timer = (enemy.hurt_timer - dt).max(0.0);
        enemy.jump_cooldown = (enemy.jump_cooldown - dt).max(0.0);
        // A lurker found out fights in the open for its hunt, whatever it is
        // doing meanwhile.
        // So does a burrower come up, before it digs in again.
        if enemy.lurk.is_some() || enemy.burrow.is_some() {
            mind.hunting_s = (mind.hunting_s - dt).max(0.0);
        }
        // The wait before it next folds runs on through its attacks.
        if let Some(wait_s) = &mut mind.fold_wait_s {
            *wait_s -= dt;
        }
        // Nothing shoves one that stands its ground, nor one held to a side
        // or an underside.
        // Nor one held up by the hero's path alone.
        if enemy.movement == EnemyMovement::Stationary
            || enemy.up.y < 0.7
            || mind
                .retracing
                .as_ref()
                .is_some_and(|path| path.at.is_some())
        {
            enemy.knockback_velocity = 0.0;
        }
        if enemy.knockback_velocity.abs() > 0.01 {
            // A shove stops against a platform's side and the room's edge,
            // as a walk does.
            let wanted_x = (transform.translation.x
                + enemy.knockback_velocity * H_WORLD_UNITS * dt)
                .clamp(HALF_BODY_WIDTH, room_width - HALF_BODY_WIDTH);
            let feet_y = enemy.home_y - enemy.feet_offset - enemy.hover;
            let shoved_x = surfaces.blocked_x(transform.translation.x, wanted_x, feet_y);
            // And at the lip of the floor it stands on, so a blow never
            // knocks it down a level.
            if enemy.grounded
                && surfaces
                    .standing_on(shoved_x, feet_y, SLOPE_STRIDE)
                    .is_none()
            {
                enemy.knockback_velocity = 0.0;
            } else {
                transform.translation.x = shoved_x;
                enemy.knockback_velocity = move_towards(
                    enemy.knockback_velocity,
                    0.0,
                    blows::KNOCKBACK_DRAG_H_S2 * dt,
                );
            }
        }
        // Hung over a floor, an ambusher also sees whoever passes under it,
        // however far below.
        let under = enemy
            .ambush
            .filter(|_| enemy.hanging())
            .is_some_and(|ambush| {
                ambush::under(&surfaces, (middle, &ambush), player_mark.feet, player_box)
            });
        // One that hunts by sound sees nothing: it hears (`hearing.rs`).
        let sees_player = enemy.hearing.is_none()
            && (under
                || enemy.sees_player(&transform, player_box, &data.enemies.detection, &surfaces));
        if !enemy.engaged && sees_player {
            enemy.engaged = true;
            sounds.push(SoundCue::enemy_idle(&enemy.type_id));
            idle_life::startle(&mut commands, &data, &sheets, &mut enemy, &transform);
        }
        if enemy.engaged
            && enemy.hearing.is_none()
            && !data.enemies.detection.retain_target
            && !sees_player
        {
            enemy.engaged = false;
        }
        // Hunting by sound, it goes back to waiting once it has heard nothing
        // for long enough; woken by a blow, it knows where that came from.
        if enemy.loses_track(&mind) {
            idle_life::lose(
                &mut commands,
                &data,
                &sheets,
                (&mut enemy, &mut mind),
                &transform,
            );
            set_enemy_animation(&mut sprite, &mut animation, &sheets, &enemy.type_id, "idle");
        } else if enemy.engaged && enemy.hearing.is_some() && mind.heard.is_none() {
            mind.heard = Some(hearing::Heard {
                mark: player_mark,
                since_s: 0.0,
                struck: false,
            });
        }
        if !enemy.engaged {
            // Still rising with its wave, it stands where it comes in.
            if let Some((stance, left_s)) = enemy.stance {
                enemy.stance = (left_s - dt > 0.0).then_some((stance, left_s - dt));
                continue;
            }
            if enemy.procedural_movement.is_some() {
                transform.translation.y = enemy.home_y;
                transform.rotation = Quat::IDENTITY;
            }
            // An ambusher waits for anyone clinging to the underside nearest
            // it, when there is one.
            if let Some(ambush) = enemy.ambush
                && enemy.hang.is_none()
                && enemy.grounded
                && enemy.jump.is_none()
            {
                let feet = Vec2::new(
                    transform.translation.x,
                    enemy.home_y - enemy.feet_offset - enemy.hover,
                );
                enemy.hang =
                    ambush::underside(&surfaces, feet, &ambush, feet.x, enemy.hurtbox_size.y);
                if enemy.hang.is_some() {
                    continue;
                }
            }
            idle_life::wander(
                idle_life::Surroundings {
                    data: &data,
                    sheets: &sheets,
                    surfaces: &surfaces,
                    random: &mut random,
                    room_width,
                    dt,
                },
                idle_life::Wanderer {
                    enemy: &mut enemy,
                    mind: &mut mind,
                    transform: &mut transform,
                    sprite: &mut sprite,
                    animation: &mut animation,
                },
            );
            continue;
        }
        // One that hunts by sound goes for where it last heard the player.
        let mark = mind.heard.map_or(player_mark, |heard| heard.mark);
        let dx = mark.feet.x - transform.translation.x;
        let distance_h = dx.abs() / H_WORLD_UNITS;
        let committed = enemy.windup_remaining > 0.0
            || matches!(enemy.stance, Some((Stance::Redrawing { .. }, _)))
            || (enemy.stance.is_some()
                && enemy
                    .attacks
                    .get(enemy.active_attack)
                    .is_some_and(|attack| attack.lock_facing));
        // One with a guarded front is slow to turn: with the player at its
        // back it stands until they have stayed there its `turn_s`.
        let mut turning_round = false;
        if !committed {
            let toward = if dx < 0.0 { -1.0 } else { 1.0 };
            match enemy.front_guard {
                Some(guard) if toward * enemy.facing < 0.0 && dx.abs() > 1.0 => {
                    mind.behind_s += dt;
                    turning_round = mind.behind_s < guard.turn_s;
                    if !turning_round {
                        enemy.facing = toward;
                        mind.behind_s = 0.0;
                    }
                }
                _ => {
                    mind.behind_s = 0.0;
                    enemy.facing = toward;
                }
            }
        }
        // Upside down, a body drawn facing right faces left.
        sprite.flip_x = (enemy.facing < 0.0) != enemy.hanging();
        let feet = enemy.hanging_feet(&transform).unwrap_or(Vec2::new(
            transform.translation.x,
            enemy.home_y - enemy.feet_offset - enemy.hover,
        ));

        // Airborne after a jump or a step off a ledge: physics owns the motion.
        if !enemy.grounded {
            enemy.clinging = false;
            enemy.up = Vec2::Y;
            transform.translation.y = enemy.home_y;
            // A wall walker or an ambusher that let go turns upright as it
            // falls.
            transform.rotation =
                if enemy.movement == EnemyMovement::WallWalk || enemy.ambush.is_some() {
                    transform
                        .rotation
                        .slerp(Quat::IDENTITY, (12.0 * dt).min(1.0))
                } else {
                    Quat::IDENTITY
                };
            // A ball that rolled off a ledge falls as a ball.
            let action = if matches!(enemy.stance, Some((Stance::Rolling { .. }, _))) {
                "roll"
            } else if enemy.vertical_velocity > 0.0 {
                "jump"
            } else {
                "fall"
            };
            set_enemy_animation(&mut sprite, &mut animation, &sheets, &enemy.type_id, action);
            if !matches!(animation.sheet.rsplit_once('_'), Some((_, "jump" | "fall"))) {
                // Without jump art, hold the current walk frame in the air.
                animation.timer.reset();
            }
            continue;
        }
        // A landed jump always ends here; a slam also resolves its impact.
        if let Some(jump) = enemy.jump.take()
            && jump.slam
            && let Some(attack) = enemy.attacks.get(enemy.active_attack).cloned()
        {
            sounds.push(SoundCue::EnemyAttack(audio::EnemySoundStyle::from(
                &enemy.type_id,
            )));
            if attack.hits(feet, dx, player_box) {
                mark.strike(
                    PlayerDamageResources {
                        commands: &mut commands,
                        data: &data,
                        session: &mut session,
                        sounds: &mut sounds,
                    },
                    PlayerDamageTarget {
                        player: &mut player,
                        transform: player_transform,
                        along: (player_transform.translation - transform.translation).truncate(),
                    },
                    attack.damage,
                    (entity, &mut *enemy),
                );
            }
            attack.show_the_strike(&mut commands, &sheets, feet, enemy.facing);
            enemy.play_out("land", &mut sprite, &mut animation, &sheets);
        }

        // Every phase past the first is announced on its feet, and a boss
        // drawn with a flare for it drops whatever it was doing, a flinch
        // included, to stand in it. A blow big enough to carry it past two
        // thresholds at once turns it through both as one.
        let reached = enemy.phases_reached();
        if reached > enemy.phases_announced {
            enemy.phases_announced = reached;
            sounds.push(SoundCue::BossPhase);
            enemy.stance = None;
            // A phase with a transition stops the fight for it
            // (`phase_shift.rs`); the others flare their `buff` clip.
            let staged = data
                .enemies
                .types
                .get(&enemy.type_id)
                .and_then(|profile| profile.phases.get(reached - 1))
                .is_some_and(|phase| phase.transition.is_some());
            if staged {
                enemy.phase_shift_s = Some(0.0);
            } else {
                enemy.play_out("buff", &mut sprite, &mut animation, &sheets);
            }
            if enemy.stance.is_some() || staged {
                enemy.hurt_timer = 0.0;
                enemy.windup_remaining = 0.0;
                enemy.combo_hit_pending = None;
                enemy.countering = false;
            }
        }
        if enemy.phase_shift_s.is_some() {
            continue;
        }

        if let Some((stance, left_s)) = enemy.stance {
            let left_s = left_s - dt;
            // Shut into a ball, it rolls along the outlines toward where it
            // set off for, wounding whoever it rolls into, and opens again
            // once there or once its roll is spent.
            if let Stance::Rolling { toward, struck } = stance
                && let Some(attack) = enemy.attacks.get(enemy.active_attack).cloned()
                && let Some(rolls) = attack.rolls
            {
                enemy.clinging = true;
                let crawled = wall_walk::crawl(
                    rails.rails(&surfaces, room),
                    &mut enemy,
                    &mut transform,
                    toward,
                    (
                        rolls.speed_h_s * H_WORLD_UNITS,
                        0.5 * getting_about.wall_walk.turn_s,
                        dt,
                    ),
                );
                if let wall_walk::Crawl::Moved {
                    flip: Some(flip), ..
                } = crawled
                {
                    sprite.flip_x = flip;
                }
                set_enemy_animation(&mut sprite, &mut animation, &sheets, &enemy.type_id, "roll");
                let mut struck = struck;
                if !struck && !enemy.hurtbox(&transform).intersect(player_box).is_empty() {
                    let hurt = mark.strike(
                        PlayerDamageResources {
                            commands: &mut commands,
                            data: &data,
                            session: &mut session,
                            sounds: &mut sounds,
                        },
                        PlayerDamageTarget {
                            player: &mut player,
                            transform: player_transform,
                            along: (player_transform.translation - transform.translation)
                                .truncate(),
                        },
                        attack.damage,
                        (entity, &mut *enemy),
                    );
                    struck = hurt == Hurt::Taken;
                }
                let arrived = matches!(crawled, wall_walk::Crawl::Stayed { .. });
                if left_s > 0.0 && !arrived {
                    enemy.stance = Some((Stance::Rolling { toward, struck }, left_s));
                } else {
                    enemy.stance = None;
                    enemy.play_out("uncurl", &mut sprite, &mut animation, &sheets);
                }
                continue;
            }
            // Thrown down its line, it dives to the end of it, wounding
            // whoever it crosses, then glides back up to its spot.
            if matches!(stance, Stance::Diving { .. } | Stance::Gliding)
                && let Some(attack) = enemy.attacks.get(enemy.active_attack).cloned()
                && let Some(dive) = attack.dive
                && let body = flight::body_size(&enemy)
                && let Some(sky) = skies.for_body(
                    &surfaces,
                    room,
                    getting_about.flight.cell_h * H_WORLD_UNITS,
                    body,
                )
            {
                let air = flight::Air {
                    sky,
                    platforms: &surfaces,
                    room,
                    body,
                };
                if let Stance::Diving { along, struck } = stance {
                    let next = air.straight(feet, along * dive.speed_h_s * H_WORLD_UNITS * dt);
                    if let Some(next) = next {
                        dive::carry(&mut enemy, &mut transform, next);
                    }
                    let here = next.unwrap_or(feet);
                    let struck = struck
                        || attack.hits(here, enemy.facing, player_box)
                            && mark.strike(
                                PlayerDamageResources {
                                    commands: &mut commands,
                                    data: &data,
                                    session: &mut session,
                                    sounds: &mut sounds,
                                },
                                PlayerDamageTarget {
                                    player: &mut player,
                                    transform: player_transform,
                                    along,
                                },
                                attack.damage,
                                (entity, &mut *enemy),
                            ) == Hurt::Taken;
                    if next.is_some() && left_s > 0.0 {
                        enemy.stance = Some((Stance::Diving { along, struck }, left_s));
                    } else {
                        enemy.stance = Some((Stance::Gliding, dive.glide_s));
                        transform.rotation = Quat::IDENTITY;
                        set_enemy_animation(
                            &mut sprite,
                            &mut animation,
                            &sheets,
                            &enemy.type_id,
                            "glide",
                        );
                        animation.looping = true;
                    }
                } else {
                    let spot = air.spot(
                        feet,
                        mark.feet,
                        (
                            0.95 * enemy.preferred_distance_h.unwrap_or(attack.reach_h),
                            getting_about.flight.cruise_height_h,
                            true,
                        ),
                    );
                    let glided = air.fly(feet, spot, dive.glide_h_s * H_WORLD_UNITS, dt);
                    if let Some(next) = glided {
                        if (next.x - feet.x).abs() > 0.01 {
                            enemy.facing = (next.x - feet.x).signum();
                            sprite.flip_x = enemy.facing < 0.0;
                        }
                        dive::carry(&mut enemy, &mut transform, next);
                    }
                    enemy.stance =
                        (glided.is_some() && left_s > 0.0).then_some((Stance::Gliding, left_s));
                }
                continue;
            }
            // Turning edge-on and back, each over the whole of its clip.
            if stance == Stance::Folded
                && let Some(fold) = enemy.fold
            {
                let turned = ((fold.length_s() - left_s).min(left_s) / fold.turn_s).clamp(0.0, 1.0);
                let last = animation.frames.saturating_sub(1) as f32;
                animation.hold_frame(
                    &mut sprite,
                    usize::try_from((turned * last).round() as i64).unwrap_or(0),
                );
            }
            if let Stance::Roll { direction } = stance
                && let Some(roll) = data
                    .enemies
                    .types
                    .get(&enemy.type_id)
                    .and_then(|profile| profile.roll.as_ref())
            {
                // It rolls along the floor it stands on, and stops at a wall
                // or a ledge as a walk does. Its clip is spread over the roll.
                let next_x = surfaces.blocked_x(
                    feet.x,
                    (feet.x + direction * roll.distance_h / roll.duration_s * H_WORLD_UNITS * dt)
                        .clamp(HALF_BODY_WIDTH, room_width - HALF_BODY_WIDTH),
                    feet.y,
                );
                if surfaces.standing_on(next_x, feet.y, SLOPE_STRIDE).is_some() {
                    transform.translation.x = next_x;
                }
                sprite.flip_x = direction < 0.0;
                let frame = (1.0 - left_s / roll.duration_s) * animation.frames as f32;
                animation.hold_frame(&mut sprite, usize::try_from(frame as i64).unwrap_or(0));
            }
            // Left open by a blow that missed, it stands caught in its
            // follow-through, pulsing its opening's tint until it recovers.
            if stance == Stance::Open {
                let frame = animation.frame;
                animation.hold_frame(&mut sprite, frame);
                let tint = enemy
                    .attacks
                    .get(enemy.active_attack)
                    .and_then(|attack| attack.open_on_miss)
                    .map(|opening| Color::from(opening.tint).to_srgba());
                if left_s <= 0.0 {
                    sprite.color = Color::WHITE;
                } else if let Some(tint) = tint.filter(|_| enemy.flash_s == 0.0) {
                    let pulse = 0.4 + 0.3 * (left_s * 12.0).sin();
                    sprite.color = Color::srgb(
                        1.0 + (tint.red - 1.0) * pulse,
                        1.0 + (tint.green - 1.0) * pulse,
                        1.0 + (tint.blue - 1.0) * pulse,
                    );
                }
            }
            enemy.stance = (left_s > 0.0).then_some((stance, left_s));
            if enemy.stance.is_none() && stance == Stance::Guard {
                enemy.play_out("guard_miss", &mut sprite, &mut animation, &sheets);
            }
            continue;
        }

        // Knocked out of a dive, it is no longer turned along its line.
        if enemy.movement.flies() {
            transform.rotation = Quat::IDENTITY;
        }

        if enemy.hurt_timer > 0.0 {
            // A blow stops a burrower digging in.
            if enemy.burrowed == Burrowed::Digging {
                enemy.burrowed = Burrowed::Up;
            }
            // A blow knocks an ambusher off its underside, and it hunts on
            // the floor a while before it goes up again.
            if let Some(ambush) = enemy.ambush.filter(|_| enemy.hanging()) {
                ambush::let_go(&mut enemy, &transform, 0.0, false);
                mind.hunting_s = ambush.wait_s;
            }
            // Struck, a lurker is found out, and fights in the open a while.
            if let Some(lurk) = enemy.lurk {
                enemy.lurking = false;
                mind.hunting_s = lurk.hunt_s;
            }
            if enemy.procedural_movement.is_some() {
                transform.translation.y = enemy.home_y;
                transform.rotation = Quat::IDENTITY;
            }
            set_enemy_animation(&mut sprite, &mut animation, &sheets, &enemy.type_id, "hurt");
            continue;
        }

        // Still standing as it was before it noticed anyone: a type drawn
        // with a weapon to draw draws it before anything else.
        if animation.sheet == enemy.type_id.idle_sheet() {
            enemy.play_out("draw", &mut sprite, &mut animation, &sheets);
        }
        // Beaten on for long enough, it rolls through whoever is doing it
        // and comes up at their back, once the attack in hand is through (a
        // boss is not stopped by the blows that wound it).
        if let Some(roll) = data
            .enemies
            .types
            .get(&enemy.type_id)
            .and_then(|profile| profile.roll.as_ref())
            && enemy.wounds >= roll.after_wounds
            && enemy.windup_remaining == 0.0
            && enemy.combo_hit_pending.is_none()
            && !enemy.countering
        {
            enemy.wounds = 0;
            enemy.stance = Some((
                Stance::Roll {
                    direction: if roll.away {
                        -enemy.facing
                    } else {
                        enemy.facing
                    },
                },
                roll.duration_s,
            ));
            set_enemy_animation(&mut sprite, &mut animation, &sheets, &enemy.type_id, "roll");
        }
        if enemy.stance.is_some() {
            continue;
        }
        if reactions::dodge(
            reactions::Threat {
                data: &data,
                surfaces: &surfaces,
                random: &mut random,
                player: &player,
                player_x: player_transform.translation.x,
                blow_started,
            },
            &mut enemy,
            &mut mind,
            transform.translation.x,
        ) {
            set_enemy_animation(&mut sprite, &mut animation, &sheets, &enemy.type_id, "jump");
            continue;
        }

        if enemy.windup_remaining > 0.0 {
            if enemy.procedural_movement.is_some() {
                transform.translation.y = enemy.home_y;
                transform.rotation = Quat::IDENTITY;
            }
            let before = enemy.windup_remaining;
            enemy.windup_remaining = (enemy.windup_remaining - dt).max(0.0);
            let Some(attack) = enemy.attacks.get(enemy.active_attack).cloned() else {
                continue;
            };
            // A blink that comes back mirrored opens its rift there as it
            // winds up, so where it will stand is seen first.
            if attack.kind == "blink" && attack.lands_mirrored && before >= attack.windup_s {
                let x = room_width - feet.x;
                let floor = surfaces
                    .floor_below(x, feet.y + SLOPE_STRIDE)
                    .unwrap_or(feet.y);
                if let Some(effect) = &attack.trail_effect {
                    play_effect(
                        &mut commands,
                        &sheets,
                        &effect.sheet,
                        Vec3::new(x, floor, 6.0) + Vec3::Y * effect.size_h * H_WORLD_UNITS / 2.0,
                        effect.size_h,
                        false,
                    );
                }
            }
            // A dive shows the line it will take (`dive.rs`).
            if let Some(dive) = attack.dive.filter(|_| before >= attack.windup_s) {
                dive::draw_the_line(&mut commands, entity, dive.line);
            }
            // A beam shows where it will start as the light gathers.
            if let Some(beam) = attack.beam.filter(|_| before >= attack.windup_s) {
                beams::aim_the_beam(
                    &mut commands,
                    (entity, enemy.facing),
                    (beam, attack.damage, attack.windup_s),
                    Cause::enemy(&enemy.type_id),
                );
            }
            if !enemy.countering && enemy.combo_hit_pending.is_none() {
                attack.start_the_swing(
                    &mut commands,
                    &sheets,
                    (feet, enemy.facing),
                    (before, enemy.windup_remaining),
                );
            }
            // An attack that names the frame its strike lands on spreads the
            // frames before it over the wind-up, so the telegraph ends
            // exactly as it hits; the clip plays on by itself from there. A
            // combo's second blow comes out of that follow-through.
            let telegraph = match (&attack.guard, enemy.combo_hit_pending) {
                (Some(guard), _) if enemy.countering => {
                    Some((0, guard.counter_strike_frame, guard.counter_windup_s))
                }
                (_, Some(wait_s)) => attack
                    .strike_frame
                    .zip(attack.second_strike_frame)
                    .map(|(first, second)| (first, second, wait_s)),
                (_, None) => attack.strike_frame.map(|frame| (0, frame, attack.windup_s)),
            };
            if let Some((from, to, span_s)) = telegraph {
                let progress = 1.0 - enemy.windup_remaining / span_s;
                let frame = from as f32 + progress * to.saturating_sub(from) as f32;
                animation.hold_frame(&mut sprite, usize::try_from(frame as i64).unwrap_or(0));
            }
            // A blink's wind-up is the body fading out of where it stands.
            // Every other one is worn as a warning: the body warms, and is
            // at its brightest the moment it strikes.
            if attack.kind == "blink" {
                sprite.color =
                    Color::WHITE.with_alpha(0.15 + 0.85 * enemy.windup_remaining / attack.windup_s);
            } else if enemy.flash_s == 0.0 && attack.animated_telegraph {
                sprite.color = Color::WHITE;
            } else if enemy.flash_s == 0.0 {
                let warning = &data.gameplay.effects.telegraph;
                let warm = Color::from(warning.color).to_srgba() * warning.brightness;
                let nearness = (1.0 - enemy.windup_remaining / attack.windup_s).clamp(0.0, 1.0);
                sprite.color = Color::srgb(
                    1.0 + (warm.red - 1.0) * nearness,
                    1.0 + (warm.green - 1.0) * nearness,
                    1.0 + (warm.blue - 1.0) * nearness,
                );
            }
            if enemy.windup_remaining == 0.0 {
                if enemy.flash_s == 0.0 {
                    sprite.color = Color::WHITE;
                }
                let kind = attack.kind.as_str();
                // A loud one is heard by those that hunt by sound.
                if let Some(noise_h) = attack.noise_h {
                    commands.write_message(hearing::Noise {
                        at: Mark {
                            hurtbox: enemy.hurtbox(&transform),
                            feet,
                            grounded: true,
                        },
                        carries_h: Some(noise_h),
                        from: Some(entity),
                        shown: true,
                    });
                }
                // A guard that has been raised is held, until a blow lands
                // on it or it is lowered; `blows.rs` starts the answer.
                if let Some(guard) = attack.guard.as_ref().filter(|_| !enemy.countering) {
                    enemy.stance = Some((Stance::Guard, guard.hold_s));
                    continue;
                }
                enemy.countering = false;
                // Up out of the floor: from here it is hit as anything else.
                if enemy.burrowed == Burrowed::Under {
                    enemy.burrowed = Burrowed::Up;
                }
                if let Some(burrow) = enemy.burrow {
                    mind.hunting_s = burrow.surface_s;
                }
                // The beam lights and sweeps (`beams.rs`) while it stands.
                if let Some(beam) = attack.beam.as_ref().filter(|_| kind == "beam") {
                    enemy.stance = Some((Stance::Clip, beams::Beam::burn_s(beam)));
                    continue;
                }
                // It throws itself down the line at where its mark stands.
                if let Some(dive) = attack.dive.filter(|_| kind == "dive") {
                    sounds.push(SoundCue::EnemyAttack(audio::EnemySoundStyle::from(
                        &enemy.type_id,
                    )));
                    let way = dive::aim(mark.feet) - feet;
                    let along = way.try_normalize().unwrap_or(Vec2::NEG_Y);
                    if along.x.abs() > 0.01 {
                        enemy.facing = along.x.signum();
                        sprite.flip_x = enemy.facing < 0.0;
                    }
                    // Its sheet is drawn level and facing right.
                    transform.rotation =
                        Quat::from_rotation_z(enemy.facing * along.y.atan2(along.x * enemy.facing));
                    enemy.stance = Some((
                        Stance::Diving {
                            along,
                            struck: false,
                        },
                        (way.length() / H_WORLD_UNITS + dive.past_h) / dive.speed_h_s,
                    ));
                    set_enemy_animation(
                        &mut sprite,
                        &mut animation,
                        &sheets,
                        &enemy.type_id,
                        "dive",
                    );
                    animation.looping = true;
                    continue;
                }
                // Shut into a ball, it sets off rolling past its mark.
                if let Some(rolls) = attack.rolls.filter(|_| kind == "roll") {
                    sounds.push(SoundCue::EnemyAttack(audio::EnemySoundStyle::from(
                        &enemy.type_id,
                    )));
                    let past = if dx < 0.0 { -1.0 } else { 1.0 };
                    enemy.stance = Some((
                        Stance::Rolling {
                            toward: mark.feet + Vec2::X * past * rolls.past_h * H_WORLD_UNITS,
                            struck: false,
                        },
                        rolls.last_s,
                    ));
                    set_enemy_animation(
                        &mut sprite,
                        &mut animation,
                        &sheets,
                        &enemy.type_id,
                        "roll",
                    );
                    continue;
                }
                if kind == "blink" {
                    // It comes back on the floor its mark stands on, past
                    // them by its reach: at their back, or in front of them
                    // where the floor ends behind. Platforms are no cover
                    // from it. A mark in mid-air has no floor to come back on.
                    let past = if dx < 0.0 { -1.0 } else { 1.0 };
                    let mirrored = attack.lands_mirrored.then(|| {
                        let x = (room_width - feet.x)
                            .clamp(HALF_BODY_WIDTH * 2.0, room_width - HALF_BODY_WIDTH * 2.0);
                        let floor = surfaces
                            .floor_below(x, feet.y + SLOPE_STRIDE)
                            .unwrap_or(feet.y);
                        Vec2::new(x, floor)
                    });
                    // One making for a perch comes back on whatever floor
                    // sees its mark from far enough, and stays where it is
                    // when none does.
                    let perched = attack.perch.map(|perch| {
                        rain::perch(
                            &surfaces,
                            &mut random,
                            (
                                HALF_BODY_WIDTH * 2.0,
                                room_width - HALF_BODY_WIDTH * 2.0,
                                room.y,
                            ),
                            (feet, mark.hurtbox.center()),
                            (
                                perch.apart_h * H_WORLD_UNITS,
                                perch.within_h * H_WORLD_UNITS,
                            ),
                            (enemy.feet_offset, enemy.hurtbox_size.y),
                        )
                        .unwrap_or(feet)
                    });
                    let landing = mirrored.or(perched).or(match attack.lands_apart_h {
                        // One that keeps its distance comes back anywhere on
                        // the floor far enough from its mark and from where
                        // it left, mark in the air or not.
                        Some(apart_h) => rain::spot_apart(
                            &surfaces,
                            &mut random,
                            (HALF_BODY_WIDTH * 2.0, room_width - HALF_BODY_WIDTH * 2.0),
                            feet,
                            mark.feet.x,
                            apart_h * H_WORLD_UNITS,
                        ),
                        None => [past, -past]
                            .map(|side| mark.feet.x + side * attack.reach_h * H_WORLD_UNITS)
                            .into_iter()
                            .find(|x| {
                                surfaces
                                    .standing_on(*x, mark.feet.y, SLOPE_STRIDE)
                                    .is_some()
                            })
                            .filter(|_| mark.grounded)
                            .map(|x| Vec2::new(x, mark.feet.y)),
                    });
                    if let Some(Vec2 { x, y: floor }) = landing {
                        // A rift opens where it left and where it returns:
                        // its `trail_effect`, or a ring.
                        for spot in [feet, Vec2::new(x, floor)] {
                            match &attack.trail_effect {
                                Some(effect) => play_effect(
                                    &mut commands,
                                    &sheets,
                                    &effect.sheet,
                                    spot.extend(6.0)
                                        + Vec3::Y * effect.size_h * H_WORLD_UNITS / 2.0,
                                    effect.size_h,
                                    false,
                                ),
                                None => play_effect(
                                    &mut commands,
                                    &sheets,
                                    "effect_kill_ring",
                                    spot.extend(6.0) + Vec3::Y * 0.5 * H_WORLD_UNITS,
                                    1.4,
                                    false,
                                ),
                            };
                        }
                        transform.translation.x = x;
                        enemy.home_y = floor + enemy.feet_offset;
                        transform.translation.y = enemy.home_y;
                        // One that bursts out of the floor wounds whoever
                        // still stands over it as it comes up.
                        if let Some(hazard) = &attack.hazard {
                            let half_width = hazard.size_h.width / 2.0 * H_WORLD_UNITS;
                            Hazard {
                                area: Rect::new(
                                    x - half_width,
                                    floor,
                                    x + half_width,
                                    floor + hazard.size_h.height * H_WORLD_UNITS,
                                ),
                                damage: attack.damage,
                                arm_s: hazard.arm_s,
                                burn_s: hazard.burn_s,
                                elapsed_s: 0.0,
                                cause: Cause::enemy(&enemy.type_id),
                            }
                            .lay_as(
                                &mut commands,
                                &sheets,
                                hazard.art.as_ref(),
                            );
                        }
                    }
                    sprite.color = Color::WHITE;
                    // A clip with frames after the one it goes on is it
                    // coming back together, played out before it moves.
                    if attack.strike_frame.is_some() {
                        enemy.stance = Some((Stance::Clip, opening_s(&attack, &animation)));
                    }
                    continue;
                }
                if let Some(rain) = attack.rain.as_ref().filter(|_| kind == "rain") {
                    // The ceiling lets go of what it holds: each drop marked
                    // on the floor first, then brought down on it.
                    sounds.push(SoundCue::EnemyAttack(audio::EnemySoundStyle::from(
                        &enemy.type_id,
                    )));
                    attack.show_the_strike(&mut commands, &sheets, feet, enemy.facing);
                    rain::bring_down(
                        &mut commands,
                        rain,
                        (&surfaces, room),
                        (feet.x, mark.feet),
                        rain.damage.unwrap_or(attack.damage),
                        Cause::enemy(&enemy.type_id),
                    );
                    if attack.strike_frame.is_some() {
                        enemy.stance = Some((Stance::Clip, opening_s(&attack, &animation)));
                    }
                    continue;
                }
                if let Some(hazard) = attack.hazard.as_ref().filter(|_| kind == "hazard") {
                    // The floor under its mark is set alight: the patch
                    // warns, then burns whoever is still standing in it.
                    sounds.push(SoundCue::EnemyAttack(audio::EnemySoundStyle::from(
                        &enemy.type_id,
                    )));
                    attack.show_the_strike(&mut commands, &sheets, feet, enemy.facing);
                    let target = enemy.attack_target.unwrap_or(mark.feet);
                    let floor = surfaces
                        .floor_below(target.x, target.y + SLOPE_STRIDE)
                        .unwrap_or(target.y);
                    let half_width = hazard.size_h.width / 2.0 * H_WORLD_UNITS;
                    let patch = Hazard {
                        area: Rect::new(
                            target.x - half_width,
                            floor,
                            target.x + half_width,
                            floor + hazard.size_h.height * H_WORLD_UNITS,
                        ),
                        damage: attack.damage,
                        arm_s: hazard.arm_s,
                        burn_s: hazard.burn_s,
                        elapsed_s: 0.0,
                        cause: Cause::enemy(&enemy.type_id),
                    };
                    patch.lay_as(&mut commands, &sheets, hazard.art.as_ref());
                    if attack.strike_frame.is_some() {
                        enemy.stance = Some((Stance::Clip, opening_s(&attack, &animation)));
                    }
                    continue;
                }
                let off_a_floor = enemy.clinging && enemy.up.y < 0.7;
                if kind == "jump_slam" && (enemy.hanging() || off_a_floor) {
                    // Hung over the player, or held to a wall beside them,
                    // it lets go and comes down on them: the slam resolves
                    // on touchdown as a leap's does.
                    let velocity_x = ambush::drop_velocity(
                        feet,
                        mark.feet,
                        gravity,
                        jumping.air_speed_h_s * H_WORLD_UNITS,
                    );
                    // Off a wall it pushes out from the face first, clear
                    // of it.
                    if off_a_floor {
                        transform.translation.x += enemy.up.x * HALF_BODY_WIDTH;
                    }
                    ambush::let_go(&mut enemy, &transform, velocity_x, true);
                    if let Some(effect) = &attack.trail_effect {
                        attack_art::leave_a_trail(
                            &mut commands,
                            &sheets,
                            effect,
                            feet,
                            enemy.facing,
                        );
                    }
                    set_enemy_animation(
                        &mut sprite,
                        &mut animation,
                        &sheets,
                        &enemy.type_id,
                        "fall",
                    );
                    continue;
                }
                if kind == "jump_slam" {
                    // Leap at the player; the slam resolves on touchdown.
                    let jump_height = enemy.jump_height_h * H_WORLD_UNITS;
                    let arc = JumpArc::between(
                        feet,
                        Vec2::new(mark.feet.x, mark.feet.y.min(feet.y + jump_height)),
                        jump_height,
                        gravity,
                    );
                    let air_speed = jumping.air_speed_h_s * H_WORLD_UNITS;
                    enemy.vertical_velocity = arc.vertical_velocity;
                    enemy.grounded = false;
                    enemy.jump = Some(EnemyJump {
                        velocity_x: arc.horizontal_velocity.clamp(-air_speed, air_speed),
                        slam: true,
                        landed: false,
                    });
                    if let Some(effect) = &attack.trail_effect {
                        attack_art::leave_a_trail(
                            &mut commands,
                            &sheets,
                            effect,
                            feet,
                            enemy.facing,
                        );
                    }
                    set_enemy_animation(
                        &mut sprite,
                        &mut animation,
                        &sheets,
                        &enemy.type_id,
                        "jump",
                    );
                    continue;
                }
                sounds.push(SoundCue::EnemyAttack(audio::EnemySoundStyle::from(
                    &enemy.type_id,
                )));
                // Whether the strike hurt anyone: one that did not leaves
                // an opening, when its attack says so.
                let mut landed = false;
                if kind.contains("projectile") {
                    if let Some(sound) = attack.shot_sound {
                        sounds.push(sound.into());
                    }
                    let direction = if dx >= 0.0 { 1.0 } else { -1.0 };
                    let projectile_size = attack.projectile_size;
                    let muzzle = attack.shot.as_ref().and_then(|art| art.muzzle_h).map_or(
                        transform.translation + Vec3::new(direction * 24.0, 0.0, 0.4),
                        |origin| {
                            Vec3::new(
                                feet.x + direction * origin.x_h * H_WORLD_UNITS,
                                feet.y + origin.y_h * H_WORLD_UNITS,
                                transform.translation.z + 0.4,
                            )
                        },
                    );
                    let speed = attack.projectile_speed_h_s * H_WORLD_UNITS;
                    // A flier shooting down at the player aims every shot.
                    let aimed = enemy.movement.flies()
                        || attack.shot.as_ref().is_some_and(|art| art.aim_at_player);
                    let velocity = if let Some(gravity) = attack.lob_gravity {
                        // Thrown in an arc that comes down on the mark: as
                        // fast across as it is thrown, up as fast as that
                        // takes.
                        let aim = mark.hurtbox.center() - muzzle.truncate();
                        let flight_s = (aim.x.abs() / speed).max(0.2);
                        Vec2::new(
                            aim.x / flight_s,
                            aim.y / flight_s + gravity * flight_s / 2.0,
                        )
                    } else if aimed {
                        (mark.hurtbox.center() - muzzle.truncate()).normalize_or_zero() * speed
                    } else {
                        Vec2::new(direction * speed, 0.0)
                    };
                    // A shot drawn with a start of its own leaves in that,
                    // the others in a flash.
                    if attack.shot.as_ref().is_none_or(|art| art.start.is_none()) {
                        play_effect(
                            &mut commands,
                            &sheets,
                            "effect_hit_spark",
                            muzzle.with_z(6.0),
                            data.gameplay.effects.bolt.flash_size_h,
                            direction < 0.0,
                        );
                    }
                    // A shot with a colour of its own lights by it, at the
                    // muzzle and all the way along.
                    let tint = attack.shot.as_ref().and_then(|art| art.light);
                    let lights = &data.gameplay.lighting.lights;
                    lighting::flare(
                        &mut commands,
                        muzzle.truncate(),
                        &lighting::tinted(&lights.muzzle, tint),
                        None,
                    );
                    let projectile = commands.spawn((
                        Transform::from_translation(muzzle),
                        CombatProjectile {
                            velocity_x: velocity.x,
                            velocity_y: velocity.y,
                            damage: attack.damage,
                            life_s: 3.0,
                            remaining_range: attack.projectile_speed_h_s * H_WORLD_UNITS * 3.0,
                            half_size: projectile_size / 2.0,
                            cause: Cause::enemy(&enemy.type_id),
                        },
                        RoomEntity,
                    ));
                    let projectile = projectile.id();
                    if let Some(mark) = attack.exposes {
                        commands.entity(projectile).insert(exposure::Exposes(mark));
                    }
                    if let Some(stick) = attack.sticks {
                        commands.entity(projectile).insert(Sticks(stick));
                    }
                    if let Some(gravity) = attack.lob_gravity {
                        commands.entity(projectile).insert(Lobbed(gravity));
                    }
                    if let Some(flare) = attack.flare.clone() {
                        commands.entity(projectile).insert(hearing::Flares(flare));
                    }
                    if let Some(smoke) = attack.smoke.clone() {
                        commands.entity(projectile).insert(smoke::Smokes(smoke));
                    }
                    if let Some(color) = tint {
                        // Inserted here so `lighting::lights` leaves it be:
                        // it only lights the shots that carry none.
                        commands.entity(projectile).insert(lighting::Light::from(
                            &lighting::tinted(&lights.bolt, Some(color)),
                        ));
                    }
                    if let Some(art) = &attack.shot {
                        attack_art::draw_the_shot(
                            &mut commands,
                            &sheets,
                            projectile,
                            art,
                            muzzle,
                            direction,
                        );
                    } else {
                        commands.entity(projectile).insert((
                            Visibility::default(),
                            Bolt {
                                size: projectile_size,
                                direction,
                            },
                        ));
                    }
                } else {
                    // The charge began in this direction; a player who
                    // dodges behind the enemy does not turn the committed blow.
                    let strike_direction = enemy.facing;
                    let mut lunge = 0.0;
                    if (kind == "telegraphed_lunge" || kind == "lunge")
                        && distance_h > (attack.reach_h + player_half_width_h)
                    {
                        // The blow lands from where the lunge will carry it,
                        // and the body is thrown there rather than set down:
                        // the shove slows over exactly that distance.
                        let dash_h = (distance_h - (attack.reach_h + player_half_width_h)).min(1.5);
                        lunge = strike_direction * dash_h * H_WORLD_UNITS;
                        enemy.knockback_velocity =
                            strike_direction * (2.0 * blows::KNOCKBACK_DRAG_H_S2 * dash_h).sqrt();
                        if let Some(effect) = &attack.trail_effect {
                            attack_art::leave_a_trail(
                                &mut commands,
                                &sheets,
                                effect,
                                feet,
                                dx.signum(),
                            );
                        }
                    }
                    let strike_feet = Vec2::new(transform.translation.x + lunge, feet.y);
                    // In the Mirror, a type with an echo has its reflection
                    // strike the same blow again behind it.
                    if let Some(echo) = data
                        .enemies
                        .types
                        .get(&enemy.type_id)
                        .and_then(|profile| profile.echo)
                        && let Some(area) = attack.hitbox_at(strike_feet, -strike_direction)
                    {
                        commands.write_message(mirror::EnemyEchoed {
                            enemy: entity,
                            area,
                            from_x: strike_feet.x,
                            damage: attack.damage,
                            cause: Cause::enemy(&enemy.type_id),
                            delay_s: echo.delay_s,
                        });
                    }
                    if attack.hits(strike_feet, strike_direction, player_box) {
                        let hurt = mark.strike(
                            PlayerDamageResources {
                                commands: &mut commands,
                                data: &data,
                                session: &mut session,
                                sounds: &mut sounds,
                            },
                            PlayerDamageTarget {
                                player: &mut player,
                                transform: player_transform,
                                along: (player_transform.translation - transform.translation)
                                    .truncate(),
                            },
                            attack.damage,
                            (entity, &mut *enemy),
                        );
                        // A blow that lands heavily is heard, and throws
                        // whoever took it off the spot they took it on. One
                        // dashed through or parried does neither: it never
                        // reached them.
                        if let Some(heavy) = attack.heavy.filter(|_| hurt == Hurt::Taken) {
                            sounds.push(SoundCue::BossBlow);
                            let away = if (player_mark.feet.x - feet.x).abs() < f32::EPSILON {
                                enemy.facing
                            } else {
                                (player_mark.feet.x - feet.x).signum()
                            };
                            player.velocity.x =
                                away * heavy.distance_h / heavy.duration_s * H_WORLD_UNITS;
                            // The same lock the push off a wall uses: no
                            // steering and no drag while it runs, so the
                            // throw carries exactly as far as it says.
                            player.wall_control_lock_s = heavy.duration_s;
                        }
                        landed = hurt == Hurt::Taken;
                        if landed && let Some(mark) = attack.exposes {
                            exposure::expose(&mut player, mark);
                        }
                        // A hook that bit drags whoever it caught to the
                        // enemy's front, out of their own control.
                        if let Some(pull) = attack.pull.filter(|_| landed) {
                            let stop =
                                strike_feet.x + strike_direction * pull.stops_h * H_WORLD_UNITS;
                            player.velocity.x =
                                (stop - player_transform.translation.x) / pull.duration_s;
                            player.wall_control_lock_s = pull.duration_s;
                        }
                    }
                    attack.show_the_strike(&mut commands, &sheets, strike_feet, enemy.facing);
                    // A blow heavy enough shakes the ceiling, and what it
                    // held comes down around the mark, each marked first.
                    if let Some(rain) = attack
                        .rain
                        .as_ref()
                        .filter(|_| enemy.combo_hit_pending.is_none())
                    {
                        rain::bring_down(
                            &mut commands,
                            rain,
                            (&surfaces, room),
                            (strike_feet.x, mark.feet),
                            rain.damage.unwrap_or(attack.damage),
                            Cause::enemy(&enemy.type_id),
                        );
                        commands.spawn(impact::Impact {
                            freeze_s: 0.0,
                            shake_h: rain.shake_h,
                            along: Vec2::NEG_Y,
                            hold_s: 0.0,
                        });
                    }
                    // The strike carries on along the floor as a low wave,
                    // which is jumped or rolled through: drawn as what it
                    // leaves rising out of the floor, or as fire.
                    if let Some(wave) = &attack.shockwave
                        && enemy.combo_hit_pending.is_none()
                    {
                        let size = Vec2::new(wave.size_h.width, wave.size_h.height) * H_WORLD_UNITS;
                        let start_x = strike_feet.x + enemy.facing * attack.reach_h * H_WORLD_UNITS;
                        let mut spawned = commands.spawn((
                            Visibility::default(),
                            Transform::from_xyz(
                                start_x,
                                // Clear of the floor it runs along, which
                                // would stop it as it stops a shot.
                                strike_feet.y + size.y / 2.0 + 2.0,
                                3.4,
                            ),
                            CombatProjectile {
                                velocity_x: enemy.facing * wave.speed_h_s * H_WORLD_UNITS,
                                velocity_y: 0.0,
                                damage: wave.damage,
                                life_s: wave.range_h / wave.speed_h_s,
                                remaining_range: wave.range_h * H_WORLD_UNITS,
                                half_size: size / 2.0,
                                cause: Cause::enemy(&enemy.type_id),
                            },
                            RoomEntity,
                        ));
                        match &wave.art {
                            Some(art) => spawned.insert(attack_art::WaveTrail::new(
                                art.clone(),
                                wave.lingers.clone(),
                                start_x,
                            )),
                            None => spawned.insert(Flame {
                                size,
                                heat: 1.0,
                                burning: true,
                            }),
                        };
                    }
                }
                // An attack of several hits throws the next once its clip
                // comes to it: a blow waits out the player's flinch, so the
                // two never land as one.
                if attack.hits > 1 {
                    if enemy.combo_hit_pending.is_some() {
                        enemy.combo_hit_pending = None;
                    } else {
                        // A quarter second on, or once the player's flinch
                        // is over; a second shot is not held back.
                        let gap_s = attack.strike_frame.zip(attack.second_strike_frame).map_or(
                            0.25,
                            |(first, second)| {
                                second.saturating_sub(first) as f32
                                    * animation.timer.duration().as_secs_f32()
                            },
                        );
                        let wait_s =
                            if player.invulnerability_timer > 0.0 && !kind.contains("projectile") {
                                (player.invulnerability_timer + 0.06).max(gap_s)
                            } else {
                                gap_s
                            };
                        enemy.windup_remaining = wait_s;
                        enemy.combo_hit_pending = Some(wait_s);
                    }
                }
                // A clip with frames left after its last blow or its shot
                // plays them out before the enemy moves again: its
                // follow-through is the opening it leaves.
                let opening = attack
                    .open_on_miss
                    .filter(|_| !landed && !kind.contains("projectile"));
                if let Some(opening) = opening.filter(|_| enemy.combo_hit_pending.is_none()) {
                    enemy.stance = Some((Stance::Open, opening.open_s));
                } else if attack.strike_frame.is_some() && enemy.combo_hit_pending.is_none() {
                    enemy.stance = Some((Stance::Clip, opening_s(&attack, &animation)));
                }
            }
            continue;
        }

        // Between two attacks, a flat body turns edge-on now and then.
        if let Some(fold) = enemy.fold {
            let wait_s = mind.fold_wait_s.get_or_insert_with(|| {
                let [least, most] = fold.every_s;
                least + (most - least) * random.roll()
            });
            if *wait_s <= 0.0 {
                mind.fold_wait_s = None;
                enemy.stance = Some((Stance::Folded, fold.length_s()));
                set_enemy_animation(&mut sprite, &mut animation, &sheets, &enemy.type_id, "edge");
                continue;
            }
        }

        // Only a grounded player defines a level; a mid-jump player does not
        // send enemies scrambling for platforms. A flier gets to any of them,
        // and a wall walker off the floor is on none.
        let rise = mark.feet.y - feet.y;
        let on_another_floor = match enemy.movement {
            EnemyMovement::Fly | EnemyMovement::Drift => false,
            EnemyMovement::WallWalk if enemy.up.y < 0.7 => true,
            _ => mark.grounded && rise.abs() > level_change_threshold,
        };
        let sees_mark = !surfaces.blocks_sight(middle, mark.hurtbox.center());
        let (place, chosen) = enemy.choose_attack(
            distance_h,
            (on_another_floor, sees_mark),
            player_half_width_h,
        );
        let cycle_len = enemy.cycle().len().max(1);
        let Some(attack) = enemy.attacks.get(chosen).cloned() else {
            continue;
        };
        let standing = surfaces
            .standing_on(feet.x, feet.y, SLOPE_STRIDE)
            .filter(|_| enemy.grounded)
            .map(|(platform, _)| platform);
        let cooldown_multiplier =
            enemy.cooldown_multiplier() * reactions::cooldown_multiplier(&data, &enemy, &mind);
        // One that retraces the hero's steps goes along their path, and
        // bites once they are in its reach.
        if let Some(retrace) = data
            .enemies
            .types
            .get(&enemy.type_id)
            .and_then(|profile| profile.retrace.as_ref())
        {
            let reach_h = attack.start_range_h.unwrap_or(attack.reach_h) + player_half_width_h;
            let in_reach = distance_h <= reach_h && rise.abs() < 0.8 * H_WORLD_UNITS;
            if in_reach && enemy.attack_cooldown <= 0.0 && sees_mark {
                begin_the_attack(
                    &mut enemy,
                    (place, chosen, cycle_len),
                    &attack,
                    mark.feet,
                    cooldown_multiplier,
                    &mut sounds,
                    (&mut sprite, &mut animation, &sheets),
                );
                continue;
            }
            let went = retrace::go_along(
                &mut commands,
                &sheets,
                retrace,
                (&mut enemy, &mut mind, &mut transform),
                (in_reach, dt),
            );
            let action = match went {
                retrace::Retraced::Went(across) => {
                    if across.abs() > 0.01 {
                        sprite.flip_x = across < 0.0;
                    }
                    "walk"
                }
                retrace::Retraced::Stood => "idle",
            };
            set_enemy_animation(&mut sprite, &mut animation, &sheets, &enemy.type_id, action);
            continue;
        }
        // An ambusher creeps along its underside over the player and drops
        // on them once they are under it; left waiting too long, it comes
        // down to hunt them on the floor.
        if let Some(ambush) = enemy.ambush {
            if enemy.hanging() {
                if under {
                    mind.ambush_waited_s = 0.0;
                } else {
                    mind.ambush_waited_s += dt;
                }
                if under && enemy.attack_cooldown <= 0.0 {
                    begin_the_attack(
                        &mut enemy,
                        (place, chosen, cycle_len),
                        &attack,
                        mark.feet,
                        cooldown_multiplier,
                        &mut sounds,
                        (&mut sprite, &mut animation, &sheets),
                    );
                } else if mind.ambush_waited_s >= ambush.wait_s {
                    mind.ambush_waited_s = 0.0;
                    mind.hunting_s = ambush.wait_s;
                    ambush::let_go(&mut enemy, &transform, 0.0, false);
                } else {
                    let speed = enemy.movement_speed_h_s * H_WORLD_UNITS;
                    let crept = ambush::creep(
                        &mut enemy,
                        &mut transform,
                        &surfaces,
                        mark.feet.x,
                        (speed, dt),
                    );
                    sprite.flip_x = enemy.facing > 0.0;
                    let action = if crept { "walk" } else { "idle" };
                    set_enemy_animation(
                        &mut sprite,
                        &mut animation,
                        &sheets,
                        &enemy.type_id,
                        action,
                    );
                }
                continue;
            }
            mind.hunting_s = (mind.hunting_s - dt).max(0.0);
            if mind.hunting_s == 0.0 && enemy.jump.is_none() && standing.is_some() {
                enemy.hang =
                    ambush::underside(&surfaces, feet, &ambush, mark.feet.x, enemy.hurtbox_size.y);
                if enemy.hang.is_some() {
                    continue;
                }
            }
        }
        // A lurker stands hidden and still, and strikes out at whoever comes
        // in its reach; once it has, it fights in the open a while, then
        // hides again where it stands.
        if let Some(lurk) = enemy.lurk {
            if enemy.lurking {
                let reach_h = attack.start_range_h.unwrap_or(attack.reach_h) + player_half_width_h;
                if !on_another_floor && distance_h <= reach_h && enemy.attack_cooldown <= 0.0 {
                    enemy.lurking = false;
                    mind.hunting_s = lurk.hunt_s;
                    begin_the_attack(
                        &mut enemy,
                        (place, chosen, cycle_len),
                        &attack,
                        mark.feet,
                        cooldown_multiplier,
                        &mut sounds,
                        (&mut sprite, &mut animation, &sheets),
                    );
                } else {
                    set_enemy_animation(
                        &mut sprite,
                        &mut animation,
                        &sheets,
                        &enemy.type_id,
                        "idle",
                    );
                }
                continue;
            }
            if mind.hunting_s == 0.0 && standing.is_some() {
                enemy.lurking = true;
                continue;
            }
        }
        // A burrower digs in on its mark's floor and travels under it, and
        // comes up under them with its attack; up again, it stands in the
        // open a while before it digs in once more. With its mark on another
        // floor it comes up and goes after them on foot, never biting.
        if let Some(burrow) = enemy.burrow {
            match enemy.burrowed {
                // Its `burrow` clip is through: it is under.
                Burrowed::Digging => {
                    enemy.burrowed = Burrowed::Under;
                    continue;
                }
                Burrowed::Under if on_another_floor => {
                    enemy.burrowed = Burrowed::Up;
                    enemy.play_out("emerge", &mut sprite, &mut animation, &sheets);
                    continue;
                }
                Burrowed::Under => {
                    let reach_h =
                        attack.start_range_h.unwrap_or(attack.reach_h) + player_half_width_h;
                    if distance_h <= reach_h
                        && enemy.attack_cooldown <= 0.0
                        && mark.feet.y - feet.y < H_WORLD_UNITS
                    {
                        begin_the_attack(
                            &mut enemy,
                            (place, chosen, cycle_len),
                            &attack,
                            mark.feet,
                            cooldown_multiplier,
                            &mut sounds,
                            (&mut sprite, &mut animation, &sheets),
                        );
                        continue;
                    }
                    // The mound runs along its floor to under its mark, and no
                    // further than the floor goes.
                    let (left, right) = standing.map_or((feet.x, feet.x), |platform| {
                        (
                            platform.left + 0.5 * enemy.hurtbox_size.x,
                            platform.right - 0.5 * enemy.hurtbox_size.x,
                        )
                    });
                    let goal = mark.feet.x.clamp(left.min(right), right.max(left));
                    let stride = burrow.speed_h_s * H_WORLD_UNITS * dt;
                    let next_x = surfaces.blocked_x(
                        feet.x,
                        feet.x + (goal - feet.x).clamp(-stride, stride),
                        feet.y,
                    );
                    let moved = next_x - feet.x;
                    transform.translation.x = next_x;
                    if moved.abs() > 0.01 {
                        sprite.flip_x = moved < 0.0;
                    }
                    // Only the glass crest shows, shivering as it goes: the
                    // first frames of its coming up.
                    set_enemy_animation(
                        &mut sprite,
                        &mut animation,
                        &sheets,
                        &enemy.type_id,
                        "emerge",
                    );
                    let shiver = (next_x / (0.12 * H_WORLD_UNITS)).floor() as i64;
                    animation.hold_frame(
                        &mut sprite,
                        usize::try_from(shiver.rem_euclid(6)).unwrap_or(0),
                    );
                    mind.sand_h += moved.abs() / H_WORLD_UNITS;
                    if mind.sand_h >= MOUND_SAND_EVERY_H {
                        mind.sand_h = 0.0;
                        play_effect(
                            &mut commands,
                            &sheets,
                            "vfx_dust_land",
                            Vec3::new(feet.x, feet.y + 0.25 * H_WORLD_UNITS, 6.0),
                            0.7,
                            moved < 0.0,
                        );
                    }
                    continue;
                }
                Burrowed::Up if !on_another_floor => {
                    if mind.hunting_s > 0.0 {
                        set_enemy_animation(
                            &mut sprite,
                            &mut animation,
                            &sheets,
                            &enemy.type_id,
                            "idle",
                        );
                    } else if standing.is_some() {
                        enemy.burrowed = Burrowed::Digging;
                        enemy.play_out("burrow", &mut sprite, &mut animation, &sheets);
                    }
                    continue;
                }
                Burrowed::Up => {}
            }
        }
        // With its guarded front turned away from the player, it stands
        // until it has turned round.
        if turning_round {
            set_enemy_animation(&mut sprite, &mut animation, &sheets, &enemy.type_id, "idle");
            continue;
        }
        // A blink is thrown at a mark on another floor from where it stands:
        // it is its way there.
        // So is a shot one that stands its ground aims, at a mark it sees.
        let aimed_from_its_post = enemy.movement == EnemyMovement::Stationary
            && attack.kind.contains("projectile")
            && attack.shot.as_ref().is_some_and(|art| art.aim_at_player);
        let other_level = on_another_floor && attack.kind != "blink" && !aimed_from_its_post;
        let opens_at_h = attack.start_range_h.unwrap_or(attack.reach_h) + player_half_width_h;
        let maximum_distance = match enemy.preferred_distance_h {
            Some(preferred) if enemy.behavior == "ranged_keep_distance" => preferred,
            _ => opens_at_h,
        };
        // A body of a herd running from the hero or gathering with the rest
        // keeps to the post `herd.rs` gives it, and attacks no one.
        let herding = mind.herd_post;
        // One that stands as the hero's reflection (`mirrored`) keeps to
        // their mirror image across the room's middle, and throws its attack
        // from there the moment they come in its reach, still or not.
        let mirrored = (enemy.behavior == "mirrored" && herding.is_none())
            .then(|| Vec2::new(room_width - mark.feet.x, mark.feet.y));
        if mirrored.is_some_and(|spot| (spot.x - feet.x).abs() <= H_WORLD_UNITS)
            && enemy.attack_cooldown <= 0.0
            && !other_level
            && distance_h <= opens_at_h
            && sees_mark
        {
            begin_the_attack(
                &mut enemy,
                (place, chosen, cycle_len),
                &attack,
                mark.feet,
                cooldown_multiplier,
                &mut sounds,
                (&mut sprite, &mut animation, &sheets),
            );
            continue;
        }
        // One waiting its turn to strike keeps to its post beside the
        // player rather than closing in; a shot is never held back for it.
        let waits_its_turn = herding.is_none()
            && mirrored.is_none()
            && !mind.turn
            && !other_level
            && !attack.kind.contains("projectile");
        // A shot that is ready is fired from wherever the enemy stands, however
        // close the player is. While it cools down a ranged type that minds
        // its distance (`backs_away_within_h`) steps back from a player too
        // near; the others hold their ground.
        let backs_away = herding.is_none()
            && !other_level
            && enemy.attack_cooldown > 0.0
            && data
                .enemies
                .types
                .get(&enemy.type_id)
                .and_then(|profile| profile.backs_away_within_h)
                .is_some_and(|within_h| distance_h < within_h);
        let repositioning = waits_its_turn || backs_away || herding.is_some() || mirrored.is_some();
        let post_gap = if let Some(post) = herding {
            post - feet.x
        } else if let Some(spot) = mirrored {
            spot.x - feet.x
        } else if waits_its_turn {
            mind.waiting_post(mark.feet.x, tactics) - feet.x
        } else {
            -dx
        };
        let should_approach = enemy.movement != EnemyMovement::Stationary
            && if let Some(spot) = mirrored {
                post_gap.abs() > 0.3 * H_WORLD_UNITS
                    || (mark.grounded && (spot.y - feet.y).abs() > level_change_threshold)
            } else if repositioning {
                backs_away || post_gap.abs() > 0.3 * H_WORLD_UNITS
            } else {
                distance_h > maximum_distance || other_level
            };
        let target = if let Some(post) = herding {
            Vec2::new(post, feet.y)
        } else if let Some(spot) = mirrored {
            spot
        } else if waits_its_turn {
            Vec2::new(mind.waiting_post(mark.feet.x, tactics), mark.feet.y)
        } else {
            mark.feet
        };
        // A flier makes for its spot by the player, and strikes or shoots
        // once it is near enough, on the way or there. A drifter goes there
        // straight, through the platforms, and is never spent by an attack.
        if enemy.movement.flies() {
            let drifts = enemy.movement == EnemyMovement::Drift;
            let flight = &getting_about.flight;
            let body = flight::body_size(&enemy);
            let Some(sky) = skies.for_body(&surfaces, room, flight.cell_h * H_WORLD_UNITS, body)
            else {
                continue;
            };
            let air = flight::Air {
                sky,
                platforms: &surfaces,
                room,
                body,
            };
            // Spent by its last attack, it sinks to the floor under it and
            // hangs there in reach before it rises again.
            if let Some(left_s) = enemy.lull_s {
                let floor = surfaces.floor_below(feet.x, feet.y + 1.0).unwrap_or(feet.y);
                let low = Vec2::new(feet.x, floor + flight.lull_height_h * H_WORLD_UNITS);
                let sunk = air.fly(feet, low, flight.sink_speed_h_s * H_WORLD_UNITS, dt);
                match sunk {
                    Some(next) => {
                        transform.translation.x = next.x;
                        enemy.home_y = next.y + enemy.feet_offset + enemy.hover;
                        transform.translation.y = enemy.home_y;
                    }
                    None => enemy.lull_s = Some(left_s - dt).filter(|left_s| *left_s > 0.0),
                }
                let action = if sunk.is_some() { "walk" } else { "idle" };
                set_enemy_animation(&mut sprite, &mut animation, &sheets, &enemy.type_id, action);
                continue;
            }
            let shoots = enemy.behavior == "ranged_keep_distance";
            let spot_distance_h = if waits_its_turn {
                0.0
            } else if shoots {
                0.95 * maximum_distance
            } else {
                (0.8 * opens_at_h).max(0.3)
            };
            let spot = air.spot(
                feet,
                target,
                (spot_distance_h, flight.cruise_height_h, shoots),
            );
            let speed = enemy.movement_speed_h_s * H_WORLD_UNITS;
            let flown = if drifts {
                flight::drift(feet, spot, (speed, dt), room)
            } else {
                air.fly(feet, spot, speed, dt)
            };
            if let Some(next) = flown {
                transform.translation.x = next.x;
                enemy.home_y = next.y + enemy.feet_offset + enemy.hover;
                transform.translation.y = enemy.home_y;
            }
            let up_close = !(attack.kind.contains("projectile")
                || attack.kind == "hazard"
                || attack.kind == "blink"
                || attack.kind == "beam"
                || attack.kind == "dive");
            let in_reach = if up_close {
                feet.distance(spot) <= 0.5 * H_WORLD_UNITS && distance_h <= opens_at_h
            } else {
                // Shots and spells come from up at its spot, never from
                // where an attack left it hanging low.
                feet.distance(spot) <= 0.75 * H_WORLD_UNITS
                    && distance_h <= 1.25 * maximum_distance.max(opens_at_h)
                    && !surfaces
                        .blocks_sight(enemy.hurtbox(&transform).center(), mark.hurtbox.center())
            };
            if enemy.attack_cooldown <= 0.0 && in_reach && !waits_its_turn && herding.is_none() {
                // A dive brings it down by itself, and it glides back up.
                if !drifts && attack.dive.is_none() {
                    enemy.lull_s = Some(flight.lull_s);
                }
                begin_the_attack(
                    &mut enemy,
                    (place, chosen, cycle_len),
                    &attack,
                    mark.feet,
                    cooldown_multiplier,
                    &mut sounds,
                    (&mut sprite, &mut animation, &sheets),
                );
            } else if flown.is_some() {
                set_enemy_animation(&mut sprite, &mut animation, &sheets, &enemy.type_id, "walk");
            } else if set_enemy_animation(
                &mut sprite,
                &mut animation,
                &sheets,
                &enemy.type_id,
                "idle",
            ) {
                sounds.push(SoundCue::enemy_idle(&enemy.type_id));
            }
            continue;
        }
        // A wall walker runs the outlines to the floor the player stands on,
        // and fights as the others do once on it and near enough. Held to a
        // wall or an underside over them, it drops on them from there.
        if enemy.movement == EnemyMovement::WallWalk
            && enemy.grounded
            && enemy.up.y < 0.7
            && attack.kind == "jump_slam"
            && enemy.attack_cooldown <= 0.0
            && herding.is_none()
            && feet.y - mark.feet.y >= H_WORLD_UNITS
            && distance_h <= opens_at_h
            && sees_mark
        {
            begin_the_attack(
                &mut enemy,
                (place, chosen, cycle_len),
                &attack,
                mark.feet,
                cooldown_multiplier,
                &mut sounds,
                (&mut sprite, &mut animation, &sheets),
            );
            continue;
        }
        if enemy.movement == EnemyMovement::WallWalk && enemy.grounded {
            enemy.clinging = true;
            let turn_s = getting_about.wall_walk.turn_s;
            if should_approach || enemy.up.y < 0.7 {
                let rails = rails.rails(&surfaces, room);
                let speed = enemy.movement_speed_h_s * H_WORLD_UNITS;
                let crawled = wall_walk::crawl(
                    rails,
                    &mut enemy,
                    &mut transform,
                    target,
                    (speed, turn_s, dt),
                );
                let (turning, action) = match crawled {
                    wall_walk::Crawl::Moved { flip, turning } => {
                        if let Some(flip) = flip {
                            sprite.flip_x = flip;
                        }
                        (turning, "walk")
                    }
                    wall_walk::Crawl::Dropped => (0.0, "fall"),
                    wall_walk::Crawl::Stayed { turning } => (turning, "idle"),
                };
                if !wall_walk::show_the_turn(
                    &enemy,
                    (turning, sprite.flip_x),
                    &mut sprite,
                    &mut animation,
                    &sheets,
                ) {
                    set_enemy_animation(
                        &mut sprite,
                        &mut animation,
                        &sheets,
                        &enemy.type_id,
                        action,
                    );
                }
                continue;
            }
            let turning = wall_walk::turn_about_its_feet(&mut enemy, &mut transform, (turn_s, dt));
            if wall_walk::show_the_turn(
                &enemy,
                (turning, sprite.flip_x),
                &mut sprite,
                &mut animation,
                &sheets,
            ) {
                continue;
            }
        }
        let mut direction = if repositioning {
            post_gap.signum()
        } else {
            dx.signum()
        };
        // Running with its herd it looks the way it goes, and a scattering
        // body runs as fast as its herd says.
        let mut pace = 1.0;
        if herding.is_some() {
            enemy.facing = direction;
            if matches!(mind.herding, Some(herd::Herding::Scattering { .. })) {
                pace = data
                    .enemies
                    .types
                    .get(&enemy.type_id)
                    .and_then(|profile| profile.herd)
                    .map_or(1.0, |herd| herd.scatter_speed);
            }
        }
        // On its way to the player it takes the quickest way there across
        // the room's floors (`routes.rs`); once on theirs, it closes in.
        let step = match standing {
            // One keeping to the hero's mirror image takes its way there.
            Some(_) if should_approach && (!repositioning || mirrored.is_some()) => {
                let climbs = enemy.movement == EnemyMovement::Climb;
                let reach = Reach {
                    jump_height: if enemy.movement == EnemyMovement::Jump {
                        enemy.jump_height_h * H_WORLD_UNITS
                    } else {
                        0.0
                    },
                    air_speed: jumping.air_speed_h_s * H_WORLD_UNITS,
                    gravity,
                    max_drop: jumping.max_drop_h * H_WORLD_UNITS,
                    climb_height: if climbs {
                        getting_about.climb.max_height_h * H_WORLD_UNITS
                    } else {
                        0.0
                    },
                    climb_speed: if climbs {
                        getting_about.climb.speed_h_s * H_WORLD_UNITS
                    } else {
                        0.0
                    },
                };
                let known = routes.iter().position(|routes| routes.reach == reach);
                let routes = match known {
                    Some(index) => routes.get(index),
                    None => {
                        routes.push(Routes::of(&surfaces, reach));
                        routes.last()
                    }
                };
                match routes {
                    Some(routes) => {
                        let (step, taken) = routes.step(
                            feet,
                            target,
                            enemy.movement_speed_h_s * H_WORLD_UNITS,
                            (mind.route, jumping.route_commitment_s, jumping.leap_cost_s),
                        );
                        mind.route = taken;
                        step
                    }
                    None => Step::Arrived,
                }
            }
            _ => Step::Arrived,
        };
        let mut waiting = false;
        // Walking to a takeoff, or off a ledge on purpose, it goes right to
        // the lip.
        let mut steps_off = false;
        let mut ledge_margin = direction * jumping.ledge_margin_h * H_WORLD_UNITS;
        match step {
            Step::Leap(arc) if enemy.jump_cooldown == 0.0 => {
                enemy.vertical_velocity = arc.vertical_velocity;
                enemy.grounded = false;
                enemy.jump_cooldown = jumping.cooldown_s;
                enemy.jump = Some(EnemyJump {
                    velocity_x: arc.horizontal_velocity,
                    slam: false,
                    landed: false,
                });
                transform.translation.y = enemy.home_y;
                transform.rotation = Quat::IDENTITY;
                set_enemy_animation(&mut sprite, &mut animation, &sheets, &enemy.type_id, "jump");
                continue;
            }
            Step::Leap(_) => waiting = true,
            Step::Climb(landing) => {
                enemy.climb = Some(Climb::up(feet, landing, &getting_about.climb));
                climbing::climb_on(
                    &mut enemy,
                    &mut transform,
                    &mut sprite,
                    &mut animation,
                    &sheets,
                    0.0,
                );
                continue;
            }
            Step::WalkTo(takeoff_x) => {
                direction = (takeoff_x - feet.x).signum();
                ledge_margin = 0.0;
            }
            Step::WalkOff(towards) => {
                direction = towards;
                ledge_margin = 0.0;
                steps_off = true;
            }
            Step::Arrived => {
                // Right above or below a player it has no way to: it waits
                // there rather than stepping back and forth over them.
                waiting = other_level && dx.abs() < 0.5 * H_WORLD_UNITS;
            }
        }
        // Platform sides stop an enemy as they stop the player, and so does a
        // ledge: it keeps to the floor it stands on, and short of its lip by
        // `ledge_margin_h`, so a blow from behind does not find it teetering
        // there. It only steps off where its way to the player goes down.
        let next_x = surfaces.blocked_x(
            feet.x,
            (feet.x + direction * pace * enemy.movement_speed_h_s * H_WORLD_UNITS * dt)
                .clamp(HALF_BODY_WIDTH, room_width - HALF_BODY_WIDTH),
            feet.y,
        );
        let ahead_x = next_x + ledge_margin;
        let keeps_its_floor = surfaces
            .standing_on(ahead_x, feet.y, SLOPE_STRIDE + ledge_margin.abs())
            .is_some();
        waiting |= !(keeps_its_floor || steps_off);
        if should_approach && !waiting {
            enemy.movement_sound_timer = (enemy.movement_sound_timer - dt).max(0.0);
            if enemy.movement_sound_timer == 0.0 {
                sounds.push(SoundCue::EnemyMovement(audio::EnemySoundStyle::from(
                    &enemy.type_id,
                )));
                enemy.movement_sound_timer = data.gameplay.audio.footstep_interval_s;
            }
            // Stepping back or round to its post, it keeps its eyes on the
            // player.
            sprite.flip_x = if repositioning && herding.is_none() {
                enemy.facing < 0.0
            } else {
                direction < 0.0
            };
            transform.translation.x = next_x;
            let movement_speed_h_s = enemy.movement_speed_h_s;
            let home_y = enemy.home_y;
            let facing = enemy.facing;
            if let Some(movement) = &mut enemy.procedural_movement {
                movement.phase_radians = (movement.phase_radians
                    + dt * movement_speed_h_s * movement.cycles_per_h * std::f32::consts::TAU)
                    .rem_euclid(std::f32::consts::TAU);
                let gait = movement.phase_radians.sin();
                transform.translation.y =
                    home_y + gait.max(0.0) * movement.bob_height_h * H_WORLD_UNITS;
                transform.rotation = Quat::from_rotation_z(gait * movement.lean_radians * facing);
            }
            set_enemy_animation(&mut sprite, &mut animation, &sheets, &enemy.type_id, "walk");
        } else {
            if let Some(movement) = &mut enemy.procedural_movement {
                movement.phase_radians = 0.0;
                transform.translation.y = enemy.home_y;
                transform.rotation = Quat::IDENTITY;
            }
            // Held where it stands with the player out of its reach, only a
            // shot is worth throwing.
            // One that stands its ground throws what reaches from afar at a
            // player anywhere it would see.
            // A blink is the only way about of one that stands its ground.
            let in_reach = (distance_h <= maximum_distance
                || attack.kind.contains("projectile")
                || (enemy.movement == EnemyMovement::Stationary
                    && attack.kind == "hazard"
                    && distance_h <= data.enemies.detection.range_h)
                || (enemy.movement == EnemyMovement::Stationary && attack.kind == "blink"))
                && (sees_mark || !aimed_from_its_post);
            // A burrower bites only from under the floor.
            if enemy.attack_cooldown <= 0.0
                && !other_level
                && in_reach
                && !waits_its_turn
                && herding.is_none()
                && enemy.burrow.is_none()
            {
                begin_the_attack(
                    &mut enemy,
                    (place, chosen, cycle_len),
                    &attack,
                    mark.feet,
                    cooldown_multiplier,
                    &mut sounds,
                    (&mut sprite, &mut animation, &sheets),
                );
            } else {
                enemy.movement_sound_timer = 0.0;
                // Heard as it comes to rest, not for as long as it stands.
                if set_enemy_animation(&mut sprite, &mut animation, &sheets, &enemy.type_id, "idle")
                {
                    sounds.push(SoundCue::enemy_idle(&enemy.type_id));
                }
            }
        }
    }
}

/// Starts the attack at `chosen` of its attacks, at `place` of its cycle of
/// `cycle_len`: its wind-up, its cooldown (`cooldown_multiplier` of its own),
/// its warning and its clip.
fn begin_the_attack(
    enemy: &mut EnemyBody,
    (place, chosen, cycle_len): (usize, usize, usize),
    attack: &EnemyAttack,
    target: Vec2,
    cooldown_multiplier: f32,
    sounds: &mut SoundQueue,
    (sprite, animation, sheets): (&mut Sprite, &mut AnimatedSprite, &SpriteSheets),
) {
    enemy.movement_sound_timer = 0.0;
    enemy.active_attack = chosen;
    enemy.next_attack = (place + 1) % cycle_len;
    enemy.windup_remaining = attack.windup_s;
    enemy.attack_target = attack.hazard.as_ref().map(|_| target);
    enemy.attack_cooldown = attack.cooldown_s * cooldown_multiplier;
    sounds.push(SoundCue::EnemyTelegraph(audio::EnemySoundStyle::from(
        &enemy.type_id,
    )));
    let action = match (&attack.clip, attack.kind.as_str()) {
        (Some(clip), _) => clip,
        // A boss gathers for its leap in the air clip; anything else
        // that leaps winds up as it does for a strike.
        (None, "jump_slam") if enemy.behavior == "boss" => "jump",
        _ => "attack",
    };
    set_enemy_animation(sprite, animation, sheets, &enemy.type_id, action);
}

pub(in crate::game) fn update_enemy_platform_physics(
    time: Res<Time>,
    data: Res<GameData>,
    session: Res<RunSession>,
    mut enemies: Query<(&mut EnemyBody, &mut Transform), Without<PlayerBody>>,
    platforms: Query<&PlatformSurface>,
) {
    let dt = time.delta_secs().min(0.05);
    let gravity = data.gameplay.player.gravity_h_s2 * H_WORLD_UNITS;
    let Some(room_width) = data
        .rooms
        .get(&session.room_id)
        .map(|room| room.size.width_h * H_WORLD_UNITS)
    else {
        return;
    };
    let surfaces = Platforms(platforms.iter().collect());

    for (mut enemy, mut transform) in &mut enemies {
        // A training target stands, or hangs, where `training.rs` holds it.
        if enemy.training() {
            continue;
        }
        if enemy.health <= 0.0 || enemy.hauled.is_some() {
            // Nothing holds a corpse up, nor a body being hauled: it lets go
            // of any wall and stops any climb.
            enemy.climb = None;
            enemy.hang = None;
            if enemy.clinging || enemy.up != Vec2::Y {
                enemy.clinging = false;
                enemy.up = Vec2::Y;
                enemy.home_y = transform.translation.y;
                transform.rotation = Quat::IDENTITY;
            }
        }
        if enemy.health <= 0.0 {
            // Corpses drop straight down instead of finishing a leap.
            enemy.jump = None;
        }
        // A body Grab is hauling is carried.
        if enemy.hauled.is_some() {
            continue;
        }
        // A climber on its way up, a wall walker held to its faces and a
        // flier in the fight hold themselves up.
        let held_up = enemy.climb.is_some()
            || (enemy.clinging && enemy.grounded)
            || (enemy.movement.flies() && enemy.engaged);
        if enemy.health > 0.0 && held_up {
            enemy.grounded = true;
            enemy.vertical_velocity = 0.0;
            enemy.jump = None;
            continue;
        }
        let gait_offset = transform.translation.y - enemy.home_y;
        let previous_foot_y = enemy.home_y - enemy.feet_offset - enemy.hover;
        if let Some(jump) = enemy.jump.filter(|jump| !jump.landed) {
            let wanted_x = (transform.translation.x + jump.velocity_x * dt)
                .clamp(HALF_BODY_WIDTH, room_width - HALF_BODY_WIDTH);
            // As for the player, the frame's highest feet decide what its
            // sides block, so a leap over a ledge is never cut short.
            let reach_foot_y = previous_foot_y.max(previous_foot_y + enemy.vertical_velocity * dt);
            transform.translation.x =
                surfaces.blocked_x(transform.translation.x, wanted_x, reach_foot_y);
        }
        let x = transform.translation.x;
        let standing = surfaces
            .standing_on(x, previous_foot_y, SLOPE_STRIDE)
            .filter(|_| enemy.vertical_velocity <= 0.0);

        let (next_foot_y, grounded) = if let Some((_, floor)) = standing {
            enemy.vertical_velocity = 0.0;
            (floor, true)
        } else {
            // Average velocity over the frame keeps jump arcs exact at any frame rate.
            let launch_velocity = enemy.vertical_velocity;
            enemy.vertical_velocity -= gravity * dt;
            let mut next_foot_y =
                previous_foot_y + (launch_velocity + enemy.vertical_velocity) / 2.0 * dt;
            // A rising enemy bumps its head on a platform's underside.
            if launch_velocity > 0.0
                && let Some(bottom) = surfaces.ceiling(
                    x,
                    previous_foot_y + H_WORLD_UNITS,
                    next_foot_y + H_WORLD_UNITS,
                )
            {
                next_foot_y = bottom - H_WORLD_UNITS;
                enemy.vertical_velocity = 0.0;
            }
            if enemy.vertical_velocity <= 0.0
                && let Some((_, floor)) =
                    surfaces.landing(x, previous_foot_y, next_foot_y, SLOPE_STRIDE, false)
            {
                enemy.vertical_velocity = 0.0;
                (floor, true)
            } else {
                (next_foot_y, false)
            }
        };

        enemy.grounded = grounded;
        if grounded && let Some(jump) = &mut enemy.jump {
            jump.landed = true;
        }
        enemy.home_y = next_foot_y + enemy.feet_offset + enemy.hover;
        transform.translation.y = enemy.home_y + gait_offset;
    }
}
