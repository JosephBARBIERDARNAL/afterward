// The Square button (`_pad.typ`).
#import "../_pad.typ": face

#face("s", (dx, dy) => (
  calc.max(calc.abs(dx), calc.abs(dy)) == 3
))
