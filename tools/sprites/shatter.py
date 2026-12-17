"""The shared death animation: the last picture cracks, flies apart and burns out."""

import math

from .canvas import Grid

_SOLID = "#^dDywcCe"


def _noise(x, y):
    return ((x * 73856093) ^ (y * 19349663)) % 997 / 997.0


def shatter(source, frames, reach):
    """`frames` death frames from `source` (a finished frame); pieces travel `reach` px."""
    solid = [
        (x, y, source.get(x, y))
        for y in range(source.h)
        for x in range(source.w)
        if source.get(x, y) in _SOLID
    ]
    cx = sum(p[0] for p in solid) / len(solid)
    cy = sum(p[1] for p in solid) / len(solid)

    flash = Grid(source.w, source.h)
    for x, y, ch in solid:
        edge = any(source.get(x + a, y + b) not in _SOLID for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1)))
        flash.put(x, y, "w" if edge or ch in "dy" else "#")
    flash.glow()
    out = [flash]

    for i in range(1, frames):
        t = i / (frames - 1)
        g = Grid(source.w, source.h)
        for x, y, ch in solid:
            # Whole crumbs of 3 px fly together, each at its own speed.
            bx, by = x // 3, y // 3
            keep = _noise(bx, by)
            if keep < t * 0.9 or _noise(x, y) < t * 0.3:
                continue
            angle = math.atan2(by * 3 + 1 - cy, bx * 3 + 1 - cx) + (_noise(by, bx) - 0.5) * 0.9
            speed = reach * t * (0.4 + _noise(bx + 7, by + 3))
            nx = int(round(x + math.cos(angle) * speed))
            ny = int(round(y + math.sin(angle) * speed + reach * 0.7 * t * t))
            colour = "#" if ch in "#^" else ch
            if keep < t * 0.9 + 0.12:
                # A crumb about to vanish shrinks to one ember.
                if (x % 3, y % 3) != (1, 1):
                    continue
                colour = "d" if i < frames - 1 else "D"
            g.put(nx, ny, colour)
        g.finish()
        out.append(g)
    return out
