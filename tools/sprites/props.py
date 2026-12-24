"""The things of a room that are used, broken, ridden or hurt: the shop, switches, breakable
walls, crumbling and moving platforms, barriers, the bars of a locked exit and the hazards.

What hurts is a dark point with danger-colored tips, what breaks is pale cracked stone, what can
be used is pale gold (docs/art-direction.md). Pieces marked W are tinted by the game.
"""

from .canvas import Grid, Sheet


def _grid(sheet, rows, ox=0, oy=0):
    g = sheet.grid()
    g.blit(rows, ox, oy)
    return g


# --- shop: a stall with its keeper (32x32) ------------------------------------------------

_KEEPER = [
    "......^^^^......",
    "....^^####^^....",
    "...^########^...",
    "...##########...",
    "..###kkkkkk###..",
    "..##kuukkuuk##..",
    "..##kuukkuuk##..",
    "..###kkkkkk###..",
    "...##########...",
    "..^##########^..",
    ".^############^.",
    ".##############.",
]


def shop():
    s = Sheet("shop", 32, 32)
    frames = []
    for step in range(4):
        g = s.grid()
        # Posts, then the keeper between them, then the counter in front.
        for x in (2, 29):
            g.line((x, 6), (x, 31), "t")
        bob = 1 if step in (2, 3) else 0
        g.blit(_KEEPER, 7, 9 + bob)
        g.recolor("k", "#")
        if step == 3:
            for x in (13, 14, 17, 18):
                g.put(x, 15, "#")
        # The awning: two-tone stripes with a scalloped hem.
        for x in range(32):
            stripe = "U" if (x // 4) % 2 == 0 else "t"
            for y in range(2, 8):
                g.put(x, y, stripe)
            if x % 4 in (1, 2):
                g.put(x, 8, stripe)
            g.put(x, 1, "^")
        g.blit(["^" * 32], 0, 22)
        for y in range(23, 32):
            g.blit(["#" * 30], 1, y)
        g.blit(["U" * 30], 1, 24)
        # Wares on the counter.
        g.blit([".gg.", "gGgg", "gggg"], 4, 19)
        g.blit([".m.", "mnm", "MMM"], 10, 19)
        # A coin sign on the counter's front.
        g.blit([".uuuu.", "uu##uu", "u#uu#u", "uu##uu", ".uuuu."], 13, 25)
        # The lantern, swelling and fading.
        g.line((26, 8), (26, 11), "t")
        g.blit([".UU.", "uuuu", "uGGu", "uuuu", ".UU."], 24, 12)
        g.glow()
        if step in (1, 2):
            for x, y in ((22, 14), (29, 14), (25, 18), (26, 18)):
                g.put(x, y, "q")
        frames.append(g)
    s.add("idle", 200, frames)
    return s


# --- switch: a lever plate (12x12) ----------------------------------------------------------


def _lever(s, lean):
    g = s.grid()
    g.blit(["^^^^^^^^^^^^", "############", "############", "t##########t"], 0, 8)
    g.line((6, 8), (6 + lean, 3), "u", 2)
    return g


def switch():
    """`off`/`on` are the plate and lever; `off_tint`/`on_tint` the knob and stripe."""
    s = Sheet("switch", 12, 12)
    for name, lean in (("off", -4), ("on", 3)):
        s.add(name, 200, [_lever(s, lean)])
        tint = s.grid()
        x = 6 + lean - 1
        tint.blit([".WW.", "WWWW", "WWWW", ".WW."], x, 0)
        tint.blit(["WWWWWWWW"], 2, 10)
        s.add(f"{name}_tint", 200, [tint])
    return s


# --- breakable wall -------------------------------------------------------------------------


def wall():
    s = Sheet("wall", 16, 16)
    g = s.grid()
    g.blit(["t" * 16] * 16)
    for y in (0, 8):
        g.blit(["S" * 16], 0, y)
        g.blit(["#" * 16], 0, y + 7)
    for x, y in ((12, 0), (4, 8)):
        g.line((x, y), (x, y + 6), "#")
    # A chip knocked out of each course.
    for x, y in ((2, 3), (10, 12)):
        g.blit(["sS", "S."], x, y)
    s.add("idle", 200, [g])
    return s


def crack():
    """One thin crack, top to bottom; a wall shows one for each hit it has left."""
    s = Sheet("crack", 4, 16)
    g = s.grid()
    g.path([(2, 2), (1, 5), (2, 7), (1, 10), (2, 13)], "s")
    g.put(3, 7, "s")
    g.put(0, 10, "s")
    s.add("idle", 200, [g])
    return s


# --- platforms (16x10) ----------------------------------------------------------------------


def crumble():
    """Five stages: hairline cracks that open and widen until the slab is about to go."""
    s = Sheet("crumble", 16, 10)
    base = [
        "ssss.sssss.sssss", "tttsttttttsttttt", "tttttttttttttttt", "tttttttttttttttt",
        "tttttttttttttttt", "tttttttttttttttt", "tttttttttttttttt", "StttttStttttSttt",
        "SS.SSSS.SSS.SSSS", ".S...S....S...S.",
    ]
    cracks = [
        [((4, 1), (5, 4)), ((11, 1), (10, 3))],
        [((5, 4), (4, 6)), ((10, 3), (12, 5))],
        [((4, 6), (6, 9)), ((12, 5), (11, 8))],
        [((5, 1), (6, 4)), ((13, 5), (15, 4)), ((4, 6), (1, 7))],
        [((6, 4), (5, 6)), ((12, 1), (13, 5)), ((6, 9), (7, 9))],
    ]
    frames, drawn = [], []
    for stage in cracks:
        drawn += stage
        g = _grid(s, base)
        for a, b in drawn:
            g.line(a, b, "#")
            g.put(a[0] + 1, a[1], "s")
        frames.append(g)
    s.add("idle", 200, frames)
    return s


def mover():
    """A riveted metal plate; `end` caps each side."""
    s = Sheet("mover", 16, 10)
    plate = _grid(s, ["L" * 16, "L" * 16] + ["t" * 16] * 5 + ["#" * 16] * 2)
    plate.blit(["LL", "L#"], 7, 3)
    s.add("idle", 200, [plate])
    end = _grid(s, ["LLLL", "LLLL", "LttL", "L##L", "LttL", "L##L", "LttL", "####", "####"])
    s.add("end", 200, [end])
    return s


# --- barriers and bars ----------------------------------------------------------------------


def barrier():
    """A post of a barrier (8 wide): dark iron with a tinted core of light."""
    s = Sheet("barrier", 8, 16)
    iron = _grid(s, [".t####^."] * 16)
    s.add("idle", 200, [iron])
    light = _grid(s, ["...WW..."] * 6 + ["..7WW7..", "...77..."] + ["...WW..."] * 6
                  + ["..7WW7..", "...77..."])
    s.add("tint", 200, [light])
    return s


def grate():
    """The black bars over a locked way."""
    s = Sheet("grate", 8, 8)
    g = _grid(s, [".^##....", ".^##....", ".^##....", "^^^^^^^^", "########", ".^##....",
                  ".^##....", ".^##...."])
    s.add("idle", 200, [g])
    return s


# --- hazards --------------------------------------------------------------------------------
# Each is drawn pointing up, its points at row 0, then turned for the other ways. `<way>` is
# the dark shape, `<way>_tint` what takes the hazard's color (danger, unless its author chose).


def _turned(sheet, rows, way):
    """`rows` (pointing up) on a 16x16 canvas, pointing `way`, against the top left."""
    if way == "down":
        rows = rows[::-1]
    elif way in ("left", "right"):
        rows = ["".join(column) for column in zip(*rows)]
        if way == "right":
            rows = [row[::-1] for row in rows]
    return _grid(sheet, rows)


def _four_ways(sheet, ms, body, tint):
    for way in ("up", "down", "left", "right"):
        sheet.add(way, ms, [_turned(sheet, rows, way) for rows in body])
        sheet.add(f"{way}_tint", ms, [_turned(sheet, rows, way) for rows in tint])
    return sheet


def _split(rows):
    """Art with `W` and `7` accents, as its dark layer and its tinted layer."""
    body = ["".join("." if c in "W7" else c for c in row) for row in rows]
    tint = ["".join(c if c in "W7" else "." for c in row) for row in rows]
    return body, tint


def spikes():
    body, tint = _split([
        "...W.......W....",
        "..WWW.....WWW...",
        "..WWW.....WWW...",
        "..^WW7....^WW7..",
        ".^###7...^###7..",
        ".^####...^####..",
        "^######.^######.",
        "################",
    ])
    return _four_ways(Sheet("spikes", 16, 16), 200, [body], [tint])


def thorns():
    body, tint = _split([
        ".W..............",
        ".WW.........W...",
        "..#7.......WW...",
        "..##...W..7#....",
        "...#..WW..##....",
        "...##.#7..#...W.",
        "....#.##.##..7#.",
        ".##.####.#.####.",
        "####.###########",
        "###..####..####.",
    ])
    return _four_ways(Sheet("thorns", 16, 16), 200, [body], [tint])


def lava():
    """The surface, six deep, rolling; the game fills the rest with a darker tone of it."""
    heights = [1, 1, 0, 0, 0, 1, 1, 2, 2, 2, 2, 1, 1, 1, 2, 2]
    bodies, tints = [], []
    for step in range(4):
        body, tint = Grid(16, 6), Grid(16, 6)
        for x in range(16):
            top = heights[(x + step * 4) % 16]
            for y in range(top, 6):
                tint.put(x, y, "W" if y < top + 3 else "7")
            if (x + step * 4) % 16 in (3, 4, 11):
                body.put(x, top, "y")
        bodies.append(body.rows())
        tints.append(tint.rows())
    return _four_ways(Sheet("lava", 16, 16), 160, bodies, tints)
