// The Circle button (`_pad.typ`).
#import "../_pad.typ": face

#face("o", (dx, dy) => {
  let distance = calc.sqrt(dx * dx + dy * dy)
  distance >= 2.4 and distance <= 3.5
})
