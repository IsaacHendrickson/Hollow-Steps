#!/usr/bin/env python3
"""Writes assets/tiles/<preset>.ron, one 16x16 tile set per terrain preset (art pixels, drawn
at 2x). Letters are color roles, so a room's color overrides can recolor them (see
docs/terrain-look.md). Standard library only; overwrites hand edits."""

import pathlib
import random

OUT = pathlib.Path(__file__).resolve().parent.parent / "assets" / "tiles"
N = 16

# f fill, s speckle, h/m/l the lit line's three rows, e side and underside rim,
# a plant stem, t plant tip.
PALETTES = {
    "cave": dict(f="090814", s="14132e", h="3fbfc0", m="1b4a62", l="101d38", e="1c1b40", a="1f7f86", t="9ff6ee"),
    "stone": dict(f="0a0b0f", s="171a24", h="b9cbe0", m="46566c", l="1a2230", e="232a39", a="5d7590", t="dbeaff"),
    "mossy": dict(f="07100c", s="102318", h="9fdc6a", m="3d6b3a", l="12261b", e="1a3324", a="4c8a46", t="d4ff9e"),
    "ruins": dict(f="100b0f", s="201720", h="e6cfa8", m="7d6652", l="2a2026", e="33252f", a="7d6652", t="e6cfa8"),
}


def blank(letter="."):
    return [[letter] * N for _ in range(N)]


def put(g, x, y, c):
    if 0 <= x < N and 0 <= y < N:
        g[y][x] = c


def fill(preset, variant):
    rng = random.Random(f"{preset}-fill-{variant}")
    g = blank("f")
    if preset == "ruins":
        # Courses of masonry: mortar lines, offset joints.
        for y in (7, 15):
            for x in range(N):
                if rng.random() < 0.8:
                    put(g, x, y, "s")
        for y0, x0 in ((0, 3 + variant), (8, 11 - variant)):
            for y in range(y0, y0 + 7):
                put(g, x0, y, "s")
    elif preset == "stone":
        for _ in range(2 + variant % 2):
            x, y = rng.randrange(1, 12), rng.randrange(1, 13)
            for dx in range(rng.randrange(2, 5)):
                put(g, x + dx, y, "s")
            put(g, x - 1, y + 1, "s")
    else:
        for _ in range(3 + variant):
            x, y = rng.randrange(N - 1), rng.randrange(N - 1)
            put(g, x, y, "s")
            if preset == "mossy":
                put(g, x + 1, y, "s")
                put(g, x, y + 1, "s")
    if variant == 3:
        x, y = rng.randrange(4, 11), 2
        for _ in range(9):
            put(g, x, y, "s")
            y += 1
            x += rng.choice((-1, 0, 0, 1))
    return g


def top(preset, variant):
    rng = random.Random(f"{preset}-top-{variant}")
    g = blank()
    for x in range(N):
        g[0][x], g[1][x], g[2][x] = "h", "m", "l"
        if rng.random() < 0.3:
            g[3][x] = "l"
    for _ in range(2):
        x = rng.randrange(N - 2)
        if preset == "mossy":
            # Moss creeping down from the lit line.
            g[1][x] = "h"
            g[2][x] = g[3][x] = "m"
        else:
            g[2][x] = g[2][x + 1] = "m"
    if preset == "ruins":
        g[1][5 + variant] = g[2][5 + variant] = "f"
    return g


def under(preset, variant):
    rng = random.Random(f"{preset}-under-{variant}")
    g = blank()
    for x in range(N):
        g[15][x] = "e"
        if rng.random() < 0.35:
            g[14][x] = "e"
    return g


def side(preset, right):
    rng = random.Random(f"{preset}-side-{right}")
    g = blank()
    for y in range(N):
        g[y][0] = "e"
        if rng.random() < 0.35:
            g[y][1] = "e"
    return [row[::-1] for row in g] if right else g


def corner(preset, bottom, right):
    g = blank()
    if bottom:
        for i in range(3):
            put(g, i, 15, "e")
            put(g, 0, 15 - i, "e")
        put(g, 1, 14, "e")
    else:
        g[0][0] = "m"
        for y, c in ((1, "h"), (2, "m"), (3, "m"), (4, "l"), (5, "l")):
            put(g, 0, y, c)
        put(g, 1, 1, "h")
    if right:
        g = [row[::-1] for row in g]
    return g


def plant(preset, variant):
    """Thin stems with round tips on the bottom 3 rows: never solid, never pointed."""
    rng = random.Random(f"{preset}-plant-{variant}")
    g = blank()
    x = 1 + rng.randrange(3)
    while x < N - 1:
        height = rng.choice((2, 2, 3))
        for y in range(N - height + 1, N):
            g[y][x] = "a"
        g[N - height][x + rng.choice((0, 0, 1))] = "t"
        x += rng.randrange(3, 6)
    return g


def hang(preset, variant):
    """Blunt crumbs of rock under an underside, on the top 3 rows."""
    rng = random.Random(f"{preset}-hang-{variant}")
    g = blank()
    x = rng.randrange(4)
    while x < N - 3:
        width, depth = rng.choice((2, 3)), rng.choice((1, 2, 3))
        for y in range(depth):
            for i in range(width if y < 2 else width - 1):
                g[y][x + i] = "e" if y == depth - 1 else "f"
        x += width + rng.randrange(2, 6)
    return g


def tiles(preset):
    out = {f"fill{i}": fill(preset, i) for i in range(4)}
    out |= {f"top{i}": top(preset, i) for i in range(3)}
    out |= {f"under{i}": under(preset, i) for i in range(2)}
    out |= {f"plant{i}": plant(preset, i) for i in range(3)}
    out |= {f"hang{i}": hang(preset, i) for i in range(2)}
    out |= {"left": side(preset, False), "right": side(preset, True)}
    out |= {
        "top_left": corner(preset, False, False),
        "top_right": corner(preset, False, True),
        "bottom_left": corner(preset, True, False),
        "bottom_right": corner(preset, True, True),
    }
    return out


def write(preset):
    lines = ["// Written by tools/draw_tiles.py.", "(", f"    size: ({N}, {N}),", "    anchor: (0, 0),", "    palette: {"]
    lines += [f"        '{letter}': \"{color}\"," for letter, color in PALETTES[preset].items()]
    lines += ["    },", "    animations: {"]
    for name, grid in tiles(preset).items():
        lines.append(f'        "{name}": (ms: [100], loops: false, frames: ["')
        lines += ["            " + "".join(row) for row in grid]
        lines.append('        "]),')
    lines += ["    },", ")", ""]
    (OUT / f"{preset}.ron").write_text("\n".join(lines), newline="\n")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for name in PALETTES:
        write(name)
