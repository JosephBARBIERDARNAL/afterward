//! The Grab's hook: thrown on its chain from the hero's hand `throw_s` after
//! the key, it flies `fly_s` to the enemy it was aimed at and bites, then
//! rides that body in as it is hauled (`techniques.rs`). Thrown with no one
//! to haul, it flies straight ahead and stops at the first body in its way,
//! one it cannot haul (armored, or a boss), and strikes it before it is
//! reeled back; meeting no one, it flies to the end of its reach and is
//! reeled back empty. Drawn as the
//! `effects/grab_hook.png` head at the tip and `effects/grab_chain.png`
//! tiled back to the hand.

use super::*;
use crate::game::ui_style::load_pixel_art;

const HOOK_IMAGE: &str = "effects/grab_hook.png";
const CHAIN_IMAGE: &str = "effects/grab_chain.png";
/// The size of one of the art's pixels in the world: the hero's own.
const ART_PIXEL: f32 = H_WORLD_UNITS / 68.0;
/// Where the thrown hand is, from the middle of the hero facing right.
const HAND_H: Vec2 = Vec2::new(0.5, 0.15);
const HOOK_Z: f32 = 4.5;

/// What a hook was thrown at.
#[derive(Clone, Copy)]
pub(super) enum HookAim {
    /// An enemy, bitten and hauled in.
    Body(Entity),
    /// An enemy too heavy to haul, struck where it stands.
    Strike(Entity),
    /// No one: the spot where the hook's reach ends.
    Air(Vec2),
}

#[derive(Component)]
pub(crate) struct GrabHook {
    pub(super) aim: HookAim,
    pub(super) elapsed_s: f32,
    /// Where a struck body was bitten, the hook reeled back from there.
    pub(super) bit_at: Option<Vec2>,
    /// The chain's sprite, a separate entity so it can be stretched and
    /// turned on its own.
    chain: Option<Entity>,
}

impl GrabHook {
    pub(super) fn throw(commands: &mut Commands, aim: HookAim) {
        commands.spawn((
            GrabHook {
                aim,
                elapsed_s: 0.0,
                bit_at: None,
                chain: None,
            },
            Transform::from_xyz(0.0, 0.0, HOOK_Z),
            Visibility::Hidden,
            RoomEntity,
        ));
    }
}

type HookEnemies<'w, 's> = Query<
    'w,
    's,
    (&'static EnemyBody, &'static Transform),
    (Without<GrabHook>, Without<PlayerBody>),
>;
type HookChains<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Sprite,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (Without<GrabHook>, Without<PlayerBody>, Without<EnemyBody>),
>;
type Hooks<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut GrabHook,
        &'static mut Transform,
        &'static mut Visibility,
        Option<&'static Sprite>,
    ),
>;

/// Flies every hook out, keeps it on its bitten body, reels it in, and lays
/// its chain from the hand to it.
pub(in crate::game) fn fly_the_grab_hooks(
    mut commands: Commands,
    (time, data, asset_server): (Res<Time>, Res<GameData>, Res<AssetServer>),
    players: Query<(&PlayerBody, &Transform), Without<GrabHook>>,
    enemies: HookEnemies,
    mut hooks: Hooks,
    mut chains: HookChains,
) {
    let grab = &data.gameplay.player.techniques.grab;
    let Ok((player, player_transform)) = players.single() else {
        for (entity, hook, ..) in &hooks {
            despawn_hook(&mut commands, entity, hook);
        }
        return;
    };
    let hand = player_transform.translation.truncate()
        + Vec2::new(player.facing * HAND_H.x, HAND_H.y) * H_WORLD_UNITS;
    for (entity, mut hook, mut transform, mut visibility, sprite) in &mut hooks {
        if sprite.is_none() {
            let chain = commands
                .spawn((
                    Sprite {
                        image: load_pixel_art(&asset_server, CHAIN_IMAGE),
                        image_mode: SpriteImageMode::Tiled {
                            tile_x: true,
                            tile_y: false,
                            stretch_value: ART_PIXEL,
                        },
                        ..default()
                    },
                    Transform::from_xyz(0.0, 0.0, HOOK_Z - 0.01),
                    Visibility::Hidden,
                    RoomEntity,
                ))
                .id();
            hook.chain = Some(chain);
            commands.entity(entity).insert(Sprite {
                image: load_pixel_art(&asset_server, HOOK_IMAGE),
                custom_size: Some(Vec2::splat(15.0 * ART_PIXEL)),
                ..default()
            });
        }
        hook.elapsed_s += time.delta_secs();
        let flown = (hook.elapsed_s - grab.throw_s) / grab.fly_s;
        let tip = match hook.aim {
            HookAim::Body(target) => {
                let Some((enemy, enemy_transform)) = enemies
                    .get(target)
                    .ok()
                    .filter(|(enemy, _)| enemy.health > 0.0)
                else {
                    despawn_hook(&mut commands, entity, &hook);
                    continue;
                };
                // Bitten and hauled all the way in: the hook comes away.
                if flown >= 1.0 && enemy.hauled.is_none() {
                    despawn_hook(&mut commands, entity, &hook);
                    continue;
                }
                let body = enemy.hurtbox(enemy_transform).center();
                hand.lerp(body, flown.clamp(0.0, 1.0))
            }
            HookAim::Strike(target) => match hook.bit_at {
                Some(_) if flown >= 2.0 => {
                    despawn_hook(&mut commands, entity, &hook);
                    continue;
                }
                Some(spot) => spot.lerp(hand, (flown - 1.0).clamp(0.0, 1.0)),
                None => {
                    let Ok((enemy, enemy_transform)) = enemies.get(target) else {
                        despawn_hook(&mut commands, entity, &hook);
                        continue;
                    };
                    let body = enemy.hurtbox(enemy_transform).center();
                    hand.lerp(body, flown.clamp(0.0, 1.0))
                }
            },
            HookAim::Air(end) => {
                if flown >= 2.0 {
                    despawn_hook(&mut commands, entity, &hook);
                    continue;
                }
                // Out along a quick ease, then reeled back.
                let out = if flown < 1.0 {
                    flown.max(0.0)
                } else {
                    2.0 - flown
                };
                hand.lerp(end, out * (2.0 - out))
            }
        };
        let shown = if flown > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let along = tip - hand;
        let angle = if along.length() > 0.5 {
            along.to_angle()
        } else if player.facing < 0.0 {
            std::f32::consts::PI
        } else {
            0.0
        };
        transform.translation = tip.extend(HOOK_Z);
        transform.rotation = Quat::from_rotation_z(angle);
        *visibility = shown;
        if let Some(Ok((mut sprite, mut chain_transform, mut chain_visibility))) =
            hook.chain.map(|chain| chains.get_mut(chain))
        {
            sprite.custom_size = Some(Vec2::new(along.length(), 5.0 * ART_PIXEL));
            chain_transform.translation = hand.lerp(tip, 0.5).extend(HOOK_Z - 0.01);
            chain_transform.rotation = Quat::from_rotation_z(angle);
            *chain_visibility = shown;
        }
    }
}

fn despawn_hook(commands: &mut Commands, entity: Entity, hook: &GrabHook) {
    if let Some(chain) = hook.chain {
        commands.entity(chain).despawn();
    }
    commands.entity(entity).despawn();
}
