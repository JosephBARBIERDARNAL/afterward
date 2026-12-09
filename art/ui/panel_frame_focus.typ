// The panel frame (panel_frame.typ) where the focus stands, drawn in light
// greys so the game tints it: white on a save card, a bonus's rarity on an
// offer. Its inner ring is lit from the top left like the plain frame's.
#import "../_pixel.typ": pixels
#import "../_palettes.typ": steel

#pixels(
  (
    ".##########.",
    "#mllllllllm#",
    "#lxxxxxxxxd#",
    "#lxxxxxxxxd#",
    "#lxxxxxxxxd#",
    "#lxxxxxxxxd#",
    "#lxxxxxxxxd#",
    "#lxxxxxxxxd#",
    "#lxxxxxxxxd#",
    "#lxxxxxxxxd#",
    "#mddddddddm#",
    ".##########.",
  ),
  steel
    + (
      "l": rgb("#ffffff"),
      "d": rgb("#a8a8b4"),
      "m": rgb("#d0d0da"),
      "x": rgb("#171a26e6"),
    ),
)
