//! A boss turning into its next phase, staged rather than cut to (the
//! `transition` of the phase it is turning into, in
//! `enemies/enemy_types.yaml`): the fight stops, it gathers itself while the
//! camera closes on it, then lets go in a burst that shoves the player away,
//! and wears its rage from then on.
//! `EnemyBody::phase_shift_s` is the whole state: `update_enemy_ai` sets it
//! and leaves the body alone while it lasts, and `blows.rs` lets nothing
//! reach it.
//!
//! What a heavy type's walk does to the floor (`footsteps`) is here too.

use super::*;
use crate::data::{LightPreset, PhaseTransitionConfig};

/// Runs every boss's turn: the camera, its pose and colour, what swells
/// round it and what bursts off it, and the player held still, kept from
/// harm and shoved off once it lets go.
pub(in crate::game) fn shift_the_boss_phase(
    mut commands: Commands,
    (time, data, sheets): (Res<Time>, Res<GameData>, Res<SpriteSheets>),
    (mut focus, mut random): (ResMut<CameraFocus>, ResMut<RandomState>),
    mut sounds: ResMut<SoundQueue>,
    mut enemies: Query<
        (&mut EnemyBody, &Transform, &mut Sprite, &mut AnimatedSprite),
        Without<PlayerBody>,
    >,
    mut players: Query<(&mut PlayerBody, &Transform)>,
    mut holding: Local<bool>,
) {
    let Ok((mut player, player_transform)) = players.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    let mut turning = false;
    for (mut enemy, transform, mut sprite, mut animation) in &mut enemies {
        let Some(before) = enemy.phase_shift_s else {
            continue;
        };
        let Some(turn) = data
            .enemies
            .types
            .get(&enemy.type_id)
            .and_then(|profile| profile.phases.get(enemy.phases_announced.saturating_sub(1)))
            .and_then(|phase| phase.transition.as_ref())
        else {
            enemy.phase_shift_s = None;
            continue;
        };
        let now = before + dt;
        let feet = Vec2::new(transform.translation.x, enemy.home_y - enemy.feet_offset);
        let middle = enemy.hurtbox(transform).center();
        // Every moment of the turn is reached once, its start on its first
        // frame.
        let crossed = |at: f32| (before < at && now >= at) || (before == 0.0 && at == 0.0);
        turning = true;

        // The camera closes on it, slow off the mark and slow onto it, and
        // is let go of once it is done.
        let closing = (now / 0.5).min(1.0);
        let eased = closing * closing * (3.0 - 2.0 * closing);
        focus.hold(
            middle / H_WORLD_UNITS,
            1.0 + (turn.zoom - 1.0) * eased,
            0.8 * eased,
        );
        // Neither can be hurt meanwhile, and the player cannot move until
        // the burst has thrown them clear.
        player.invulnerability_timer = player
            .invulnerability_timer
            .max(turn.duration_s - now + 0.3);
        player.held_still = true;
        *holding = true;

        if crossed(0.0) {
            begin_the_turn(&mut commands, &sheets, turn, middle, &mut random);
            set_enemy_animation(
                &mut sprite,
                &mut animation,
                &sheets,
                &enemy.type_id,
                &turn.pose.clip,
            );
        }
        if now < turn.burst_at_s {
            // Gathering itself: the pose rises to the frame it bursts on and
            // the body reddens, trembling harder as it comes.
            let gathered = (now / turn.burst_at_s).clamp(0.0, 1.0);
            animation.hold_frame(
                &mut sprite,
                usize::try_from((gathered * turn.pose.burst_frame as f32) as i64).unwrap_or(0),
            );
            let red = Color::from(turn.tint).to_srgba();
            let flicker = 0.85 + 0.15 * (now * 40.0).sin();
            sprite.color = Color::srgb(
                1.0 + (red.red * flicker - 1.0) * gathered,
                1.0 + (red.green * flicker - 1.0) * gathered,
                1.0 + (red.blue * flicker - 1.0) * gathered,
            );
            commands.spawn(impact::Impact {
                freeze_s: 0.0,
                shake_h: turn.shake_h * 0.25 * gathered,
                along: Vec2::ZERO,
                hold_s: 0.0,
            });
        }
        if crossed(turn.burst_at_s) {
            sprite.color = Color::WHITE;
            animation.frame = turn.pose.burst_frame;
            animation.looping = false;
            animation.timer.reset();
            let away = if player_transform.translation.x < feet.x {
                -1.0
            } else {
                1.0
            };
            player.velocity = Vec2::new(away * turn.shove_h_s, turn.shove_hop_h_s) * H_WORLD_UNITS;
            player.grounded = false;
            player.wall_cling = None;
            player.strike = None;
            player.dash_s = None;
            player.wall_control_lock_s = turn.shove_s;
            player.facing = -away;
            let burst = Burst {
                turn,
                feet,
                middle,
                light: &data.gameplay.lighting.lights.kill,
            };
            burst.go_off(&mut commands, &sheets, &mut random);
            sounds.push(SoundCue::BossPhaseBurst);
        }
        if now >= turn.duration_s {
            enemy.phase_shift_s = None;
            sprite.color = Color::WHITE;
            enemy.attack_cooldown = enemy.attack_cooldown.max(0.4);
        } else {
            enemy.phase_shift_s = Some(now);
        }
    }
    if *holding && !turning {
        player.held_still = false;
        *holding = false;
    }
}

/// The turn's first frame: the air starts to swell round the body and the
/// motes are drawn in.
fn begin_the_turn(
    commands: &mut Commands,
    sheets: &SpriteSheets,
    turn: &PhaseTransitionConfig,
    middle: Vec2,
    random: &mut RandomState,
) {
    // Spread so its bursting frame lands with the burst.
    if let Some(sheet) = sheets.0.get(&turn.gather.sheet) {
        let over_s =
            turn.burst_at_s * sheet.frames as f32 / turn.gather.lands_on_frame.max(1) as f32;
        play_effect_over(
            commands,
            sheets,
            &turn.gather.sheet,
            middle.extend(2.9),
            turn.gather.size_h,
            over_s,
            false,
        );
    }
    let color = Color::from(turn.mote_color);
    for index in 0..turn.motes {
        let angle = random.roll() * std::f32::consts::TAU;
        let reach = (2.5 + 2.5 * random.roll()) * H_WORLD_UNITS;
        let from = middle + Vec2::from_angle(angle) * reach;
        let delay_s = turn.burst_at_s * 0.7 * f32::from(index) / f32::from(turn.motes.max(1));
        motes::Mote::send(
            commands,
            (from, middle),
            (random.roll() - 0.5) * 2.0,
            true,
            (delay_s, (turn.burst_at_s - delay_s).max(0.2)),
            color,
        );
    }
}

/// The moment a turning boss lets go.
struct Burst<'a> {
    turn: &'a PhaseTransitionConfig,
    feet: Vec2,
    middle: Vec2,
    light: &'a LightPreset,
}

impl Burst<'_> {
    /// The floor breaks under it, the screen flashes and shakes, and the
    /// motes are flung off.
    fn go_off(&self, commands: &mut Commands, sheets: &SpriteSheets, random: &mut RandomState) {
        let turn = self.turn;
        for (index, effect) in turn.burst.iter().enumerate() {
            play_effect(
                commands,
                sheets,
                &effect.sheet,
                Vec3::new(
                    self.feet.x,
                    self.feet.y + effect.size_h * H_WORLD_UNITS / 2.0,
                    6.0 + 0.1 * index as f32,
                ),
                effect.size_h,
                false,
            );
        }
        wash::Wash::spawn(
            commands,
            Color::from(turn.flash),
            (turn.flash_opacity, 0.0),
            turn.flash_s,
        );
        commands.spawn(impact::Impact {
            freeze_s: turn.freeze_s,
            shake_h: turn.shake_h,
            along: Vec2::ZERO,
            hold_s: 0.0,
        });
        lighting::flare(commands, self.middle, self.light, None);
        let color = Color::from(turn.mote_color);
        for _ in 0..turn.motes {
            let angle = random.roll() * std::f32::consts::TAU;
            let to =
                self.middle + Vec2::from_angle(angle) * (3.0 + 3.0 * random.roll()) * H_WORLD_UNITS;
            motes::Mote::send(
                commands,
                (self.middle, to),
                (random.roll() - 0.5) * 0.8,
                false,
                (0.0, 0.5 + 0.6 * random.roll()),
                color,
            );
        }
    }
}

/// Shakes the floor under every heavy type's walk: each time its walk clip
/// comes to one of its `footsteps` frames, the effect is played under its
/// feet and the camera jolts.
pub(in crate::game) fn shake_the_floor(
    mut commands: Commands,
    (data, sheets): (Res<GameData>, Res<SpriteSheets>),
    mut sounds: ResMut<SoundQueue>,
    enemies: Query<(Entity, &EnemyBody, &Transform, &AnimatedSprite), Without<DeadEnemy>>,
    mut last_frames: Local<BTreeMap<Entity, usize>>,
) {
    let mut seen = BTreeMap::new();
    for (entity, enemy, transform, animation) in &enemies {
        let Some(steps) = data
            .enemies
            .types
            .get(&enemy.type_id)
            .and_then(|profile| profile.footsteps.as_ref())
        else {
            continue;
        };
        if animation.sheet != format!("{}_walk", enemy.type_id) || !enemy.grounded {
            continue;
        }
        seen.insert(entity, animation.frame);
        if last_frames.get(&entity) == Some(&animation.frame)
            || !steps.frames.contains(&animation.frame)
        {
            continue;
        }
        let feet = Vec2::new(transform.translation.x, enemy.home_y - enemy.feet_offset);
        play_effect(
            &mut commands,
            &sheets,
            &steps.effect.sheet,
            feet.extend(6.0) + Vec3::Y * steps.effect.size_h * H_WORLD_UNITS / 2.0,
            steps.effect.size_h,
            enemy.facing < 0.0,
        );
        commands.spawn(impact::Impact {
            freeze_s: 0.0,
            shake_h: steps.shake_h,
            along: Vec2::ZERO,
            hold_s: 0.0,
        });
        sounds.push(SoundCue::BossStep);
    }
    *last_frames = seen;
}

/// The charge a boss carries once it has turned: an arc struck somewhere
/// inside its body every so often (`arcs` of the phase it turned into), so
/// that a turned boss reads as live rather than merely angrier. The waits
/// are drawn one at a time, so no two of them fall into step.
pub(in crate::game) fn arc_over_a_turned_boss(
    mut commands: Commands,
    (data, sheets, time): (Res<GameData>, Res<SpriteSheets>, Res<Time>),
    mut random: ResMut<RandomState>,
    enemies: Query<(Entity, &EnemyBody, &Transform), Without<DeadEnemy>>,
    mut due_in_s: Local<BTreeMap<Entity, f32>>,
) {
    let dt = time.delta_secs();
    let mut live = BTreeMap::new();
    for (entity, enemy, transform) in &enemies {
        let Some(arcs) = data
            .enemies
            .types
            .get(&enemy.type_id)
            .and_then(|profile| profile.phases.get(enemy.phases_announced.checked_sub(1)?))
            .and_then(|phase| phase.transition.as_ref())
            .and_then(|turn| turn.arcs.as_ref())
        else {
            continue;
        };
        // It wears them from the burst on, not from the moment it turned.
        if enemy
            .phase_shift_s
            .is_some_and(|elapsed_s| elapsed_s < arcs.apart_s[0])
        {
            continue;
        }
        let [soonest, latest] = arcs.apart_s;
        let left_s = due_in_s.get(&entity).copied().unwrap_or(0.0) - dt;
        if left_s > 0.0 {
            live.insert(entity, left_s);
            continue;
        }
        // Drawn `size_h` tall and as wide as its sheet is, turned up to
        // `tilt_deg`. The box it is struck in is pulled in by some of that
        // reach: all of it, and the box ends up narrower than the sprite and
        // every arc lands on the same spot; none of it, and the far end of
        // one hangs off in the room rather than on the thing.
        const KEPT_ON: f32 = 0.5;
        let drawn_h = arcs.effect.size_h * H_WORLD_UNITS;
        let reach = sheets.0.get(&arcs.effect.sheet).map_or(drawn_h, |sheet| {
            drawn_h * (sheet.frame_size.x / sheet.frame_size.y).max(1.0)
        }) * KEPT_ON
            / 2.0;
        let body = enemy.hurtbox(transform);
        let mut inside = |low: f32, high: f32| {
            let middle = (low + high) / 2.0;
            let room = ((high - low) / 2.0 - reach).max(0.0);
            middle + (random.roll() * 2.0 - 1.0) * room
        };
        let at = Vec2::new(
            inside(body.min.x, body.max.x),
            inside(body.min.y, body.max.y),
        );
        drop(inside);
        let tilt = (random.roll() * 2.0 - 1.0) * arcs.tilt_deg.to_radians();
        if let Some(struck) = play_effect(
            &mut commands,
            &sheets,
            &arcs.effect.sheet,
            at.extend(6.0),
            arcs.effect.size_h,
            random.roll() < 0.5,
        ) {
            commands.entity(struck).insert(
                Transform::from_translation(at.extend(6.0))
                    .with_rotation(Quat::from_rotation_z(tilt)),
            );
        }
        live.insert(
            entity,
            soonest + random.roll() * (latest - soonest).max(0.0),
        );
    }
    *due_in_s = live;
}
