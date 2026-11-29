// The bonus capsule being taken (`room_flow.bonus_pickup.open_frames`, spread
// over `moments.bonus_opening.duration_s`): the base lights come on one by
// one and the shard spins faster, rises and burns toward white in a widening
// glow while the bubbles race; cracks run over the glass; at
// `shatter_frame` the glass bursts outward in pieces that fly and fall, and
// the shard goes in a white flare that thins into rays, leaving the empty
// capsule with its lights going out.
#import "_bonus_capsule.typ": cx, sheet

#let frames = 16
#let shatter = 11

// The pieces flying off: where each starts, relative to the middle of the
// tube, how far it flies each frame (gravity bends it down), its size and
// its key. The glass pieces are pale and heavy; the gold sparks come off the
// shard, faster and smaller.
#let pieces = (
  (-20, 30, -4, -3, 3, 4, "H"),
  (-19, 48, -5, -1, 2, 5, "h"),
  (-20, 66, -5, 0, 3, 3, "h"),
  (-19, 84, -4, 1, 2, 4, "H"),
  (19, 28, 4, -3, 2, 4, "h"),
  (20, 46, 5, -2, 3, 5, "H"),
  (19, 64, 5, 0, 2, 3, "h"),
  (20, 82, 4, 1, 3, 4, "h"),
  (-10, 26, -2, -4, 4, 2, "H"),
  (10, 24, 2, -4, 3, 2, "h"),
  (-12, 90, -3, 2, 4, 2, "h"),
  (12, 92, 3, 2, 3, 2, "H"),
  (-6, 40, -3, -3, 2, 3, "h"),
  (7, 70, 4, -1, 2, 2, "H"),
  (-2, 54, -6, -4, 2, 2, "5"),
  (2, 54, 6, -3, 2, 2, "4"),
  (0, 56, -7, 1, 1, 1, "5"),
  (0, 56, 7, 2, 1, 1, "5"),
  (-1, 52, -3, -6, 1, 2, "4"),
  (1, 52, 3, -6, 1, 2, "4"),
)

#sheet(
  range(frames).map(i => {
    let c = calc.min(i / (shatter - 1), 1)
    let k = i - shatter + 1
    let lights = if i < 6 {
      range(6).map(n => if n <= i { "4" } else { "o" })
    } else if k < 2 {
      range(6).map(_ => if calc.rem(i, 2) == 0 { "5" } else { "4" })
    } else if k < 4 { range(6).map(_ => "O") } else { range(6).map(_ => "o") }
    (
      angle: 0.3 * i + 0.09 * i * i,
      sy: 58 - 4 * c,
      shard: i < shatter,
      flare: c * c,
      glint: none,
      bubbles: i * 7,
      breath: 1 + 0.35 * c,
      lights: lights,
      beacon: if calc.rem(i, 2) == 0 and k < 3 { "6" } else { "o" },
      cracks: if i < 6 { 0 } else { calc.min((i - 5) / 4, 1) },
      glass: i < shatter,
      frags: if k < 1 { () } else {
        pieces
          .map(((x0, y0, vx, vy, w, h, key)) => (
            calc.round(cx + x0 + vx * k * 1.6),
            calc.round(y0 + vy * k * 1.6 + 0.9 * k * k),
            w,
            h,
            key,
          ))
          .filter(((x, y, ..)) => k < 5 or calc.rem(x + y, 2) == 0)
      },
      burst: if k == 1 { (7, 26) } else if k == 2 { (4, 36) } else if k == 3 {
        (1, 40)
      } else { none },
    )
  }),
)
