// Dash Strike: a blade thrown forward at speed (`shop.rs`, `ui/shop/dash_strike.png`), 16 x 16 px.
#import "../../_pixel.typ": pixels
#import "_shop.typ": palettes

#let rows = (
  "................",
  "................",
  "................",
  "................",
  "........######..",
  "##.###..#wlll##.",
  "........#lllllw#",
  "###.##..#mmmmmm#",
  "........#dddd##.",
  "##.###..######..",
  "................",
  "................",
  "................",
  "................",
  "................",
  "................",
)

#pixels(rows, palettes.gold)
