// A plane crossing the night sky far off, nose to the right: a faint body
// caught by the city's glow, its fin swept back and its wing under it, and
// its landing light burning at its nose. The red light on its fin is the
// game's, blinking (`lighting/ambience.rs`).
#import "../_pixel.typ": pixels

#pixels(
  (
    "..+.................",
    "..++................",
    "..+++...............",
    "..=##############=..",
    ".=#################*",
    ".....==#####=.......",
    "........===.........",
  ),
  (
    "#": rgb("#3c4562"),
    "=": rgb("#2a3049"),
    "+": rgb("#353d58"),
    "*": rgb("#ffe6a0"),
  ),
)
