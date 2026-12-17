"""The two bosses, both facing right. Pose names match the boss files
(docs/art-direction.md, "Warnings").
"""

from .canvas import Grid, Sheet
from .shatter import shatter


def _hot(pulse):
    """Warning accent of frame `pulse`: the flash color first, then danger."""
    return "d" if pulse % 2 else "w"


def _embers(g, seeds, step, rise=3):
    """Single sparks that drift upward; `step` cycles them."""
    for i, (x, y) in enumerate(seeds):
        lift = ((step + i) % 4) * rise
        if g.get(x, y - lift) == ".":
            g.put(x, y - lift, "d")


# --- Ash Warden: a crowned, hooded jailer with floating gauntlets (48x40) -------------------


def _gauntlet(g, x, y, claw="d"):
    part = Grid(g.w, g.h)
    part.ellipse(x, y, 4.4, 4.0)
    part.line((x - 3, y - 2), (x + 2, y - 2), "D")
    # Three hooked fingers with burning tips.
    for dx in (-3, 0, 3):
        part.line((x + dx, y + 2), (x + dx, y + 4), "#", 2)
        part.put(int(x) + dx, int(y) + 6, claw)
    g.layer(part)


_HEM = (0, 0, 2, 4, 2, 0, 1, 1, 0, 3, 5, 2, 0, 0, 1, 3, 1, 0, 2, 0, 0, 4, 2, 1)


def _crown(g, cx, top, flame, spread=0):
    for dx, height, lean in ((-6, 6, -2 - spread), (0, 8, 0), (6, 6, 2 + spread)):
        base = (cx + dx * 0.8, top + abs(dx) * 0.35 + 1)
        tip = (cx + dx + lean, top - height + 2)
        g.poly([(base[0] - 2, base[1] + 1), (tip[0], tip[1]), (base[0] + 2, base[1] + 1)])
        g.line(base, tip, "#")
        g.put(int(round(tip[0])), int(round(tip[1])), flame)
        g.put(int(round(tip[0])), int(round(tip[1])) + 1, "d")


def _warden(
    bob=0,
    lean=0,
    hem=0,
    trail=0,
    back=(12, 30),
    front=(36, 30),
    eye="d",
    core="d",
    knuckle="d",
    crown="d",
    spread=0,
    squash=0,
    embers=0,
):
    g = Grid(48, 40)
    hx, hy = 24 + lean, 19 + bob + squash
    _crown(g, hx, hy - 6, crown, spread)
    # The robe: broad at the shoulders, torn at the hem.
    bottom = 39 + min(bob, 1)
    g.poly(
        [
            (hx - 8, hy + 2),
            (hx + 8, hy + 2),
            (34 + lean // 2, 30 + squash),
            (37 - trail, bottom),
            (11 - trail * 2, bottom),
            (14 - trail + lean // 2, 30 + squash),
        ]
    )
    # An uneven torn edge that ripples sideways.
    for x in range(g.w):
        torn = _HEM[(x + hem * 2 + trail) % len(_HEM)]
        for y in range(bottom - torn, g.h):
            g.put(x, y, ".")
    # Robe folds catch a little ember light.
    g.path([(hx - 3, hy + 9), (hx - 5 - trail, 36)], "D")
    g.path([(hx + 4, hy + 10), (hx + 6 - trail, 35)], "D")
    # Pauldrons with a spike each.
    for side in (-1, 1):
        part = Grid(g.w, g.h)
        px = hx + side * 9
        part.ellipse(px + 0.5, hy + 4, 5.0, 3.8)
        part.poly([(px - 2 + side, hy + 2), (px + side * 5, hy - 3 - spread), (px + 2 + side, hy + 2)])
        part.put(px + side * 4, hy - 2 - spread, "d")
        part.line((px - 3, hy + 6), (px + 3, hy + 6), "D")
        g.layer(part)
    # Hood and the face inside it.
    hood = Grid(g.w, g.h)
    hood.ellipse(hx + 0.5, hy, 6.6, 6.8)
    hood.poly([(hx - 5, hy - 3), (hx + 1, hy - 9), (hx + 6, hy - 3)])
    g.layer(hood)
    g.path([(hx - 1, hy - 3), (hx + 4, hy - 4), (hx + 6, hy - 1), (hx + 5, hy + 4), (hx, hy + 5)], "D")
    if eye == "shut":
        g.line((hx, hy), (hx + 1, hy), "D")
        g.line((hx + 4, hy), (hx + 5, hy), "D")
    else:
        g.blit(["X..", "XyX"], hx - 1, hy - 1)
        g.blit(["..X", "XyX"], hx + 3, hy - 1)
        g.recolor("X", eye)
    # The furnace in its chest.
    cx, cy = hx, hy + 11
    g.blit(["..X..", ".XyX.", "XyyyX", ".XyX.", "..X.."], cx - 2, cy - 2)
    g.recolor("X", core)
    # Chains to the gauntlets, then the gauntlets themselves.
    for anchor, hand in (((hx - 11, hy + 6), back), ((hx + 11, hy + 6), front)):
        for k in range(1, 4):
            x = anchor[0] + (hand[0] - anchor[0]) * k / 4
            y = anchor[1] + (hand[1] - 4 - anchor[1]) * k / 4
            g.put(int(round(x)), int(round(y)), "D")
        _gauntlet(g, hand[0], hand[1], knuckle)
    _embers(g, [(9, 39), (39, 37), (8, 24), (40, 21), (15, 13), (34, 11)], embers)
    return g.finish()


def _warden_idle(i):
    bob = (0, 0, 1, 1, 1, 0)[i]
    hands = (0, -1, -1, 0, 1, 1)[i]
    return _warden(bob=bob, hem=i, back=(12, 30 + hands), front=(36, 30 - hands), embers=i)


def _warden_windup(i):
    hot = _hot(i)
    lift = (0, 1, 2)[i]
    return _warden(
        bob=-1,
        hem=i,
        back=(11, 11 - lift),
        front=(37, 11 - lift),
        eye=hot,
        core=hot,
        knuckle=hot,
        crown=hot,
        spread=2,
        embers=i,
    )


def _warden_slam(i):
    g = _warden(squash=4, lean=3, hem=i, back=(15, 35), front=(37, 35), spread=1, embers=i)
    for k, x in enumerate((8, 20, 33, 46)):
        height = 3 + (k + i) % 3
        g.line((x, 39), (x + (-2 if x < 24 else 2), 39 - height), "d")
    g.glow()
    return g


def _warden_dash(i):
    g = _warden(lean=7, trail=4 + i, hem=i * 2, back=(10 + i, 24), front=(37, 25), spread=1, embers=i)
    for y, x, length in ((12, 4, 7), (19, 1, 6), (33, 0, 5)):
        for k in range(length):
            if g.get(x + k + i, y) == ".":
                g.put(x + k + i, y, "D" if k < length - 2 else "d")
    g.glow()
    return g


def ash_warden():
    sheet = Sheet("ash_warden", 48, 40)
    idle = [_warden_idle(i) for i in range(6)]
    sheet.add("idle", 200, idle)
    move = [
        _warden(lean=2, trail=2, hem=i, bob=(0, 1, 0, -1)[i], back=(11, 29 + (i % 2)), front=(35, 30), embers=i)
        for i in range(4)
    ]
    sheet.add("move", 100, move)
    windup = [_warden_windup(i) for i in range(3)]
    sheet.add("ash_warden_windup", 80, windup)
    # A warning whose action names no pose uses the same picture.
    sheet.add("windup", 80, windup)
    sheet.add("ash_warden_slam", 60, [_warden_slam(0), _warden_slam(1)], loops=False)
    sheet.add("ash_warden_dash", 60, [_warden_dash(0), _warden_dash(1)], loops=False)
    hurt = [_warden(lean=-4, trail=-1, eye="shut", back=(11, 22), front=(34, 24), spread=2)]
    sheet.add("ash_warden_hurt", 150, hurt, loops=False)
    sheet.add("hurt", 150, hurt, loops=False)
    sheet.add("death", 100, shatter(idle[0], 8, 12), loops=False)
    return sheet


# --- Cinder Hound: a lean beast with a burning mane and tail (48x32) ------------------------


def _flame(g, base, tip, core="d"):
    """One tongue of fire: a dim root, a bright tip."""
    bx, by = base
    tx, ty = tip
    mid = ((bx + tx) / 2 + 1, (by + ty) / 2)
    g.poly([(bx - 2, by + 1), (mid[0] - 1, mid[1]), (tx, ty), (mid[0] + 1, mid[1] + 1), (bx + 2, by + 1)], "D")
    g.line((bx, by), (int(mid[0]), int(mid[1])), core, 2)
    g.path([(int(mid[0]), int(mid[1])), (tx, ty)], core)
    g.put(tx, ty, core)


def _hound_leg(g, points, lit=False, claws=False):
    part = Grid(g.w, g.h)
    part.path(points, "#", 2)
    x, y = points[-1]
    part.line((x, y), (x + 3, y), "#", 1)
    part.line((x, y + 1), (x + 3, y + 1), "#", 1)
    if claws:
        part.put(x + 4, y + 1, "d")
        part.put(x + 2, y + 1, "d")
    g.layer(part, lit)


def _narrow(x):
    return 24 + (x - 27.5) * 0.8


def _squeeze(points):
    return [(int(round(_narrow(x))), y) for x, y in points]


def _hound(
    hips=(18.0, 22.0, 6.5, 5.5),
    chest=(29.0, 21.0, 6.5, 6.5),
    head=(37, 18),
    far_legs=(((19, 24), (20, 28), (21, 30)), ((28, 24), (29, 28), (29, 30))),
    near_legs=(((16, 23), (12, 27), (14, 30)), ((31, 23), (33, 27), (33, 30))),
    mane=((26, 17), (20, 8), (30, 16), (27, 7), (22, 18), (14, 12), (33, 15), (33, 9)),
    tail=((13, 21), (8, 19), (5, 15)),
    flame=(3, 8),
    eye="d",
    jaws=1,
    hot="d",
    ears=0,
    claws=False,
    arch=0,
):
    # Poses are authored long and drawn narrower, centered on the canvas.
    hips = (_narrow(hips[0]), hips[1], hips[2] * 0.9, hips[3])
    chest = (_narrow(chest[0]), chest[1], chest[2] * 0.9, chest[3])
    head, flame = _squeeze([head, flame])
    far_legs = [_squeeze(leg) for leg in far_legs]
    near_legs = [_squeeze(leg) for leg in near_legs]
    mane, tail = _squeeze(mane), _squeeze(tail)
    g = Grid(48, 32)
    for leg in far_legs:
        _hound_leg(g, leg)
    # Tail: a sinew ending in fire.
    g.path(list(tail), "#", 2)
    end = tail[-1]
    _flame(g, end, flame, hot)
    _flame(g, (end[0] + 1, end[1] + 1), (flame[0] + 4, flame[1] + 2), hot)
    # The mane burns behind the shoulders.
    for base, tip in zip(mane[::2], mane[1::2]):
        _flame(g, base, tip, hot)
    g.ellipse(*hips)
    g.ellipse(*chest)
    # The narrow waist joins them.
    g.poly(
        [
            (hips[0], hips[1] - hips[3] + 1),
            (chest[0], chest[1] - chest[3] + 1),
            (chest[0], chest[1] + chest[3] - 2),
            (hips[0], hips[1] + hips[3] - 2),
        ]
    )
    if arch:
        top = min(hips[1], chest[1]) - arch
        g.poly([(hips[0] - 3, hips[1] - 2), ((hips[0] + chest[0]) / 2, top - 4), (chest[0] + 3, chest[1] - 3), (chest[0], chest[1]), (hips[0], hips[1])])
    hx, hy = head
    g.line((int(chest[0]) + 2, int(chest[1]) - 2), (hx - 1, hy + 1), "#", 6)
    skull = Grid(g.w, g.h)
    skull.ellipse(hx, hy, 5.0, 4.4)
    # Ears, then the long muzzle and the lower jaw.
    skull.poly([(hx - 5, hy - 2), (hx - 7 - ears, hy - 9 + ears * 3), (hx - 1, hy - 3)])
    skull.poly([(hx - 1, hy - 3), (hx + 0 - ears * 2, hy - 9 + ears * 3), (hx + 3, hy - 3)])
    skull.poly([(hx + 1, hy - 3), (hx + 8, hy), (hx + 7, hy + 2), (hx + 1, hy + 2)])
    skull.poly([(hx - 1, hy + 2), (hx + 7, hy + 2 + jaws * 2), (hx + 6, hy + 4 + jaws * 2), (hx - 1, hy + 4)])
    g.layer(skull)
    if jaws:
        for k in (3, 4, 6):
            g.put(hx + k, hy + 2, "y")
        g.put(hx + 5, hy + 2 + max(1, int(round(jaws * 1.5))), "y")
        g.line((hx + 1, hy + 3), (hx + 4, hy + 3 + jaws // 2), "D")
    else:
        g.line((hx + 2, hy + 2), (hx + 6, hy + 2), "D")
    if eye == "shut":
        g.line((hx + 1, hy - 1), (hx + 3, hy - 1), "D")
    else:
        g.blit(["XX..", ".XyX", "..XX"], hx, hy - 2)
        g.recolor("X", eye)
    # Cracks in the hide show the fire inside.
    cx, cy = int(chest[0]) - 1, int(chest[1])
    g.path([(cx - 2, cy - 3), (cx, cy), (cx - 1, cy + 3)], "D" if hot == "d" else hot)
    g.path([(cx, cy), (cx + 3, cy + 1)], "D" if hot == "d" else hot)
    g.path([(int(hips[0]) - 2, int(hips[1]) - 1), (int(hips[0]) + 2, int(hips[1]) + 1)], "D" if hot == "d" else hot)
    for leg in near_legs:
        _hound_leg(g, leg, lit=True, claws=claws)
    return g.finish()


_MANE = [((26, 17), (20, 8)), ((30, 16), (27, 7)), ((22, 18), (14, 12)), ((33, 15), (32, 9))]


def _mane(step, grow=0.0, dy=0, dx=0):
    """The four tongues, flickering; `grow` stretches them, dx/dy moves them."""
    flat = []
    for i, ((bx, by), (tx, ty)) in enumerate(_MANE):
        flick = ((step + i) % 3) - 1
        tx = bx + (tx - bx) * (1.0 + grow) + flick
        ty = by + (ty - by) * (1.0 + grow) + (flick if i % 2 else 0)
        flat += [(bx + dx, by + dy), (int(round(tx + dx)), max(1, int(round(ty + dy))))]
    return tuple(flat)


def _tail(step, lift=0):
    flick = (0, 1, 0, -1)[step % 4]
    return ((13, 21), (8, 19 - lift), (5 + flick, 15 - lift)), (3 - flick, 8 - lift)


def _hound_idle(i):
    breathe = (0, 0, 1, 1, 1, 0)[i]
    tail, flame = _tail(i)
    return _hound(
        chest=(29.0, 21.0 + breathe * 0.5, 6.5, 6.5),
        head=(37, 18 + breathe),
        mane=_mane(i),
        tail=tail,
        flame=flame,
        jaws=1 if i < 3 else 0,
    )


def _hound_run(i):
    """A four-beat gallop: gather, push, stretch, land."""
    far = [
        (((20, 24), (22, 27), (23, 29)), ((28, 24), (25, 27), (27, 29))),
        (((19, 24), (15, 27), (14, 30)), ((29, 24), (31, 27), (32, 29))),
        (((17, 24), (12, 26), (10, 28)), ((30, 24), (35, 26), (37, 28))),
        (((19, 24), (19, 28), (21, 30)), ((28, 24), (30, 28), (30, 30))),
    ]
    near = [
        (((17, 23), (19, 27), (19, 30)), ((31, 23), (29, 27), (30, 30))),
        (((16, 23), (11, 27), (9, 29)), ((32, 23), (35, 26), (35, 28))),
        (((15, 23), (9, 25), (6, 27)), ((32, 23), (38, 25), (40, 28))),
        (((16, 23), (14, 27), (15, 30)), ((31, 23), (35, 28), (36, 30))),
    ]
    lift = (0, -1, -2, 0)[i]
    tail, flame = _tail(i, lift=2)
    return _hound(
        hips=(18.0 - (i == 2), 22.0 + lift, 6.5, 5.5),
        chest=(29.0 + (i == 2), 21.0 + lift, 6.5, 6.5),
        head=(37, 18 + lift + (i == 3)),
        far_legs=far[i],
        near_legs=near[i],
        mane=_mane(i, grow=0.1, dx=-2, dy=lift),
        tail=tail,
        flame=flame,
    )


def _hound_crouch(i):
    """The pounce warning: chest to the floor, haunches high, ears pinned."""
    hot = _hot(i)
    tail, flame = _tail(i, lift=7)
    return _hound(
        hips=(18.0, 18.0 + i, 6.0, 6.0),
        chest=(29.0, 25.0, 6.5, 5.5),
        head=(36, 25),
        far_legs=(((20, 20), (18, 26), (20, 30)), ((29, 27), (34, 30), (37, 30))),
        near_legs=(((15, 20), (11, 25), (13, 30)), ((31, 27), (36, 30), (40, 30))),
        mane=_mane(i, grow=0.25, dy=1),
        tail=tail,
        flame=flame,
        eye=hot,
        hot=hot,
        jaws=0,
        ears=2,
    )


def _hound_leap(i):
    """Hanging overhead: spine arched high, head and claws aimed down."""
    return _hound(
        hips=(17.0, 17.0, 6.0, 5.5),
        chest=(29.0, 19.0, 6.0, 6.5),
        head=(34, 24),
        far_legs=(((19, 19), (21, 25), (18, 27)), ((31, 22), (39, 26), (42, 29))),
        near_legs=(((15, 19), (10, 24), (14, 27)), ((29, 23), (26, 28), (27, 30))),
        mane=((24, 13), (20 - i, 1), (29, 14), (28, 2 + i), (19, 13), (13 + i, 3), (33, 16), (36, 6 - i)),
        tail=((12, 15), (8, 12), (6, 9)),
        flame=(7 + i, 1),
        claws=True,
        jaws=3,
        arch=2,
    )


def _hound_windup(i):
    """The lunge warning: drawn back, head low, mane at full height."""
    hot = _hot(i)
    tail, flame = _tail(i, lift=4 + i % 2)
    return _hound(
        hips=(15.0, 23.0, 6.5, 5.5),
        chest=(25.0, 23.0, 6.5, 6.0),
        head=(32 - (i % 2), 24),
        far_legs=(((16, 25), (19, 28), (20, 30)), ((26, 26), (30, 29), (31, 30))),
        near_legs=(((13, 25), (10, 28), (13, 30)), ((28, 26), (33, 29), (35, 30))),
        mane=_mane(i, grow=0.45, dx=-4, dy=2),
        tail=tail,
        flame=flame,
        eye=hot,
        hot=hot,
        jaws=2,
    )


def _hound_strike(i):
    """The lunge: one long line, jaws wide."""
    return _hound(
        hips=(16.0, 22.0, 6.5, 4.8),
        chest=(29.0, 21.0, 7.0, 5.5),
        head=(36, 19),
        far_legs=(((17, 23), (11, 26), (8, 28)), ((30, 23), (36, 25), (39, 26))),
        near_legs=(((14, 23), (7, 27), (3, 28)), ((31, 23), (37, 27), (42, 28))),
        mane=((26, 17), (14, 12 + i), (30, 16), (19, 9 - i), (21, 19), (9, 17 + i), (33, 16), (25, 10)),
        tail=((11, 21), (7, 20), (5, 19)),
        flame=(0, 17 + i),
        claws=True,
        jaws=3,
    )


def _hound_flare(i):
    """The quake warning: rearing up, the whole back alight."""
    hot = _hot(i)
    return _hound(
        hips=(21.0, 24.0, 6.0, 5.5),
        chest=(27.0, 17.0, 6.0, 6.5),
        head=(31, 10 + i),
        far_legs=(((22, 26), (24, 29), (25, 30)), ((28, 19), (34, 19), (35, 22))),
        near_legs=(((19, 26), (15, 28), (17, 30)), ((30, 18), (37, 15 - i), (39, 18 - i))),
        mane=((22, 17), (10, 7 - i), (24, 13), (17, 1 + i), (20, 22), (7, 17 + i), (27, 10), (23, 1)),
        tail=((17, 27), (11, 28), (8, 25)),
        flame=(4, 20 - i * 2),
        eye=hot,
        hot=hot,
        claws=True,
        jaws=2,
    )


def _hound_stomp(i):
    g = _hound(
        hips=(18.0, 23.0, 6.5, 5.5),
        chest=(29.0, 25.0, 7.5, 5.5),
        head=(36, 25),
        far_legs=(((19, 25), (17, 29), (17, 30)), ((28, 26), (32, 29), (33, 30))),
        near_legs=(((15, 24), (10, 28), (10, 30)), ((31, 26), (37, 29), (38, 30))),
        mane=_mane(i, grow=0.3, dy=2),
        tail=((13, 22), (9, 18), (7, 13)),
        flame=(6, 5 + i * 2),
        claws=True,
        jaws=1,
    )
    for k, x in enumerate((2, 7, 45, 47)):
        height = 3 + (k + i) % 3
        g.line((x, 31), (x + (-2 if x < 24 else 1), 31 - height), "d")
    g.glow()
    return g


def cinder_hound():
    sheet = Sheet("cinder_hound", 48, 32)
    idle = [_hound_idle(i) for i in range(6)]
    sheet.add("idle", 200, idle)
    sheet.add("move", 100, [_hound_run(i) for i in range(4)])
    sheet.add("crouch", 80, [_hound_crouch(0), _hound_crouch(1)])
    sheet.add("leap", 60, [_hound_leap(0), _hound_leap(1)], loops=False)
    sheet.add("windup", 80, [_hound_windup(i) for i in range(3)])
    sheet.add("strike", 60, [_hound_strike(0), _hound_strike(1)], loops=False)
    sheet.add("flare", 80, [_hound_flare(0), _hound_flare(1)])
    sheet.add("stomp", 60, [_hound_stomp(0), _hound_stomp(1)], loops=False)
    sheet.add(
        "hurt",
        150,
        [_hound(head=(34, 14), mane=_mane(1, grow=-0.3), eye="shut", jaws=3, hips=(17.0, 23.0, 6.5, 5.0))],
        loops=False,
    )
    sheet.add("death", 100, shatter(idle[0], 8, 12), loops=False)
    return sheet
