# Paper theatre source artwork

Generated with the built-in image tool from the approved Chapter 6 room concept.
The depth and relief asset paths and exact prompts are in [prompts.md](prompts.md).
These are independent transparent parallax planes, not room geometry. Sources
are exported unchanged by `art.assets.export_paper_environment()`.

- `distant-woodland.png`: two distinct layered-paper trees framing an open
  center, with branching trunks, torn leaf clusters and soft gray shadows.
  At least 65% transparent area; no continuous forest or ground strip.
- `hills.png`: shallow torn-paper hills in the lowest fifth of the image,
  with a few small folded sails and fans; at least 75% transparent sky.
- `hanging-shapes.png`: five small suspended diamonds, a ribbon, fan and
  triangle; at least 90% empty space, with no leafy canopy.
- `stock.png`: a seamless, uniformly lit white cotton paper face texture,
  visible fibers and small indentations, without stripes, folds or borders.
- `depth.png`: distant small trees above three overlapping low torn hills;
  transparent upper sky, pale gray cotton paper with soft contact shadows.
  Generated with the built-in image tool as a separate distant parallax plane.
- `overhead.png`: three shallow overlapping torn cotton paper sheets framing
  the upper edge, with broad folds and soft shadows; empty transparent sky below.
  Generated from the approved original concept as a separate near parallax plane.

- `curl.png`: a lifted cotton paper corner with a curved crease, visible fibers
  and a soft shadow fading to transparency. Exported to
  `src/assets/surfaces/textures/paper/fold.png`.
- `crease.png`: a broader diagonal folded ridge and short branching crease,
  with soft relief shadows fading to transparency. Exported to
  `src/assets/surfaces/textures/paper/crease.png`.

Torn platform lips are authored with tinyworld in `art/paper/environment.py`.
Their seeded contours and grain are reproducible. Lips and curls are placed
inside the shared solids without changing collision.

The grain source remains unchanged. Creases and curls vary deterministically
in placement, size and mirroring. The border's two wandering cuts frame a raised
paper lip with a translucent contact shadow, rather than a straight ink rule.
Decorative fans use native tinyworld accordion rosettes at 256 pixels per frame,
with fourteen folded sectors, source cotton fibers and four turning poses.
Their shared size, four-frame count and 12 FPS timing remain unchanged. Solid
props retain their geometry; the shelf is painted over its shared collision box.

Shared generation prompt: Match the approved concept's tactile, sculptural
white paper relief, natural hand-cut edges and gentle offset shadows. Neutral
white and light gray only. Independent transparent landscape background plane,
16:9. No buildings, platforms, characters, enemies, UI, text or watermark.

The original concept is a visual reference, not a game asset. The shared
platforms and props are still drawn independently from their existing geometry.
