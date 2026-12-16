//! How a flier (`movement: fly`) gets about: it hangs in the air and flies
//! to a spot near the player, round the platforms rather than through them.
//! The room is laid out as a grid of cells, each free when a flier's body
//! fits there; the way to the spot is searched through the free cells, and
//! the flier steers for the furthest of them it can fly to straight.
//! Tuned from `movement.flight` of `enemies/enemy_types.yaml`.

use std::collections::{BinaryHeap, HashMap};

use super::*;

/// How many cells ahead along its way a flier looks for one it can fly to
/// straight.
const LOOK_AHEAD: usize = 8;
/// How near its spot a flier counts as there, in world units.
const ARRIVED: f32 = 0.2 * H_WORLD_UNITS;

/// The free cells of a room for one size of body, by its feet: a cell is
/// free when a body standing with its feet at the cell's middle touches no
/// platform and stays inside the room.
pub(super) struct Sky {
    cell: f32,
    columns: usize,
    rows: usize,
    free: Vec<bool>,
}

impl Sky {
    fn of(platforms: &Platforms, room: Vec2, cell: f32, body: Vec2) -> Self {
        let columns = usize::try_from((room.x / cell).ceil() as i64)
            .unwrap_or(0)
            .max(1);
        let rows = usize::try_from((room.y / cell).ceil() as i64)
            .unwrap_or(0)
            .max(1);
        let free = (0..rows)
            .flat_map(|row| (0..columns).map(move |column| (column, row)))
            .map(|(column, row)| {
                let feet = Vec2::new((column as f32 + 0.5) * cell, (row as f32 + 0.5) * cell);
                fits(platforms, room, feet, body)
            })
            .collect();
        Self {
            cell,
            columns,
            rows,
            free,
        }
    }

    fn cell_of(&self, at: Vec2) -> (i32, i32) {
        (
            (at.x / self.cell).floor() as i32,
            (at.y / self.cell).floor() as i32,
        )
    }

    fn middle(&self, (column, row): (i32, i32)) -> Vec2 {
        Vec2::new(
            (column as f32 + 0.5) * self.cell,
            (row as f32 + 0.5) * self.cell,
        )
    }

    fn is_free(&self, (column, row): (i32, i32)) -> bool {
        usize::try_from(column)
            .ok()
            .zip(usize::try_from(row).ok())
            .filter(|(column, row)| *column < self.columns && *row < self.rows)
            .and_then(|(column, row)| self.free.get(row * self.columns + column))
            .copied()
            .unwrap_or(false)
    }

    /// The free cell nearest `at`, looking a few cells out.
    fn nearest_free(&self, at: Vec2) -> Option<(i32, i32)> {
        let (column, row) = self.cell_of(at);
        (0..6).find_map(|ring: i32| {
            (-ring..=ring)
                .flat_map(|dx| (-ring..=ring).map(move |dy| (column + dx, row + dy)))
                .filter(|cell| self.is_free(*cell))
                .min_by(|first, second| {
                    self.middle(*first)
                        .distance(at)
                        .total_cmp(&self.middle(*second).distance(at))
                })
        })
    }

    /// Whether every cell a straight flight from `from` to `to` passes
    /// through is free.
    fn clear(&self, from: Vec2, to: Vec2) -> bool {
        let samples = usize::try_from((from.distance(to) / (self.cell / 3.0)).ceil() as i64)
            .unwrap_or(0)
            .max(1);
        (0..=samples)
            .all(|sample| self.is_free(self.cell_of(from.lerp(to, sample as f32 / samples as f32))))
    }

    /// Where a flier with its feet at `from` steers for on its way to `to`:
    /// the furthest point along the quickest way through the free cells that
    /// it can fly to straight. `None` when there is no way.
    fn steer(&self, from: Vec2, to: Vec2) -> Option<Vec2> {
        if self.clear(from, to) {
            return Some(to);
        }
        let start = self.nearest_free(from)?;
        let goal = self.nearest_free(to)?;
        // A* over the free cells, eight ways round each.
        let mut best: HashMap<(i32, i32), (f32, (i32, i32))> = HashMap::new();
        let mut open = BinaryHeap::new();
        let guess = |cell: (i32, i32)| self.middle(cell).distance(self.middle(goal));
        best.insert(start, (0.0, start));
        open.push(Open {
            cost: guess(start),
            cell: start,
        });
        while let Some(Open { cell, .. }) = open.pop() {
            if cell == goal {
                break;
            }
            let Some(&(spent, _)) = best.get(&cell) else {
                continue;
            };
            for (dx, dy) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let next = (cell.0 + dx, cell.1 + dy);
                // A diagonal never cuts a corner.
                if !self.is_free(next)
                    || !self.is_free((cell.0 + dx, cell.1))
                    || !self.is_free((cell.0, cell.1 + dy))
                {
                    continue;
                }
                let cost = spent + if dx != 0 && dy != 0 { 1.414 } else { 1.0 } * self.cell;
                if best.get(&next).is_none_or(|(known, _)| cost < *known) {
                    best.insert(next, (cost, cell));
                    open.push(Open {
                        cost: cost + guess(next),
                        cell: next,
                    });
                }
            }
        }
        best.get(&goal)?;
        let mut way = vec![goal];
        while let Some(last) = way.last().copied()
            && last != start
        {
            way.push(best.get(&last)?.1);
        }
        way.reverse();
        let mut aim = self.middle(*way.get(1).or(way.first())?);
        for cell in way.iter().skip(1).take(LOOK_AHEAD) {
            let middle = self.middle(*cell);
            if self.clear(from, middle) {
                aim = middle;
            }
        }
        if way.len() <= 2 && self.clear(self.middle(goal), to) {
            aim = to;
        }
        Some(aim)
    }
}

/// A cell waiting its turn in the search, cheapest first.
struct Open {
    cost: f32,
    cell: (i32, i32),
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

/// Whether a body `body` across and tall, its feet at `feet`, fits there:
/// inside the room, and clear of every platform.
fn fits(platforms: &Platforms, room: Vec2, feet: Vec2, body: Vec2) -> bool {
    let area = Rect::new(
        feet.x - body.x / 2.0,
        feet.y,
        feet.x + body.x / 2.0,
        feet.y + body.y,
    );
    area.min.x >= 0.0
        && area.max.x <= room.x
        && area.min.y >= 0.0
        && area.max.y <= room.y
        && !platforms.overlap(area)
}

/// The grids of the room worked out so far, one for each size of body, kept
/// from frame to frame until the room's platforms change.
#[derive(Default)]
pub(in crate::game) struct Skies {
    platforms: u64,
    skies: Vec<(Vec2, Sky)>,
}

impl Skies {
    /// The grid for a body `body` in size, worked out the first time it is
    /// asked for.
    pub(super) fn for_body(
        &mut self,
        platforms: &Platforms,
        room: Vec2,
        cell: f32,
        body: Vec2,
    ) -> Option<&Sky> {
        let print = fingerprint(platforms, room);
        if print != self.platforms {
            self.platforms = print;
            self.skies.clear();
        }
        if !self.skies.iter().any(|(size, _)| *size == body) {
            self.skies
                .push((body, Sky::of(platforms, room, cell, body)));
        }
        self.skies
            .iter()
            .find(|(size, _)| *size == body)
            .map(|(_, sky)| sky)
    }
}

/// What tells one layout of a room's platforms from another.
pub(super) fn fingerprint(platforms: &Platforms, room: Vec2) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::hash::DefaultHasher::new();
    for value in [room.x, room.y] {
        value.to_bits().hash(&mut hasher);
    }
    for platform in &platforms.0 {
        for corner in platform.corners() {
            corner.x.to_bits().hash(&mut hasher);
            corner.y.to_bits().hash(&mut hasher);
        }
    }
    hasher.finish()
}

/// The size the grid takes a flier's body to be: its hurtbox, a little
/// larger so it keeps clear of the platforms it flies by.
pub(super) fn body_size(enemy: &EnemyBody) -> Vec2 {
    enemy.hurtbox_size + Vec2::splat(4.0)
}

/// The air a flier of one size fights in: the room's grid for its body, and
/// the platforms the grid was worked out from.
pub(super) struct Air<'s, 'p, 'a> {
    pub(super) sky: &'s Sky,
    pub(super) platforms: &'p Platforms<'a>,
    pub(super) room: Vec2,
    pub(super) body: Vec2,
}

impl Air<'_, '_, '_> {
    /// Where a flier's feet go while it fights, its feet now at `feet`:
    /// level with the player's (at `target`), beside them by `distance_h`,
    /// for one that strikes up close; for one that shoots, `cruise_h` over
    /// them at that distance, on its own side unless only the other has
    /// sight of them.
    pub(super) fn spot(
        &self,
        feet: Vec2,
        target: Vec2,
        (distance_h, cruise_h, shoots): (f32, f32, bool),
    ) -> Vec2 {
        let side = if feet.x < target.x { -1.0 } else { 1.0 };
        let distance = distance_h * H_WORLD_UNITS;
        if !shoots {
            return Vec2::new(target.x + side * distance, target.y);
        }
        let cruise = cruise_h * H_WORLD_UNITS;
        let eye = |spot: Vec2| spot + Vec2::Y * self.body.y * 0.6;
        let aim = target + Vec2::Y * 0.5 * H_WORLD_UNITS;
        [side, -side]
            .into_iter()
            .flat_map(|side| {
                [
                    cruise,
                    cruise + H_WORLD_UNITS,
                    cruise - H_WORLD_UNITS,
                    0.2 * H_WORLD_UNITS,
                ]
                .into_iter()
                .map(move |height| {
                    (
                        side,
                        Vec2::new(target.x + side * distance, target.y + height),
                    )
                })
            })
            .filter(|(_, spot)| self.sky.is_free(self.sky.cell_of(*spot)))
            .map(|(spot_side, spot)| {
                let blind = self.platforms.blocks_sight(eye(spot), aim);
                // Held at its cruise height unless that leaves it blind.
                let cost = spot.distance(feet)
                    + 2.0 * (spot.y - target.y - cruise).abs()
                    + if (spot_side > 0.0) == (side > 0.0) {
                        0.0
                    } else {
                        4.0 * H_WORLD_UNITS
                    }
                    + if blind { 20.0 * H_WORLD_UNITS } else { 0.0 };
                (cost, spot)
            })
            .min_by(|first, second| first.0.total_cmp(&second.0))
            .map_or(
                Vec2::new(target.x + side * distance, target.y + cruise),
                |(_, spot)| spot,
            )
    }

    /// Where a straight step of `step` takes a flier's feet from `feet`;
    /// `None` when a platform or the room's edge stops it.
    pub(super) fn straight(&self, feet: Vec2, step: Vec2) -> Option<Vec2> {
        let next = feet + step;
        fits(
            self.platforms,
            self.room,
            next,
            self.body - Vec2::splat(4.0),
        )
        .then_some(next)
    }

    /// Flies a flier's feet from `feet` toward `spot` at `speed` for `dt`,
    /// round the platforms. Returns where its feet are now, or `None` when it
    /// is there already (or has no way there).
    pub(super) fn fly(&self, feet: Vec2, spot: Vec2, speed: f32, dt: f32) -> Option<Vec2> {
        if feet.distance(spot) <= ARRIVED {
            return None;
        }
        let aim = self.sky.steer(feet, spot)?;
        let step = (aim - feet).clamp_length_max(speed * dt);
        // Kept out of the platforms, sliding along one it brushes.
        let body = self.body - Vec2::splat(4.0);
        let next = [step, Vec2::new(step.x, 0.0), Vec2::new(0.0, step.y)]
            .into_iter()
            .map(|step| feet + step)
            .find(|next| fits(self.platforms, self.room, *next, body))?;
        (next.distance(feet) > 0.01).then_some(next)
    }
}

/// A drifter's next spot on its way to `spot`: straight toward it, through
/// whatever stands between, at `speed` for `dt`, kept inside the room.
/// `None` once it is there.
pub(super) fn drift(feet: Vec2, spot: Vec2, (speed, dt): (f32, f32), room: Vec2) -> Option<Vec2> {
    if feet.distance(spot) <= ARRIVED {
        return None;
    }
    let next = (feet + (spot - feet).clamp_length_max(speed * dt)).clamp(
        Vec2::new(HALF_BODY_WIDTH, 0.0),
        Vec2::new(room.x - HALF_BODY_WIDTH, room.y - H_WORLD_UNITS),
    );
    (next.distance(feet) > 0.01).then_some(next)
}
