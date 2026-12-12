// Dust Orb: the hero's dust packed into a ball, specks loose about it (`shop.rs`, `ui/shop/dust_unit.png`), 16 x 16 px.
#import "../../_pixel.typ": pixels
#import "_shop.typ": palettes

#let rows = (
  "................",
  "............m...",
  ".....######.....",
  "....#dmmmmd#....",
  "...#dmllmmmd#...",
  "..#dmlhhlmmmd#..",
  "..#mlhhhhlmmm#..",
  "m.#mlhhhhlmmm#..",
  "..#mmlhhlmmmm#..",
  "..#dmmllmmmmd#..",
  "...#dmmmmmmd#...",
  "....#dmmmmd#..m.",
  ".....######.....",
  "...m............",
  "................",
  "................",
)

#pixels(rows, palettes.dust)
