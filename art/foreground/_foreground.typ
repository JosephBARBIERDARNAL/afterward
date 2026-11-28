// The dark shapes passing in front of a room (`lighting.*.foreground` of
// `config/gameplay.yaml`): near-black silhouettes, 16 px to the H, with a
// faint rim on their upper edges where the sky catches them. The game tints
// them in its chapter's mood.

#let palette = (
  "#": rgb("#0b0e18"),
  "=": rgb("#141a2c"),
  "+": rgb("#262f4a"),
)

// The key of a body pixel: the rim where the pixel above is empty, the
// shade where the pixel to its left is, the body elsewhere.
#let shaded(inside, x, y) = {
  if not inside(x, y) { none } else if not inside(x, y - 1) { "+" } else if (
    not inside(x - 1, y)
  ) { "=" } else { "#" }
}
