//! How a wall walker (`movement: wall_walk`) gets about: it runs along the
//! outlines of the platforms, their floors, sides and undersides alike.
//!
//! Every face of every platform is marked out in spots a short step apart
//! (`Rails`), each with the way a body standing there stands out from the
//! face; a spot buried in another platform, or with no room before it, is
//! left out. Spots next along a face are joined, and so are spots of
//! different faces that meet, round a corner or where one platform stands on
//! another. From an underside a wall walker may also let go and
//! drop onto the floor below. An engaged one searches that graph for the
//! quickest way to the floor under the player and takes its first step,
//! turning onto each new face over `movement.wall_walk.turn_s` of
//! `enemies/enemy_types.yaml` with its `turn` clip.

use std::collections::{BinaryHeap, HashMap};

use super::*;

/// How far apart the spots along a face are, at most.
const STEP: f32 = 0.25 * H_WORLD_UNITS;
/// How near two spots of different faces are to be joined.
const JOIN: f32 = 0.4 * H_WORLD_UNITS;
/// How much room a spot needs before it, out from its face.
const CLEARANCE: f32 = 0.35 * H_WORLD_UNITS;
/// What turning onto another face costs, over the way it covers.
const TURN_COST: f32 = 0.25 * H_WORLD_UNITS;
/// What letting go costs, over a third of the height dropped.
const DROP_COST: f32 = 0.5 * H_WORLD_UNITS;
/// The least height a drop is worth letting go for.
const LEAST_DROP: f32 = H_WORLD_UNITS;

/// A spot a wall walker stands on: where its feet are, and the way its body
/// stands out from the face.
#[derive(Clone, Copy)]
struct Spot {
    at: Vec2,
    up: Vec2,
}

impl Spot {
    fn on_a_floor(&self) -> bool {
        self.up.y > 0.7
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Link {
    Along,
    Drop,
}

/// Every spot of a room's outlines and the ways between them.
pub(super) struct Rails {
    spots: Vec<Spot>,
    links: Vec<Vec<(usize, f32, Link)>>,
    /// The spots by square of the room, `JOIN` across.
    squares: HashMap<(i32, i32), Vec<usize>>,
}

/// Adds the way from one spot to another, `cost` long.
fn join(links: &mut [Vec<(usize, f32, Link)>], (from, to): (usize, usize), cost: f32, link: Link) {
    if let Some(ways) = links.get_mut(from) {
        ways.push((to, cost, link));
    }
}

fn square(at: Vec2) -> (i32, i32) {
    ((at.x / JOIN).floor() as i32, (at.y / JOIN).floor() as i32)
}

impl Rails {
    fn of(platforms: &Platforms, room: Vec2) -> Self {
        let open = |at: Vec2| {
            at.x > 0.0
                && at.x < room.x
                && at.y > 0.0
                && at.y < room.y
                && !platforms.overlap(Rect::from_center_half_size(at, Vec2::splat(0.5)))
        };
        let mut spots: Vec<Spot> = Vec::new();
        let mut links: Vec<Vec<(usize, f32, Link)>> = Vec::new();
        for platform in &platforms.0 {
            let corners = platform.corners();
            for (from, to) in corners.into_iter().zip(corners.into_iter().cycle().skip(1)) {
                let along = to - from;
                let length = along.length();
                if length < 1.0 {
                    continue;
                }
                // Counter-clockwise, a face stands out to its right.
                let up = Vec2::new(along.y, -along.x) / length;
                let count = usize::try_from((length / STEP).ceil() as i64)
                    .unwrap_or(0)
                    .max(1);
                let mut last: Option<usize> = None;
                for step in 0..=count {
                    let at = from + along * (step as f32 / count as f32);
                    if !(open(at + up * 2.0) && open(at + up * CLEARANCE)) {
                        last = None;
                        continue;
                    }
                    let index = spots.len();
                    spots.push(Spot { at, up });
                    links.push(Vec::new());
                    if let Some(previous) = last {
                        let length = along.length() / count as f32;
                        join(&mut links, (previous, index), length, Link::Along);
                        join(&mut links, (index, previous), length, Link::Along);
                    }
                    last = Some(index);
                }
            }
        }
        let mut squares: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (index, spot) in spots.iter().enumerate() {
            squares.entry(square(spot.at)).or_default().push(index);
        }
        let near = |at: Vec2| {
            let (x, y) = square(at);
            (-1..=1)
                .flat_map(move |dx| (-1..=1).map(move |dy| (x + dx, y + dy)))
                .filter_map(|key| squares.get(&key))
                .flatten()
                .copied()
        };
        // Faces that meet are joined where their spots come together.
        for (index, spot) in spots.iter().enumerate() {
            for other in near(spot.at) {
                let Some(next) = spots.get(other).filter(|_| other > index) else {
                    continue;
                };
                let distance = spot.at.distance(next.at);
                // Faces turning away from one another meet at an edge, and
                // only at its very corner: a step short of it would cut
                // through the platform. Into a corner the faces' own end
                // spots are buried, so a step across it is the way.
                let away = next.at - spot.at;
                let turns = spot.up.dot(next.up) < 0.9;
                let into_a_corner = away.dot(spot.up) > 0.0 && away.dot(next.up) < 0.0;
                if turns && distance > 2.0 && !into_a_corner {
                    continue;
                }
                let linked = links
                    .get(index)
                    .is_some_and(|ways| ways.iter().any(|(to, ..)| *to == other));
                if distance > JOIN || linked {
                    continue;
                }
                let cost = distance + if turns { TURN_COST } else { 0.0 };
                join(&mut links, (index, other), cost, Link::Along);
                join(&mut links, (other, index), cost, Link::Along);
            }
        }
        // And from an underside it drops onto the floor below: a side it
        // walks down.
        for (index, spot) in spots.iter().enumerate() {
            if spot.up.y > -0.5 {
                continue;
            }
            let x = spot.at.x + spot.up.x * HALF_BODY_WIDTH;
            let Some(floor) = platforms.floor_below(x, spot.at.y - 1.0) else {
                continue;
            };
            let drop = spot.at.y - floor;
            if drop < LEAST_DROP {
                continue;
            }
            let landing = near(Vec2::new(x, floor))
                .filter(|other| {
                    spots
                        .get(*other)
                        .is_some_and(|other| other.on_a_floor() && (other.at.y - floor).abs() < 2.0)
                })
                .min_by(|first, second| {
                    let off = |index: &usize| {
                        spots
                            .get(*index)
                            .map_or(f32::MAX, |spot| (spot.at.x - x).abs())
                    };
                    off(first).total_cmp(&off(second))
                });
            if let Some(landing) = landing {
                join(
                    &mut links,
                    (index, landing),
                    DROP_COST + drop / 3.0,
                    Link::Drop,
                );
            }
        }
        Self {
            spots,
            links,
            squares,
        }
    }

    /// The spot nearest `at`, one facing the way `up` does counting as
    /// nearer.
    fn nearest(&self, at: Vec2, up: Vec2) -> Option<usize> {
        let score = |spot: &Spot| {
            spot.at.distance(at)
                + if spot.up.dot(up) < 0.9 {
                    0.3 * H_WORLD_UNITS
                } else {
                    0.0
                }
        };
        let (x, y) = square(at);
        let close = (-1..=1)
            .flat_map(|dx| (-1..=1).map(move |dy| (x + dx, y + dy)))
            .filter_map(|key| self.squares.get(&key))
            .flatten()
            .copied()
            .filter_map(|index| self.spots.get(index).map(|spot| (index, score(spot))))
            .min_by(|first, second| first.1.total_cmp(&second.1));
        close
            .or_else(|| {
                self.spots
                    .iter()
                    .enumerate()
                    .map(|(index, spot)| (index, score(spot)))
                    .min_by(|first, second| first.1.total_cmp(&second.1))
            })
            .map(|(index, _)| index)
    }

    /// The spot of a floor nearest `at`, a difference in height counting
    /// twice over.
    fn nearest_floor(&self, at: Vec2) -> Option<usize> {
        self.spots
            .iter()
            .enumerate()
            .filter(|(_, spot)| spot.on_a_floor())
            .map(|(index, spot)| {
                (
                    index,
                    (spot.at.x - at.x).abs() + 2.0 * (spot.at.y - at.y).abs(),
                )
            })
            .min_by(|first, second| first.1.total_cmp(&second.1))
            .map(|(index, _)| index)
    }

    /// The first step of the quickest way from spot `from` to spot `goal`:
    /// the next spot, and whether it is dropped to. `None` once there, or
    /// with no way there.
    fn first_step(&self, from: usize, goal: usize) -> Option<(usize, Link)> {
        if from == goal {
            return None;
        }
        let count = self.spots.len();
        let mut best = vec![f32::INFINITY; count];
        let mut came = vec![(usize::MAX, Link::Along); count];
        let mut open = BinaryHeap::new();
        *best.get_mut(from)? = 0.0;
        open.push(Open {
            cost: 0.0,
            spot: from,
        });
        while let Some(Open { cost, spot }) = open.pop() {
            if spot == goal {
                break;
            }
            if cost > best.get(spot).copied().unwrap_or(f32::INFINITY) {
                continue;
            }
            for &(next, length, link) in self.links.get(spot).into_iter().flatten() {
                let through = cost + length;
                if let Some(known) = best.get_mut(next)
                    && through < *known
                {
                    *known = through;
                    if let Some(way) = came.get_mut(next) {
                        *way = (spot, link);
                    }
                    open.push(Open {
                        cost: through,
                        spot: next,
                    });
                }
            }
        }
        let mut at = goal;
        loop {
            let (before, link) = *came.get(at)?;
            if before == usize::MAX {
                return None;
            }
            if before == from {
                return Some((at, link));
            }
            at = before;
        }
    }
}

/// A spot waiting its turn in the search, cheapest first.
struct Open {
    cost: f32,
    spot: usize,
}

impl PartialEq for Open {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost
    }
}

impl Eq for Open {}

impl PartialOrd for Open {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Open {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.cost.total_cmp(&self.cost)
    }
}

/// The rails of the room, kept from frame to frame until its platforms
/// change.
#[derive(Default)]
pub(in crate::game) struct RailsCache {
    platforms: u64,
    rails: Option<Rails>,
}

impl RailsCache {
    pub(super) fn rails(&mut self, platforms: &Platforms, room: Vec2) -> &Rails {
        let print = flight::fingerprint(platforms, room);
        if print != self.platforms || self.rails.is_none() {
            self.platforms = print;
            self.rails = None;
        }
        self.rails.get_or_insert_with(|| Rails::of(platforms, room))
    }
}

/// What a wall walker did on its way.
pub(super) enum Crawl {
    /// It moved along its faces, turned the other way from how it is drawn
    /// when `flip` (left as it was when it only turned on the spot), with
    /// `turning` of its turn onto a new face still to go.
    Moved { flip: Option<bool>, turning: f32 },
    /// It let go, and is falling to the floor below.
    Dropped,
    /// It is where its way ends, or has none.
    Stayed { turning: f32 },
}

/// How far a turn may still have to go for the body to walk on through it:
/// turning round an edge it pivots on its feet first.
const WALKS_THROUGH: f32 = 0.6;

/// The way its body stands out as it is drawn: `up` as far as its turn
/// onto a new face has come.
fn shown_up(transform: &Transform) -> Vec2 {
    (transform.rotation * Vec3::Y).truncate()
}

/// Where a wall walker's feet are, on the face it holds to.
pub(super) fn feet(enemy: &EnemyBody, transform: &Transform) -> Vec2 {
    transform.translation.truncate() - shown_up(transform) * enemy.feet_offset
}

/// Sets a wall walker down with its feet at `feet`, its body standing out
/// the way it is drawn.
fn set_down(enemy: &mut EnemyBody, transform: &mut Transform, feet: Vec2) {
    let at = feet + shown_up(transform) * enemy.feet_offset;
    transform.translation.x = at.x;
    transform.translation.y = at.y;
    enemy.home_y = at.y;
}

/// The turn that stands a body out from its face the way `up` points.
fn upright_angle(up: Vec2) -> f32 {
    up.y.atan2(up.x) - std::f32::consts::FRAC_PI_2
}

/// Turns a wall walker's body about its feet toward standing out of its
/// face (`enemy.up`), at a quarter turn every `turn_s`. Returns how much of
/// the turn is still to go, counter-clockwise positive.
pub(super) fn turn_about_its_feet(
    enemy: &mut EnemyBody,
    transform: &mut Transform,
    (turn_s, dt): (f32, f32),
) -> f32 {
    let feet = feet(enemy, transform);
    let (_, _, current) = transform.rotation.to_euler(EulerRot::XYZ);
    let left = (upright_angle(enemy.up) - current + std::f32::consts::PI)
        .rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    let rate = std::f32::consts::FRAC_PI_2 / turn_s.max(f32::EPSILON);
    let turn = left.clamp(-rate * dt, rate * dt);
    transform.rotation = Quat::from_rotation_z(current + turn);
    set_down(enemy, transform, feet);
    left - turn
}

/// Plays its turn while `turning` of it is left: `turn_in` into a corner,
/// the nose lifting onto a face rising ahead, `turn_out` round an edge, the
/// nose going down over it. `flip` is whether it is drawn turned the other
/// way. Returns whether it is turning.
pub(super) fn show_the_turn(
    enemy: &EnemyBody,
    (turning, flip): (f32, bool),
    sprite: &mut Sprite,
    animation: &mut AnimatedSprite,
    sheets: &SpriteSheets,
) -> bool {
    if turning.abs() <= 0.05 {
        return false;
    }
    let into_a_corner = (turning > 0.0) != flip;
    let clip = if into_a_corner { "turn_in" } else { "turn_out" };
    set_enemy_animation(sprite, animation, sheets, &enemy.type_id, clip);
    let progress = 1.0 - (turning.abs() / std::f32::consts::FRAC_PI_2).min(1.0);
    let frame = progress * animation.frames as f32;
    animation.hold_frame(sprite, usize::try_from(frame as i64).unwrap_or(0));
    true
}

/// Carries a wall walker on toward the floor spot nearest `target` at
/// `speed` for `dt`, turning onto each new face over `turn_s`.
pub(super) fn crawl(
    rails: &Rails,
    enemy: &mut EnemyBody,
    transform: &mut Transform,
    target: Vec2,
    (speed, turn_s, dt): (f32, f32, f32),
) -> Crawl {
    let feet = feet(enemy, transform);
    let step = rails
        .nearest(feet, enemy.up)
        .zip(rails.nearest_floor(target))
        .and_then(|(from, goal)| {
            let (next, link) = rails.first_step(from, goal)?;
            Some((*rails.spots.get(from)?, *rails.spots.get(next)?, link))
        });
    let Some((here, there, link)) = step else {
        let turning = turn_about_its_feet(enemy, transform, (turn_s, dt));
        return Crawl::Stayed { turning };
    };
    if link == Link::Drop {
        // It lets go where it hangs, and turns upright as it falls.
        enemy.up = Vec2::Y;
        enemy.clinging = false;
        enemy.grounded = false;
        enemy.vertical_velocity = 0.0;
        enemy.jump = Some(EnemyJump {
            velocity_x: 0.0,
            slam: false,
            landed: false,
        });
        transform.translation.x += here.up.x * HALF_BODY_WIDTH;
        enemy.home_y = transform.translation.y;
        return Crawl::Dropped;
    }
    // A spot on another face is a corner. Into a corner it starts turning
    // onto the face ahead as it sets off for it, so it never arrives side
    // on; round an edge it turns once its feet are on the edge itself.
    let ahead = there.at - feet;
    if there.up.dot(enemy.up) < 0.99 && (ahead.dot(enemy.up) > 1.0 || ahead.length() < 2.0) {
        enemy.up = there.up;
    }
    let turning = turn_about_its_feet(enemy, transform, (turn_s, dt));
    let feet = self::feet(enemy, transform);
    let way = there.at - feet;
    // Round an edge it pivots on its feet before it walks on; into a corner
    // it walks on while it turns, at half its pace.
    let pivoting = turning.abs() > WALKS_THROUGH && way.length() < 0.15 * H_WORLD_UNITS;
    let stride = if pivoting {
        0.0
    } else if turning.abs() > 0.05 {
        0.5 * speed * dt
    } else {
        speed * dt
    };
    let moved_to = if way.length() <= stride {
        there.at
    } else {
        feet + way.normalize_or_zero() * stride
    };
    set_down(enemy, transform, moved_to);
    if way.x.abs() > 0.01 {
        enemy.facing = way.x.signum();
    }
    // Drawn facing right, it is turned to face the way it goes along the
    // face it stands on.
    let right = Vec2::from_angle(upright_angle(enemy.up));
    let along = way.dot(right);
    Crawl::Moved {
        flip: (along.abs() > 0.01).then_some(along < 0.0),
        turning,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: f32 = H_WORLD_UNITS;

    fn block(left: f32, right: f32, bottom: f32, top: f32) -> PlatformSurface {
        PlatformSurface {
            left: left * H,
            right: right * H,
            bottom: bottom * H,
            top: top * H,
            footstep: FootstepSound::Stone,
            tilt: None,
        }
    }

    #[test]
    fn the_way_onto_a_ledge_goes_up_its_side() {
        // A floor, and a wall 3 H high standing on it, too tall to leap.
        let floor = block(0.0, 20.0, 0.0, 1.0);
        let wall = block(10.0, 12.0, 1.0, 4.0);
        let platforms = Platforms(vec![&floor, &wall]);
        let rails = Rails::of(&platforms, Vec2::new(20.0, 10.0) * H);
        let start = rails
            .nearest_floor(Vec2::new(5.0, 1.0) * H)
            .expect("the floor is walked");
        let goal = rails
            .nearest_floor(Vec2::new(11.0, 4.0) * H)
            .expect("the wall's top is walked");
        let mut at = start;
        let mut climbed_its_side = false;
        for _ in 0..400 {
            let Some((next, _)) = rails.first_step(at, goal) else {
                break;
            };
            let spot = rails.spots.get(next).copied().expect("a spot of the rails");
            climbed_its_side |= spot.up.x < -0.9 && spot.at.y > 2.0 * H;
            at = next;
        }
        assert_eq!(at, goal, "it gets onto the wall's top");
        assert!(climbed_its_side, "by going up its left side");
    }

    #[test]
    fn it_drops_off_an_underside_onto_the_floor_below() {
        // A slab floating 4 H over the floor, walked underneath.
        let floor = block(0.0, 20.0, 0.0, 1.0);
        let slab = block(4.0, 16.0, 5.0, 5.5);
        let platforms = Platforms(vec![&floor, &slab]);
        let rails = Rails::of(&platforms, Vec2::new(20.0, 10.0) * H);
        let under = rails
            .nearest(Vec2::new(10.0, 5.0) * H, Vec2::NEG_Y)
            .expect("the underside is walked");
        assert!(rails.spots.get(under).is_some_and(|spot| spot.up.y < -0.9));
        let goal = rails
            .nearest_floor(Vec2::new(10.0, 1.0) * H)
            .expect("the floor is walked");
        let (_, link) = rails.first_step(under, goal).expect("a way down");
        assert!(link == Link::Drop, "it lets go rather than walk round");
    }
}
