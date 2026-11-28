// The Cross button (`_pad.typ`).
#import "../_pad.typ": face

#face("x", (dx, dy) => calc.abs(dx) <= 3 and (dx == dy or dx == -dy))
