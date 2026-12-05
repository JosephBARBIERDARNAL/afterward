// A shard, the currency the Hub's merchant takes (`shop.rs`): a splinter of
// gold crystal lit from the top left, 9 x 13 px, drawn beside a count.
#import "../_pixel.typ": pixels

#pixels(
  (
    "....#....",
    "...#r#...",
    "...#rl#..",
    "..#rll#..",
    "..#rllm#.",
    ".#rllmm#.",
    ".#lllmmd#",
    "#llmmmdd#",
    ".#lmmmd#.",
    "..#lmdd#.",
    "..#mmd#..",
    "...#d#...",
    "....#....",
  ),
  (
    "#": rgb("#2b2007"), // outline
    "d": rgb("#8a6a12"), // shadowed side
    "m": rgb("#d8aa22"), // body
    "l": rgb("#f4d75f"), // lit side
    "r": rgb("#fff6c0"), // highlight
  ),
)
