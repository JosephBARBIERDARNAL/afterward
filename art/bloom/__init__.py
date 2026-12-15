"""Chapter 8, the Bloom: a shrine valley that died and waits to flower again.

Everything here is drawn twice by the same strokes, as ash and alive, so the
game can wake it pixel by pixel (`paint.Pair`):

- `ground.py`: the earth of the platforms, the crust or turf along their
  tops, their faces and undersides, and the cornerstones where edges meet.
- `plants.py`: what stands on the floors and hangs under them, in stages from
  dead to flowering, and the petals they let go.
- `shrine.py`: the shrine's pieces set in the rooms: the niche in place of a
  fan, the rope and lantern in place of a lamp, the weeping cherry.
- `valley.py`: the backdrop, the valley under the moon round its sacred tree.

The enemies (`enemies/`) are drawn apart.
"""

from pathlib import Path

from . import ground, plants, shrine, valley


def export(output):
    output = Path(output)
    ground.export(output)
    plants.export(output)
    shrine.export(output)
    valley.export(output)
