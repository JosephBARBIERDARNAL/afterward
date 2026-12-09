// The frame of every panel the interface reads from (offers, saves, the
// shop, a run's summary), drawn nine-sliced: the outer 4 px are the frame
// and the middle is the fill. Notched corners, a dark outer ring, and an
// inner ring lit from the top left. The game draws it at 2x (ui_style.rs).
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
  steel + ("x": rgb("#0d0f17e0")),
)
