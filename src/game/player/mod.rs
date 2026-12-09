use super::*;

mod animation;
mod body;
mod feel;
mod wound;

use animation::{AnimationState, PlayerSprite};
pub(super) use body::{LedgeClimb, PlayerAction, PlayerBody, PounceLeap, Strike, Thrown};
pub(super) use feel::feel_the_weight;
pub(super) use wound::show_the_wound;

#[derive(SystemParam)]
pub(super) struct PlayerUpdateResources<'w> {
    time: Res<'w, Time>,
    screen: Res<'w, State<GameScreen>>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    controls: Res<'w, ControlBindings>,
    data: Res<'w, GameData>,
    session: Res<'w, RunSession>,
    sheets: Res<'w, SpriteSheets>,
    sounds: ResMut<'w, SoundQueue>,
    tells: MessageWriter<'w, BonusTell>,
}

/// The enemies whose bodies stand in the player's way.
type StandingEnemies<'w, 's> = Query<
    'w,
    's,
    (&'static EnemyBody, &'static Transform),
    (Without<PlayerBody>, Without<combat::DeadEnemy>),
>;

pub(super) fn update_player(
    resources: PlayerUpdateResources,
    room_query: Query<&PlatformSurface>,
    ladders: Query<&devices::Ladder>,
    enemies: StandingEnemies,
    mut player_query: Query<(
        &mut PlayerBody,
        &mut Transform,
        &mut Sprite,
        &mut AnimatedSprite,
        Has<BareFace>,
    )>,
) {
    let PlayerUpdateResources {
        time,
        screen,
        keys,
        controls,
        data,
        session,
        sheets,
        mut sounds,
        mut tells,
    } = resources;
    let Ok((mut player, mut transform, mut sprite, mut animation, bare_faced)) =
        player_query.single_mut()
    else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let tuning = &data.gameplay.player;
    let wall_tuning = &tuning.wall;
    let clips = &data.player_animations.clips;
    let platforms = Platforms(room_query.iter().collect());
    player.action_animation_timer = (player.action_animation_timer - dt).max(0.0);
    if player.action_animation_timer == 0.0 {
        player.action = None;
    }
    player.wall_control_lock_s = (player.wall_control_lock_s - dt).max(0.0);
    player.wall_push_s = (player.wall_push_s - dt).max(0.0);
    player.left_wall = player
        .left_wall
        .map(|(wall, left_s)| (wall, left_s - dt))
        .filter(|(_, left_s)| *left_s > 0.0);
    // The dash runs on its own clock for `dash.duration_s`, and the next one
    // waits out the cooldown from the moment it ends.
    let dash = &tuning.dash;
    let was_dashing = player.dash_s.is_some();
    player.dash_s = player
        .dash_s
        .filter(|_| matches!(player.action, Some(PlayerAction::Dash { .. })))
        .map(|elapsed_s| elapsed_s + dt)
        .filter(|elapsed_s| *elapsed_s < dash.duration_s);
    player.dash_ended = was_dashing && player.dash_s.is_none();
    // Second Wind shortens the wait for the next dash.
    let dash_cooldown_s = dash.cooldown_s
        * session.bonus_multiplier(&data, "second_wind", "dash_cooldown_multiplier");
    player.dash_cooldown_s = if player.dash_ended {
        dash_cooldown_s
    } else {
        (player.dash_cooldown_s - dt).max(0.0)
    };
    if player.dash_ended && matches!(player.action, Some(PlayerAction::Dash { .. })) {
        player.action = None;
    }
    let mut sprite_view = PlayerSprite {
        sprite: &mut sprite,
        animation: &mut animation,
        sheets: &sheets,
    };

    // A dying player only falls; every control is ignored. The player also
    // keeps living, without input, behind the bonus screen: an airborne
    // player lands, then idles.
    let alive = player.dying_s.is_none();
    let controllable = alive && !player.held_still && *screen.get() == GameScreen::Playing;
    let held = |action| controllable && controls.pressed(action, &keys);
    let tapped = |action| controllable && controls.just_pressed(action, &keys);

    let previous_feet = transform.translation.y - H_WORLD_UNITS / 2.0;
    let previous_x = transform.translation.x;

    let movement_multiplier =
        session.bonus_multiplier(&data, "fleet_feet", "movement_speed_multiplier");
    let jog_speed = data.player_animations.jog_speed_fraction
        * tuning.max_speed_h_s
        * movement_multiplier
        * H_WORLD_UNITS;
    let mut direction: f32 = 0.0;
    if held(GameAction::MoveLeft) {
        direction -= 1.0;
    }
    if held(GameAction::MoveRight) {
        direction += 1.0;
    }
    let animation_state = |moving| AnimationState {
        moving,
        jog_speed,
        climb_pace: movement_multiplier,
        ledge_climb_s: tuning.ledge.climb_s,
    };
    // Climbing over a ledge: the body is carried up beside the edge, then
    // over onto the top, and nothing else moves it meanwhile.
    if let Some(mut ledge) = player.ledge_climb {
        ledge.elapsed_s += dt;
        let progress = (ledge.elapsed_s / tuning.ledge.climb_s).min(1.0);
        let ease = |from: f32, to: f32| {
            let t = ((progress - from) / (to - from)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let feet = ledge.from
            + Vec2::new(
                (ledge.to.x - ledge.from.x) * ease(0.4, 1.0),
                (ledge.to.y - ledge.from.y) * ease(0.0, 0.6),
            );
        transform.translation.x = feet.x;
        transform.translation.y = feet.y + H_WORLD_UNITS / 2.0;
        player.velocity = Vec2::ZERO;
        player.ledge_climb = (progress < 1.0 && alive).then_some(ledge);
        if player.ledge_climb.is_none() {
            // On the top: the ordinary movement takes over next frame.
            player.grounded = alive;
            player.jumps_used = 0;
            player.air_dashes_used = 0;
            sounds.push(SoundCue::Landing);
        }
        sprite_view.update(
            &mut player,
            &data.player_animations,
            &animation_state(false),
        );
        sprite_view.sprite.flip_x = player.facing < 0.0;
        return;
    }

    // A Pounce's leap: the body is thrown in an arc from where it set off
    // onto the enemy it leapt at, untouchable, and nothing else moves it
    // meanwhile. `combat::techniques` lands the blow once it arrives.
    if let Some(mut leap) = player.pounce {
        leap.elapsed_s += dt;
        let progress = (leap.elapsed_s / tuning.techniques.pounce.leap_s).min(1.0);
        let eased = progress * (2.0 - progress);
        let lift = 4.0 * progress * (1.0 - progress) * 0.8 * H_WORLD_UNITS;
        let feet = leap.from.lerp(leap.to, eased) + Vec2::new(0.0, lift);
        transform.translation.x = feet.x;
        transform.translation.y = feet.y + H_WORLD_UNITS / 2.0;
        player.velocity = Vec2::ZERO;
        player.grounded = false;
        player.wall_cling = None;
        player.pounce = (progress < 1.0 && alive).then_some(leap);
        if player.pounce.is_none() && alive {
            player.pounce_landed = Some(leap);
        }
        sprite_view.update(
            &mut player,
            &data.player_animations,
            &animation_state(false),
        );
        sprite_view.sprite.flip_x = player.facing < 0.0;
        return;
    }

    // A ladder: Up or Down inside its column grabs it, and while the player
    // climbs it nothing but the ladder holds them up. What speeds the run
    // speeds the climb.
    let climb = &tuning.climb;
    let climb_speed = climb.speed_h_s * movement_multiplier * H_WORLD_UNITS;
    let feet_now = transform.translation.y - H_WORLD_UNITS / 2.0;
    if player.climbing.is_none()
        && alive
        && player.dash_s.is_none()
        && !player.slamming
        && player.strike.is_none()
        && let Some(ladder) = ladders.iter().map(|ladder| ladder.area).find(|area| {
            (transform.translation.x - area.center().x).abs() <= climb.reach_h * H_WORLD_UNITS
                && (area.min.y - 1.0..=area.max.y + 1.0).contains(&feet_now)
        })
        && ((held(GameAction::MoveUp) && feet_now < ladder.max.y - 1.0)
            || (held(GameAction::MoveDown) && feet_now > ladder.min.y + 1.0))
    {
        player.climbing = Some(ladder);
    }
    if let Some(ladder) = player.climbing {
        let up_down = f32::from(u8::from(held(GameAction::MoveUp)))
            - f32::from(u8::from(held(GameAction::MoveDown)));
        let feet = (feet_now + up_down * climb_speed * dt).clamp(ladder.min.y, ladder.max.y);
        transform.translation.x = ladder.center().x;
        transform.translation.y = feet + H_WORLD_UNITS / 2.0;
        player.velocity = Vec2::new(0.0, up_down * climb_speed);
        player.grounded = false;
        player.wall_cling = None;
        player.jumps_used = 0;
        player.air_dashes_used = 0;
        player.jump_buffer_s = 0.0;
        if direction != 0.0 {
            player.facing = direction.signum();
        }
        let at_top = feet >= ladder.max.y - 1.0;
        let at_bottom = feet <= ladder.min.y + 1.0;
        if tapped(GameAction::Jump) || !alive {
            // Letting go with a hop, the way the player steers.
            player.climbing = None;
            player.velocity = Vec2::new(
                direction * tuning.air_max_speed_h_s * H_WORLD_UNITS,
                climb.jump_off_impulse_h_s * H_WORLD_UNITS,
            );
            player.jumps_used = 1;
        } else if direction != 0.0 && !at_top && up_down == 0.0 {
            // Left or Right alone lets go of the ladder that way: the player
            // drops off it already moving.
            player.climbing = None;
            player.velocity = Vec2::new(
                direction * tuning.air_max_speed_h_s * movement_multiplier * H_WORLD_UNITS,
                0.0,
            );
        } else if (at_top && direction != 0.0)
            || (at_bottom && held(GameAction::MoveDown))
            || !ladders.iter().any(|other| other.area == ladder)
        {
            // Stepping off its top onto the ledge, or onto the floor at its
            // foot: the ordinary movement takes over next frame.
            player.climbing = None;
            player.velocity = Vec2::ZERO;
        }
        sprite_view.update(
            &mut player,
            &data.player_animations,
            &animation_state(false),
        );
        sprite_view.sprite.flip_x = player.facing < 0.0;
        return;
    }

    // Dash: the way the player steers, else away from the wall they cling
    // to, else the way they face. In mid-air only `air_dashes` of them until
    // something holds the player up again. It cuts a blow in hand short:
    // `combat/player_melee.rs` lets the blow go once its clip is no longer
    // the one playing.
    if !bare_faced
        && tapped(GameAction::Dash)
        && player.dash_s.is_none()
        && player.dash_cooldown_s == 0.0
        && !player.slamming
        && (player.grounded || player.air_dashes_used < dash.air_dashes)
    {
        if !player.grounded {
            player.air_dashes_used += 1;
        }
        let way = if direction != 0.0 {
            direction.signum()
        } else {
            player.wall_cling.map_or(player.facing, |wall| -wall)
        };
        player.facing = way;
        player.dash_direction = way;
        player.dash_s = Some(0.0);
        sounds.push(SoundCue::Dash);
        player.dashed_through.clear();
        player.trail_run = 0.0;
        player.trail_lit = false;
        player.wall_cling = None;
        player.left_wall = None;
        player.wall_control_lock_s = 0.0;
        player.wall_push_s = 0.0;
        player.start_action(
            PlayerAction::Dash {
                speed: clips.dash.duration_s() / dash.duration_s,
            },
            dash.duration_s,
        );
    }

    // A clung wall is let go of by steering away from it for a moment, which
    // leaves time to press Jump after it, or at once by Down. Jump can still
    // push off it for a moment after.
    if let Some(wall) = player.wall_cling {
        player.wall_release_s = if (direction + wall).abs() < f32::EPSILON {
            player.wall_release_s + dt
        } else {
            0.0
        };
        if held(GameAction::MoveDown) || player.wall_release_s >= wall_tuning.release_s {
            player.wall_cling = None;
            player.wall_release_s = 0.0;
            player.left_wall = Some((wall, wall_tuning.coyote_s));
        }
    }

    // A shove owns the player until its lock runs out: no steering then, and
    // no drag either, so it carries them clear instead of being rubbed out
    // the frame it is given.
    if player.slamming {
        // The slam is a straight drop: nothing steers it.
        player.velocity.x = 0.0;
    } else if player.dash_s.is_some() {
        // The dash cannot be steered once it is under way.
        player.velocity.x = player.dash_direction * dash.speed_h_s * H_WORLD_UNITS;
    } else if player
        .strike
        .is_some_and(|strike| strike.contact_in_s > 0.0)
    {
        // A blow on its way in carries the player with it: the lunge
        // `combat/player_melee.rs` gave them holds until it connects.
    } else if player
        .wall_cling
        .is_some_and(|wall| (direction - wall).abs() > f32::EPSILON)
    {
        // A clung wall holds the player until it is let go of above.
        player.velocity.x = 0.0;
    } else if player.wall_control_lock_s == 0.0 {
        // Just pushed off a wall, steering pulls only gently, so the push
        // carries the player clear and the way they face holds.
        let control = if player.wall_push_s > 0.0 {
            wall_tuning.push_control
        } else {
            1.0
        };
        if direction != 0.0 && player.wall_push_s == 0.0 {
            player.facing = direction.signum();
        }
        let max_speed_h_s = if player.grounded {
            tuning.max_speed_h_s
        } else {
            tuning.air_max_speed_h_s
        };
        let rate_h_s2 = if direction == 0.0 {
            tuning.deceleration_h_s2
        } else {
            tuning.acceleration_h_s2
        };
        player.velocity.x = move_towards(
            player.velocity.x,
            direction
                * max_speed_h_s
                * controls.move_pace(&keys)
                * movement_multiplier
                * H_WORLD_UNITS,
            rate_h_s2 * control * H_WORLD_UNITS * dt,
        );
    }

    // A Jump that cannot be obeyed yet is remembered for a moment, so one
    // pressed just before landing, or just before a dash ends, still counts.
    player.jump_buffer_s = if tapped(GameAction::Jump) {
        tuning.jump_buffer_s
    } else {
        (player.jump_buffer_s - dt).max(0.0)
    };
    let jump_asked = controllable && player.jump_buffer_s > 0.0;
    if jump_asked && player.dash_s.is_none() {
        let wall_to_push_off = player
            .wall_cling
            .or(player.left_wall.map(|(wall, _)| wall))
            .filter(|_| !player.grounded);
        if let Some(wall) = wall_to_push_off {
            player.jump_buffer_s = 0.0;
            // Pushing off a wall throws the player up and away from it, and
            // turns them to face the way they are thrown. Still steered
            // into, the wall is hopped up instead: steeper and nearer, so
            // steering brings the player back onto it higher up.
            let (impulse_h_s, push_h_s) = if (direction - wall).abs() < f32::EPSILON {
                (wall_tuning.climb_impulse_h_s, wall_tuning.climb_push_h_s)
            } else {
                (wall_tuning.jump_impulse_h_s, wall_tuning.jump_push_h_s)
            };
            player.velocity.y = impulse_h_s * H_WORLD_UNITS;
            player.velocity.x = -wall * push_h_s * H_WORLD_UNITS;
            player.facing = -wall;
            player.wall_cling = None;
            player.left_wall = None;
            player.wall_release_s = 0.0;
            player.wall_push_s = wall_tuning.push_control_s;
            // The push is the jump: the one a takeoff gives is spent on it,
            // and only what Double Jump adds is left for the air.
            player.jumps_used = tuning.jumps_per_takeoff;
            player.jump_held = true;
            player.grounded = false;
            player.start_action(PlayerAction::WallJump, clips.wall_jump.duration_s());
            sounds.push(SoundCue::Jump);
        } else {
            // Double Jump adds one jump in mid-air, Double Jump+ two in its
            // place: the most any bonus held allows.
            let extra_jump =
                u8::try_from(session.best_effect(&data, "extra_midair_jumps") as i64).unwrap_or(0);
            let jumps_allowed = tuning.jumps_per_takeoff + extra_jump;
            if player.grounded || player.jumps_used < jumps_allowed {
                let jump_factor = if player.jumps_used < tuning.jumps_per_takeoff {
                    1.0
                } else {
                    session.best_effect(&data, "extra_jump_impulse_factor")
                };
                // A jump Double Jump gives shows the air it pushed off, where
                // it pushed off rather than where the player has risen to by
                // the time it is shown.
                if player.jumps_used >= tuning.jumps_per_takeoff {
                    tells.write(BonusTell {
                        at: TellAt::Spot(transform.translation),
                        effect: TellEffect::new("air_burst", 0.7).at_the_feet(),
                    });
                }
                player.jump_buffer_s = 0.0;
                player.velocity.y = tuning.jump_impulse_h_s * jump_factor * H_WORLD_UNITS;
                player.jumps_used += 1;
                player.jump_held = true;
                if player.grounded {
                    sounds.push(SoundCue::Jump);
                }
                player.grounded = false;
            }
        }
    }
    if player.jump_held && !held(GameAction::Jump) {
        player.jump_held = false;
        if player.velocity.y > 0.0 {
            player.velocity.y *= tuning.jump_release_velocity_multiplier;
        }
    }

    // Gravity before the horizontal step, so the frame's whole vertical reach
    // is known: a body rising over a ledge this frame also clears its side.
    // A wall the body clings to slows the fall.
    // An air dash holds the player level for its length.
    if player.slamming {
        player.velocity.y = -tuning.melee.slam.drop_speed_h_s * H_WORLD_UNITS;
    } else if player.dash_s.is_some() && !player.grounded {
        player.velocity.y = 0.0;
    } else {
        player.velocity.y -= tuning.gravity_h_s2 * H_WORLD_UNITS * dt;
        if player.wall_cling.is_some() {
            player.velocity.y = player
                .velocity
                .y
                .max(-wall_tuning.slide_speed_h_s * H_WORLD_UNITS);
        }
    }
    let dx = player.velocity.x * dt;
    let Some(room) = data.rooms.get(&session.room_id) else {
        return;
    };
    let room_width_world = room.size.width_h * H_WORLD_UNITS;
    let wanted_x = (previous_x + dx).clamp(HALF_BODY_WIDTH, room_width_world - HALF_BODY_WIDTH);
    // Platform sides are solid: the player stops against them. The test takes
    // the frame's highest feet, so a body sinking into the floor it lands on
    // is never pushed sideways and a rise over a ledge is never cut short.
    let reach_feet = previous_feet.max(previous_feet + player.velocity.y * dt);
    let x = platforms.blocked_x(previous_x, wanted_x, reach_feet);
    if (x - wanted_x).abs() > f32::EPSILON {
        player.velocity.x = 0.0;
    }
    // Enemies' bodies stop the player as platform sides do; only a dash
    // carries them through. A body already inside one (landed on it, or left
    // there by a dash) is only kept from going further in, so it can step out.
    // Pushing against one keeps the player's pace, so they keep walking in
    // place rather than freezing as if stuck.
    let x = if player.dash_s.is_some() {
        x
    } else {
        enemies.iter().fold(x, |x, (enemy, enemy_transform)| {
            let body = enemy.hurtbox(enemy_transform);
            if enemy.health <= 0.0
                || previous_feet >= body.max.y
                || previous_feet + H_WORLD_UNITS <= body.min.y
            {
                return x;
            }
            let (left, right) = (body.min.x, body.max.x);
            if previous_x + HALF_BODY_WIDTH <= left {
                x.min(left - HALF_BODY_WIDTH)
            } else if previous_x - HALF_BODY_WIDTH >= right {
                x.max(right + HALF_BODY_WIDTH)
            } else if previous_x < body.center().x {
                x.min(previous_x)
            } else {
                x.max(previous_x)
            }
        })
    };
    // A dash run into a wall (or the room's edge) ends there and hands the
    // player back at once, rather than holding them against it until its
    // clip has played out.
    if player.dash_s.is_some() && (x - (previous_x + dx)).abs() > f32::EPSILON {
        player.dash_s = None;
        player.dash_ended = true;
        player.dash_cooldown_s = dash_cooldown_s;
        if matches!(player.action, Some(PlayerAction::Dash { .. })) {
            player.action = None;
        }
    }
    transform.translation.x = x;

    transform.translation.y += player.velocity.y * dt;
    // Platform undersides are solid too: a rising player bumps their head.
    if player.velocity.y > 0.0
        && let Some(bottom) = platforms.ceiling(
            x,
            previous_feet + H_WORLD_UNITS,
            transform.translation.y + H_WORLD_UNITS / 2.0,
        )
    {
        transform.translation.y = bottom - H_WORLD_UNITS / 2.0;
        player.velocity.y = 0.0;
    }
    if player.velocity.y <= 0.0 {
        player.jump_held = false;
    }

    let was_grounded = player.grounded;
    player.grounded = false;
    let mut grounded_footstep = None;
    let feet = transform.translation.y - H_WORLD_UNITS / 2.0;
    // A slope carries the player up it as far as they stepped, and holds
    // them down on it while they walk the other way.
    if player.velocity.y <= 0.0
        && let Some((platform, floor)) =
            platforms.landing(x, previous_feet, feet, (x - previous_x).abs(), was_grounded)
    {
        transform.translation.y = floor + H_WORLD_UNITS / 2.0;
        player.velocity.y = 0.0;
        player.grounded = true;
        grounded_footstep = Some(platform.footstep);
    }
    let room_top = room.size.height_h * H_WORLD_UNITS;
    if transform.translation.y + H_WORLD_UNITS / 2.0 > room_top {
        transform.translation.y = room_top - H_WORLD_UNITS / 2.0;
        player.velocity.y = player.velocity.y.min(0.0);
    }

    // Pressed into a platform's side in mid-air by the player's own
    // steering: a ledge within reach is climbed over, and only a true wall,
    // too tall or roofed over, is clung to on the way down.
    let feet = transform.translation.y - H_WORLD_UNITS / 2.0;
    let pressed_into_side = !player.grounded
        && player.dash_s.is_none()
        && player.wall_control_lock_s == 0.0
        && !held(GameAction::MoveDown)
        && direction != 0.0
        && platforms.wall_beside(transform.translation.x, feet, direction);
    let ledge = (pressed_into_side && alive && !player.slamming && player.strike.is_none())
        .then(|| {
            platforms.ledge(
                transform.translation.x,
                feet,
                direction,
                tuning.ledge.reach_h * H_WORLD_UNITS,
            )
        })
        .flatten();
    if let Some(top) = ledge {
        player.ledge_climb = Some(LedgeClimb {
            from: Vec2::new(transform.translation.x, feet),
            to: top,
            elapsed_s: 0.0,
        });
        player.facing = direction;
        player.velocity = Vec2::ZERO;
        player.jump_held = false;
        if matches!(
            player.action,
            Some(PlayerAction::Land | PlayerAction::WallJump)
        ) {
            player.action = None;
        }
    }
    // Once caught, the wall is held whatever is steered, until the player
    // jumps or dashes off it, lands, or slides past its foot.
    let still_clinging = player.wall_cling.filter(|&wall| {
        !player.grounded
            && player.dash_s.is_none()
            && alive
            && platforms.wall_beside(transform.translation.x, feet, wall)
    });
    player.wall_cling = (pressed_into_side && ledge.is_none() && player.velocity.y <= 0.0)
        .then_some(direction)
        .or(still_clinging);

    if player.grounded || player.wall_cling.is_some() {
        player.air_dashes_used = 0;
        player.left_wall = None;
    }
    if player.wall_cling.is_none() {
        player.wall_release_s = 0.0;
    }
    if player.wall_cling.is_some() {
        // A wall is left by pushing off it: one slid off or let go of leaves
        // no takeoff jump behind, only what Double Jump adds.
        player.jumps_used = tuning.jumps_per_takeoff;
    }
    if player.grounded {
        player.jumps_used = 0;
        if !was_grounded {
            sounds.push(SoundCue::Landing);
            if player.slamming {
                // The floor is reached: `combat/player_melee.rs` breaks it.
                player.slamming = false;
                player.slam_landed = true;
            } else if direction == 0.0 && player.action.is_none() && alive {
                // Touching down in place plays the landing crouch.
                player.start_action(PlayerAction::Land, clips.land.duration_s());
            }
        }
    } else if matches!(player.action, Some(PlayerAction::Land)) {
        player.action = None;
    }
    let moving = player.velocity.x.abs() > MOVING_SPEED_THRESHOLD;
    if player.grounded && moving {
        player.footstep_timer = if was_grounded {
            (player.footstep_timer - dt).max(0.0)
        } else {
            data.gameplay.audio.footstep_interval_s
        };
        if player.footstep_timer == 0.0 {
            if let Some(footstep) = grounded_footstep {
                sounds.push(SoundCue::Footstep(footstep));
            }
            player.footstep_timer = data.gameplay.audio.footstep_interval_s;
        }
    } else {
        player.footstep_timer = 0.0;
    }

    sprite_view.update(
        &mut player,
        &data.player_animations,
        &animation_state(moving),
    );
    sprite_view.sprite.flip_x = player.facing < 0.0;
}
