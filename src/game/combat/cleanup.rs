use super::*;
use crate::game::room_won::Won;

/// What a fight leaves behind and goes with it once it is won: shots still
/// flying, damage numbers, corpses, impacts, what the dead laid burning on
/// the floor, and the fire and poison the player's powers left there. The
/// last body is spared: the win comes apart from it (`room_won`).
type LeftByTheFight = Or<(
    With<CombatProjectile>,
    With<DamageNumber>,
    With<DeadEnemy>,
    With<ImpactEffect>,
    With<Hazard>,
    With<Ground>,
)>;

pub(in crate::game) fn clear_room_combat_effects(
    mut commands: Commands,
    left: Query<Entity, LeftByTheFight>,
    won: Query<&Won>,
    mut players: Query<&mut PlayerBody>,
) {
    for entity in &left {
        if won.iter().any(|won| won.spares(entity)) {
            continue;
        }
        commands.entity(entity).despawn();
    }
    // The fight stands down, so the walk to the bonus is a true calm: no
    // combo to keep going, no guard up, no Storm waiting to strike.
    for mut player in &mut players {
        player.combo_step = 0;
        player.combo_window_s = 0.0;
        player.parry_s = None;
        player.riposte = None;
        player.storm_s = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::MinimalPlugins;

    #[test]
    fn room_clear_removes_what_the_fight_left_and_stands_the_player_down() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);

        let projectile = app
            .world_mut()
            .spawn(CombatProjectile {
                velocity_x: 1.0,
                velocity_y: 0.0,
                damage: 15.0,
                life_s: 1.0,
                remaining_range: 100.0,
                half_size: Vec2::splat(4.0),
                cause: Cause::default(),
            })
            .id();
        let damage_number = app
            .world_mut()
            .spawn(DamageNumber {
                timer: Timer::from_seconds(0.65, TimerMode::Once),
                color: Color::WHITE,
                slam: 1.0,
            })
            .id();
        let corpse = app
            .world_mut()
            .spawn(DeadEnemy {
                timer: Timer::from_seconds(0.9, TimerMode::Once),
            })
            .id();
        let last_body = app
            .world_mut()
            .spawn(DeadEnemy {
                timer: Timer::from_seconds(0.9, TimerMode::Once),
            })
            .id();
        app.world_mut()
            .spawn(Won::new(Some(last_body), Vec2::ZERO, Vec2::ZERO));
        let impact = app
            .world_mut()
            .spawn(ImpactEffect {
                timer: Timer::from_seconds(0.35, TimerMode::Once),
                velocity: Vec2::ZERO,
                growth: 0.5,
                color: Color::WHITE,
            })
            .id();

        let player = app
            .world_mut()
            .spawn(PlayerBody {
                parry_s: Some(0.1),
                combo_step: 2,
                combo_window_s: 0.3,
                ..default()
            })
            .id();
        app.add_systems(Update, clear_room_combat_effects);
        app.update();

        assert!(app.world().get_entity(projectile).is_err());
        assert!(app.world().get_entity(damage_number).is_err());
        assert!(app.world().get_entity(corpse).is_err());
        assert!(
            app.world().get_entity(last_body).is_ok(),
            "the last body is left for the win to break up"
        );
        assert!(app.world().get_entity(impact).is_err());
        let player = app
            .world()
            .get::<PlayerBody>(player)
            .expect("the player stays");
        assert!(player.parry_s.is_none(), "the guard is lowered");
        assert_eq!(player.combo_step, 0);
    }
}
