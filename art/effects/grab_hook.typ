// The head of the Grab's hook, pointing right: a ring the chain is tied to,
// a short shank, and two barbed prongs curling back, in bare steel lit from
// above. Drawn at the hero's own scale (68 px per H); the game turns it
// along the chain (`combat/grab_hook.rs`).
#import "../_pixel.typ": pixels

#pixels(
  (
    "......##.......",
    ".....#ll#......",
    "......#ml#.....",
    "###....#ml#....",
    "#l#.....#mm#...",
    "#.###########..",
    "#l#llllllllll#.",
    "#.#mmmmmmmmmmm#",
    "#l#ddddddddddd#",
    "#.###########..",
    "#l#.....#dd#...",
    "###....#md#....",
    "......#md#.....",
    ".....#dd#......",
    "......##.......",
  ),
  (
    "#": rgb("#1e2128"), // rim
    "d": rgb("#5b6170"), // shadowed steel
    "m": rgb("#9aa1b1"), // steel
    "l": rgb("#e3e7f0"), // lit edge
  ),
)
