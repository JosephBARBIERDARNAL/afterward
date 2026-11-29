// One link and a half of the Grab's chain, tiled along it by the game from
// the hero's hand to the hook (`combat/grab_hook.rs`): an open link seen
// side on, then the next one edge on, in the hook's steel.
#import "../_pixel.typ": pixels

#pixels(
  (
    ".####...",
    "#lmmm#..",
    "#d..d####",
    "#lmmm#..",
    ".####...",
  ).map(row => row.slice(0, 8)),
  (
    "#": rgb("#1e2128"), // rim
    "d": rgb("#5b6170"), // shadowed steel
    "m": rgb("#9aa1b1"), // steel
    "l": rgb("#e3e7f0"), // lit edge
  ),
)
