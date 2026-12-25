"""Things lying in a room: coins, shards, ability items, keys and charms, with the glint over
them and the burst when one is taken. Colors carry meaning (docs/art-direction.md): gold is
reward, pale gold is a key or ability, violet is a charm.
"""

from .canvas import Sheet


def _icon(sheet, rows, size=16, glow=True):
    """`rows` centered on the canvas, with its baked halo."""
    g = sheet.grid()
    g.blit(rows, (size - len(rows[0])) // 2, (size - len(rows)) // 2)
    if glow:
        g.glow()
    return g


_COIN = [
    ["...gggg...", ".ggGGgggo.", ".gGggggoo.", "ggGgoogggo", "ggGgoogggo",
     "ggggoogggo", "ggggoogggo", ".gggggggo.", ".ggggggoo.", "...oooo..."],
    ["....gg....", "...gGgo...", "..gGggoo..", "..gGoggo..", "..gGoggo..",
     "..ggoggo..", "..ggoggo..", "..ggggoo..", "...gggo...", "....oo...."],
    ["....Gg....", "....Ggo...", "....Ggo...", "....Ggo...", "....Ggo...",
     "....Ggo...", "....Ggo...", "....Ggo...", "....Ggo...", "....go...."],
    ["....gg....", "...oGgg...", "..ooggGg..", "..oggoGg..", "..oggoGg..",
     "..oggogg..", "..oggogg..", "..oogggg..", "...oggg...", "....oo...."],
]


def coin():
    s = Sheet("coin", 14, 14, anchor=(7, 14))
    s.add("idle", 120, [_icon(s, rows, 14) for rows in _COIN])
    return s


_SHARD = [
    "......G.....", ".....GGg....", "....GGggo...", "....Gggoo...", "...GGggoo...",
    "...Gggggo...", "..GGgggoo...", "..Gggggoo...", "..ogggoo.G..", "...oggoo.gg.",
    "....ooo..go.",
]

_DASH = [
    "uu....uu....", ".uu....uu...", "..uu....uu..", "...uu....uu.", "....uu....uu",
    "...uu....uu.", "..uu....uu..", ".uu....uu...", "uu....uu....",
]

_DOUBLE_JUMP = [
    ".....uu.....", "....uuuu....", "...uu..uu...", "..uu....uu..", ".uu......uu.",
    ".....uu.....", "....uuuu....", "...uu..uu...", "..uu....uu..", ".uu......uu.",
    "............", "..UUUUUUUU..",
]

_WALL_JUMP = [
    "UU..........", "tU......uuuu", "UU.......uuu", "tU......uuuu", "UU.....uuu.u",
    "tU....uuu...", "UU...uuu....", "tU..uuu.....", "UUuuu.......", "tU.uu.......",
    "UU..........", "tU..........",
]

_KEY = [
    "..uuuu......", ".uu..uu.....", ".u....u.....", ".uu..uu.....", "..uuuu......",
    "...uu.......", "...uu.......", "...uuUU.....", "...uu.......", "...uuUU.....",
    "...uu.......",
]

# 3x5 digits for the key's number, beside its shaft.
_DIGITS = {
    1: [".u.", "uu.", ".u.", ".u.", "uuu"],
    2: ["uuu", "..u", "uuu", "u..", "uuu"],
    3: ["uuu", "..u", ".uu", "..u", "uuu"],
    4: ["u.u", "u.u", "uuu", "..u", "..u"],
    5: ["uuu", "u..", "uuu", "..u", "uuu"],
    6: ["uuu", "u..", "uuu", "u.u", "uuu"],
    7: ["uuu", "..u", "..u", ".u.", ".u."],
    8: ["uuu", "u.u", "uuu", "u.u", "uuu"],
}


def items():
    s = Sheet("items", 16, 16, anchor=(8, 16))
    s.add("shard", 200, [_icon(s, _SHARD)])
    s.add("dash", 200, [_icon(s, _DASH)])
    s.add("double_jump", 200, [_icon(s, _DOUBLE_JUMP)])
    s.add("wall_jump", 200, [_icon(s, _WALL_JUMP)])
    for number, digit in _DIGITS.items():
        g = _icon(s, _KEY, glow=False)
        g.blit(digit, 10, 8)
        g.glow()
        s.add(f"key{number}", 200, [g])
    return s


# One shape per charm id in assets/charms.ron; "other" is for a charm added later.
_CHARMS = {
    "heart": [
        ".mm...mm.", "mnnm.mmmm", "mnmmmmmmm", "mmmmmmmmm", ".mmmmmmm.",
        "..mmmmm..", "...mmm...", "....m....",
    ],
    "swift": [
        "......nnm", "....nnmmm", "...nmmnm.", "..nmmnmm.", ".nmmnmm..",
        ".mmnmm...", ".mnmm....", "nM.......", "n........",
    ],
    "sharp": [
        "........n", ".......nm", "......nmm", ".....nmm.", "m...nmm..",
        ".m.nmm...", "..mmm....", "..mm.....", ".m..m....", "m........",
    ],
    "ward": [
        "nnnnnnnnn", "nmmmnmmmm", "nmmmnmmmm", "nnnnnnnnm", "nmmmnmmmm",
        ".mmmnmmm.", "..mmnmm..", "...mnm...", "....m....",
    ],
    "wisp_lantern": [
        "...mmm...", "..m...m..", ".mmmmmmm.", ".m..n..m.", ".m.nnn.m.",
        ".m.nnn.m.", ".m..n..m.", ".mmmmmmm.", "..mmmmm..",
    ],
    "gleaning_sack": [
        "..m...m..", "...mmm...", "...MMM...", "..mmmmm..", ".mnmmmmm.",
        "mnmmmmmmm", "mmmmmmmmm", "mmmmmmmmm", ".mmmmmmm.",
    ],
    "mending_knot": [
        ".mmm.mmm.", "m...m...m", "m..m.m..m", "m..n.m..m", ".mm.n.mm.",
        "...m.m...", "..m...m..", ".n.....n.",
    ],
    "hush_veil": [
        "...mmm...", "..mnmmm..", ".mnMMMmm.", ".mM...Mm.", "mmMn.nMmm",
        "mmM...Mmm", "mmmMMMmmm", "mmmmmmmmm", "m.mm.mm.m",
    ],
    "still_pool": [
        "....n....", "...nmm...", "..nmmmm..", "...mmm...", ".........",
        "..mmmmm..", "mm.....mm", ".mm...mm.", "...mmm...",
    ],
    "other": [
        "....m....", "...mnm...", "..mnmmm..", ".mnmmmmm.", "..mmmmm..",
        "...mmm...", "....m....",
    ],
}


def charms():
    s = Sheet("charms", 14, 14, anchor=(7, 14))
    for name, rows in _CHARMS.items():
        s.add(name, 200, [_icon(s, rows, 14)])
    return s


def glint():
    """A four-point sparkle that passes over a pickup now and then. White: the game tints it."""
    s = Sheet("glint", 7, 7, anchor=(3, 7))
    frames = []
    for reach in (1, 2, 3, 2):
        g = s.grid()
        for d in range(1, reach + 1):
            ch = "W" if d < reach else "7"
            for x, y in ((3 + d, 3), (3 - d, 3), (3, 3 + d), (3, 3 - d)):
                g.put(x, y, ch)
        g.put(3, 3, "W")
        frames.append(g)
    s.add("idle", 70, frames, loops=False)
    return s


def burst():
    """What a taken pickup leaves: a ring of sparks flying out. White: the game tints it."""
    s = Sheet("burst", 24, 24, anchor=(12, 24))
    ways = ((1, 0), (.7, .7), (0, 1), (-.7, .7), (-1, 0), (-.7, -.7), (0, -1), (.7, -.7))
    frames = []
    for step, (reach, ch) in enumerate(((2, "W"), (5, "W"), (7, "W"), (9, "7"), (11, "8"))):
        g = s.grid()
        if step == 0:
            g.ellipse(12, 12, 4, 4, "W")
        for i, (dx, dy) in enumerate(ways):
            r = reach if i % 2 == 0 else reach * 0.75
            x, y = round(11.5 + dx * r), round(11.5 + dy * r)
            g.put(x, y, ch)
            if step < 3:
                g.put(round(11.5 + dx * (r - 1.5)), round(11.5 + dy * (r - 1.5)), "7")
                g.put(x + 1, y, ch)
        frames.append(g)
    s.add("idle", 80, frames, loops=False)
    return s
