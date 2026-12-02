//! The hero's mask (`room_flow.hub.mask` of `config/gameplay.yaml`). A run
//! begins in the Hub bare-faced: the mask was left where the last run fell.
//! It lies on the Hub's `bonus` spot, carrying a scar for so many of the runs
//! that died. Standing in reach, the hero puts it on with Interact or a
//! click on the prompt. The `don` clip plays, the eye catches in a flare,
//! and the way on opens. Until then the hero is drawn from the bare-faced
//! sheets and cannot attack or dash.

use super::*;
use crate::game::stats::PlayerStats;
use bevy::sprite::Anchor;

/// What a clip's key starts with in `SpriteSheets` when it is drawn with the
/// face bare, in place of `player_`.
pub(crate) const BARE_PREFIX: &str = "player_bare_";
/// The mask lying in the Hub: one frame for each number of its scars.
const LYING: &str = "player_lying_mask";
/// Just behind the hero.
const MASK_Z: f32 = 3.95;

/// On the hero while their face is bare.
#[derive(Component)]
pub(crate) struct BareFace;

/// The mask lying in the Hub, waiting to be taken up, and the spot its
/// sprite's feet stand on.
#[derive(Component)]
pub(super) struct LyingMask {
    spot: Vec2,
}

/// The hero putting the mask on: how long since they began, where their
/// feet slide from and to, under the mask the clip shows lying in front of
/// them, and whether the eye has caught yet.
#[derive(Component)]
pub(super) struct Donning {
    elapsed_s: f32,
    from_x: f32,
    to_x: f32,
    lit: bool,
}

/// As the Hub opens (its hero laid), bares the hero's face and lays the mask
/// on the room's `bonus` spot, glowing faintly, with as many scars as the
/// runs that died have earned it.
pub(super) fn lay_the_mask(
    mut commands: Commands,
    (data, session, stats, sheets): (
        Res<GameData>,
        Res<RunSession>,
        Res<PlayerStats>,
        Res<SpriteSheets>,
    ),
    opened: Query<Entity, Added<PlayerBody>>,
) {
    let Ok(hero) = opened.single() else {
        return;
    };
    if session.room_id != RoomConfig::HUB_ID {
        return;
    }
    commands.entity(hero).insert(BareFace);
    let (Some(room), Some(sheet)) = (data.rooms.get(&RoomConfig::HUB_ID), sheets.0.get(LYING))
    else {
        return;
    };
    let deaths = stats.saved.lifetime.deaths;
    let scars = data
        .gameplay
        .room_flow
        .hub
        .mask
        .scars_at_deaths
        .iter()
        .filter(|at| deaths >= **at)
        .count();
    // Drawn in the hero's own cells, at the hero's scale, its feet on the
    // spot as the hero's are.
    let animations = &data.player_animations;
    let mut sprite = Sprite::from_atlas_image(
        sheet.image.clone(),
        TextureAtlas {
            layout: sheet.layout.clone(),
            index: scars.min(sheet.frames.saturating_sub(1)),
        },
    );
    sprite.custom_size = Some(
        sheet.frame_size * animations.body_height_h * H_WORLD_UNITS / animations.body_height_px,
    );
    let px_per_h = animations.body_height_px / animations.body_height_h;
    let spot = Vec2::new(room.bonus.x_h, room.bonus.y_h) * H_WORLD_UNITS;
    // A faint glow at the mask, near the floor below the cell's middle, so
    // it is found.
    let mut glow = lighting::Light::from(&data.gameplay.lighting.lights.mask);
    glow.offset_h = Vec2::new(0.0, -0.4);
    commands.spawn((
        sprite,
        Anchor(Vec2::new(
            0.0,
            (sheet.frame_size.y - animations.feet_row_px + px_per_h / 2.0) / sheet.frame_size.y
                - 0.5,
        )),
        Transform::from_translation((spot + Vec2::Y * H_WORLD_UNITS / 2.0).extend(MASK_Z)),
        LyingMask { spot },
        Interactable {
            reach_h: Vec2::new(data.gameplay.room_flow.hub.mask.reach_h, 0.25),
            verb: "Put on mask",
        },
        glow,
        RoomEntity,
        Unlit,
    ));
}

/// The hero while their face is bare and the mask not yet in hand.
type BareHanded = (With<BareFace>, Without<Donning>);

/// Takes the mask up when the hero stands in reach and uses Interact:
/// they turn to it and are held still while the `don` clip plays, slid to
/// where the clip shows it lying.
pub(super) fn take_up_the_mask(
    mut commands: Commands,
    (data, keys, controls, in_reach): (
        Res<GameData>,
        Res<ButtonInput<KeyCode>>,
        Res<ControlBindings>,
        Res<InReach>,
    ),
    mut clicks: MessageReader<PointerClick>,
    prompt_buttons: Query<(), With<interact::InteractButton>>,
    mut players: Query<(Entity, &mut PlayerBody, &Transform), BareHanded>,
    masks: Query<(Entity, &LyingMask)>,
) {
    let clicked = clicks.read().any(|click| {
        click.button == PointerButton::Primary && prompt_buttons.contains(click.entity)
    });
    if !clicked && !controls.just_pressed(GameAction::Interact, &keys) {
        return;
    }
    let Some((entity, mask)) = in_reach.0.and_then(|entity| masks.get(entity).ok()) else {
        return;
    };
    let Ok((hero, mut player, transform)) = players.single_mut() else {
        return;
    };
    // A landing may be cut short; nothing else may.
    let free = player
        .action
        .is_none_or(|action| action == PlayerAction::Land);
    if !player.grounded || !free || player.dying_s.is_some() || player.held_still {
        return;
    }
    let x = transform.translation.x;
    let animations = &data.player_animations;
    if (mask.spot.x - x).abs() > f32::EPSILON {
        player.facing = (mask.spot.x - x).signum();
    }
    player.velocity = Vec2::ZERO;
    player.held_still = true;
    player.start_action(PlayerAction::Don, animations.clips.don.duration_s());
    let in_front = animations.don_mask.in_front_px * animations.body_height_h * H_WORLD_UNITS
        / animations.body_height_px;
    commands.entity(entity).despawn();
    commands.entity(hero).insert(Donning {
        elapsed_s: 0.0,
        from_x: x,
        to_x: mask.spot.x - player.facing * in_front,
        lit: false,
    });
}

/// Plays the mask going on: the feet slide under it while the hero bends to
/// it, the eye flares as it meets the face, and once the clip is over the
/// hero has their face back, is let go, and the way on opens.
pub(super) fn put_on_the_mask(
    mut commands: Commands,
    (time, data): (Res<Time>, Res<GameData>),
    mut session: ResMut<RunSession>,
    mut players: Query<(Entity, &mut PlayerBody, &mut Transform, &mut Donning)>,
) {
    let animations = &data.player_animations;
    let clip = &animations.clips.don;
    for (hero, mut player, mut transform, mut donning) in &mut players {
        donning.elapsed_s += time.delta_secs();
        // Over the stoop to it, before the hand closes on it.
        let slid = (donning.elapsed_s / (clip.duration_s() / 4.0)).min(1.0);
        transform.translation.x =
            donning.from_x + (donning.to_x - donning.from_x) * slid * slid * (3.0 - 2.0 * slid);
        let on_face_s = animations.don_mask.on_face_frame as f32 / clip.fps;
        if !donning.lit && donning.elapsed_s >= on_face_s {
            donning.lit = true;
            // The eye, at the front of the head.
            let eye = transform.translation.truncate()
                + Vec2::new(player.facing * 0.15, animations.body_height_h - 0.6) * H_WORLD_UNITS;
            lighting::flare(
                &mut commands,
                eye,
                &data.gameplay.lighting.lights.mask_on,
                None,
            );
        }
        if donning.elapsed_s >= clip.duration_s() {
            player.held_still = false;
            commands.entity(hero).remove::<(Donning, BareFace)>();
            session.way_open = true;
        }
    }
}

/// Draws the hero's clip from its bare-faced sheet while their face is bare,
/// and from its own otherwise. The two share their frames, so only the image
/// changes.
pub(super) fn show_the_face(
    sheets: Res<SpriteSheets>,
    mut players: Query<(&AnimatedSprite, &mut Sprite, Has<BareFace>), With<PlayerBody>>,
) {
    for (animation, mut sprite, bare) in &mut players {
        let bare_sheet = animation
            .sheet
            .strip_prefix("player_")
            .filter(|_| bare)
            .and_then(|clip| sheets.0.get(&format!("{BARE_PREFIX}{clip}")));
        let Some(sheet) = bare_sheet.or_else(|| sheets.0.get(&animation.sheet)) else {
            continue;
        };
        if sprite.image != sheet.image {
            sprite.image = sheet.image.clone();
        }
    }
}
