// A dead lamp hanging on its cable.
#import "../_pixel.typ": pixels-by
#import "_foreground.typ": palette, shaded

#let width = 17
#let height = 52
#let inside(x, y) = {
  if x < 0 or y < 0 or x >= width or y >= height { return false }
  // The cable, then the cap, then the shade flaring out.
  if y < 38 { return x == 8 }
  if y < 41 { return x >= 6 and x <= 10 }
  let flare = calc.floor((y - 41) * 0.8)
  if y < 49 { return x >= 5 - flare and x <= 11 + flare }
  // The bulb's rim under it.
  y < 50 and x >= 7 and x <= 9
}

#pixels-by(width, height, palette, (x, y) => shaded(inside, x, y))
