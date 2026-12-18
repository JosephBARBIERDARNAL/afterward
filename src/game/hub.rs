//! The Hub, room 0: where every run begins and death leads back to. It holds
//! no enemies, so what keeps it alive is laid here as it opens
//! (`room_flow.hub`): faint echoes of the hero, one for each run that died,
//! each on one of the room's `echo_spots` drawn at random, standing about
//! and now and then coming apart to form again elsewhere.

use super::*;
use crate::data::SpawnPosition;
use bevy::sprite::Anchor;

/// A faint copy of the hero, standing for a run that died, its face bare.
#[derive(Component)]
pub(super) struct Echo {
    /// The spot of the Hub's `echo_spots` it stands on.
    spot: usize,
    stance: EchoStance,
    /// Seconds since it was laid, which its breathing is paced by.
    clock_s: f32,
    /// Where in its breath it started, so the echoes never breathe as one.
    phase: f32,
    /// Its own draws, so the Hub's echoes never shift the run's.
    random: RandomState,
}

enum EchoStance {
    Standing {
        left_s: f32,
    },
    /// Coming apart, then forming on its new spot.
    Fading {
        left_s: f32,
    },
    Forming {
        left_s: f32,
    },
}

/// The hero laid in the Hub, in a run or in the editor.
#[derive(Component)]
pub(super) struct HubHero;

const IDLE: &str = "player_idle";
const DISSOLVE: &str = "player_dissolve";
const MATERIALIZE: &str = "player_materialize";
/// Just behind the hero.
const ECHO_Z: f32 = 3.9;
/// The echoes are the hero's smoke gone cold: its own sheets, drawn paler.
const ECHO_TINT: (f32, f32, f32) = (0.78, 0.74, 1.0);

/// What laying the Hub out reads.
#[derive(SystemParam)]
pub(super) struct HubParts<'w> {
    data: Res<'w, GameData>,
    save: Res<'w, PlayerSave>,
    sheets: Res<'w, SpriteSheets>,
    random: ResMut<'w, RandomState>,
}

/// As the Hub opens (its hero laid), stands its echoes.
pub(super) fn wake_the_hub(
    mut commands: Commands,
    parts: HubParts,
    opened: Query<(), (Added<PlayerBody>, With<HubHero>)>,
) {
    let HubParts {
        data,
        save,
        sheets,
        mut random,
    } = parts;
    if opened.is_empty() {
        return;
    }
    let hub = &data.gameplay.room_flow.hub;
    let slot = save.slot();

    let echoes = &hub.echoes;
    let Some(idle) = sheets.0.get(IDLE) else {
        return;
    };
    let animations = &data.player_animations;
    let size =
        idle.frame_size * animations.body_height_h * H_WORLD_UNITS / animations.body_height_px;
    let px_per_h = animations.body_height_px / animations.body_height_h;
    let anchor = Anchor(Vec2::new(
        0.0,
        (idle.frame_size.y - animations.feet_row_px + px_per_h / 2.0) / idle.frame_size.y - 0.5,
    ));
    let spots = data
        .rooms
        .get(&RoomConfig::HUB_ID)
        .map_or(&[][..], |room| &room.echo_spots);
    // One echo for each run that died, as long as there are spots for them,
    // each on one drawn at random among those still free.
    let deaths = usize::try_from(slot.deaths).unwrap_or(usize::MAX);
    let mut free = (0..spots.len()).collect::<Vec<_>>();
    for _ in 0..deaths.min(spots.len()) {
        let spot = free.swap_remove(random.index(free.len()));
        let Some(&at) = spots.get(spot) else {
            continue;
        };
        let mut own = RandomState(random.next_u64().max(1));
        let mut sprite = Sprite::from_atlas_image(
            idle.image.clone(),
            TextureAtlas {
                layout: idle.layout.clone(),
                index: own.index(idle.frames),
            },
        );
        sprite.custom_size = Some(size);
        sprite.flip_x = own.roll() < 0.5;
        let left_s = own.roll() * echoes.linger_s[1];
        commands.spawn((
            sprite,
            anchor,
            Transform::from_translation(echo_at(at)),
            AnimatedSprite {
                sheet: IDLE.to_owned(),
                frame: 0,
                frames: idle.frames,
                timer: Timer::from_seconds(1.0 / idle.fps, TimerMode::Repeating),
                looping: true,
            },
            Echo {
                spot,
                stance: EchoStance::Standing { left_s },
                clock_s: 0.0,
                phase: own.roll(),
                random: own,
            },
            RoomEntity,
        ));
    }
}

/// Breathes the echoes, and now and then has one come apart and form again
/// on a spot none of the others stands on.
pub(super) fn stir_the_echoes(
    time: Res<Time>,
    data: Res<GameData>,
    sheets: Res<SpriteSheets>,
    mut echoes: Query<(&mut Echo, &mut Sprite, &mut AnimatedSprite, &mut Transform)>,
) {
    let config = &data.gameplay.room_flow.hub.echoes;
    let spots = data
        .rooms
        .get(&RoomConfig::HUB_ID)
        .map_or(&[][..], |room| &room.echo_spots);
    let clip_s = |key: &str| {
        sheets
            .0
            .get(key)
            .map_or(0.0, |sheet| sheet.frames as f32 / sheet.fps)
    };
    let mut taken = echoes
        .iter()
        .map(|(echo, ..)| echo.spot)
        .collect::<Vec<_>>();
    let delta_s = time.delta_secs();
    for (mut echo, mut sprite, mut animation, mut transform) in &mut echoes {
        echo.clock_s += delta_s;
        let breath = (std::f32::consts::TAU * (echo.clock_s / config.breathe_s + echo.phase)).sin();
        let mut alpha = config.opacity;
        let random_spot = |random: &mut RandomState, taken: &[usize]| {
            let free = (0..spots.len())
                .filter(|spot| !taken.contains(spot))
                .collect::<Vec<_>>();
            free.get(random.index(free.len().max(1))).copied()
        };
        echo.stance = match echo.stance {
            EchoStance::Standing { left_s } if left_s > delta_s => {
                alpha *= 0.8 + 0.2 * breath;
                EchoStance::Standing {
                    left_s: left_s - delta_s,
                }
            }
            EchoStance::Standing { .. } => {
                sprites::set_animation(&mut sprite, &mut animation, &sheets, DISSOLVE, false);
                EchoStance::Fading {
                    left_s: clip_s(DISSOLVE),
                }
            }
            EchoStance::Fading { left_s } if left_s > delta_s => EchoStance::Fading {
                left_s: left_s - delta_s,
            },
            EchoStance::Fading { .. } => {
                let echo = &mut *echo;
                if let Some(spot) = random_spot(&mut echo.random, &taken) {
                    taken.retain(|other| *other != echo.spot);
                    taken.push(spot);
                    echo.spot = spot;
                }
                if let Some(&at) = spots.get(echo.spot) {
                    transform.translation = echo_at(at);
                }
                sprite.flip_x = echo.random.roll() < 0.5;
                sprites::set_animation(&mut sprite, &mut animation, &sheets, MATERIALIZE, false);
                EchoStance::Forming {
                    left_s: clip_s(MATERIALIZE),
                }
            }
            EchoStance::Forming { left_s } if left_s > delta_s => EchoStance::Forming {
                left_s: left_s - delta_s,
            },
            EchoStance::Forming { .. } => {
                sprites::set_animation(&mut sprite, &mut animation, &sheets, IDLE, true);
                let [shortest, longest] = config.linger_s;
                EchoStance::Standing {
                    left_s: shortest + echo.random.roll() * (longest - shortest),
                }
            }
        };
        let (red, green, blue) = ECHO_TINT;
        sprite.color = Color::srgba(red, green, blue, alpha);
    }
}

/// Where an echo standing on `spot` is drawn: its body's middle, half an H
/// over the floor.
fn echo_at(spot: SpawnPosition) -> Vec3 {
    Vec3::new(
        spot.x_h * H_WORLD_UNITS,
        (spot.y_h + 0.5) * H_WORLD_UNITS,
        ECHO_Z,
    )
}
