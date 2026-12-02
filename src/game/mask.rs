//! The hero's mask (`room_flow.hub.mask` of `config/gameplay.yaml`). A run
//! begins in the Hub bare-faced: the mask was left where the last run fell.
//! It lies on the Hub's `bonus` spot, carrying a scar for so many of the runs
//! that died. Standing in reach, the hero puts it on with Interact or a
//! click on the prompt. The `don` clip plays, the camera closing in and
//! specks of light gathering to the face; the eye catches in a flare that
//! holds the game still a moment, the specks burst off it, and the way on
//! opens. Until then the hero is drawn from the bare-faced sheets, dark, and
//! cannot dash; an Attack only plays the `fizzle` clip, a blow coming to
//! nothing. The mask calls the hero: specks of light drift from it into
//! them, thicker and quicker the nearer they come.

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
pub(crate) struct LyingMask {
    pub(crate) spot: Vec2,
}

/// A step of the mask going on, for what follows it (`audio.rs` scores it).
#[derive(Message, Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum MaskMoment {
    /// Taken up off the floor.
    TakenUp,
    /// Meeting the face: the eye catches and its light runs down the body.
    On,
    /// The clip over, the hero let go.
    Settled,
}

/// A speck of the mask's light on its way into the hero, kept aimed at them.
#[derive(Component)]
pub(super) struct DrawnIn;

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
            verb: "Put on",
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
    mut moments: MessageWriter<MaskMoment>,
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
    moments.write(MaskMoment::TakenUp);
    commands.entity(hero).insert(Donning {
        elapsed_s: 0.0,
        from_x: x,
        to_x: mask.spot.x - player.facing * in_front,
        lit: false,
    });
}

/// One of the mask's colours, at random.
fn mote_color(data: &GameData, random: &mut RandomState) -> Color {
    let colors = &data.gameplay.room_flow.hub.mask.mote_colors;
    colors
        .get(random.index(colors.len()))
        .map_or(Color::WHITE, |&color| Color::from(color))
}

/// Sends a speck of the mask's light from `from` to `to` (see
/// `motes::Mote::send`), in one of its colours and of one of its sizes, and
/// gives its entity.
fn send_speck(
    commands: &mut Commands,
    (data, random): (&GameData, &mut RandomState),
    way: (Vec2, Vec2),
    (turn, gathering): (f32, bool),
    life_s: f32,
) -> Entity {
    let mask = &data.gameplay.room_flow.hub.mask;
    let [least, most] = mask.mote_size_h;
    let size_h = least + (most - least) * random.roll();
    let flicker = random.roll() * std::f32::consts::TAU;
    let color = mote_color(data, random);
    let speck = motes::Mote::send(commands, way, turn, gathering, (0.0, life_s), color);
    commands
        .entity(speck)
        .insert(motes::Speck::new(size_h, flicker));
    speck
}

/// A swirl of `least` radians and up to `more` beyond, one way or the
/// other, at random.
fn swirl(random: &mut RandomState, least: f32, more: f32) -> f32 {
    let swirl = least + more * random.roll();
    if random.roll() < 0.5 { -swirl } else { swirl }
}

/// The mask calling the hero (`room_flow.hub.mask.call`): specks of its light
/// leave it and drift into them, a few from afar, thicker and quicker the
/// nearer they come. Each is kept aimed at the hero while it comes, and
/// those still on their way when the hero takes the mask up go on in.
pub(super) fn call_the_hero(
    mut commands: Commands,
    (time, data): (Res<Time>, Res<GameData>),
    mut random: ResMut<RandomState>,
    players: Query<&Transform, (With<PlayerBody>, With<BareFace>)>,
    masks: Query<&LyingMask>,
    mut drawn_in: Query<&mut motes::Mote, With<DrawnIn>>,
    mut owed: Local<f32>,
) {
    let Ok(hero) = players.single() else {
        return;
    };
    let middle = hero.translation.truncate();
    for mut mote in &mut drawn_in {
        mote.aim(middle);
    }
    let Ok(mask) = masks.single() else {
        *owed = 0.0;
        return;
    };
    let call = &data.gameplay.room_flow.hub.mask.call;
    let away_h = (middle - mask.spot).length() / H_WORLD_UNITS;
    let near = (1.0 - away_h / call.reach_h).clamp(0.0, 1.0);
    let near = near * near;
    let rate = call.motes_per_s[0] + (call.motes_per_s[1] - call.motes_per_s[0]) * near;
    let life_s = call.life_s[0] + (call.life_s[1] - call.life_s[0]) * near;
    *owed += rate * time.delta_secs();
    while *owed >= 1.0 {
        *owed -= 1.0;
        // Off the mask lying on the floor, from anywhere along it.
        let from = mask.spot
            + Vec2::new(random.roll() - 0.5, 0.05 + 0.2 * random.roll()) * 0.5 * H_WORLD_UNITS;
        let turn = swirl(&mut random, 0.4, 0.8);
        let life_s = life_s * (0.8 + 0.4 * random.roll());
        let speck = send_speck(
            &mut commands,
            (&data, &mut random),
            (from, middle),
            (turn, true),
            life_s,
        );
        commands.entity(speck).insert(DrawnIn);
    }
}

/// Attack with the face bare: the hero still means to strike, and the
/// `fizzle` clip plays, the fist's smoke coming apart. A blow begun on the
/// floor stops if the hero leaves it.
pub(super) fn strike_at_nothing(
    (data, keys, controls): (
        Res<GameData>,
        Res<ButtonInput<KeyCode>>,
        Res<ControlBindings>,
    ),
    mut sounds: ResMut<SoundQueue>,
    mut players: Query<&mut PlayerBody, BareHanded>,
) {
    let Ok(mut player) = players.single_mut() else {
        return;
    };
    let fizzling = player.action == Some(PlayerAction::Fizzle);
    if fizzling && !player.grounded {
        player.action = None;
        return;
    }
    let free = player
        .action
        .is_none_or(|action| action == PlayerAction::Land);
    if !controls.just_pressed(GameAction::Attack, &keys)
        || !player.grounded
        || !free
        || player.dying_s.is_some()
        || player.held_still
        || player.climbing.is_some()
    {
        return;
    }
    player.start_action(
        PlayerAction::Fizzle,
        data.player_animations.clips.fizzle.duration_s(),
    );
    sounds.push(SoundCue::MeleeMiss);
}

/// Plays the mask going on: the feet slide under it while the hero bends to
/// it and the camera closes in; the eye flares as it meets the face, the
/// game holding still a moment; and once the clip is over the hero has
/// their face back, is let go, and the way on opens.
pub(super) fn put_on_the_mask(
    mut commands: Commands,
    (time, data): (Res<Time>, Res<GameData>),
    (mut session, mut focus, mut sounds, mut random): (
        ResMut<RunSession>,
        ResMut<CameraFocus>,
        ResMut<SoundQueue>,
        ResMut<RandomState>,
    ),
    mut players: Query<(Entity, &mut PlayerBody, &mut Transform, &mut Donning)>,
    mut moments: MessageWriter<MaskMoment>,
    mut gathering: Local<f32>,
) {
    let animations = &data.player_animations;
    let clip = &animations.clips.don;
    let don = &data.gameplay.room_flow.hub.mask.don;
    for (hero, mut player, mut transform, mut donning) in &mut players {
        donning.elapsed_s += time.delta_secs();
        // Over the stoop to it, before the hand closes on it.
        let slid = (donning.elapsed_s / (clip.duration_s() / 4.0)).min(1.0);
        transform.translation.x =
            donning.from_x + (donning.to_x - donning.from_x) * slid * slid * (3.0 - 2.0 * slid);
        let on_face_s = animations.don_mask.on_face_frame as f32 / clip.fps;
        // The eye, at the front of the head.
        let eye = transform.translation.truncate()
            + Vec2::new(player.facing * 0.15, animations.body_height_h - 0.6) * H_WORLD_UNITS;
        // Closing in until the mask is on, and held there to the end:
        // `follow_camera` lets it go once nothing holds it.
        let closing = (donning.elapsed_s / on_face_s).min(1.0);
        let eased = closing * closing * (3.0 - 2.0 * closing);
        focus.hold(
            transform.translation.truncate() / H_WORLD_UNITS,
            1.0 + (don.zoom - 1.0) * eased,
            don.pull * eased,
        );
        // Specks swirling in to the face, more and more of them, until the
        // mask is on.
        if !donning.lit {
            *gathering += don.gather_motes_per_s * eased * time.delta_secs();
            let left_s = on_face_s - donning.elapsed_s;
            while *gathering >= 1.0 {
                *gathering -= 1.0;
                let life_s = (0.4 + 0.5 * random.roll()).min(left_s);
                if life_s < 0.08 {
                    continue;
                }
                let reach = don.gather_reach_h * (0.5 + 0.5 * random.roll()) * H_WORLD_UNITS;
                let from = eye + Vec2::from_angle(random.roll() * std::f32::consts::TAU) * reach;
                let turn = swirl(&mut random, 1.0, 1.5);
                send_speck(
                    &mut commands,
                    (&data, &mut random),
                    (from, eye),
                    (turn, true),
                    life_s,
                );
            }
        }
        if !donning.lit && donning.elapsed_s >= on_face_s {
            donning.lit = true;
            *gathering = 0.0;
            // The consecration: the specks burst off the face.
            for _ in 0..don.burst_motes {
                let reach = don.burst_reach_h * (0.3 + 0.7 * random.roll()) * H_WORLD_UNITS;
                let to = eye + Vec2::from_angle(random.roll() * std::f32::consts::TAU) * reach;
                let turn = swirl(&mut random, 0.0, 0.3);
                let life_s = 0.5 + 0.7 * random.roll();
                send_speck(
                    &mut commands,
                    (&data, &mut random),
                    (eye, to),
                    (turn, false),
                    life_s,
                );
            }
            commands.spawn(impact::Impact {
                freeze_s: don.freeze_s,
                shake_h: don.shake_h,
            });
            sounds.push(SoundCue::MaskOn);
            moments.write(MaskMoment::On);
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
            moments.write(MaskMoment::Settled);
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
