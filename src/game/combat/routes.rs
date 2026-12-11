//! How an engaged enemy finds its way to the player across a room's floors.
//!
//! The room's platforms are cut into the stretches of floor a body can walk
//! from end to end (`Floor`): a platform's top, split wherever a wall stands
//! on it or a ceiling hangs too low over it. Stretches are joined three ways:
//! walking on (the next platform at the same height), stepping off a lip onto
//! the floor below, and leaping (up onto a ledge, or across a gap), every
//! leap's arc checked against what it would pass through; a climber
//! (`movement: climb`) hauls itself up a ledge's side instead, and a type
//! that does neither only walks and steps off. An enemy searches
//! that graph for the quickest way to the stretch the player stands on and
//! takes its first step; one that cannot get there goes as near as it can.
//! A way already taken is given a head start (`route_commitment_s`), so two
//! about as quick never take turns and leave the enemy pacing on the spot.
//! Tuned from `jumping:` of `enemies/enemy_types.yaml`.

use super::*;

/// How far from a take-off an enemy may stand and still leap from it, in
/// world units: more than a frame's walk, so it never steps over the spot.
const TAKEOFF_TOLERANCE: f32 = 0.15 * H_WORLD_UNITS;
/// How far past the nearest spot a climb can start from an enemy is sent to
/// take off, in world units: its walk there stops a step short of the spot.
const TAKEOFF_MARGIN: f32 = 2.0;
/// How much smaller than a body the box swept along a leap's arc is, on each
/// side, so a leap grazing a corner is not refused.
const ARC_SLACK: f32 = 2.0;
/// The points a leap's arc is checked at.
const ARC_SAMPLES: usize = 16;
/// How many times over a difference in height counts against a floor, next
/// to one across, for an enemy that cannot reach the player's.
const HEIGHT_WEIGHT: f32 = 4.0;
/// How far in from a floor's end a body lands or takes off, in world units.
const INSET: f32 = HALF_BODY_WIDTH + 0.1 * H_WORLD_UNITS;

/// Launch velocities, in world units per second, for a ballistic jump.
pub(super) struct JumpArc {
    pub vertical_velocity: f32,
    pub horizontal_velocity: f32,
}

impl JumpArc {
    /// Carries feet from `from` to `to`, peaking `apex` above `from` (raised
    /// when needed so the arc always clears the target height).
    pub(super) fn between(from: Vec2, to: Vec2, apex: f32, gravity: f32) -> Self {
        let apex = apex.max(to.y - from.y).max(0.0);
        let vertical_velocity = (2.0 * gravity * apex).sqrt();
        let flight_time = (vertical_velocity / gravity
            + (2.0 * (from.y + apex - to.y) / gravity).sqrt())
        .max(f32::EPSILON);
        Self {
            vertical_velocity,
            horizontal_velocity: (to.x - from.x) / flight_time,
        }
    }

    /// How long the leap is in the air, coming down `rise` above where it
    /// took off.
    pub(super) fn flight_s(&self, rise: f32, gravity: f32) -> f32 {
        let apex = self.vertical_velocity * self.vertical_velocity / (2.0 * gravity);
        self.vertical_velocity / gravity + (2.0 * (apex - rise).max(0.0) / gravity).sqrt()
    }
}

/// What an enemy can do to get about: how high and how far it leaps (not at
/// all with no `jump_height`), how high and how quickly it climbs (not at all
/// with no `climb_height`), and how far it drops.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Reach {
    pub(super) jump_height: f32,
    pub(super) air_speed: f32,
    pub(super) gravity: f32,
    pub(super) max_drop: f32,
    pub(super) climb_height: f32,
    pub(super) climb_speed: f32,
}

/// A stretch of floor a body walks from end to end.
struct Floor<'a> {
    platform: &'a PlatformSurface,
    left: f32,
    right: f32,
    /// Whether a body can walk off its left and its right end, rather than
    /// meeting a wall there.
    open: [bool; 2],
}

impl Floor<'_> {
    /// The height a body centered at `x` stands at on it.
    fn height(&self, x: f32) -> f32 {
        self.platform
            .floor_at(x.clamp(self.left, self.right))
            .unwrap_or(self.platform.top)
    }

    /// The spots a body can stand on, by its middle: up to a wall, or
    /// hanging half off an open end.
    fn stands(&self) -> (f32, f32) {
        let end = |open: bool| {
            if open {
                -HALF_BODY_WIDTH + 1.0
            } else {
                HALF_BODY_WIDTH
            }
        };
        (
            self.left + end(self.open[0]),
            self.right - end(self.open[1]),
        )
    }

    /// The spots a body takes off from or lands on, kept in from the ends.
    fn footing(&self) -> (f32, f32) {
        if self.right - self.left > 2.0 * INSET {
            (self.left + INSET, self.right - INSET)
        } else {
            let middle = (self.left + self.right) / 2.0;
            (middle, middle)
        }
    }
}

/// How a body crosses from one floor to another.
#[derive(Clone, Copy)]
enum Crossing {
    /// Walked or stepped off the floor's end, the way it points.
    Off(f32),
    Leap {
        apex: f32,
    },
    /// Up a ledge's side, standing against it at the take-off.
    Climb,
}

struct Edge {
    to: usize,
    /// Where the body leaves the floor it is on, by its middle.
    takeoff: f32,
    /// Where it comes down on the next.
    landing: Vec2,
    /// How long it is in the air.
    air_s: f32,
    crossing: Crossing,
}

/// A floor as the search reached it: how long it took to, the spot it
/// landed on, and the first way out of the start it went by (a floor and the
/// index of one of its ways out).
#[derive(Clone, Copy)]
struct Reached {
    cost: f32,
    x: f32,
    first: (usize, usize),
}

/// The next thing an enemy does on its way to the player.
pub(super) enum Step {
    /// On the player's floor, or as near to it as it can get: it closes in
    /// on them along it.
    Arrived,
    /// Walks to this spot of its floor, to leap from there.
    WalkTo(f32),
    /// Walks this way, and off the end of its floor.
    WalkOff(f32),
    Leap(JumpArc),
    /// Climbs the ledge it stands against, onto this spot of its top.
    Climb(Vec2),
}

/// Every floor of a room, and every way from one to another, for one reach.
pub(super) struct Routes<'a> {
    pub(super) reach: Reach,
    floors: Vec<Floor<'a>>,
    /// The ways out of each floor.
    edges: Vec<Vec<Edge>>,
}

impl<'a> Routes<'a> {
    pub(super) fn of(platforms: &Platforms<'a>, reach: Reach) -> Self {
        let floors = cut_into_floors(platforms);
        let edges = floors
            .iter()
            .map(|floor| {
                let mut ways = Vec::new();
                for (open, direction) in floor.open.into_iter().zip([-1.0, 1.0]) {
                    if open {
                        ways.extend(step_off(floor, direction, &floors, platforms, reach));
                    }
                }
                for (to, other) in floors.iter().enumerate() {
                    if !std::ptr::eq(other.platform, floor.platform) {
                        ways.extend(leaps(floor, to, other, platforms, reach));
                        ways.extend(climbs(floor, to, other, platforms, reach));
                    }
                }
                ways
            })
            .collect();
        Self {
            reach,
            floors,
            edges,
        }
    }

    /// The floor under a body centered at `x` with its feet at `feet_y`:
    /// the highest no higher than its feet.
    fn floor_under(&self, x: f32, feet_y: f32) -> Option<usize> {
        self.floors
            .iter()
            .enumerate()
            .filter(|(_, floor)| {
                let (left, right) = floor.stands();
                (left - 1.0..=right + 1.0).contains(&x)
            })
            .map(|(index, floor)| (index, floor.height(x)))
            .filter(|(_, height)| *height <= feet_y + 2.0 * TAKEOFF_MARGIN)
            .max_by(|first, second| first.1.total_cmp(&second.1))
            .map(|(index, _)| index)
    }

    /// The first step of the quickest way for an enemy standing at `feet`
    /// to a player standing (or coming down) at `target`, at `speed` world
    /// units a second. `committed` is the take-off of the way it took last,
    /// which is given `commitment_s` of a head start. Returns the step, and
    /// the take-off of the way it now takes.
    pub(super) fn step(
        &self,
        feet: Vec2,
        target: Vec2,
        speed: f32,
        (committed, commitment_s, leap_cost_s): (Option<f32>, f32, f32),
    ) -> (Step, Option<f32>) {
        let (Some(start), Some(goal)) = (
            self.floor_under(feet.x, feet.y),
            self.floor_under(target.x, target.y),
        ) else {
            return (Step::Arrived, None);
        };
        if start == goal {
            return (Step::Arrived, None);
        }
        let speed = speed.max(1.0);
        // Dijkstra over the floors, each reached at the spot its quickest
        // way lands on, keeping the first edge out of the start.
        let count = self.floors.len();
        let mut best: Vec<Option<Reached>> = vec![None; count];
        let mut settled = vec![false; count];
        if let Some(reached) = best.get_mut(start) {
            *reached = Some(Reached {
                cost: 0.0,
                x: feet.x,
                first: (start, usize::MAX),
            });
        }
        let mut arrival: Option<(f32, (usize, usize))> = None;
        while let Some((at, Reached { cost, x, first })) = best
            .iter()
            .zip(&settled)
            .enumerate()
            .filter(|(_, (_, settled))| !**settled)
            .filter_map(|(index, (reached, _))| reached.map(|reached| (index, reached)))
            .min_by(|first, second| first.1.cost.total_cmp(&second.1.cost))
        {
            if arrival.is_some_and(|(total, _)| cost >= total) {
                break;
            }
            if let Some(done) = settled.get_mut(at) {
                *done = true;
            }
            if at == goal {
                let total = cost + (x - target.x).abs() / speed;
                if arrival.is_none_or(|(best_total, _)| total < best_total) {
                    arrival = Some((total, first));
                }
                continue;
            }
            for (index, edge) in self.edges.get(at).into_iter().flatten().enumerate() {
                if settled.get(edge.to).is_none_or(|done| *done) {
                    continue;
                }
                let mut next = cost + (x - edge.takeoff).abs() / speed + edge.air_s;
                if matches!(edge.crossing, Crossing::Leap { .. } | Crossing::Climb) {
                    next += leap_cost_s;
                }
                let first = if at == start { (start, index) } else { first };
                if at == start
                    && committed
                        .is_some_and(|taken| (taken - edge.takeoff).abs() < 0.5 * H_WORLD_UNITS)
                {
                    next = (next - commitment_s).max(cost);
                }
                if let Some(known) = best.get_mut(edge.to)
                    && known.is_none_or(|known| next < known.cost)
                {
                    *known = Some(Reached {
                        cost: next,
                        x: edge.landing.x,
                        first,
                    });
                }
            }
        }
        // Out of reach: as near to the player as it can get, with height
        // counting `HEIGHT_WEIGHT` times over, so it keeps to the player's
        // level rather than dropping under them onto a floor it cannot climb
        // back from; the quicker way breaks a tie.
        let (from, index) = match arrival {
            Some((_, first)) => first,
            None => {
                let nearest = self
                    .floors
                    .iter()
                    .zip(best.iter().zip(&settled))
                    .enumerate()
                    .filter(|(_, (_, (_, settled)))| **settled)
                    .filter_map(|(index, (floor, (reached, _)))| {
                        reached.map(|reached| (index, floor, reached.cost, reached.first))
                    })
                    .min_by(|first, second| {
                        let nearness = |floor: &Floor| {
                            let (left, right) = floor.stands();
                            let x = target.x.clamp(left, right);
                            (x - target.x).abs()
                                + HEIGHT_WEIGHT * (floor.height(x) - target.y).abs()
                        };
                        nearness(first.1)
                            .total_cmp(&nearness(second.1))
                            .then(first.2.total_cmp(&second.2))
                    });
                match nearest {
                    Some((index, _, _, first)) if index != start => first,
                    _ => return (Step::Arrived, None),
                }
            }
        };
        let Some(edge) = self.edges.get(from).and_then(|edges| edges.get(index)) else {
            return (Step::Arrived, None);
        };
        let step = match edge.crossing {
            Crossing::Off(direction) => Step::WalkOff(direction),
            Crossing::Leap { .. } | Crossing::Climb
                if (edge.takeoff - feet.x).abs() > TAKEOFF_TOLERANCE =>
            {
                Step::WalkTo(edge.takeoff)
            }
            Crossing::Climb => Step::Climb(edge.landing),
            Crossing::Leap { apex } => Step::Leap(JumpArc::between(
                feet,
                edge.landing,
                apex,
                self.reach.gravity,
            )),
        };
        (step, Some(edge.takeoff))
    }
}

/// Every stretch of floor of the room: each platform's walkable top, less
/// what stands on it too low to walk under.
fn cut_into_floors<'a>(platforms: &Platforms<'a>) -> Vec<Floor<'a>> {
    let mut floors = Vec::new();
    for platform in platforms.0.iter().copied() {
        let Some((left, right)) = platform.walkable_span() else {
            continue;
        };
        let mut stretches = vec![(left, right)];
        for other in platforms.0.iter().copied() {
            if std::ptr::eq(other, platform) {
                continue;
            }
            let height = platform
                .floor_at(((other.left + other.right) / 2.0).clamp(left, right))
                .unwrap_or(platform.top);
            let Some((wall_left, wall_right)) = other.sides_beside(height) else {
                continue;
            };
            if wall_right <= left || wall_left >= right {
                continue;
            }
            stretches = stretches
                .into_iter()
                .flat_map(|(from, to)| {
                    [(from, to.min(wall_left)), (from.max(wall_right), to)]
                        .into_iter()
                        .filter(|(from, to)| to - from > 1.0)
                })
                .collect();
        }
        for (from, to) in stretches {
            // An end is open when a body standing at it can walk on past it.
            let open = [(from, -1.0), (to, 1.0)].map(|(end, direction)| {
                let inside = end - direction * HALF_BODY_WIDTH;
                let past = end + direction * (HALF_BODY_WIDTH + 1.0);
                let height = platform.floor_at(inside).unwrap_or(platform.top);
                (end - if direction < 0.0 { left } else { right }).abs() < 1.0
                    && (platforms.blocked_x(inside, past, height) - past).abs() < 0.5
            });
            floors.push(Floor {
                platform,
                left: from,
                right: to,
                open,
            });
        }
    }
    floors
}

/// The way off a floor's open end: onto the floor carrying on at the same
/// height, or down onto the one below.
fn step_off(
    floor: &Floor,
    direction: f32,
    floors: &[Floor],
    platforms: &Platforms,
    reach: Reach,
) -> Option<Edge> {
    let end = if direction < 0.0 {
        floor.left
    } else {
        floor.right
    };
    let height = floor.height(end);
    let past = end + direction * (HALF_BODY_WIDTH + 1.0);
    let landing_y = match platforms.standing_on(past, height, HALF_BODY_WIDTH) {
        Some((_, y)) => y,
        None => platforms.floor_below(past, height)?,
    };
    let drop = height - landing_y;
    if drop > reach.max_drop {
        return None;
    }
    let to = floors.iter().position(|other| {
        let (left, right) = other.stands();
        !std::ptr::eq(other, floor)
            && (left - 1.0..=right + 1.0).contains(&past)
            && (other.height(past) - landing_y).abs() < 1.0
    })?;
    Some(Edge {
        to,
        takeoff: end,
        landing: Vec2::new(past, landing_y),
        air_s: (2.0 * drop.max(0.0) / reach.gravity).sqrt(),
        crossing: Crossing::Off(direction),
    })
}

/// The leaps from one floor onto another: up onto it over either of its
/// ends, or across the gap to it from either of the floor's own.
fn leaps(
    floor: &Floor,
    to: usize,
    other: &Floor,
    platforms: &Platforms,
    reach: Reach,
) -> Vec<Edge> {
    let mut found = Vec::new();
    // A turned platform is walked onto, never leapt at: its bounds say
    // nothing of where its slope could be landed on.
    if reach.jump_height <= 0.0
        || other.platform.tilt.is_some()
        || other.right - other.left <= 2.0 * INSET
    {
        return found;
    }
    let (low, high) = floor.footing();
    let (land_left, land_right) = other.footing();
    let leap = |takeoff: f32, landing: Vec2| {
        let from = Vec2::new(takeoff, floor.height(takeoff));
        let rise = landing.y - from.y;
        let apex = (rise.max(0.0) + 0.5 * H_WORLD_UNITS).min(reach.jump_height);
        let arc = JumpArc::between(from, landing, apex, reach.gravity);
        (arc.horizontal_velocity.abs() <= reach.air_speed
            && clear_arc(platforms, from, &arc, reach.gravity, landing.y))
        .then(|| Edge {
            to,
            takeoff,
            landing,
            air_s: arc.flight_s(landing.y - from.y, reach.gravity),
            crossing: Crossing::Leap { apex },
        })
    };
    let rise = other.platform.top - floor.height((low + high) / 2.0);
    if rise > reach.jump_height - 0.1 * H_WORLD_UNITS {
        return found;
    }
    if rise >= 0.25 * H_WORLD_UNITS {
        // A ledge is climbed at an end: the enemy takes off clear of it and
        // lands just inside, instead of rising through its underside. Clear
        // means far enough out that its feet are over the top by the time its
        // body is over the end: the leap covers the run-up while it rises and
        // the way in once it is above.
        let apex = (rise + 0.5 * H_WORLD_UNITS).min(reach.jump_height);
        let rise_time = (2.0 * apex / reach.gravity).sqrt();
        let over_the_top = (2.0 * (apex - rise) / reach.gravity).sqrt();
        let run_up = (HALF_BODY_WIDTH + INSET) * (rise_time - over_the_top)
            / (2.0 * over_the_top).max(f32::EPSILON);
        for (open, direction) in other.open.into_iter().zip([-1.0, 1.0]) {
            if !open {
                continue;
            }
            let (end, landing_x) = if direction < 0.0 {
                (other.left, land_left)
            } else {
                (other.right, land_right)
            };
            let takeoff =
                (end + direction * (HALF_BODY_WIDTH + run_up + TAKEOFF_MARGIN)).clamp(low, high);
            let clear = (takeoff - end) * direction >= HALF_BODY_WIDTH + run_up;
            if clear && let Some(edge) = leap(takeoff, Vec2::new(landing_x, other.platform.top)) {
                found.push(edge);
            }
        }
    } else if rise >= -reach.jump_height {
        for (open, direction) in floor.open.into_iter().zip([-1.0, 1.0]) {
            if !open {
                continue;
            }
            let (gap, takeoff, landing_x) = if direction < 0.0 {
                (floor.left - other.right, low, land_right)
            } else {
                (other.left - floor.right, high, land_left)
            };
            // Next to it at about the same height, it is walked onto.
            if gap < 0.0 || (gap < INSET && rise.abs() < 1.0) {
                continue;
            }
            if let Some(edge) = leap(takeoff, Vec2::new(landing_x, other.platform.top)) {
                found.push(edge);
            }
        }
    }
    found
}

/// The climbs from one floor onto another: up the side under either of its
/// open ends, from where the floor meets that side, onto the top just inside
/// it, when the column the body rises in is clear (`Platforms::ledge`).
fn climbs(
    floor: &Floor,
    to: usize,
    other: &Floor,
    platforms: &Platforms,
    reach: Reach,
) -> Vec<Edge> {
    let mut found = Vec::new();
    if reach.climb_height <= 0.0 || other.platform.tilt.is_some() {
        return found;
    }
    let (stand_left, stand_right) = floor.stands();
    let (land_left, land_right) = other.footing();
    for (open, direction) in other.open.into_iter().zip([-1.0, 1.0]) {
        if !open {
            continue;
        }
        let end = if direction < 0.0 {
            other.left
        } else {
            other.right
        };
        let wall_x = end + direction * HALF_BODY_WIDTH;
        if !(stand_left - 1.0..=stand_right + 1.0).contains(&wall_x) {
            continue;
        }
        let feet_y = floor.height(wall_x);
        let rise = other.platform.top - feet_y;
        if !(0.25 * H_WORLD_UNITS..=reach.climb_height).contains(&rise) {
            continue;
        }
        let Some(over) = platforms.ledge(wall_x, feet_y, -direction, reach.climb_height) else {
            continue;
        };
        // The top the climb comes out on must be this floor's.
        if (over.y - other.height(over.x)).abs() > 1.0 {
            continue;
        }
        let landing_x = if direction < 0.0 {
            land_left
        } else {
            land_right
        };
        found.push(Edge {
            to,
            takeoff: wall_x,
            landing: Vec2::new(landing_x, over.y),
            air_s: rise / reach.climb_speed.max(1.0),
            crossing: Crossing::Climb,
        });
    }
    found
}

/// Whether a body leaping from `from` along `arc` passes clear of every
/// platform on its way down to `landing_y`.
fn clear_arc(
    platforms: &Platforms,
    from: Vec2,
    arc: &JumpArc,
    gravity: f32,
    landing_y: f32,
) -> bool {
    let flight_s = arc.flight_s(landing_y - from.y, gravity);
    (1..ARC_SAMPLES).all(|sample| {
        let t = flight_s * sample as f32 / ARC_SAMPLES as f32;
        let feet = Vec2::new(
            from.x + arc.horizontal_velocity * t,
            from.y + arc.vertical_velocity * t - gravity * t * t / 2.0,
        );
        let (left, right) = (
            feet.x - HALF_BODY_WIDTH + ARC_SLACK,
            feet.x + HALF_BODY_WIDTH - ARC_SLACK,
        );
        let (bottom, top) = (feet.y + ARC_SLACK, feet.y + H_WORLD_UNITS - ARC_SLACK);
        !platforms.0.iter().any(|platform| {
            platform.left < right
                && platform.right > left
                && platform.bottom < top
                && platform.top > bottom
        })
    })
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

    fn reach() -> Reach {
        Reach {
            jump_height: 2.25 * H,
            air_speed: 5.0 * H,
            gravity: 32.0 * H,
            max_drop: 5.0 * H,
            climb_height: 0.0,
            climb_speed: 0.0,
        }
    }

    #[test]
    fn an_enemy_right_above_the_player_keeps_to_one_way_down() {
        // A floor, and a ledge 3 H up over the player's head, its left end
        // nearer the enemy than its right.
        let floor = block(0.0, 40.0, 0.0, 1.0);
        let ledge = block(10.0, 20.0, 3.5, 4.0);
        let platforms = Platforms(vec![&floor, &ledge]);
        let routes = Routes::of(&platforms, reach());
        let player = Vec2::new(14.0 * H, H);
        let mut taken = None;
        let mut feet_x = 14.5 * H;
        // Walking over the player's head to the lip, it never turns back.
        for _ in 0..60 {
            let (step, now) = routes.step(
                Vec2::new(feet_x, 4.0 * H),
                player,
                3.0 * H,
                (taken, 0.3, 0.15),
            );
            taken = now;
            let direction = match step {
                Step::WalkOff(direction) => Some(direction),
                _ => None,
            }
            .expect("the way down is off an end of the ledge");
            assert!(direction < 0.0, "the left end is the nearer way down");
            feet_x += direction * 0.05 * 3.0 * H;
            if feet_x < 10.0 * H {
                break;
            }
        }
    }

    #[test]
    fn a_leap_under_a_ceiling_is_not_taken() {
        // A step 2 H up, roofed over 1.5 H above the floor up to a stride
        // short of it: the step's end is open, but a leap from under the roof
        // would hit it, and from anywhere further out falls short.
        let floor = block(0.0, 40.0, 0.0, 1.0);
        let step = block(14.0, 20.0, 1.0, 3.0);
        let roof = block(5.0, 13.0, 2.5, 6.0);
        let platforms = Platforms(vec![&floor, &step, &roof]);
        let routes = Routes::of(&platforms, reach());
        let (step, _) = routes.step(
            Vec2::new(8.0 * H, H),
            Vec2::new(17.0 * H, 3.0 * H),
            3.0 * H,
            (None, 0.3, 0.15),
        );
        assert!(
            matches!(step, Step::Arrived),
            "with no way up it closes in along its own floor"
        );
    }

    #[test]
    fn an_enemy_on_a_block_narrower_than_its_body_finds_its_way_without_panicking() {
        // A 0.5 H wide stalagmite, and a ledge 2 H up and 3 H away.
        let floor = block(0.0, 40.0, 0.0, 0.5);
        let standing = block(10.0, 10.5, 0.5, 1.0);
        let ledge = block(13.0, 17.0, 2.5, 3.0);
        let platforms = Platforms(vec![&floor, &standing, &ledge]);
        let routes = Routes::of(&platforms, reach());
        routes.step(
            Vec2::new(10.25 * H, H),
            Vec2::new(15.0 * H, 3.0 * H),
            3.0 * H,
            (None, 0.3, 0.15),
        );
    }
}
