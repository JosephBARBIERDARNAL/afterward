// The Triangle button (`_pad.typ`).
#import "../_pad.typ": face

// Its apex at the top, its base three pixels under the middle, each row
// half a pixel wider on either side than the one above it.
#face("t", (dx, dy) => {
  let row = dy + 3
  let half = calc.floor((row + 1) / 2)
  (
    row >= 0
      and row <= 6
      and (calc.abs(dx) == half or (row == 6 and calc.abs(dx) <= half))
  )
})
