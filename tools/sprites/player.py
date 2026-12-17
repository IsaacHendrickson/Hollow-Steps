"""The wanderer (32x32) and its sword slash.

Idle and run are the approved frames from docs/art/look-a-player-*.png, padded onto the
canvas. Every other pose reuses the same head, eyes and scarf colors.
"""

from .canvas import Grid, Sheet

# The approved frames are 24x30; their body center lands on the canvas center here.
OX, OY = 4, 2

# --- approved frames -------------------------------------------------------------------

_TOP = [
    "..........^^^^..........",
    "........^^######........",
    ".......^#########.......",
    "......^###########......",
    ".....^############......",
    "....########k###k##.....",
    "....#######kek#kek#.....",
    "...########kek#kek#.....",
    "..##.#######k###k##.....",
    ".....#############......",
]
_TOP_BLINK = _TOP[:5] + [
    "....###############.....",
    "....###############.....",
    "...#########b###b##.....",
    "..##.##############.....",
    ".....#############......",
]
_CLOAK = [
    ".....############^......",
    ".....#######cc####^.....",
    ".....#############^.....",
    "....###############^....",
    "....################....",
]
_IDLE_SCARF = [
    "..2222###########22.....",
    ".22111ccccccccccc12.....",
    "22Ccc11cccccccccC22.....",
    "2CcC12######Ccc#^2......",
    "2CC222######Cc##^.......",
    ".222..###########^......",
]
_IDLE_SCARF_B = [
    "..2222###########22.....",
    ".22111ccccccccccc12.....",
    ".2Ccc11cccccccccC22.....",
    ".2CcC2######Ccc#^2......",
    ".2CC22######Cc##^.......",
    "..222.###########^......",
]
_LEGS = ["........##....##........"] * 4 + ["........###...###......."]


def _approved(rows):
    g = Grid(32, 32)
    g.blit(rows, OX, OY)
    return g


def _idle():
    blank = ["." * 24] * 4
    a = blank + _TOP + _IDLE_SCARF + _CLOAK + _LEGS
    breathe = blank + ["." * 24] + _TOP + _IDLE_SCARF + _CLOAK + _LEGS[1:]
    c = blank + ["." * 24] + _TOP + _IDLE_SCARF_B + _CLOAK + _LEGS[1:]
    blink = blank + _TOP_BLINK + _IDLE_SCARF_B + _CLOAK + _LEGS
    return [_approved(f) for f in (a, breathe, c, blink)]


_RUN_SCARVES = {
    "low": [
        "2222..#############.....",
        "2112222###########22....",
        "Ccc1111ccccccccccc12....",
        "2Ccccc1cccccccccC122....",
        "221CCC######Ccc#^22.....",
        ".22222######Cc##^.......",
        "......###########^......",
    ],
    "mid": [
        "......#############.....",
        ".222222###########22....",
        "2211111ccccccccccc12....",
        "CCccccccccccccccC122....",
        "Cc1CCC######Ccc#^22.....",
        "212222######Cc##^.......",
        "222...###########^......",
    ],
    "high": [
        "......#############.....",
        "..22222###########22....",
        ".221111ccccccccccc12....",
        "22CcccccccccccccC122....",
        "2CccC1######Ccc#^22.....",
        "CcC122######Cc##^.......",
        "21222.###########^......",
        "222..############^......",
    ],
}
_RUN_LEGS = {
    "stride": [
        ".......###...##.........",
        "......##......##........",
        ".....##........##.......",
        "....##..........##......",
        "...##...........###.....",
    ],
    "contact": [
        ".......##.....##........",
        "......##......##........",
        ".....##.......##........",
        ".....#........###.......",
    ],
    "pass": [
        "..........####..........",
        "..........####..........",
        ".........##.##..........",
        "........##..##..........",
        "........###.##..........",
        "............###.........",
    ],
}


def _run_frame(lift, scarf, legs):
    """`lift` is the row of the frame's first head pixel."""
    rows = ["." * 24] * lift + _TOP[:-1]
    head_bottom = _RUN_SCARVES[scarf]
    rows += head_bottom
    used = len(head_bottom)
    # The cloak rows left after the scarf rows (the approved frames overlap them).
    rows += _CLOAK[used - 7 :] if used > 7 else _CLOAK
    rows += _RUN_LEGS[legs]
    g = Grid(32, 32)
    g.blit(rows, OX, OY)
    return g


def _run():
    return [
        _run_frame(4, "low", "stride"),
        _run_frame(5, "mid", "contact"),
        _run_frame(3, "high", "pass"),
        _run_frame(4, "mid", "stride"),
        _run_frame(5, "low", "contact"),
        _run_frame(3, "high", "pass"),
    ]


# --- composed poses --------------------------------------------------------------------

# The head without eyes, in canvas columns 6..22.
_HEAD = [
    "........^^^^.....",
    "......^^######...",
    ".....^#########..",
    "....^###########.",
    "...^############.",
    "..###############",
    "..###############",
    ".################",
    "##.##############",
    "...#############.",
]
_HEAD_X = 6

_EYES = {
    "open": [".k...k.", "kek.kek", "kek.kek", ".k...k."],
    "wide": ["kek.kek", "kek.kek", "kek.kek", ".k...k."],
    "closed": [".......", ".......", "bbb.bbb", "......."],
    "squint": [".......", "kek.kek", ".......", "......."],
    "hurt": ["e.....e", ".e...e.", "..e.e..", ".e...e."],
}


def _head(g, dx=0, dy=0, eyes="open", look=0):
    """The head with its top-left at canvas (6 + dx, 6 + dy)."""
    x, y = _HEAD_X + dx, 6 + dy
    g.blit(_HEAD, x, y)
    g.blit(_EYES[eyes], x + 9, y + 5 + look)


def _scarf(g, neck_y, neck_x, tail, width=11, front=False):
    """The band under the chin, its hanging knot and a tail through `tail` points."""
    for x in range(neck_x, neck_x + width):
        g.put(x, neck_y, "c")
    for x in range(neck_x + 1, neck_x + width - 1):
        g.put(x, neck_y + 1, "c" if x < neck_x + width - 2 else "C")
    knot = neck_x + width - 5
    g.put(knot, neck_y + 2, "C")
    g.put(knot + 1, neck_y + 2, "c")
    g.put(knot + 2, neck_y + 2, "c")
    g.put(knot, neck_y + 3, "C")
    g.put(knot + 1, neck_y + 3, "c")
    points = [(neck_x + width - 1 if front else neck_x, neck_y)] + tail
    for i, (a, b) in enumerate(zip(points, points[1:])):
        g.line(a, b, "c")
        # The near half is two pixels thick, the tip thins out and darkens.
        if i < len(points) - 2:
            g.line((a[0], a[1] + 1), (b[0], b[1] + 1), "C")
    g.put(*tail[-1], "C")


def _limb(g, hip, knee, foot, toe=1):
    g.line(hip, knee, "#", 2)
    g.line(knee, foot, "#", 2)
    g.put(foot[0] + (2 if toe > 0 else -1), foot[1] + 1, "#")


def _blade(g, hilt, tip):
    """A short sword of light: two pixels wide, behind a dark crossguard so it never reads as
    part of the scarf."""
    dx, dy = tip[0] - hilt[0], tip[1] - hilt[1]
    ox, oy = (0, 1) if abs(dx) >= abs(dy) else (1, 0)
    short = (tip[0] - (dx > 0) + (dx < 0), tip[1] - (dy > 0) + (dy < 0))
    g.line((hilt[0] + ox, hilt[1] + oy), (short[0] + ox, short[1] + oy), "c")
    g.line(hilt, tip, "e")
    for step in (-2, -1, 1, 2, 3):
        g.put(hilt[0] + ox * step, hilt[1] + oy * step, "#")


def _arm(g, shoulder, hand):
    g.line(shoulder, hand, "#", 2)


def _jump():
    a = Grid(32, 32)
    _limb(a, (13, 25), (12, 28), (10, 30), -1)
    _limb(a, (18, 25), (18, 28), (17, 30))
    a.poly([(11, 14), (21, 14), (23, 26), (9, 26)])
    _head(a, 1, -1, look=-1)
    _scarf(a, 15, 10, [(7, 18), (5, 22), (3, 25)])

    b = Grid(32, 32)
    _limb(b, (13, 23), (10, 25), (8, 28), -1)
    _limb(b, (18, 23), (22, 25), (19, 28))
    b.poly([(11, 14), (21, 14), (24, 24), (7, 24)])
    _head(b, 1, -2, look=-1)
    _scarf(b, 14, 10, [(7, 18), (4, 20), (2, 24)])
    return [a.finish(), b.finish()]


def _fall():
    frames = []
    for flutter in (0, 1):
        g = Grid(32, 32)
        _limb(g, (13, 24), (12, 27), (10 + flutter, 29), -1)
        _limb(g, (18, 24), (20, 26), (19, 29 - flutter))
        g.poly(
            [
                (11, 15),
                (21, 15),
                (24, 20),
                (28, 22 - flutter),
                (24, 23),
                (22, 26),
                (19, 23),
                (15, 26),
                (12, 24),
                (7, 26),
                (8, 22),
                (4, 21 + flutter),
                (9, 18),
            ]
        )
        _head(g, 0, -1, look=1)
        if flutter:
            _scarf(g, 15, 10, [(6, 12), (6, 8), (3, 5)])
        else:
            _scarf(g, 15, 10, [(6, 13), (4, 9), (5, 5)])
        frames.append(g.finish())
    return frames


def _wall_slide():
    """The wall is on the facing side: a hand and a foot drag on it."""
    frames = []
    for shift in (0, 1):
        g = Grid(32, 32)
        _limb(g, (15, 25), (15, 28), (13, 29 + shift), -1)
        _limb(g, (19, 24), (24, 24), (23, 28))
        g.poly([(12, 16), (22, 16), (24, 23), (21, 26), (10, 27), (8, 24)])
        _arm(g, (20, 18), (23, 16 + shift))
        g.blit(["##", "##"], 23, 14 + shift)
        _head(g, 1, shift, look=1)
        _scarf(g, 16 + shift, 11, [(8, 13), (8 - shift, 9), (6, 6 + shift)])
        frames.append(g.finish())
    return frames


def _dash():
    frames = []
    for step in (0, 1):
        g = Grid(32, 32)
        g.poly(
            [
                (16, 16),
                (24, 18),
                (23, 26),
                (17, 29),
                (10, 28),
                (1 + step, 29),
                (8, 25),
                (2 - step, 23),
                (12, 19),
            ]
        )
        _limb(g, (20, 27), (17, 29), (13, 30), -1)
        _head(g, 4, 4, eyes="squint")
        _scarf(g, 19, 13, [(9, 17 + step), (4, 18 - step), (0, 16 + step)])
        frames.append(g.finish())
    return frames


def _heal():
    """Kneeling, head bowed, motes of light rising."""
    motes = [
        [(5, 28), (27, 24), (8, 18)],
        [(5, 25), (27, 21), (8, 15), (26, 29)],
        [(5, 22), (27, 18), (8, 12), (26, 26), (3, 27)],
        [(5, 19), (27, 15), (26, 23), (3, 24), (10, 9)],
    ]
    frames = []
    for i, points in enumerate(motes):
        g = Grid(32, 32)
        swell = 1 if i in (1, 2) else 0
        g.poly([(11, 19), (21, 19), (25 + swell, 31), (26, 32), (6, 32), (7 - swell, 31)])
        _head(g, 1, 5 - swell, eyes="closed", look=1)
        _scarf(g, 21 - swell, 10, [(7, 24), (6, 27), (3, 29)])
        g.blit([".cc.", "ceec", ".cc."] if i % 2 == 0 else [".ee.", "eeee", ".ee."], 15, 26)
        for x, y in points:
            g.put(x, y, "c")
        g.put(points[0][0], points[0][1] - 1, "e")
        frames.append(g.finish())
    return frames


def _attack_forward():
    # Wind up: weight back, blade drawn behind.
    a = Grid(32, 32)
    _limb(a, (13, 25), (11, 28), (10, 30), -1)
    _limb(a, (18, 25), (20, 28), (20, 30))
    a.poly([(11, 15), (20, 15), (23, 27), (8, 27)])
    _arm(a, (13, 20), (8, 17))
    _head(a, -1, 0, eyes="squint")
    _scarf(a, 16, 9, [(7, 19), (5, 21)])
    _blade(a, (7, 15), (2, 7))

    # Strike: lunge, blade out.
    b = Grid(32, 32)
    _limb(b, (13, 25), (9, 28), (6, 30), -1)
    _limb(b, (19, 25), (23, 26), (23, 30))
    b.poly([(13, 16), (23, 16), (23, 27), (12, 27), (6, 25)])
    _head(b, 2, 1, eyes="squint")
    _arm(b, (20, 21), (25, 20))
    _scarf(b, 17, 12, [(8, 16), (4, 17), (0, 15)])
    _blade(b, (26, 20), (31, 19))

    # Follow through: blade swept low.
    c = Grid(32, 32)
    _limb(c, (13, 25), (10, 28), (8, 30), -1)
    _limb(c, (19, 25), (22, 27), (22, 30))
    c.poly([(12, 16), (22, 16), (24, 27), (10, 27), (7, 25)])
    _head(c, 1, 1)
    _arm(c, (20, 21), (24, 23))
    _scarf(c, 17, 11, [(7, 18), (4, 20), (1, 20)])
    _blade(c, (25, 23), (30, 27))
    return [a.finish(), b.finish(), c.finish()]


def _attack_up():
    frames = []
    # (hand, blade hilt, blade tip, head dy)
    for hand, hilt, tip, dy in (
        ((23, 23), (24, 23), (29, 27), 1),
        ((23, 14), (24, 13), (25, 2), -1),
        ((8, 14), (8, 13), (3, 6), 0),
    ):
        g = Grid(32, 32)
        _limb(g, (13, 25), (12, 28), (11, 30), -1)
        _limb(g, (18, 25), (20, 28), (20, 30))
        g.poly([(11, 15), (21, 15), (23, 27), (9, 27)])
        _head(g, 0, dy, eyes="squint", look=-1)
        _arm(g, (20 if hand[0] > 16 else 12, 20), hand)
        _scarf(g, 16 + dy, 10, [(7, 19), (5, 21)])
        _blade(g, hilt, tip)
        frames.append(g.finish())
    return frames


def _attack_down():
    frames = []
    for hand, hilt, tip in (
        ((23, 14), (24, 13), (28, 6)),
        ((21, 24), (21, 25), (21, 31)),
        ((23, 23), (24, 23), (30, 27)),
    ):
        g = Grid(32, 32)
        _limb(g, (13, 22), (8, 23), (8, 27), -1)
        _limb(g, (17, 22), (16, 27), (12, 28), -1)
        g.poly([(11, 14), (21, 14), (24, 23), (7, 23)])
        _head(g, 1, -2, eyes="squint", look=1)
        _arm(g, (20, 18), hand)
        _scarf(g, 14, 10, [(7, 11), (5, 7), (6, 3)])
        _blade(g, hilt, tip)
        frames.append(g.finish())
    return frames


def _hurt():
    frames = []
    for jolt in (0, 1):
        g = Grid(32, 32)
        _limb(g, (13, 25), (11, 28), (9, 30), -1)
        _limb(g, (17, 24), (23, 24), (25, 28 - jolt))
        g.poly([(9, 16), (19, 15), (22, 26), (8, 28), (4, 25 - jolt)])
        _head(g, -3 - jolt, 1, eyes="hurt", look=0)
        _scarf(g, 17, 9, [(22, 17 - jolt), (26, 19), (30, 15 + jolt)], front=True)
        frames.append(g.finish())
    return frames


def wanderer():
    sheet = Sheet("player", 32, 32)
    sheet.add("idle", [200, 200, 200, 120], _idle())
    sheet.add("run", 80, _run())
    sheet.add("jump", 100, _jump(), loops=False)
    sheet.add("fall", 100, _fall())
    sheet.add("wall_slide", 100, _wall_slide())
    sheet.add("dash", 100, _dash(), loops=False)
    sheet.add("heal", 150, _heal())
    sheet.add("attack_forward", 40, _attack_forward(), loops=False)
    sheet.add("attack_up", 40, _attack_up(), loops=False)
    sheet.add("attack_down", 40, _attack_down(), loops=False)
    sheet.add("hurt", 150, _hurt(), loops=False)
    return sheet


# --- slash ------------------------------------------------------------------------------


def _crescent(width, height, stage):
    """A forward slash filling `width` x `height`, sweeping from top to bottom."""
    g = Grid(width, height)
    cx, cy = 0.0, height / 2.0
    rx, ry = width - 0.5, height / 2.0
    # How much of the arc exists (start, end in -1..1 from top to bottom) and how thick.
    start, end, thick = [(-1.0, 0.3, 0.72), (-1.0, 1.0, 0.64), (-0.15, 1.0, 0.34)][stage]
    for y in range(height):
        for x in range(width):
            dx, dy = (x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry
            outer = dx * dx + dy * dy
            ix = (x + 0.5 - cx + width * thick * 0.55) / (rx * 1.02)
            inner = ix * ix + dy * dy * 1.25
            if outer <= 1.0 and inner > 1.0 and start <= dy <= end:
                edge = 1.0 - outer**0.5
                taper = min(dy - start, end - dy)
                if stage == 2:
                    g.put(x, y, "c" if edge < 0.12 else "C")
                elif edge < 0.16 and taper > 0.2:
                    g.put(x, y, "e")
                elif edge < 0.32:
                    g.put(x, y, "c")
                else:
                    g.put(x, y, "C")
    g.glow()
    return g


def _turn(g, down):
    """The forward slash turned to point up (or down)."""
    out = Grid(g.h, g.w)
    for y in range(g.h):
        for x in range(g.w):
            out.cells[x if down else g.w - 1 - x][y] = g.cells[y][x]
    return out


def slash():
    # Hit areas from docs/art-direction.md: forward 19x16, up and down 20x19 art px. All
    # three share one canvas; the game stretches the used part over the real hit area.
    sheet = Sheet("slash", 20, 19, anchor=(10, 10))
    forward, up, down = [], [], []
    for stage in range(3):
        for frames, piece in (
            (forward, _crescent(19, 16, stage)),
            (up, _turn(_crescent(19, 20, stage), False)),
            (down, _turn(_crescent(19, 20, stage), True)),
        ):
            g = sheet.grid()
            g.blit(piece.rows())
            frames.append(g)
    sheet.add("forward", 40, forward, loops=False)
    sheet.add("up", 40, up, loops=False)
    sheet.add("down", 40, down, loops=False)
    return sheet
