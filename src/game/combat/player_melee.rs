use super::{
    blows::{Blow, BlowSource, LandingResources, MeleeEnemiesQuery, land_the_blow},
    dust,
    statuses::Infliction,
    *,
};
use crate::game::player::Thrown;

#[derive(SystemParam)]
pub(in crate::game) struct MeleeResources<'w> {
    time: Res<'w, Time>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    controls: Res<'w, ControlBindings>,
    data: Res<'w, GameData>,
    session: ResMut<'w, RunSession>,
    random: ResMut<'w, RandomState>,
    sheets: Res<'w, SpriteSheets>,
    sounds: ResMut<'w, SoundQueue>,
}

/// The player's fists.
///
/// Attack throws the next hit of the combo in `player.melee` of
/// `config/gameplay.yaml`; the hit connects partway through its clip, and
/// once it ends there is `combo_window_s` to ask for the next before the
/// combo drops back to its first hit.
///
/// Up + Attack throws the uppercut instead, a stronger blow that ends the
/// combo.
///
/// With Slam earned, Attack in mid-air with Down held drives the player at
/// the floor. `player/mod.rs` owns that drop and reports the landing, and
/// the floor breaks to both sides of them.
pub(in crate::game) fn player_melee(
    mut commands: Commands,
    resources: MeleeResources,
    mut players: Query<(&mut PlayerBody, &Transform), Without<EnemyBody>>,
    mut enemies: MeleeEnemiesQuery,
) {
    let MeleeResources {
        time,
        keys,
        controls,
        data,
        mut session,
        mut random,
        sheets,
        mut sounds,
    } = resources;
    let Ok((mut player, transform)) = players.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let melee = &data.gameplay.player.melee;
    // Both hands are on the ladder.
    if player.climbing.is_some() {
        player.attack_buffer_s = 0.0;
        return;
    }
    // An Attack pressed while it cannot be thrown is remembered for a moment
    // and thrown the instant it can, so a press made while the hit in hand
    // is still playing asks for the next rather than being lost.
    if controls.just_pressed(GameAction::Attack, &keys) {
        player.attack_buffer_s = melee.buffer_s;
    } else {
        player.attack_buffer_s = (player.attack_buffer_s - dt).max(0.0);
    }
    if player.dying_s.is_some() || player.held_still {
        player.attack_buffer_s = 0.0;
        player.strike = None;
        player.slamming = false;
        player.slam_landed = false;
        return;
    }
    // Both hands are on the edge, or the player is in the middle of a
    // technique: a press made now waits in the buffer.
    if player.ledge_climb.is_some() || player.pounce.is_some() {
        return;
    }
    let feet = Vec2::new(
        transform.translation.x,
        transform.translation.y - 0.5 * H_WORLD_UNITS,
    );
    let facing = player.facing;
    let chain = &melee.steps;
    // The slam has reached the floor: it breaks to both sides of the player,
    // wider with Slam+.
    if player.slam_landed {
        player.slam_landed = false;
        let seismic = session.has_bonus("seismic_slam");
        let width = session.bonus_multiplier(&data, "seismic_slam", "slam_width_multiplier");
        let flinch_s = 0.32_f32.max(session.bonus_effect(&data, "seismic_slam", "stun_s"));
        let inflicts = Infliction::of_trigger(&session, &data, BonusTrigger::Technique);
        if seismic {
            commands.write_message(BonusTell {
                at: TellAt::Player,
                effect: TellEffect::new("ground_slam", 0.7).on_the_floor(),
            });
        }
        land_the_blow(
            LandingResources {
                commands: &mut commands,
                data: &data,
                session: &mut session,
                random: &mut random,
                sheets: &sheets,
                sounds: &mut sounds,
            },
            &mut player,
            Blow {
                area: blow_area(melee.slam.hitbox_h, feet, facing, width, true),
                from_x: feet.x,
                source: BlowSource::Slam,
                damage: melee.slam.damage,
                flinch_s,
                target: None,
                inflicts,
                boost: 1.0,
            },
            &mut enemies,
        );
    }

    // A hit is in the air: it connects at its contact time, then plays
    // itself out, and the window to ask for the next one opens as its clip
    // ends.
    if player.strike.is_some() && !matches!(player.action, Some(PlayerAction::Strike { .. })) {
        player.strike = None;
        player.combo_window_s = melee.combo_window_s;
    }
    if let Some(mut strike) = player.strike {
        let pending = strike.contact_in_s > 0.0;
        strike.contact_in_s -= dt;
        player.strike = Some(strike);
        if !pending {
            return;
        }
        let Some(step) = (match strike.thrown {
            Thrown::Step(index) => chain.get(index).or(chain.last()),
            Thrown::Uppercut => Some(&melee.uppercut),
        }) else {
            return;
        };
        let area = step.hitbox_at(feet, player.facing);
        if strike.contact_in_s > 0.0 {
            // Still on its way in: it carries the player forward at its own
            // gentle pace, braking a run, until it can reach a body — a
            // lunge nudges in, it does not run through.
            let in_reach = enemies.iter().any(|(_, enemy, enemy_transform, ..)| {
                enemy.health > 0.0
                    && !enemy.untouchable()
                    && !enemy.hurtbox(enemy_transform).intersect(area).is_empty()
            });
            player.velocity.x = if in_reach {
                0.0
            } else {
                player.facing * step.lunge_h_s * H_WORLD_UNITS
            };
            return;
        }
        let (source, inflicts, flinch_s) = match strike.thrown {
            Thrown::Step(index) => {
                let last = index + 1 == chain.len();
                let mut inflicts = Infliction::of_trigger(&session, &data, BonusTrigger::Attack);
                if last {
                    inflicts = inflicts.and(Infliction::of_trigger(
                        &session,
                        &data,
                        BonusTrigger::ThirdHit,
                    ));
                }
                (
                    BlowSource::Attack {
                        step: index,
                        last,
                        upward: false,
                    },
                    inflicts,
                    if last { 0.32 } else { 0.24 },
                )
            }
            // The uppercut is an Attack thrown upwards: only its animation
            // and its reach are its own.
            Thrown::Uppercut => (
                BlowSource::Attack {
                    step: 1,
                    last: false,
                    upward: true,
                },
                Infliction::of_trigger(&session, &data, BonusTrigger::Attack),
                0.4,
            ),
        };
        land_the_blow(
            LandingResources {
                commands: &mut commands,
                data: &data,
                session: &mut session,
                random: &mut random,
                sheets: &sheets,
                sounds: &mut sounds,
            },
            &mut player,
            Blow {
                area,
                from_x: feet.x,
                source,
                damage: step.damage,
                flinch_s,
                target: None,
                inflicts,
                boost: 1.0,
            },
            &mut enemies,
        );
        return;
    }

    // Nothing in the air: the window to chain closes on its own.
    player.combo_window_s = (player.combo_window_s - dt).max(0.0);
    if player.combo_window_s == 0.0 {
        player.combo_step = 0;
    }
    // A slam is a commitment: nothing more is asked until it lands.
    if player.slamming {
        return;
    }
    let free_to_strike = player.wall_cling.is_none() && player.dash_s.is_none();
    if !(player.attack_buffer_s > 0.0 && free_to_strike) {
        return;
    }
    player.attack_buffer_s = 0.0;

    // A slam there is not dust enough for is refused, and the press
    // throws nothing.
    if !player.grounded
        && session.has_bonus("slam")
        && controls.pressed(GameAction::MoveDown, &keys)
    {
        let cost = dust::cost(&session, &data, data.gameplay.dust.costs.slam);
        if !dust::spend(
            &mut commands,
            &mut session,
            cost,
            transform.translation.truncate(),
        ) {
            return;
        }
        player.slamming = true;
        player.velocity = Vec2::new(0.0, -melee.slam.drop_speed_h_s * H_WORLD_UNITS);
        player.start_action(
            PlayerAction::Slam,
            data.player_animations.clips.ground_slam.duration_s(),
        );
        sounds.push(SoundCue::MeleeSwing);
        return;
    }

    let (thrown, step) = if controls.pressed(GameAction::MoveUp, &keys) {
        // The uppercut ends the combo.
        player.combo_step = 0;
        (Thrown::Uppercut, &melee.uppercut)
    } else {
        let index = player.combo_step.min(chain.len().saturating_sub(1));
        let Some(step) = chain.get(index) else {
            return;
        };
        player.combo_step = (index + 1) % chain.len();
        (Thrown::Step(index), step)
    };
    player.strike = Some(Strike {
        thrown,
        contact_in_s: step.contact_s,
    });
    player.combo_window_s = 0.0;
    player.start_action(
        PlayerAction::Strike {
            strike: step.strike,
            speed: 1.0,
        },
        step.strike.clip(&data.player_animations.clips).duration_s(),
    );
    sounds.push(SoundCue::MeleeSwing);
}
