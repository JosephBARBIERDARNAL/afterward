// The bonus item a cleared room lays on its `bonus` spot, idle: the shard
// turning and bobbing in its breathing glow, bubbles rising past it, the
// beacon blinking once a loop and the base lights chasing round. 24 frames
// (`room_flow.bonus_pickup` of `config/gameplay.yaml` plays them and says
// how tall they are drawn); the capsule itself is `_bonus_capsule.typ`.
#import "_bonus_capsule.typ": sheet

#let frames = 24
#let turn(f) = 2 * calc.pi * f / frames

#sheet(
  range(frames).map(f => (
    angle: turn(f) / 8,
    sy: 58 + 3.5 * calc.sin(turn(f)),
    shard: true,
    flare: 0,
    glint: 58 - 22 + 3.5 * calc.sin(turn(f)) + calc.rem(f * 4, 96),
    bubbles: f * 3,
    breath: 1 + 0.12 * calc.sin(turn(f) * 2),
    lights: range(6).map(k => {
      let lit = calc.rem(calc.quo(f, 4), 6)
      if k == lit { "4" } else if calc.rem(k + 1, 6) == lit { "O" } else { "o" }
    }),
    beacon: if f < 3 { "6" } else if f < 6 { "4" } else { "o" },
    cracks: 0,
    glass: true,
    frags: (),
    burst: none,
  )),
)
