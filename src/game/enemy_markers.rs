//! Rings on the edge of the screen pointing at the enemies of the wave being
//! fought that stand out of view, each showing the head of the one it stands
//! for (`head_px` of its type) and pinned where the line from the middle of
//! the screen to that enemy leaves it.
//!
//! A ring is pixel art (`art/ui/enemy_marker.typ`) with an arrowhead on its
//! rim (`art/ui/enemy_pointer.typ`), both tinted: red for a bare body, amber
//! while it still wears armor, and in the colors of the chapter's own
//! colorway. It lights up over a short flash each time its enemy winds an
//! attack up, which off the screen is the only warning of the blow. A marker
//! pops as it appears and fades as it goes. In between it keeps still: it
//! follows its enemy on a slack leash (`hold_px`), easing after it rather
//! than snapping to it, so an enemy pacing or hopping, the camera trailing
//! the hero, and the camera's shake leave it where it stands. It stands
//! smaller and fainter the further past the edge its enemy is, so a glance says how near the fight has come.
//! Markers that would pile up off one corner are turned apart along the rim.
//!
//! Tuned from `enemy_markers:` of `config/gameplay.yaml`, and turned off in
//! the Gameplay section of the settings.

use super::*;
use crate::data::{Colorway, EnemyMarkersConfig};
use std::collections::HashMap;

/// The ring, frame 0 plain and frame 1 armored, and the arrowhead on its rim.
const RING_SHEET: &str = "enemy_marker";
const POINTER_SHEET: &str = "enemy_pointer";
/// The frame of the ring sheet an armored body's marker wears.
const ARMORED_FRAME: usize = 1;
/// The ring art's side, and how far out of its middle the rim reaches: the
/// sizes below are read off `art/ui/enemy_marker.typ` and scale with
/// `diameter_px`.
const RING_ART_PX: f32 = 27.0;
const RIM_ART_PX: f32 = 10.5;
/// The disc behind the head, a little wider than the rim's clear hole so its
/// round edge tucks under the rim.
const DISC_ART_PX: f32 = 15.0;
/// The head itself, leaving a ring of the disc showing round it.
const HEAD_ART_PX: f32 = 12.0;
/// How far past the rim the arrowhead's middle stands, as a share of its own
/// width, so that its back sits on the rim and all of it shows.
const POINTER_OUT: f32 = 0.45;
/// How many passes turn markers lying on top of each other apart. Each pass
/// moves every overlapping pair, so a few settle a whole corner.
const SPREAD_PASSES: usize = 4;

/// A marker, the enemy it points at, the parts it is drawn from, and where
/// it has eased to. It keeps what its enemy last looked like so that it can
/// still be drawn over the frames it fades away on, once that enemy is gone.
#[derive(Component)]
pub(super) struct EnemyMarker {
    pub(super) enemy: Entity,
    pub(super) ring: Entity,
    pointer: Entity,
    disc: Entity,
    head: Entity,
    /// Where the marker's middle stands, eased toward `anchor`.
    spot: Vec2,
    /// Where the marker is headed: the spot on the rim its enemy asks for,
    /// held still until that spot has wandered `hold_px` away, then dragged
    /// along behind it at that distance.
    anchor: Vec2,
    /// The way the arrowhead points, eased toward the anchor's direction.
    aim: Rot2,
    /// How far out the marker is: it pops up to 1 as it appears and falls
    /// back to 0 once `leaving`, when it despawns.
    show: f32,
    /// Set the frame its enemy comes back into view or goes down.
    pub(super) leaving: bool,
    /// What is left of the flash struck as its enemy winds an attack up.
    flash: f32,
    /// Whether that enemy was winding up last frame, so one wind-up strikes
    /// one flash.
    winding: bool,
    /// How far past the edge of the view its enemy last stood, in H.
    beyond_h: f32,
    armored: bool,
    facing_left: bool,
    /// The frame of the idle sheet the head is cropped from.
    frame: usize,
}

/// What a marker's enemy looks like this frame.
struct Marked {
    /// Which way out of the middle of the screen it lies, in UI pixels.
    toward: Vec2,
    /// Where that direction leaves the box the rings keep inside.
    spot: Vec2,
    beyond_h: f32,
    facing_left: bool,
    armored: bool,
    winding: bool,
    frame: usize,
}

/// How a marker is drawn this frame, worked out from what it holds.
struct MarkerLook {
    scale: f32,
    /// The ring and its arrowhead.
    rim: Color,
    /// The disc behind the head.
    fill: Color,
    /// The head, white but for the fade it shares with the rest.
    head: Color,
    ring_frame: usize,
}

/// The enemies of the wave, as a marker reads them.
type MarkedEnemies<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static EnemyBody,
        &'static Transform,
        &'static Sprite,
        &'static AnimatedSprite,
    ),
    Without<RoomCamera>,
>;

/// Spawns a marker for each enemy of the wave that has left the view, moves
/// it along the edge as the enemy or the camera moves, and takes it away once
/// the enemy is back in view, down, or the markers are turned off.
#[derive(SystemParam)]
pub(super) struct MarkerResources<'w, 's> {
    time: Res<'w, Time>,
    screen: Res<'w, State<GameScreen>>,
    /// The camera drawing the interface, whose view the markers stand in.
    screen_camera: Query<'w, 's, &'static Camera, With<ScreenCamera>>,
    camera: Query<'w, 's, (&'static Transform, Option<&'static impact::Shake>), With<RoomCamera>>,
    enemies: MarkedEnemies<'w, 's>,
    settings: Res<'w, PlayerSettings>,
    data: Res<'w, GameData>,
    sheets: Res<'w, SpriteSheets>,
    ui_scale: Res<'w, UiScale>,
    /// The run being played, for the chapter whose colors the rings take. A
    /// room shot or the menus have none.
    session: Option<Res<'w, RunSession>>,
}

pub(super) fn update_enemy_markers(
    mut commands: Commands,
    resources: MarkerResources,
    mut markers: Query<(Entity, &mut EnemyMarker, &mut Node, &mut UiTransform)>,
    mut pointers: Query<(&mut Node, &mut UiTransform), Without<EnemyMarker>>,
    mut images: Query<&mut ImageNode>,
    mut discs: Query<&mut BackgroundColor>,
) {
    let MarkerResources {
        time,
        screen,
        screen_camera,
        camera,
        enemies,
        settings,
        data,
        sheets,
        ui_scale,
        session,
    } = resources;
    let config = &data.gameplay.enemy_markers;
    let radius = config.diameter_px / 2.0;
    let delta = time.delta_secs();
    // The chapter's art is redrawn in its colorway, and so are its markers.
    let colorway = session
        .as_deref()
        .and_then(|run| data.chapters.get(&run.chapter_id))
        .and_then(|chapter| chapter.look.colorway.as_ref())
        .and_then(|id| data.colorways.colorways.get(id));

    let mut out_of_view: HashMap<Entity, Marked> = HashMap::new();
    // The middle of the screen, which every spot on the rim lies around.
    let mut middle = Vec2::ZERO;
    if settings.enemy_markers
        && *screen.get() == GameScreen::Playing
        && let Ok((camera_transform, shake)) = camera.single()
    {
        // Where the camera stands without its shake, which the markers sit
        // out rather than trembling along the rim.
        let camera_at = camera_transform.translation.truncate()
            - shake.map_or(Vec2::ZERO, |shake| shake.offset_h) * H_WORLD_UNITS;
        // The view is the fixed 20 by 11.25 H around the camera, whatever the
        // window; a headless game has no screen, and its world units stand in
        // for the pixels.
        let world_view = Vec2::new(
            data.gameplay.viewport_width_h(),
            data.gameplay.viewport.height_h,
        ) * H_WORLD_UNITS;
        // The interface's own pixels, which `UiScale` makes fewer than the
        // window's.
        let view = screen_camera
            .single()
            .ok()
            .and_then(Camera::logical_viewport_size)
            .map_or(world_view, |view| view / ui_scale.0.max(f32::EPSILON));
        let pixels_per_unit = view / world_view;
        middle = view / 2.0;
        // The ring's middle keeps this far inside each edge.
        let reach = (middle - Vec2::splat(config.edge_margin_px + radius)).max(Vec2::ZERO);
        let mut marked = Vec::new();
        for (entity, enemy, transform, sprite, animated) in &enemies {
            // One faded out of the room (walking off a fallen player) is
            // pointed at no more.
            if enemy.health <= 0.0 || enemy.training() || sprite.color.alpha() <= 0.05 {
                continue;
            }
            let offset = transform.translation.truncate() - camera_at;
            let past = (offset.abs() - world_view / 2.0).max(Vec2::ZERO);
            if past.cmple(Vec2::ZERO).all() {
                continue;
            }
            marked.push((
                entity,
                Marked {
                    // UI y runs down.
                    toward: Vec2::new(offset.x, -offset.y) * pixels_per_unit,
                    spot: Vec2::ZERO,
                    beyond_h: past.length() / H_WORLD_UNITS,
                    facing_left: sprite.flip_x,
                    armored: enemy.armor > 0,
                    winding: enemy.windup_remaining > 0.0,
                    // The head is cut from the first idle frame, so the live
                    // frame only stands in while the enemy is on that sheet.
                    frame: if animated.sheet == enemy.type_id.idle_sheet() {
                        animated.frame
                    } else {
                        0
                    },
                },
            ));
        }
        // The query's order is the world's, which says nothing about the
        // fight: sorting keeps the spread below from dealing with the same
        // corner differently from one frame to the next.
        marked.sort_unstable_by_key(|(entity, _)| *entity);
        spread_along_the_rim(&mut marked, middle, reach, config);
        out_of_view = marked.into_iter().collect();
    }

    // How much of the way left to its spot a marker covers this frame.
    let follow = 1.0 - (-config.follow_per_s * delta).exp();
    for (marker_entity, mut marker, mut node, mut turn) in &mut markers {
        if let Some(seen) = out_of_view.remove(&marker.enemy) {
            marker.follow(&seen, follow, middle, config);
            marker.show = (marker.show + delta / config.appear_s).min(1.0);
        } else {
            marker.leaving = true;
            marker.show -= delta / config.fade_s;
            if marker.show <= 0.0 {
                commands.entity(marker_entity).despawn();
                continue;
            }
        }
        marker.flash = (marker.flash - delta).max(0.0);

        let look = marker.look(config, colorway);
        node.left = px(marker.spot.x - radius);
        node.top = px(marker.spot.y - radius);
        turn.scale = Vec2::splat(look.scale);
        if let Ok((mut pointer, mut aim)) = pointers.get_mut(marker.pointer) {
            place_pointer(&mut pointer, &mut aim, marker.aim, config);
        }
        if let Ok(mut ring) = images.get_mut(marker.ring) {
            ring.color = look.rim;
            if let Some(atlas) = ring.texture_atlas.as_mut() {
                atlas.index = look.ring_frame;
            }
        }
        if let Ok(mut pointer) = images.get_mut(marker.pointer) {
            pointer.color = look.rim;
        }
        if let Ok(mut disc) = discs.get_mut(marker.disc) {
            disc.0 = look.fill;
        }
        if let Ok(mut head) = images.get_mut(marker.head) {
            head.color = look.head;
            head.flip_x = marker.facing_left;
            if let Some(atlas) = head.texture_atlas.as_mut() {
                atlas.index = marker.frame;
            }
        }
    }

    // What is left out of view has no marker yet.
    for (enemy, seen) in out_of_view {
        let Ok((_, body, _, _, _)) = enemies.get(enemy) else {
            continue;
        };
        let (Some(ring_sheet), Some(pointer_sheet), Some(sheet)) = (
            sheets.0.get(RING_SHEET),
            sheets.0.get(POINTER_SHEET),
            sheets.0.get(body.type_id.idle_sheet()),
        ) else {
            continue;
        };
        // The head of the type's idle frame, or the largest square in the
        // middle of the frame for a type that names none.
        let crop = data
            .enemies
            .types
            .get(&body.type_id)
            .and_then(|kind| kind.head_px)
            .map_or_else(
                || {
                    let side = sheet.frame_size.min_element();
                    Rect::from_center_size(sheet.frame_size / 2.0, Vec2::splat(side))
                },
                |head| {
                    Rect::from_corners(
                        Vec2::new(head.x, head.y),
                        Vec2::new(head.x + head.size, head.y + head.size),
                    )
                },
            );

        let disc_px = config.diameter_px * DISC_ART_PX / RING_ART_PX;
        let disc = commands
            .spawn((
                centered(disc_px, config.diameter_px),
                BackgroundColor(Color::NONE),
                Pickable::IGNORE,
            ))
            .id();
        let head_px = config.diameter_px * HEAD_ART_PX / RING_ART_PX;
        let head = commands
            .spawn((
                centered(head_px, config.diameter_px),
                ImageNode {
                    texture_atlas: Some(TextureAtlas {
                        layout: sheet.layout.clone(),
                        index: seen.frame,
                    }),
                    rect: Some(crop),
                    flip_x: seen.facing_left,
                    ..ImageNode::new(sheet.image.clone())
                },
                Pickable::IGNORE,
            ))
            .id();
        let mut pointer_node = Node {
            position_type: PositionType::Absolute,
            width: px(config.pointer_px),
            height: px(config.pointer_px),
            ..default()
        };
        let mut pointer_aim = UiTransform::default();
        let aim = Rot2::radians(seen.toward.to_angle());
        place_pointer(&mut pointer_node, &mut pointer_aim, aim, config);
        // Drawn before the ring, whose rim covers all of it but the tip.
        let pointer = commands
            .spawn((
                pointer_node,
                pointer_aim,
                ImageNode {
                    texture_atlas: Some(TextureAtlas {
                        layout: pointer_sheet.layout.clone(),
                        index: 0,
                    }),
                    ..ImageNode::new(pointer_sheet.image.clone())
                },
                Pickable::IGNORE,
            ))
            .id();
        let ring = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                ImageNode {
                    texture_atlas: Some(TextureAtlas {
                        layout: ring_sheet.layout.clone(),
                        index: usize::from(seen.armored),
                    }),
                    ..ImageNode::new(ring_sheet.image.clone())
                },
                Pickable::IGNORE,
            ))
            .id();
        commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(seen.spot.x - radius),
                    top: px(seen.spot.y - radius),
                    width: px(config.diameter_px),
                    height: px(config.diameter_px),
                    ..default()
                },
                // It grows into place from nothing over `appear_s`.
                UiTransform {
                    scale: Vec2::ZERO,
                    ..default()
                },
                EnemyMarker {
                    enemy,
                    ring,
                    pointer,
                    disc,
                    head,
                    spot: seen.spot,
                    anchor: seen.spot,
                    aim,
                    show: 0.0,
                    leaving: false,
                    flash: 0.0,
                    winding: seen.winding,
                    beyond_h: seen.beyond_h,
                    armored: seen.armored,
                    facing_left: seen.facing_left,
                    frame: seen.frame,
                },
                Pickable::IGNORE,
            ))
            .add_children(&[disc, head, pointer, ring]);
    }
}

impl EnemyMarker {
    /// Takes in what its enemy looks like this frame, easing after it rather
    /// than snapping to it, and only once it has moved past the slack.
    /// `middle` is the middle of the screen, which the rim's spots lie
    /// around.
    fn follow(&mut self, seen: &Marked, follow: f32, middle: Vec2, config: &EnemyMarkersConfig) {
        self.leaving = false;
        let wandered = seen.spot - self.anchor;
        let past_slack = wandered.length() - config.hold_px;
        if past_slack > 0.0 {
            self.anchor += wandered.normalize_or_zero() * past_slack;
        }
        self.spot = self.spot.lerp(self.anchor, follow);
        // The arrowhead is held by the same leash: it points out of the
        // middle of the screen through the anchor, the enemy's way.
        self.aim = self
            .aim
            .nlerp(Rot2::radians((self.anchor - middle).to_angle()), follow);
        // How far off the enemy is eases too, so its size breathes no faster.
        self.beyond_h += (seen.beyond_h - self.beyond_h) * follow;
        self.armored = seen.armored;
        self.facing_left = seen.facing_left;
        self.frame = seen.frame;
        // One wind-up strikes one flash, however long the wind-up runs.
        if seen.winding && !self.winding {
            self.flash = config.telegraph_flash_s;
        }
        self.winding = seen.winding;
    }

    /// How large and in what colors the marker is drawn.
    fn look(&self, config: &EnemyMarkersConfig, colorway: Option<&Colorway>) -> MarkerLook {
        // Smaller and fainter the further past the edge the enemy stands.
        let far = (self.beyond_h / config.far_h.max(f32::EPSILON)).clamp(0.0, 1.0);
        let show = self.show.clamp(0.0, 1.0);
        let grown = if self.leaving {
            config.fade_scale + (1.0 - config.fade_scale) * show
        } else {
            pop_in(show)
        };
        let flash = (self.flash / config.telegraph_flash_s.max(f32::EPSILON)).clamp(0.0, 1.0);
        let alpha = show * (1.0 + (config.far_alpha - 1.0) * far);

        let base = Srgba::from(Color::from(if self.armored {
            config.armored_rim_color
        } else {
            config.rim_color
        }));
        let base = colorway.map_or(base, |way| way.recolor(base));
        let lit = Srgba::from(Color::from(config.telegraph_color));
        MarkerLook {
            scale: grown
                * (1.0 + (config.far_scale - 1.0) * far)
                * (1.0 + config.telegraph_swell * flash),
            rim: Color::from(base.mix(&lit, flash).with_alpha(alpha)),
            fill: Color::from(Srgba::from(Color::from(config.fill_color)).with_alpha(alpha)),
            head: Color::WHITE.with_alpha(alpha),
            ring_frame: if self.armored { ARMORED_FRAME } else { 0 },
        }
    }
}

/// Where each marker sits on the rim, with those whose rings would lie on top
/// of each other turned apart: several enemies off one corner stand in a row
/// rather than a pile. Their spots follow from their directions, so the pass
/// turns the directions and reads the spots off them again.
fn spread_along_the_rim(
    marked: &mut [(Entity, Marked)],
    middle: Vec2,
    reach: Vec2,
    config: &EnemyMarkersConfig,
) {
    for (_, one) in marked.iter_mut() {
        one.spot = spot_on_the_rim(one.toward, middle, reach);
    }
    if marked.len() < 2 {
        return;
    }
    let step = config.spread_deg.to_radians();
    for _ in 0..SPREAD_PASSES {
        // How far each marker turns this pass, read off where they all
        // stand now so that no one of them is moved before the rest see it.
        let turns: Vec<f32> = marked
            .iter()
            .map(|(entity, one)| {
                marked
                    .iter()
                    .filter(|(crowding, other)| {
                        crowding != entity && one.spot.distance(other.spot) < config.diameter_px
                    })
                    .map(|(crowding, other)| {
                        // The nearer they are, the harder they are turned,
                        // each away from the other; two lying in the very
                        // same direction are parted by their order.
                        let gap = one.spot.distance(other.spot);
                        let push = step * (1.0 - gap / config.diameter_px.max(f32::EPSILON));
                        let sweep = one.toward.perp_dot(other.toward);
                        if sweep < 0.0 || (sweep == 0.0 && entity > crowding) {
                            push
                        } else {
                            -push
                        }
                    })
                    .sum()
            })
            .collect();
        if turns.iter().all(|turn| turn.abs() < f32::EPSILON) {
            break;
        }
        for ((_, one), turn) in marked.iter_mut().zip(&turns) {
            one.toward = Rot2::radians(*turn) * one.toward;
            one.spot = spot_on_the_rim(one.toward, middle, reach);
        }
    }
}

/// Where the line from the middle of the screen running `toward` an enemy
/// leaves the box the rings keep inside.
fn spot_on_the_rim(toward: Vec2, middle: Vec2, reach: Vec2) -> Vec2 {
    let along = (reach / toward.abs().max(Vec2::splat(f32::EPSILON))).min_element();
    middle + toward * along
}

/// Stands the arrowhead on the ring's rim, pointing the way the marker aims.
/// Its art points right, which is the way `aim` turns it from.
fn place_pointer(node: &mut Node, turn: &mut UiTransform, aim: Rot2, config: &EnemyMarkersConfig) {
    let radius = config.diameter_px / 2.0;
    // Far enough out that the arrowhead's flat back stands on the rim and
    // the whole of it shows, rather than a nub past the ring.
    let out = config.diameter_px * RIM_ART_PX / RING_ART_PX + config.pointer_px * POINTER_OUT;
    let middle = Vec2::splat(radius) + (aim * Vec2::X) * out;
    node.left = px(middle.x - config.pointer_px / 2.0);
    node.top = px(middle.y - config.pointer_px / 2.0);
    turn.rotation = aim;
}

/// A square of `side` standing in the middle of a marker.
fn centered(side: f32, diameter: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px((diameter - side) / 2.0),
        top: px((diameter - side) / 2.0),
        width: px(side),
        height: px(side),
        border_radius: BorderRadius::MAX,
        ..default()
    }
}

/// Eases from 0 to 1 and a little past it on the way, so a marker lands
/// rather than simply appearing.
fn pop_in(show: f32) -> f32 {
    /// How far past its size the marker swings before settling.
    const PULL: f32 = 1.9;
    let back = show - 1.0;
    1.0 + back * back * ((PULL + 1.0) * back + PULL)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_marker_grows_past_its_size_before_it_settles() {
        assert!(pop_in(0.0).abs() < 1e-5, "it starts at nothing");
        assert!((pop_in(1.0) - 1.0).abs() < 1e-5, "it ends at its size");
        let most = (0..=100)
            .map(|step| pop_in(step as f32 / 100.0))
            .fold(f32::MIN, f32::max);
        assert!(most > 1.0, "it swings past its size on the way: {most}");
    }

    fn config() -> EnemyMarkersConfig {
        EnemyMarkersConfig {
            on_by_default: true,
            diameter_px: 54.0,
            edge_margin_px: 18.0,
            pointer_px: 18.0,
            fill_color: "#49536A".parse().expect("a color"),
            rim_color: "#E0485A".parse().expect("a color"),
            armored_rim_color: "#E8B23C".parse().expect("a color"),
            telegraph_color: "#FFF4D0".parse().expect("a color"),
            telegraph_flash_s: 0.35,
            telegraph_swell: 0.18,
            far_h: 12.0,
            far_scale: 0.68,
            far_alpha: 0.55,
            appear_s: 0.22,
            fade_s: 0.16,
            fade_scale: 0.8,
            follow_per_s: 6.0,
            hold_px: 28.0,
            spread_deg: 9.0,
        }
    }

    #[test]
    fn a_marker_holds_still_while_its_enemy_paces_and_follows_once_it_moves_off() {
        let config = config();
        let middle = Vec2::new(640.0, 360.0);
        let start = Vec2::new(1222.0, 300.0);
        let seen_at = |spot: Vec2| Marked {
            toward: spot - middle,
            spot,
            beyond_h: 4.0,
            facing_left: false,
            armored: false,
            winding: false,
            frame: 0,
        };
        let mut marker = EnemyMarker {
            enemy: Entity::PLACEHOLDER,
            ring: Entity::PLACEHOLDER,
            pointer: Entity::PLACEHOLDER,
            disc: Entity::PLACEHOLDER,
            head: Entity::PLACEHOLDER,
            spot: start,
            anchor: start,
            aim: Rot2::radians((start - middle).to_angle()),
            show: 1.0,
            leaving: false,
            flash: 0.0,
            winding: false,
            beyond_h: 4.0,
            armored: false,
            facing_left: false,
            frame: 0,
        };
        let follow = 1.0 - (-config.follow_per_s / 60.0).exp();
        // A second of an enemy pacing and hopping inside the slack.
        for frame in 0..60 {
            let sway = Vec2::new(0.0, 20.0 * (frame as f32 * 0.7).sin());
            marker.follow(&seen_at(start + sway), follow, middle, &config);
        }
        assert!(
            marker.spot.distance(start) < 0.5,
            "the marker stood still: {:?}",
            marker.spot
        );
        // The enemy walks well off along the edge: the marker follows it,
        // stopping the slack short of it.
        let far = start + Vec2::new(0.0, 200.0);
        for _ in 0..120 {
            marker.follow(&seen_at(far), follow, middle, &config);
        }
        assert!(
            marker.spot.distance(far) <= config.hold_px + 0.5,
            "the marker followed: {:?}",
            marker.spot
        );
    }

    #[test]
    fn markers_off_one_corner_are_turned_apart() {
        let config = config();
        let middle = Vec2::new(640.0, 360.0);
        let reach = middle - Vec2::splat(config.edge_margin_px + config.diameter_px / 2.0);
        // Three enemies behind the same corner, near enough to pile up.
        let mut marked: Vec<(Entity, Marked)> = [1.00_f32, 1.02, 1.04]
            .iter()
            .enumerate()
            .map(|(index, slope)| {
                (
                    Entity::from_raw_u32(index as u32).expect("an entity"),
                    Marked {
                        toward: Vec2::new(1.0, *slope).normalize(),
                        spot: Vec2::ZERO,
                        beyond_h: 4.0,
                        facing_left: false,
                        armored: false,
                        winding: false,
                        frame: 0,
                    },
                )
            })
            .collect();

        spread_along_the_rim(&mut marked, middle, reach, &config);

        for (first, (_, one)) in marked.iter().enumerate() {
            assert!(
                (one.spot - middle)
                    .abs()
                    .cmple(reach + Vec2::splat(0.5))
                    .all(),
                "every marker stays on the rim: {:?}",
                one.spot
            );
            for (_, other) in marked.iter().skip(first + 1) {
                assert!(
                    one.spot.distance(other.spot) > config.diameter_px / 2.0,
                    "{:?} and {:?} are no longer a pile",
                    one.spot,
                    other.spot
                );
            }
        }
    }
}
