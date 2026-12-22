//! The stage a take is played on, set up the same way every time, and what
//! directs it: the act is asked of the game by the same means a fight would
//! ask it, never drawn by hand.

use super::*;
use crate::{
    data::{EnemySpawnConfig, Facing, RoomConfig, SpawnPosition, SpawnedEnemy},
    game::{
        combat::{
            Arriving, Blow, BlowSource, Burrowed, CombatProjectile, Hazard, LandingResources,
            MeleeEnemiesQuery, RainDrop, blow_of, land_the_blow, player_hurtbox,
        },
        hitbox_overlay::{HitboxOverlay, draw_hitbox_overlay},
        player::Thrown,
        world::{self as rooms, Rolled},
    },
};

/// The enemy on show.
#[derive(Component)]
pub(in crate::game) struct Shown;

/// Every take draws the same chances.
const SEED: u64 = 0x6166_7465_7277_6172;
/// The frame a blow, or the health a phase turns at, comes on: long enough in
/// to see the enemy stand first.
pub(super) const CUE: usize = 15;
/// How long the take goes on once the act is over.
pub(super) const TAIL: usize = 24;
/// The same for a death: what is left of the body has somewhere to fall.
const DEATH_TAIL: usize = 75;
/// An act that never comes is given up on after this long.
pub(super) const LONGEST: usize = 12 * 60;
/// Frames run between two takes at least: a message lasts two.
const LET_RUN_OUT: usize = 2;
/// Longer than any take: an attack that never comes round again.
pub(super) const NEVER_S: f32 = 1e6;
/// How far from the hero an enemy that attacks no one stands.
const APART_H: f32 = 3.5;
/// The span of the stage two bodies are stood in.
const STAGE_H: (f32, f32) = (4.5, 16.0);
/// How far from the walls of a boss's own arena they are.
const OFF_THE_WALLS_H: f32 = 3.0;

/// Reads the stage, opens what the gallery was asked for, and leaves the menu
/// for it. What the player has saved is only read from here on.
pub(super) fn open_the_gallery(world: &mut World) {
    world.insert_resource(PreferencesDir(None));
    let opened = world.resource_scope(|world, mut gallery: Mut<Gallery>| {
        let data = world.resource::<GameData>();
        let sheets = world.resource::<SpriteSheets>();
        let bank = world.resource::<audio::SoundBank>();
        let asked = gallery.asked.take().unwrap_or_default();
        let subject = gallery.subject.clone();
        gallery.cast(subject, data, sheets, bank);
        gallery.armor = asked.armor;
        if let Some(name) = &asked.act {
            let Some(named) = gallery.acts.iter().find(|named| named.name == *name) else {
                let names = gallery.acts.iter().map(|named| named.name.as_str());
                return Err(format!(
                    "{} has no {name:?}; it has: {}",
                    gallery.subject,
                    names.collect::<Vec<_>>().join(", ")
                ));
            };
            let act = named.act.clone();
            gallery.show(act);
        }
        if let Some(at_s) = asked.at_s {
            // Measured first, then gone to.
            gallery.seek = usize::try_from((at_s / FRAME_S).round() as i64).ok();
            gallery.playing = false;
        }
        Ok(())
    });
    if let Err(error) = opened {
        error!("{error}");
        world.write_message(bevy::app::AppExit::error());
    }
    // The interface of a run is drawn by a camera that draws nothing.
    let screen = world
        .query_filtered::<Entity, With<ScreenCamera>>()
        .single(world);
    if let Ok(screen) = screen {
        world
            .entity_mut(screen)
            .remove::<bevy::ui::IsDefaultUiCamera>();
    }
    world.spawn((
        Camera2d,
        Camera {
            is_active: false,
            ..default()
        },
        bevy::ui::IsDefaultUiCamera,
    ));
    world
        .resource_mut::<NextState<GameScreen>>()
        .set(GameScreen::Playing);
}

/// Only the act is heard.
pub(super) fn hush_the_music(
    mut commands: Commands,
    started: Query<(Entity, &audio::ManagedAudio), Added<audio::ManagedAudio>>,
) {
    for (entity, sound) in &started {
        if matches!(
            sound.class,
            audio::AudioClass::IntroMusic | audio::AudioClass::Music | audio::AudioClass::Ambience
        ) {
            commands.entity(entity).despawn();
        }
    }
}

/// Puts everything back as the take starts: the room, the hero, the enemy.
pub(super) fn set_the_stage(world: &mut World) {
    world.resource_mut::<Gallery>().muted = true;
    // Dressed before the frames let run, the dust given is not heard filling.
    let dressed = world.run_system_cached(hero::dress).is_ok();
    // What the last frames left under way (a blow holding the moment, a
    // message on its way) is let run out first: it would carry over.
    for frame in 0..30 {
        let playing = *world.resource::<State<GameScreen>>().get() == GameScreen::Playing;
        let held = world.resource::<Time<Virtual>>().is_paused()
            || world
                .query_filtered::<(), With<impact::Impact>>()
                .iter(world)
                .next()
                .is_some();
        if frame >= LET_RUN_OUT && playing && !held {
            break;
        }
        // Nothing of these frames is the take's.
        let at = std::mem::replace(&mut world.resource_mut::<Gallery>().track.at, usize::MAX);
        clock::run_a_frame(world, true);
        world.resource_mut::<Gallery>().track.at = at;
    }
    let ready = [
        dressed,
        world.run_system_cached(rooms::cleanup_room).is_ok(),
        world.run_system_cached(stop_the_recording).is_ok(),
        world
            .run_system_cached(camera::let_go_of_the_camera)
            .is_ok(),
        world.run_system_cached(lay_the_stage).is_ok(),
        world.run_system_cached(rooms::spawn_room).is_ok(),
        world.run_system_cached(cast_the_act).is_ok(),
        world.run_system_cached(cast_without_an_enemy).is_ok(),
    ];
    if ready.contains(&false) {
        error!("the gallery's stage could not be set");
    }
    let mut gallery = world.resource_mut::<Gallery>();
    gallery.reset = false;
    if gallery.live() {
        gallery.track = Track::default();
    }
    gallery.track.rewind();
}

fn stop_the_recording(mut commands: Commands, played: Query<Entity, With<sounds::Played>>) {
    for played in &played {
        commands.entity(played).despawn();
    }
}

/// The chapter an enemy is met in, its room put in place of the test room:
/// the stage, or a boss's own arena. A scenery is seen in its own rooms.
fn lay_the_stage(
    mut data: ResMut<GameData>,
    mut session: ResMut<RunSession>,
    mut random: ResMut<RandomState>,
    bank: Res<audio::SoundBank>,
    mut gallery: ResMut<Gallery>,
    mut stage: Local<Option<RoomConfig>>,
) {
    sounds::take_up(&mut gallery, &data, &bank);
    session.playtest.no_enemies = true;
    session.playtest.infinite_health = true;
    session.health = session.max_health;
    session.dust = 0.0;
    session.walked_in = false;
    session.room_cleared = false;
    session.way_open = false;
    random.0 = SEED;
    hero::equip(&gallery, &data, &mut session);
    if let (Subject::Scenery(place), Act::View(view)) = (&gallery.subject, &gallery.act) {
        // The Hub stands in no chapter: it takes the first one's mood.
        session.chapter_id = (*place).max(1);
        scenery::lay(&mut data, &mut session, *place, view);
        return;
    }
    let (chapter_id, boss) = gallery.subject.enemy().map_or((1, false), |enemy| {
        let chapter = chapter_of(&data, enemy);
        (chapter.chapter_id, chapter.boss == *enemy)
    });
    let arena = data
        .rooms
        .get(&RoomConfig::boss_room_id(chapter_id))
        .filter(|_| boss)
        .cloned();
    let room = arena.or_else(|| {
        if stage.is_none() {
            let path = data.asset_root.join("rooms/gallery.yaml");
            *stage = std::fs::read_to_string(path)
                .ok()
                .and_then(|text| yaml_serde::from_str(&text).ok());
        }
        stage.clone()
    });
    let Some(mut room) = room else {
        error!("rooms/gallery.yaml does not read as a room");
        return;
    };
    room.room_id = RoomConfig::TEST_ROOM_ID;
    room.enemy_spawns.clear();
    data.rooms.insert(room.room_id, room);

    session.room_id = RoomConfig::TEST_ROOM_ID;
    session.chapter_id = chapter_id;
}

/// Where a body is stood: its feet, and the way it looks.
struct Mark {
    at_h: Vec2,
    facing: Facing,
}

/// Stands `enemy` on its mark.
fn stand(
    commands: &mut Commands,
    (data, sheets): (&GameData, &SpriteSheets),
    enemy: &EnemyTypeId,
    armor: u8,
    arriving: bool,
    mark: Mark,
) -> Option<Entity> {
    let chapter = chapter_of(data, enemy);
    rooms::spawn_enemy(
        commands,
        &EnemySpawnConfig {
            enemy: SpawnedEnemy::TypeId(enemy.clone()),
            position_h: SpawnPosition {
                x_h: mark.at_h.x,
                y_h: mark.at_h.y,
            },
            facing: mark.facing,
            wave: 0,
        },
        Rolled {
            type_id: enemy,
            stronger: chapter
                .enemy_slots
                .iter()
                .any(|slot| slot.stronger == *enemy),
            chapter_id: chapter.chapter_id,
            armor,
            dark: chapter.blackout.as_ref(),
        },
        data,
        sheets,
        entrances::Arrival {
            arriving,
            delay_s: 0.0,
            style: chapter.enemy_entrance,
        },
        None,
    )
}

/// Takes away the entrance of a body that stands there already.
fn skip_the_entrance(entity: &mut EntityWorldMut) {
    if let Some(entrance) = entity.get::<entrances::EnemyEntrance>() {
        let scale = entrance.base_scale;
        entity.remove::<entrances::EnemyEntrance>();
        if let Some(mut transform) = entity.get_mut::<Transform>() {
            transform.scale = scale;
        }
    }
}

/// Stands the hero where their act starts, and a body to strike before them
/// if the act lands on one. Scenery and sounds are shown without them.
fn cast_without_an_enemy(
    mut commands: Commands,
    (data, sheets): (Res<GameData>, Res<SpriteSheets>),
    mut gallery: ResMut<Gallery>,
    mut heroes: Query<(Entity, &mut Transform, &mut PlayerBody)>,
) {
    let Some(room) = data.rooms.get(&RoomConfig::TEST_ROOM_ID) else {
        return;
    };
    let floor_h = room.spawn().y_h;
    match gallery.subject {
        Subject::Enemy(_) => {}
        Subject::Hero(_) => {
            let (feet_h, facing) = match gallery.act {
                Act::Move(shown) => shown.starts(floor_h),
                _ => (Vec2::new(10.0, floor_h), 1.0),
            };
            gallery.middle_h = Vec2::new(feet_h.x + facing, floor_h + 1.0);
            for (_, mut transform, mut hero) in &mut heroes {
                let at = (feet_h + Vec2::Y * 0.5) * H_WORLD_UNITS;
                transform.translation.x = at.x;
                transform.translation.y = at.y;
                hero.facing = facing;
                hero.grounded = feet_h.y <= floor_h;
            }
            let apart_h = match gallery.act {
                Act::Move(shown) => shown.target_h(),
                Act::Fight(_) => Some(3.0),
                _ => None,
            };
            if let Some(apart_h) = apart_h
                && let Some(dummy) = stand(
                    &mut commands,
                    (&data, &sheets),
                    data.chapter(1).enemy_on(crate::data::EnemySlot::Regular(0)),
                    0,
                    false,
                    Mark {
                        at_h: Vec2::new(feet_h.x + apart_h, floor_h),
                        facing: Facing::Left,
                    },
                )
            {
                commands
                    .entity(dummy)
                    .queue(move |mut entity: EntityWorldMut| {
                        if let Some(mut body) = entity.get_mut::<EnemyBody>() {
                            hero::ready_the_dummy(&mut body);
                        }
                        skip_the_entrance(&mut entity);
                    });
            }
        }
        Subject::Scenery(_) | Subject::Sounds => {
            for (hero, ..) in &heroes {
                commands.entity(hero).despawn();
            }
            gallery.middle_h = Vec2::new(10.25, floor_h + 2.0);
            if let Some(wave) = &gallery.wave {
                // Between the panels, the right one being the wider.
                let between_h = gallery.middle_h - Vec2::X * 0.45;
                sounds::draw_the_wave(&mut commands, wave, between_h);
            }
        }
    }
}

/// Stands the enemy and the hero where the act wants them, and readies it.
fn cast_the_act(
    mut commands: Commands,
    data: Res<GameData>,
    sheets: Res<SpriteSheets>,
    mut gallery: ResMut<Gallery>,
    mut heroes: Query<(&mut Transform, &mut PlayerBody)>,
) {
    let Some(type_id) = gallery.subject.enemy().cloned() else {
        return;
    };
    let Some(profile) = data.enemies.types.get(&type_id) else {
        return;
    };
    let Some(room) = data.rooms.get(&RoomConfig::TEST_ROOM_ID) else {
        return;
    };
    let written = acts::attacks(profile);
    let apart_h = match &gallery.act {
        Act::Attack(index) => written.get(*index).map_or(APART_H, |attack| {
            let reach_h = attack
                .start_range_h
                .or(attack.hitbox_h.map(|hitbox| hitbox.right()))
                .or(profile.preferred_distance_h)
                .unwrap_or(APART_H);
            (0.9 * reach_h).max(attack.min_range_h + 0.3).max(0.6)
        }),
        Act::Hurt | Act::Die => 0.9,
        Act::Fight(_) => 6.0,
        _ => APART_H,
    };
    let boss = profile.category() == "boss";
    let (left_h, right_h) = if boss {
        (OFF_THE_WALLS_H, room.size.width_h - OFF_THE_WALLS_H)
    } else {
        STAGE_H
    };
    // The two stand about the middle; one that drops from an underside is
    // given its mark under the ledge.
    let middle_h = f32::midpoint(left_h, right_h);
    let (hero_h, enemy_h) =
        if profile.ambush.is_some() && !matches!(gallery.act, Act::Hurt | Act::Die) {
            (right_h - 1.0, right_h - 1.0 - apart_h.min(4.0))
        } else {
            (
                (middle_h - apart_h / 2.0).max(left_h),
                (middle_h + apart_h / 2.0).min(right_h),
            )
        };
    let floor_h = room.spawn().y_h;
    gallery.middle_h = Vec2::new(f32::midpoint(hero_h, enemy_h), floor_h + 1.0);
    for (mut transform, mut hero) in &mut heroes {
        transform.translation.x = hero_h * H_WORLD_UNITS;
        transform.translation.y = (floor_h + 0.5) * H_WORLD_UNITS;
        hero.facing = (enemy_h - hero_h).signum();
        hero.grounded = true;
    }
    let spawned = stand(
        &mut commands,
        (&data, &sheets),
        &type_id,
        gallery.armor,
        gallery.act == Act::Appear,
        Mark {
            at_h: Vec2::new(enemy_h, floor_h),
            facing: if hero_h <= enemy_h {
                Facing::Left
            } else {
                Facing::Right
            },
        },
    );
    let Some(enemy) = spawned else {
        return;
    };
    let act = gallery.act.clone();
    commands.entity(enemy).insert(Shown);
    commands
        .entity(enemy)
        .queue(move |mut entity: EntityWorldMut| {
            if let Some(mut body) = entity.get_mut::<EnemyBody>() {
                ready(&mut body, &act);
            }
            if act != Act::Appear {
                skip_the_entrance(&mut entity);
            }
        });
}

/// Readies `body` for `act`.
fn ready(body: &mut EnemyBody, act: &Act) {
    match act {
        Act::Attack(index) => {
            // The phase it is thrown in, if it keeps to one.
            let phase = body
                .cycles
                .iter()
                .position(|cycle| cycle.contains(index))
                .unwrap_or(0);
            start_in(body, phase);
            for cycle in &mut body.cycles {
                *cycle = vec![*index];
            }
            body.engaged = true;
        }
        Act::Fight(phase) => start_in(body, *phase),
        Act::Clip(_) => {
            // No one behind it: it neither thinks nor hides.
            body.behavior = String::from("training");
            body.lurk = None;
            body.lurking = false;
            body.intangible = false;
            body.shell = None;
        }
        _ => body.attack_cooldown = NEVER_S,
    }
}

/// Wounds `body` as far as `phase`, already turned into it.
fn start_in(body: &mut EnemyBody, phase: usize) {
    if let Some((threshold, _)) = phase
        .checked_sub(1)
        .and_then(|turned| body.phases.get(turned))
    {
        body.health = body.max_health * threshold;
        body.phases_announced = phase;
    }
}

/// Follows the frame just played: writes it down, cues what the act needs,
/// and tells when it is over.
pub(super) fn direct(world: &mut World) {
    let mut noted = true;
    if matches!(world.resource::<Gallery>().subject, Subject::Hero(_)) {
        noted = world.run_system_cached(hero::hold_the_clip).is_ok();
    }
    noted &= world.run_system_cached(track::note).is_ok();
    let cued = match world.resource::<Gallery>().subject {
        Subject::Enemy(_) => {
            world.run_system_cached(cue_the_act).is_ok()
                && world.run_system_cached(strike_the_blow).is_ok()
        }
        Subject::Hero(_) => world.run_system_cached(hero::cue_the_hero).is_ok(),
        Subject::Scenery(_) => world.run_system_cached(scenery::cue_the_view).is_ok(),
        Subject::Sounds => world.run_system_cached(sounds::play_the_recording).is_ok(),
    };
    if !(noted && cued) {
        error!("the gallery's take could not be directed");
    }
}

/// What an attack leaves in the room, which the take waits out.
type Left<'w, 's> = Query<'w, 's, (), Or<(With<CombatProjectile>, With<Hazard>, With<RainDrop>)>>;

fn cue_the_act(
    mut gallery: ResMut<Gallery>,
    sheets: Res<SpriteSheets>,
    mut enemies: Query<
        (
            &mut EnemyBody,
            &mut Sprite,
            &mut AnimatedSprite,
            Has<Arriving>,
        ),
        With<Shown>,
    >,
    thrown: Left,
    (mut begun, mut over): (Local<bool>, Local<Option<usize>>),
) {
    let at = gallery.track.at;
    if at <= 1 {
        (*begun, *over) = (false, None);
    }
    let shown = enemies.iter_mut().next();
    let mut finished = false;
    match (&gallery.act, shown) {
        // Fallen and gone from the room.
        (_, None) => finished = true,
        // A body going is waited out until it has gone.
        (Act::Fight(_) | Act::Die, Some(_)) => {}
        (Act::Attack(index), Some((mut body, ..))) => {
            let throwing = body.windup_remaining > 0.0;
            if throwing && body.active_attack == *index {
                *begun = true;
            }
            if *begun {
                body.attack_cooldown = NEVER_S;
            }
            finished = *begun
                && !throwing
                && body.stance.is_none()
                && body.combo_hit_pending.is_none()
                && body.jump.is_none()
                && body.grounded
                && body.burrowed != Burrowed::Digging
                && thrown.is_empty();
        }
        (Act::Appear, Some((.., arriving))) => finished = !arriving && at > 1,
        (Act::Hurt, Some((body, ..))) => {
            finished = at > CUE + 2 && body.hurt_timer == 0.0 && body.stance.is_none();
        }
        (Act::Turn(phase), Some((mut body, ..))) => {
            if at == CUE
                && let Some((threshold, _)) = phase
                    .checked_sub(1)
                    .and_then(|turned| body.phases.get(turned).copied())
            {
                // Turned into those before it already.
                body.phases_announced = phase - 1;
                body.engaged = true;
                body.health = body.max_health * threshold;
            }
            finished = at > CUE + 2 && body.phase_shift_s.is_none() && body.stance.is_none();
        }
        (Act::Clip(clip), Some((body, mut sprite, mut animation, _))) => {
            if at == 1 {
                combat::set_enemy_animation(
                    &mut sprite,
                    &mut animation,
                    &sheets,
                    &body.type_id,
                    clip,
                );
                animation.looping = true;
                animation.hold_frame(&mut sprite, 0);
            }
            // Once through, no more, no less.
            let clip_s = animation.frames as f32 * animation.timer.duration().as_secs_f32();
            let clip_frames = usize::try_from((clip_s / FRAME_S).round() as i64).unwrap_or(1);
            if gallery.track.length.is_none() && at > clip_frames {
                gallery.track.length = Some(clip_frames.max(1));
            }
            return;
        }
        // Not an enemy's.
        (Act::Move(_) | Act::View(_) | Act::Sound(..), Some(_)) => finished = true,
    }
    if finished {
        over.get_or_insert(at);
    }
    let tail = if matches!(gallery.act, Act::Die | Act::Fight(_)) {
        DEATH_TAIL
    } else {
        TAIL
    };
    if gallery.track.length.is_none()
        && (over.is_some_and(|over| at >= over + tail) || !gallery.live() && at >= LONGEST)
    {
        gallery.track.length = Some(at);
    }
}

/// The hero's own first blow, landed where the enemy stands.
fn strike_the_blow(
    (mut commands, gallery): (Commands, Res<Gallery>),
    (data, sheets): (Res<GameData>, Res<SpriteSheets>),
    (mut session, mut random, mut sounds): (
        ResMut<RunSession>,
        ResMut<RandomState>,
        ResMut<SoundQueue>,
    ),
    mut players: Query<(&Transform, &mut PlayerBody), Without<EnemyBody>>,
    mut enemies: MeleeEnemiesQuery,
) {
    let lethal = gallery.act == Act::Die;
    if gallery.track.at != CUE || !(lethal || gallery.act == Act::Hurt) {
        return;
    }
    let Ok((transform, mut player)) = players.single_mut() else {
        return;
    };
    let first = Thrown::Attack {
        air: false,
        step: 0,
    };
    let weapon = data.weapon(session.weapon.as_ref());
    let Some((mut damage, flinch_s, armor_break)) =
        blow_of(weapon, first).map(|blow| (blow.damage, blow.flinch_s, blow.armor_break))
    else {
        return;
    };
    for (_, mut body, ..) in &mut enemies {
        // Whatever would turn the blow aside is let down for it.
        body.intangible = false;
        body.lurking = false;
        body.shell = None;
        body.front_guard = None;
        if lethal {
            body.armor = 0;
            // A boss is felled from the health it has: any less, and it would
            // be in another phase, with that phase's guard up.
            if body.phases.is_empty() {
                body.health = body.health.min(damage);
            } else {
                damage = damage.max(body.max_health);
            }
        }
    }
    let area = player_hurtbox(transform.translation, &data);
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
            area: area.inflate(4.0 * H_WORLD_UNITS),
            from_x: transform.translation.x,
            source: BlowSource::Attack {
                step: 0,
                last: false,
            },
            damage,
            flinch_s,
            target: None,
            boost: 1.0,
            armor_break,
        },
        &mut enemies,
    );
}

/// How near the edge of the view the enemy may come before it moves, as a
/// share of the view.
const KEPT_IN: Vec2 = Vec2::new(0.24, 0.3);

/// What a scenery gone over is seen at, by turns.
const WIDE_ZOOMS: [f32; 3] = [1.0, 2.0, 3.0];

/// How much of a zoom a boss is seen at, being larger.
const BOSS_ZOOM: f32 = 0.7;

/// The share of the view the bar along its foot covers.
const UNDER_THE_BAR: f32 = 0.12;

/// The enemy on show, apart from the camera.
type OnStage = (With<Shown>, Without<RoomCamera>);

/// The hero, apart from the camera and from any enemy.
type HeroOnStage = (With<PlayerBody>, Without<EnemyBody>, Without<RoomCamera>);

/// Stands the camera where the two bodies start, and moves it only as far as
/// the subject would leave the view: what moves on screen is what moved. Over
/// a scenery it goes by itself.
pub(super) fn frame_the_act(
    (gallery, data, focus): (Res<Gallery>, Res<GameData>, Res<CameraFocus>),
    enemies: Query<(&EnemyBody, &Transform), OnStage>,
    heroes: Query<&Transform, HeroOnStage>,
    mut cameras: Query<(&mut Transform, &mut Projection, &RoomCamera, &impact::Shake)>,
) {
    let Ok((mut transform, mut projection, room, shake)) = cameras.single_mut() else {
        return;
    };
    let boss = data
        .enemies
        .types
        .get(gallery.subject.enemy().map_or("", |enemy| &**enemy))
        .is_some_and(|profile| profile.category() == "boss");
    let share = if boss { BOSS_ZOOM } else { 1.0 };
    let view = match (&gallery.subject, &gallery.act) {
        (Subject::Scenery(place), Act::View(view)) => Some((*place, view)),
        _ => None,
    };
    // What is gone over is seen as the game sees it, to begin with.
    let zooms = if view.is_some_and(|(_, view)| scenery::goes_over(view)) {
        WIDE_ZOOMS
    } else {
        ZOOMS
    };
    let zoom = zooms
        .get(gallery.zoom)
        .map_or(1.0, |zoom| (zoom * share).max(1.0) * focus.zoom);
    let view_h = Vec2::new(
        data.gameplay.viewport_width_h(),
        data.gameplay.viewport.height_h,
    ) / zoom;
    let mut center_h = gallery.middle_h;
    let followed_h = match gallery.subject {
        Subject::Enemy(_) => enemies
            .iter()
            .next()
            .map(|(enemy, at)| enemy.hurtbox(at).center() / H_WORLD_UNITS),
        Subject::Hero(_) => heroes
            .iter()
            .next()
            .map(|at| at.translation.truncate() / H_WORLD_UNITS),
        Subject::Scenery(_) | Subject::Sounds => None,
    };
    if let Some(followed_h) = followed_h {
        let slack_h = view_h * (Vec2::splat(0.5) - KEPT_IN);
        center_h = center_h.clamp(followed_h - slack_h, followed_h + slack_h);
    }
    if let Some((place, view)) = view {
        center_h = scenery::center_h(&data, place, view, gallery.track.at);
    }
    let mut stood_h = match view {
        // Past the room's wall, the way out goes on.
        Some((_, View::Gate)) => center_h,
        _ => room.clamp_center_h_at(center_h, &data.gameplay, zoom),
    };
    // The bar covers the foot of the view, so the view may go on under the
    // room by as much: the feet stay clear of it.
    let barred = !gallery.bare && gallery.shots.as_ref().is_none_or(|shots| shots.panels);
    if barred {
        let lowest_h = view_h.y * (0.5 - UNDER_THE_BAR);
        stood_h.y = center_h.y.clamp(lowest_h, stood_h.y.max(lowest_h));
    }
    let center = (stood_h + shake.offset_h) * H_WORLD_UNITS;
    transform.translation.x = center.x;
    transform.translation.y = center.y;
    if let Projection::Orthographic(orthographic) = &mut *projection {
        orthographic.scale = 1.0 / zoom;
    }
}

/// Outlines what hits and what is hit, whether the take plays or stands.
pub(super) fn draw_the_hitboxes(world: &mut World) {
    if !world.resource::<Gallery>().hitboxes {
        return;
    }
    world.resource_mut::<HitboxOverlay>().visible = true;
    if world.run_system_cached(draw_hitbox_overlay).is_err() {
        error!("the hitboxes could not be drawn");
    }
    world.resource_mut::<HitboxOverlay>().visible = false;
}
