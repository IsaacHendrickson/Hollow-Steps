"""The regular enemies, all facing right. Every one has its own outline; pose names match
the ones its behavior uses (docs/art-direction.md, "Warnings").

Warning frames use the flash color `w` first, then danger `d`.
"""

from .canvas import Grid, Sheet
from .shatter import shatter


def _done(g):
    return g.finish()


def _eye(g, x, y, ch="d", size=4):
    """A round glowing eye with a hot core."""
    if size == 4:
        g.blit([".XX.", "XXXX", "XXXX", ".XX."], x, y)
        g.blit(["yy", "yy"], x + 1, y + 1)
    elif size == 3:
        g.blit([".X.", "XXX", ".X."], x, y)
        g.put(x + 1, y + 1, "y")
    else:
        g.blit(["XX", "XX"], x, y)
        g.put(x + 1, y, "y")
    g.recolor("X", ch)


def _hot(pulse):
    """The accent of warning frame `pulse`: flash, then danger."""
    return "w" if pulse == 0 else "d"


# --- chase: a bristling round charger (24x24) --------------------------------------------

_CHASE = [
    ".......3.....3..........",
    "......3d3...3d3...3.....",
    ".......Dd3.3dD...3d3....",
    "...33...Dd3.D#..3dD.....",
    "..3dd3..#D#####3dD......",
    "...3DdD#########D#......",
    ".....D############4.....",
    "....#########dddd##4....",
    ".###########dddddd#4....",
    "..##########ddyydd##....",
    "...#########ddyydd##....",
    "...##########dddd###....",
    "...#################....",
    "...#################....",
    "....#########d#d#d#.....",
    "....###############.....",
    ".....#############......",
    "......###########.......",
]
_CHASE_LEGS = {
    "stand": [".......##.....##........", ".......##.....##........", "......###....###........"],
    "splay": ["......##.......##.......", ".....##.........##......", "....###.........###....."],
    "cross": [".........##.##..........", "..........###...........", ".........######........."],
    "kick": [".......##.....##........", "......##.......##.......", "......###......##......."],
}


def _chase_ref(dy, legs, eye=True):
    g = Grid(24, 24)
    g.blit(_CHASE, 0, 3 + dy)
    # The legs fill whatever the body's bob leaves under it.
    rows = _CHASE_LEGS[legs]
    if dy == 0:
        g.blit(rows, 0, 21)
    elif dy > 0:
        g.blit(rows[1:], 0, 22)
    else:
        g.blit([rows[0]] + rows, 0, 20)
    if not eye:
        g.recolor("y", "d")
        for y in (10 + dy, 11 + dy, 14 + dy):
            for x in range(12, 18):
                if g.get(x, y) == "d":
                    g.put(x, y, "#")
    return g


def _spikes(g, spikes, tip):
    for base, end in spikes:
        g.line(base, end, "D", 2)
        g.line(base, end, "d")
        g.put(*end, tip)


def _chase_windup(pulse):
    """Flattened and coiled, spikes standing tall."""
    g = Grid(24, 24)
    hot = _hot(pulse)
    back = pulse
    _spikes(
        g,
        [((5, 14), (1, 6 + back)), ((8, 13), (6, 3 + back)), ((12, 13), (13, 2 + back)), ((15, 14), (20, 6 + back))],
        hot,
    )
    g.ellipse(11.5 - back * 0.5, 18.0, 11.0, 5.5)
    g.poly([(1, 17), (0, 14), (4, 16)])
    g.line((5, 21), (3, 23), "#", 2)
    g.line((16, 21), (19, 23), "#", 2)
    g.blit(["XXXXX", ".XyyX"], 15 - back, 15)
    g.blit(["X.X.X.X", ".X.X.X."], 13 - back, 19)
    g.recolor("X", hot)
    return _done(g)


def _chase_strike(step):
    """Stretched into the lunge, spikes swept back, jaws open."""
    g = Grid(24, 24)
    _spikes(g, [((8, 12), (0, 9 + step)), ((11, 10), (3, 6 - step)), ((15, 10), (8, 4 + step))], "d")
    g.ellipse(13.5, 15.5, 10.0, 6.5)
    g.poly([(6, 14), (0, 15), (6, 19)])
    g.line((8, 20), (3, 23 - step), "#", 2)
    g.line((14, 20), (10, 23 - step), "#", 2)
    g.line((18, 20), (22, 22), "#", 2)
    _eye(g, 17, 10)
    g.poly([(17, 17), (24, 16), (24, 20), (18, 20)], ".")
    g.blit(["d.d.d", ".....", "d.d.d"], 18, 16)
    return _done(g)


def _chase_hurt():
    g = Grid(24, 24)
    _spikes(g, [((6, 16), (1, 13)), ((9, 14), (6, 10)), ((13, 14), (12, 9))], "d")
    g.ellipse(11.0, 18.0, 9.0, 5.5)
    g.line((6, 21), (4, 23), "#", 2)
    g.line((15, 21), (17, 23), "#", 2)
    g.blit(["d...", ".dd.", "d..."], 14, 16)
    return _done(g)


def chase():
    sheet = Sheet("chase", 24, 24)
    idle = [_chase_ref(0, "stand"), _chase_ref(1, "stand"), _chase_ref(0, "stand"), _chase_ref(1, "stand", eye=False)]
    sheet.add("idle", 200, idle)
    move = [_chase_ref(0, "splay"), _chase_ref(-1, "kick"), _chase_ref(0, "cross"), _chase_ref(1, "stand")]
    sheet.add("move", 100, move)
    sheet.add("windup", 80, [_chase_windup(0), _chase_windup(1)])
    sheet.add("strike", 60, [_chase_strike(0), _chase_strike(1)], loops=False)
    sheet.add("hurt", 150, [_chase_hurt()], loops=False)
    sheet.add("death", 100, shatter(idle[0], 4, 6), loops=False)
    return sheet


# --- patrol: a horned shell crawler (24x24) ----------------------------------------------


def _patrol_frame(bob=0, legs=(0, 0, 0), head=0, eye=True, antenna=0):
    g = Grid(24, 24)
    # Legs first, so the shell sits over them.
    for x, step in zip((5, 10, 15), legs):
        g.line((x, 19), (x + step, 22), "#", 2)
        g.put(x + step + 2, 23, "#")
        g.put(x + step + 1, 23, "#")
        g.put(x + step, 23, "#")
    dome = Grid(24, 24)
    dome.ellipse(9.5, 17.5 + bob, 9.0, 10.0)
    for y in range(20 + bob, 24):
        dome.cells[y] = ["."] * 24
    g.blit(dome.rows())
    # Three blunt spikes on the back, then the plate seams.
    for x, y in ((4, 10), (9, 7), (14, 8)):
        g.line((x, y + bob), (x - 1, y - 3 + bob), "D", 2)
        g.put(x - 1, y - 3 + bob, "d")
        g.put(x, y - 2 + bob, "d")
    g.path([(5, 18 + bob), (6, 13 + bob), (9, 10 + bob)], "D")
    g.path([(11, 18 + bob), (11, 13 + bob), (13, 10 + bob)], "D")
    hx = head
    g.ellipse(19.5 + hx, 18.5 + bob, 3.8, 3.6)
    # A thick horn that hooks forward and up, red only at the point.
    horn = bob - antenna
    g.poly(
        [
            (18 + hx, 15 + bob),
            (21 + hx, 12 + bob),
            (22 + hx, 8 + horn),
            (24 + hx, 7 + horn),
            (24 + hx, 13 + bob),
            (21 + hx, 16 + bob),
        ]
    )
    g.line((22 + hx, 9 + horn), (23 + hx, 7 + horn), "d")
    g.put(23 + hx, 8 + horn, "d")
    if eye:
        _eye(g, 19 + hx, 15 + bob, "d", 3)
    else:
        g.line((19 + hx, 17 + bob), (21 + hx, 17 + bob), "D")
    g.put(21 + hx, 20 + bob, "d")
    g.put(19 + hx, 20 + bob, "d")
    return _done(g)


def patrol():
    sheet = Sheet("patrol", 24, 24)
    idle = [
        _patrol_frame(),
        _patrol_frame(bob=1),
        _patrol_frame(antenna=1),
        _patrol_frame(bob=1, eye=False),
    ]
    sheet.add("idle", 200, idle)
    move = [
        _patrol_frame(legs=(-2, 1, -1)),
        _patrol_frame(bob=1, legs=(0, 0, 0)),
        _patrol_frame(legs=(1, -2, 2)),
        _patrol_frame(bob=1, legs=(0, 0, 0), antenna=1),
    ]
    sheet.add("move", 100, move)
    sheet.add("hurt", 150, [_patrol_frame(bob=1, head=-3, eye=False)], loops=False)
    sheet.add("death", 100, shatter(idle[0], 4, 6), loops=False)
    return sheet


# --- scout: a long-legged hopper (24x28) --------------------------------------------------


def _leg(g, points, foot=2):
    g.path(points, "#", 2)
    x, y = points[-1]
    g.line((x, y + 1), (x + foot, y + 1), "#")


def _feelers(g, left, right, tip="d"):
    for points in (left, right):
        g.path(points, "#")
        g.put(*points[-1], tip)


def _scout_stand(bob=0, sway=0, eye="d", spread=0):
    g = Grid(24, 28)
    _leg(g, [(9, 19), (2 - spread, 11 + bob), (5, 26)])
    _feelers(g, [(12, 10 + bob), (10 - sway, 5 + bob), (6 - sway, 3 + bob)], [(17, 9 + bob), (19 + sway, 4 + bob), (22, 3 + bob + sway)])
    g.ellipse(10.0, 19.0 + bob, 5.5, 5.5)
    g.ellipse(14.0, 13.5 + bob, 6.0, 5.0)
    _leg(g, [(14, 20 + bob), (17 + spread, 23), (16, 26)])
    _leg(g, [(10, 21 + bob), (6 - spread, 19 + bob), (9, 26)])
    _eye(g, 14, 10 + bob, eye, 4)
    g.blit(["X", "X"], 19, 12 + bob)
    g.recolor("X", eye)
    g.put(16, 16 + bob, "d")
    g.put(18, 16 + bob, "d")
    g.put(7, 17 + bob, "D")
    g.put(9, 16 + bob, "D")
    return _done(g)


def _scout_crouch(pulse):
    """Flat to the ground, knees out, feelers laid back."""
    g = Grid(24, 28)
    hot = _hot(pulse)
    _feelers(g, [(12, 18), (6, 17 + pulse), (1, 19)], [(14, 17), (8, 13 + pulse), (2, 13)], hot)
    _leg(g, [(8, 23), (1, 18 + pulse), (3, 26)])
    _leg(g, [(16, 23), (22, 19 + pulse), (20, 26)])
    g.ellipse(10.0, 23.5, 7.5, 4.5)
    g.ellipse(14.5, 21.5 + pulse * 0.5, 6.5, 4.5)
    _eye(g, 15, 19 + pulse, hot, 4)
    g.blit(["d.d.d"], 14, 25)
    g.put(8, 21, "D")
    return _done(g)


def _scout_leap(step):
    g = Grid(24, 28)
    _feelers(g, [(13, 5), (8, 7 + step), (4, 11)], [(17, 4), (21, 7), (22, 12 + step)])
    _leg(g, [(9, 17), (5, 21), (2, 25 + step)], -1)
    _leg(g, [(13, 18), (11, 22), (8 + step, 26)], -1)
    g.ellipse(11.0, 15.0, 5.0, 7.0)
    g.ellipse(14.5, 8.0, 5.5, 5.0)
    _leg(g, [(15, 14), (19, 17), (18, 20)], 1)
    _eye(g, 15, 5, "d", 4)
    g.put(17, 11, "d")
    g.put(19, 10, "d")
    return _done(g)


def _scout_windup(pulse):
    """Curled into a ball overhead, about to drop."""
    g = Grid(24, 28)
    hot = _hot(pulse)
    _feelers(g, [(9, 9), (6, 4), (6, 1 + pulse)], [(16, 9), (18, 4), (18, 1 + pulse)], hot)
    _leg(g, [(7, 17), (1, 10 + pulse), (2, 18)], -1)
    _leg(g, [(17, 17), (22, 10 + pulse), (21, 18)], 1)
    g.ellipse(12.0, 16.0, 8.0, 8.0)
    _eye(g, 13, 13, hot, 4)
    g.blit(["X..X"], 6, 14)
    g.recolor("X", hot)
    g.blit(["d.d.d.d", ".d.d.d."], 9, 20)
    return _done(g)


def _scout_stomp(step):
    g = Grid(24, 28)
    _feelers(g, [(9, 9), (6, 5), (7, 1 + step)], [(15, 9), (18, 5), (17, 1 + step)])
    g.ellipse(12.0, 14.0, 6.0, 7.5)
    _leg(g, [(8, 18), (6, 21), (7, 26)], 1)
    _leg(g, [(15, 18), (17, 21), (16, 26)], 1)
    _eye(g, 13, 14, "d", 4)
    g.put(9, 17, "d")
    for x in (6, 7, 8, 9, 15, 16, 17, 18):
        g.put(x, 27, "d")
    return _done(g)


def _scout_hurt():
    g = Grid(24, 28)
    _feelers(g, [(9, 17), (4, 16), (2, 20)], [(13, 16), (9, 11), (4, 11)])
    _leg(g, [(7, 23), (2, 20), (4, 26)])
    _leg(g, [(15, 23), (21, 21), (19, 26)])
    g.ellipse(10.0, 23.0, 7.0, 4.5)
    g.ellipse(12.0, 20.0, 6.0, 4.5)
    g.blit(["d..", ".dd", "d.."], 13, 18)
    return _done(g)


def scout():
    sheet = Sheet("scout", 24, 28)
    idle = [_scout_stand(), _scout_stand(bob=1), _scout_stand(sway=1), _scout_stand(bob=1, eye="D")]
    sheet.add("idle", 200, idle)
    sheet.add("move", 100, [_scout_stand(), _scout_stand(bob=-2, spread=-1), _scout_stand(sway=1), _scout_stand(bob=2, spread=1)])
    sheet.add("crouch", 80, [_scout_crouch(0), _scout_crouch(1)])
    sheet.add("leap", 60, [_scout_leap(0), _scout_leap(1)], loops=False)
    sheet.add("windup", 80, [_scout_windup(0), _scout_windup(1)])
    sheet.add("stomp", 60, [_scout_stomp(0), _scout_stomp(1)], loops=False)
    sheet.add("hurt", 150, [_scout_hurt()], loops=False)
    sheet.add("death", 100, shatter(idle[0], 4, 6), loops=False)
    return sheet


# --- scittish: a round owl that spits (32x28) ---------------------------------------------

_OWL_WINGS = {
    "up": [(13, 14), (0, 2), (1, 9), (3, 12), (4, 12), (5, 16), (7, 16), (9, 20), (13, 21)],
    "half_up": [(13, 13), (0, 8), (1, 13), (3, 15), (4, 14), (5, 19), (7, 18), (9, 22), (13, 21)],
    "mid": [(13, 13), (6, 13), (0, 16), (2, 19), (4, 19), (4, 22), (7, 21), (8, 24), (13, 22)],
    "half_down": [(13, 14), (6, 16), (2, 21), (2, 25), (5, 23), (6, 26), (9, 23), (13, 23)],
    "down": [(13, 15), (7, 19), (4, 27), (7, 25), (8, 27), (10, 24), (12, 26), (14, 21)],
}


def _wing(g, points, dx=0, dy=0, mirror=True):
    left = [(x + dx, y + dy) for x, y in points]
    g.poly(left)
    tips = [p for p in left if p[0] <= min(q[0] for q in left) + 1]
    for x, y in tips[:1]:
        g.put(x + 1, y, "D")
        g.put(x, y, "d")
    if mirror:
        right = [(32 - x + 2 * dx, y) for x, y in left]
        g.poly(right)
        for x, y in tips[:1]:
            g.put(31 - x + 2 * dx, y, "d")
            g.put(30 - x + 2 * dx, y, "D")


def _owl(wing, bob=0, eye="d", dx=0, beak="shut", puff=0):
    g = Grid(32, 28)
    _wing(g, _OWL_WINGS[wing], dx, bob)
    cx = 16.0 + dx
    g.ellipse(cx, 18.0 + bob, 7.5 + puff, 9.0 + puff)
    g.poly([(11 + dx, 12 + bob), (8 + dx - puff, 4 + bob), (15 + dx, 10 + bob)])
    g.poly([(17 + dx, 10 + bob), (24 + dx + puff, 4 + bob), (21 + dx, 13 + bob)])
    g.line((13 + dx, 26 + bob), (12 + dx, 27), "#")
    g.line((19 + dx, 26 + bob), (20 + dx, 27), "#")
    g.put(13 + dx, 27, "D")
    g.put(21 + dx, 27, "D")
    if eye == "shut":
        g.line((13 + dx, 15 + bob), (15 + dx, 15 + bob), "D")
        g.line((19 + dx, 15 + bob), (21 + dx, 15 + bob), "D")
    else:
        _eye(g, 12 + dx, 13 + bob, eye, 4)
        _eye(g, 18 + dx, 13 + bob, eye, 4)
    mouth = "d" if eye in ("d", "shut") else eye
    if beak == "open":
        g.blit(["XXXX.", ".XXXX", "...XX", ".....", "..XX.", "XXX.."], 17 + dx, 17 + bob)
    else:
        g.blit(["XXXX", ".XXX", "..X."], 16 + dx, 18 + bob)
    g.recolor("X", mouth)
    g.put(12 + dx, 22 + bob, "D")
    g.put(14 + dx, 23 + bob, "D")
    g.put(16 + dx, 22 + bob, "D")
    return _done(g)


def scittish():
    sheet = Sheet("scittish", 32, 28)
    idle = [_owl("mid"), _owl("half_down", bob=-1), _owl("mid"), _owl("half_up", eye="shut")]
    sheet.add("idle", 200, idle)
    sheet.add("move", 100, [_owl("up"), _owl("mid", bob=-1), _owl("down", bob=-1), _owl("mid")])
    sheet.add("fly_up", 60, [_owl("half_up"), _owl("up")], loops=False)
    sheet.add("fly_down", 60, [_owl("half_down", bob=-1), _owl("down", bob=-1)], loops=False)
    sheet.add(
        "windup",
        80,
        [_owl("up", eye="w", beak="open", puff=1.5, bob=-1), _owl("half_up", eye="d", beak="open", puff=2.0, bob=-1)],
    )
    sheet.add(
        "recoil",
        60,
        [_owl("down", dx=-3, beak="open", bob=-1), _owl("half_down", dx=-2, beak="open")],
        loops=False,
    )
    sheet.add("hurt", 150, [_owl("half_up", eye="shut", dx=-2, beak="open")], loops=False)
    sheet.add("death", 100, shatter(idle[0], 4, 7), loops=False)
    return sheet


# --- swooper: a cave bat (32x24) -----------------------------------------------------------

_BAT_WINGS = {
    "folded": [(13, 11), (7, 15), (6, 23), (9, 21), (11, 23), (14, 20)],
    "up": [(12, 15), (1, 1), (5, 4), (1, 8), (6, 9), (3, 14), (8, 14), (12, 20)],
    "half": [(12, 14), (0, 9), (3, 12), (0, 17), (5, 16), (5, 21), (12, 20)],
    "down": [(12, 13), (3, 16), (0, 23), (4, 20), (6, 23), (8, 19), (13, 21)],
    "spread": [(13, 12), (0, 0), (7, 3), (0, 7), (6, 9), (0, 15), (7, 15), (5, 20), (13, 19)],
    "flat": [(12, 18), (4, 19), (0, 23), (3, 22), (4, 24), (8, 22), (10, 24), (13, 22)],
}


def _bat_wings(g, pose, dx=0, dy=0, bones=None):
    for mirror in (False, True):
        points = [((32 - x) if mirror else x, y + dy) for x, y in _BAT_WINGS[pose]]
        points = [(x + dx, y) for x, y in points]
        g.poly(points)
        if pose != "folded":
            # Finger bones show the membrane is a wing, not a lump.
            elbow = points[0]
            g.line(elbow, points[1], "D")
            if bones:
                g.line(elbow, points[1], bones)
            g.put(points[1][0], points[1][1], "d")


def _bat(wings, bob=0, eye="d", dx=0, mouth="shut", low=0, bones=None):
    g = Grid(32, 24)
    _bat_wings(g, wings, dx, bob, bones)
    cx, cy = 16.0 + dx, 16.5 + bob + low
    g.ellipse(cx, cy, 6.5 + low * 0.6, 6.5 - low * 0.5)
    ear = 3 * low // 2
    g.poly([(11 + dx, 13 + bob + low), (8 + dx, 4 + bob + ear * 2), (15 + dx, 10 + bob + low)])
    g.poly([(17 + dx, 10 + bob + low), (24 + dx, 4 + bob + ear * 2), (21 + dx, 13 + bob + low)])
    g.line((13 + dx, 22), (12 + dx, 23), "D")
    g.line((19 + dx, 22), (20 + dx, 23), "D")
    y = 13 + bob + low
    if eye == "shut":
        g.line((15 + dx, y + 1), (16 + dx, y + 1), "D")
        g.line((20 + dx, y + 1), (21 + dx, y + 1), "D")
    else:
        _eye(g, 15 + dx, y, eye, 2)
        _eye(g, 20 + dx, y, eye, 2)
        if eye != "D":
            g.put(14 + dx, y - 1, eye)
            g.put(22 + dx, y - 1, eye)
    if mouth == "open":
        g.blit(["XXXXXX", "y....y", "X....X", ".XXXX."], 15 + dx, y + 3)
        g.recolor("X", eye if eye in ("w", "d") else "d")
    elif not low:
        g.put(17 + dx, y + 4, "y")
        g.put(20 + dx, y + 4, "y")
    return _done(g)


def _bat_dive(step):
    """Head first and streamlined, wings swept up and back."""
    g = Grid(32, 24)
    g.poly([(18, 11), (0, 1 + step), (7, 8), (1, 9 + step), (9, 13), (5, 16 - step), (17, 18)])
    g.poly([(22, 10), (8, 0 + step), (14, 7), (11, 8), (20, 14)])
    g.line((17, 11), (1, 2 + step), "D")
    g.put(0, 1 + step, "d")
    g.put(8, step, "d")
    g.ellipse(20.0, 15.5, 7.5, 5.5)
    g.poly([(18, 12), (13, 6), (23, 10)])
    g.poly([(23, 11), (22, 4), (27, 13)])
    g.line((17, 20), (21, 23), "#", 2)
    g.line((23, 19), (27, 22), "#", 2)
    g.put(22, 23, "d")
    g.put(28, 22, "d")
    _eye(g, 22, 13, "d", 2)
    _eye(g, 26, 14, "d", 2)
    g.blit(["dddd", "y..y", ".dd."], 23, 17)
    return _done(g)


def swooper():
    sheet = Sheet("swooper", 32, 24)
    idle = [_bat("folded"), _bat("folded", bob=1), _bat("folded"), _bat("folded", bob=1, eye="shut")]
    sheet.add("idle", 200, idle)
    sheet.add("move", 100, [_bat("up"), _bat("half"), _bat("down"), _bat("half")])
    sheet.add("fly_up", 100, [_bat("half", bob=-1), _bat("up")])
    sheet.add("fly_down", 100, [_bat("half"), _bat("down", bob=-1)])
    sheet.add(
        "windup",
        80,
        [_bat("spread", eye="w", mouth="open", bones="w"), _bat("spread", eye="d", mouth="open", bob=-1, bones="d")],
    )
    sheet.add("strike", 60, [_bat_dive(0), _bat_dive(1)], loops=False)
    sheet.add("crouch", 200, [_bat("flat", eye="D", low=2), _bat("flat", eye="shut", low=2, dx=1)])
    sheet.add("hurt", 150, [_bat("half", eye="shut", dx=-2, mouth="open")], loops=False)
    sheet.add("death", 100, shatter(_bat("half"), 4, 7), loops=False)
    return sheet


# --- brute: a horned stone giant (40x44) ---------------------------------------------------


def _fist(g, x, y, rx=5.5, ry=5.0):
    g.ellipse(x, y, rx, ry)


def _arm(g, shoulder, elbow, fist, width=3, lit=False):
    part = Grid(g.w, g.h)
    part.path([shoulder, elbow, fist], "#", width + 1)
    _fist(part, fist[0] + 0.5, fist[1] + 0.5)
    g.layer(part, lit)


def _brute(dy=0, head=(0, 0), back=((10, 20), (5, 28), (6, 37)), front=((30, 20), (35, 28), (33, 37)),
           legs=(0, 0), eye="d", lean=0, crack="D"):
    g = Grid(40, 44)
    _arm(g, *back)
    # Legs and feet.
    for x, step in ((10, legs[0]), (22, legs[1])):
        g.poly([(x + 1, 32 + dy), (x + 8, 32 + dy), (x + 7 + step, 44), (x - 1 + step, 44)])
        g.poly([(x - 1 + step, 41), (x + 9 + step, 41), (x + 10 + step, 44), (x - 2 + step, 44)])
    g.poly(
        [
            (7 + lean, 17 + dy),
            (14 + lean, 9 + dy),
            (24 + lean, 9 + dy),
            (34 + lean, 16 + dy),
            (31 + lean, 29 + dy),
            (28, 37 + min(dy, 4)),
            (12, 37 + min(dy, 4)),
            (8 + lean, 29 + dy),
        ]
    )
    # Rock plates break the shoulder line.
    g.poly([(9 + lean, 15 + dy), (10 + lean, 9 + dy), (15 + lean, 11 + dy)])
    g.poly([(14 + lean, 11 + dy), (17 + lean, 6 + dy), (21 + lean, 10 + dy)])
    hx, hy = 25 + head[0] + lean, 16 + head[1] + dy
    g.ellipse(hx, hy, 6.5, 6.5)
    g.path([(hx - 4, hy - 5), (hx - 6, hy - 9), (hx - 4, hy - 12)], "#", 2)
    g.path([(hx + 4, hy - 5), (hx + 7, hy - 8), (hx + 7, hy - 12)], "#", 2)
    for x, y in ((hx - 4, hy - 12), (hx - 4, hy - 11), (hx + 7, hy - 12), (hx + 7, hy - 11)):
        g.put(x, y, "d")
    if eye in ("D", "shut"):
        g.line((hx - 2, hy), (hx - 1, hy), "D")
        g.line((hx + 3, hy), (hx + 4, hy), "D")
    else:
        g.blit(["X...", "XyX.", ".XXX"], hx - 4, hy - 2)
        g.blit(["...X", ".XyX", "XXX."], hx + 2, hy - 2)
        g.recolor("X", eye)
        for x in range(hx - 3, hx + 6, 2):
            g.put(x, hy + 4, eye)
            g.put(x + 1, hy + 3, eye)
    cx, cy = 17 + lean, 20 + dy
    g.path([(cx, cy), (cx + 3, cy + 3), (cx + 1, cy + 6), (cx + 4, cy + 10)], crack)
    g.path([(cx + 3, cy + 3), (cx + 7, cy + 4)], crack)
    g.path([(cx + 1, cy + 6), (cx - 3, cy + 8)], crack)
    _arm(g, *front, lit=True)
    return _done(g)


def _brute_windup(pulse):
    hot = _hot(pulse)
    return _brute(
        dy=1 - pulse,
        head=(1, 2),
        back=((10, 19), (3, 13), (6, 5 + pulse)),
        front=((31, 19), (37, 13), (33, 5 + pulse)),
        eye=hot,
        crack=hot,
    )


def _brute_stomp(step):
    return _brute(
        dy=6,
        head=(2, 1),
        back=((14, 26), (20, 33), (26, 38 - step)),
        front=((30, 27), (35, 32), (33, 38 - step)),
        legs=(-2, 1),
        lean=2,
        eye="d",
        crack="d",
    )


def _brute_spent(step):
    return _brute(
        dy=7 + step,
        head=(1, 3),
        back=((9, 27), (4, 34), (5, 38)),
        front=((31, 27), (35, 34), (34, 38)),
        lean=1,
        eye="D",
    )


def brute():
    sheet = Sheet("brute", 40, 44)
    idle = [
        _brute(),
        _brute(dy=1),
        _brute(dy=1, head=(0, 1)),
        _brute(head=(0, -1)),
    ]
    sheet.add("idle", 200, idle)
    move = [
        _brute(legs=(-3, 2), back=((10, 20), (7, 29), (10, 37)), front=((30, 20), (35, 27), (31, 36))),
        _brute(dy=1),
        _brute(legs=(2, -3), back=((10, 20), (4, 27), (4, 36)), front=((30, 20), (36, 29), (35, 37))),
        _brute(dy=-1),
    ]
    sheet.add("move", 100, move)
    sheet.add("windup", 80, [_brute_windup(0), _brute_windup(1)])
    sheet.add("stomp", 60, [_brute_stomp(0), _brute_stomp(1)], loops=False)
    sheet.add("crouch", 200, [_brute_spent(0), _brute_spent(1)])
    sheet.add("hurt", 150, [_brute(head=(-3, 1), lean=-2, eye="shut")], loops=False)
    sheet.add("death", 100, shatter(idle[0], 4, 9), loops=False)
    return sheet


# --- spitter: a bulb toad with a spout (24x24) --------------------------------------------

def _gourd(sac=(7.5, 15.5, 6.0), head=(17.0, 9.0), snout=(22.0, 9.0), eye="d", foot=0, spot="D"):
    """A swollen back bulb, an upright neck and a flared mouth."""
    g = Grid(24, 24)
    sx, sy, r = sac
    hx, hy = head
    mx, my = snout
    g.ellipse(11.0, 21.5, 9.0, 2.6)
    for x in (4, 9, 14):
        g.line((x + foot, 23), (x + foot + 2, 23), "#")
    g.ellipse(sx, sy, r, r)
    neck = (14.5, 19.0)
    bend = ((neck[0] + hx) / 2 + 1.0, (neck[1] + hy) / 2 + 0.5)
    g.path([(15, 20), (int(bend[0]), int(bend[1])), (int(hx) - 1, int(hy))], "#", 3)
    g.ellipse(hx, hy, 3.6, 3.6)
    # The snout widens into a lip.
    ux, uy = mx - hx, my - hy
    length = max((ux * ux + uy * uy) ** 0.5, 1.0)
    ux, uy = ux / length, uy / length
    nx, ny = -uy, ux
    g.poly(
        [
            (hx + nx * 1.5, hy + ny * 1.5),
            (mx + nx * 3.0, my + ny * 3.0),
            (mx - nx * 3.0, my - ny * 3.0),
            (hx - nx * 1.5, hy - ny * 1.5),
        ]
    )
    # The open mouth: a red rim round a dark throat.
    lip = "d" if spot == "D" else spot
    for k in (-2.6, -1.6, -0.6, 0.4, 1.4, 2.4):
        x = int(round(mx + nx * k - ux * 0.6))
        y = int(round(my + ny * k - uy * 0.6))
        g.put(x, y, lip if abs(k) > 1.0 else "D")
    ex, ey = int(hx) - 1, int(hy) - 2
    if eye == "shut":
        g.line((ex, ey + 1), (ex + 2, ey + 1), "D")
    else:
        _eye(g, ex, ey, eye, 3)
    # Pustules on the bulb: the thing that glows before a shot.
    for dx, dy, size in ((-3, -3, 2), (1, -1, 2), (-2, 2, 2), (3, 3, 1), (2, -5, 1)):
        px, py = int(round(sx + dx * r / 6.5)), int(round(sy + dy * r / 6.5))
        g.put(px, py, spot)
        if size == 2:
            g.put(px + 1, py, spot)
    return _done(g)


def spitter():
    sheet = Sheet("spitter", 24, 24)
    idle = [
        _gourd(),
        _gourd(sac=(7.5, 15.5, 6.5), head=(17.0, 10.0), snout=(22.0, 10.0)),
        _gourd(sac=(7.5, 15.0, 6.8), head=(17.0, 10.0), snout=(22.0, 10.0), spot="d"),
        _gourd(sac=(7.5, 15.5, 6.3), eye="shut"),
    ]
    sheet.add("idle", 200, idle)
    sheet.add(
        "move",
        100,
        [
            _gourd(foot=1),
            _gourd(sac=(8.0, 15.5, 6.0), head=(17.5, 10.0), snout=(22.5, 10.0)),
            _gourd(foot=-1),
            _gourd(sac=(7.0, 15.5, 6.0), head=(16.5, 9.0), snout=(21.5, 9.0)),
        ],
    )
    sheet.add(
        "windup",
        80,
        [
            _gourd(sac=(9.0, 13.5, 9.0), head=(17.0, 7.0), snout=(21.0, 3.0), eye="w", spot="w"),
            _gourd(sac=(9.0, 14.0, 8.6), head=(17.0, 7.0), snout=(21.0, 3.0), eye="d", spot="d"),
        ],
    )
    sheet.add(
        "recoil",
        60,
        [
            _gourd(sac=(7.0, 18.0, 4.8), head=(18.0, 13.0), snout=(22.0, 15.0), eye="shut"),
            _gourd(sac=(7.0, 17.5, 5.2), head=(17.5, 12.0), snout=(22.0, 13.0)),
        ],
        loops=False,
    )
    sheet.add("hurt", 150, [_gourd(sac=(7.0, 17.0, 5.8), head=(14.0, 13.0), snout=(19.0, 17.0), eye="shut")], loops=False)
    sheet.add("death", 100, shatter(idle[0], 4, 6), loops=False)
    return sheet


# --- projectiles -----------------------------------------------------------------------------


def projectile():
    """A 6x6 art shot (the 12 px one) in a 12x12 canvas. "fly" is white, so the game can give it
    the attack's color; "core" is drawn over it in its own."""
    sheet = Sheet("projectile", 12, 12, anchor=(6, 6))
    shell, core = [], []
    for pulse in (0, 1):
        g = Grid(12, 12)
        g.ellipse(6.0, 6.0, 5.6 - pulse * 0.6, 5.6 - pulse * 0.6, "8")
        g.ellipse(6.0, 6.0, 4.4 - pulse * 0.2, 4.4 - pulse * 0.2, "7")
        g.ellipse(6.0, 6.0, 3.2, 3.2, "W")
        shell.append(g)
        c = Grid(12, 12)
        c.blit(["yy", "yy"] if pulse == 0 else [".yy.", "yyyy", ".yy."], 5 - pulse, 5 - pulse)
        core.append(c)
    sheet.add("fly", 80, shell)
    sheet.add("core", 80, core)
    return sheet
