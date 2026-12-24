#!/usr/bin/env python3
"""Writes assets/backdrops/ (tileable theme layers) and assets/props/ (landmarks), in art
pixels (drawn at 2x). Layers are white to grey so data/scene_look.ron's far and near colors
tint them; props carry their own colors. No lit lines, flat ledges or pink-red: nothing here
may look like a platform or a hazard. Standard library only."""

import math
import pathlib
import random

from pixels import Canvas

ROOT = pathlib.Path(__file__).resolve().parent.parent / "assets"
W, H = 480, 270
BASE = (255, 255, 255, 255)
SHADE = (222, 222, 222, 255)


def column(c, rng, x, half, color):
    """A full-height pillar that joins itself top to bottom, swelling in the middle."""
    phase = rng.random() * 6.28
    for y in range(H):
        t = y / H * 6.283
        w = half + 3 * math.sin(t + phase) + 2 * math.sin(3 * t)
        c.rect(x - w, y, 2 * w, 1, color)


def mound(c, cx, top, half, color, rng):
    """A rounded, uneven hump rising from the bottom."""
    for x in range(-half, half):
        u = x / half
        y = top + (H - top) * u * u + 3 * math.sin(x * 0.19) + rng.random() * 1.5
        c.rect(cx + x, y, 1, H - y, color)


def far(theme):
    rng = random.Random(f"far-{theme}")
    c = Canvas(W, H, wrap_x=True, wrap_y=True)
    if theme in ("cave", "mossy"):
        for x in (40, 150, 250, 370, 440):
            column(c, rng, x + rng.randrange(-14, 15), rng.randrange(5, 13), BASE)
        if theme == "mossy":
            for x in range(10, W, 38):
                cx, cy = x + rng.randrange(-10, 11), rng.randrange(H)
                for _ in range(14):
                    c.disc(cx + rng.randrange(-20, 21), cy + rng.randrange(-8, 9),
                           rng.randrange(4, 10), BASE)
    elif theme == "stone":
        # Faceted pillars: straight runs that step in and out, joined top to bottom.
        for x in (55, 190, 318, 436):
            half = rng.randrange(9, 17)
            y = 0
            while y < H:
                run = min(rng.randrange(24, 60), H - y)
                lean = rng.randrange(-4, 5) if 0 < y and y + run < H else 0
                c.rect(x - half - lean, y, 2 * (half + lean), run, BASE)
                c.rect(x - half // 2, y, 2, run, SHADE)
                y += run
    else:  # ruins and hub: a colonnade with pointed arches
        step = 96
        for i in range(5):
            x = i * step + 30
            c.rect(x - 9, 0, 18, H, BASE)
            c.rect(x - 3, 0, 2, H, SHADE)
            for y in (40, 175):
                c.rect(x - 13, y, 26, 6, BASE)
                for k in range(0, step // 2):
                    rise = int(30 * (k / (step / 2)) ** 0.6)
                    c.rect(x + 9 + k, y - rise, 1, 7, BASE)
                    c.rect(x - 10 - k, y - rise, 1, 7, BASE)
    return c


def near(theme):
    rng = random.Random(f"near-{theme}")
    c = Canvas(W, H, wrap_x=True)
    if theme == "cave":
        for x in range(0, W, 80):
            mound(c, x + rng.randrange(-20, 21), rng.randrange(182, 224), rng.randrange(44, 70),
                  BASE, rng)
    elif theme == "mossy":
        for x in range(0, W, 48):
            cx, cy = x + rng.randrange(-12, 13), rng.randrange(208, 236)
            for _ in range(18):
                c.disc(cx + rng.randrange(-26, 27), cy + rng.randrange(-8, 26),
                       rng.randrange(6, 15), BASE)
            c.rect(cx - 30, 250, 60, 20, BASE)
    elif theme == "stone":
        for x in range(0, W, 60):
            cx, top = x + rng.randrange(-15, 16), rng.randrange(196, 236)
            half = rng.randrange(24, 46)
            c.poly([(cx - half, H), (cx - half * 3 // 4, top + 18), (cx - half // 5, top),
                    (cx + half // 2, top + 9), (cx + half, H)], BASE)
    elif theme == "ruins":
        for x in range(20, W, 96):
            cx, top = x + rng.randrange(-16, 17), rng.randrange(150, 215)
            # A broken column: its top is a slant, never a ledge.
            c.poly([(cx - 8, H), (cx - 8, top), (cx - 2, top + 9), (cx + 8, top + 26), (cx + 8, H)],
                   BASE)
            c.rect(cx - 3, top + 14, 2, H, SHADE)
        for x in range(0, W, 52):
            mound(c, x, rng.randrange(228, 246), 34, BASE, rng)
    else:  # hub: roofs of a small settlement, with strings of pennants
        x = 0
        while x < W:
            half = rng.randrange(22, 34)
            eave = rng.randrange(196, 222)
            c.rect(x, eave, 2 * half, H - eave, BASE)
            c.poly([(x - 6, eave), (x + half, eave - rng.randrange(24, 40)),
                    (x + 2 * half + 6, eave)], BASE)
            c.rect(x + half - 5, eave + 14, 10, 14, (150, 150, 150, 255))
            x += 2 * half + rng.randrange(14, 30)
        for i in range(W):
            y = 96 + int(20 * math.sin(math.pi * (i % 160) / 160))
            c.put(i, y, SHADE)
            if i % 16 == 8:
                c.poly([(i - 4, y), (i + 4, y), (i, y + 9)], SHADE)
    return c


def ring(c, cx, cy, radius, width, color, inner):
    c.disc(cx, cy, radius, color)
    c.disc(cx, cy, radius - width, inner)


def moon_disc(c, cx, cy, r):
    c.disc(cx, cy, r + 5, (170, 190, 184, 26))
    c.disc(cx, cy, r + 2, (170, 190, 184, 52))
    c.disc(cx, cy, r, (156, 174, 172, 255))
    for dx, dy, s in ((-0.35, -0.2, 0.22), (0.3, 0.25, 0.3), (0.2, -0.45, 0.12)):
        c.disc(cx + dx * r, cy + dy * r, s * r, (132, 150, 152, 255))


def moon():
    c = Canvas(48, 48)
    moon_disc(c, 24, 24, 17)
    return c


def moon_window():
    c = Canvas(76, 76)
    frame, glass = (22, 24, 40, 255), (58, 78, 112, 255)
    ring(c, 38, 38, 37, 6, frame, glass)
    moon_disc(c, 43, 32, 15)
    c.rect(36, 3, 3, 70, frame)
    c.rect(3, 41, 70, 3, frame)
    return c


def shrine_window():
    c = Canvas(84, 84)
    frame = (20, 40, 38, 255)
    ring(c, 42, 42, 41, 5, frame, (60, 108, 96, 255))
    ring(c, 42, 42, 24, 3, frame, (112, 164, 140, 255))
    for k in range(8):
        a = k * math.pi / 4
        for d in range(22, 38):
            c.rect(42 + d * math.cos(a) - 1, 42 + d * math.sin(a) - 1, 2, 2, frame)
    c.disc(42, 42, 9, (200, 234, 208, 255))
    return c


def tall_window():
    c = Canvas(116, 384)
    frame, glass = (30, 38, 58, 255), (78, 104, 146, 200)
    c.disc(58, 58, 58, frame)
    c.rect(0, 58, 116, 326, frame)
    c.disc(58, 58, 50, glass)
    c.rect(8, 58, 100, 326, glass)
    moon_disc(c, 58, 56, 21)
    for x in (32, 82):
        c.rect(x, 20, 3, 364, frame)
    for y in range(104, 384, 56):
        c.rect(8, y, 100, 3, frame)
    return c


def skylight():
    """A soft shaft from above, widening and fading toward the floor."""
    c = Canvas(128, 300)
    for y in range(300):
        half = 22 + 36 * y / 300
        for x in range(int(64 - half), int(64 + half)):
            edge = 1 - abs(x - 64 + 0.5) / half
            alpha = int((52 - 34 * y / 300) * min(1.0, 0.35 + edge * 1.6))
            c.put(x, y, (214, 230, 236, alpha // 6 * 6))
    return c


def lantern():
    """A lamp on a long chain: the lamp's middle is 8 pixels above the bottom."""
    c = Canvas(16, 176)
    iron, hot = (28, 22, 30, 255), (255, 222, 150, 255)
    for y in range(0, 160, 4):
        c.rect(7, y, 2, 3, iron)
    c.rect(4, 160, 8, 2, iron)
    c.rect(3, 162, 10, 12, iron)
    c.rect(5, 163, 6, 10, (224, 150, 70, 255))
    c.rect(6, 165, 4, 5, hot)
    c.rect(5, 174, 6, 2, iron)
    return c


def banner():
    c = Canvas(24, 96)
    cloth, fold = (92, 52, 66, 255), (72, 40, 56, 255)
    c.rect(0, 0, 24, 3, (30, 22, 28, 255))
    c.poly([(2, 3), (22, 3), (22, 95), (12, 80), (2, 95)], cloth)
    for x in (7, 16):
        c.rect(x, 3, 2, 78, fold)
    ring(c, 12, 34, 6, 2, (168, 134, 92, 255), cloth)
    return c


def gong():
    """A bronze gong roped to a beam that hangs on two chains."""
    c = Canvas(112, 160)
    wood, rope = (38, 26, 24, 255), (84, 62, 44, 255)
    for x in (18, 92):
        for y in range(0, 44, 4):
            c.rect(x, y, 2, 3, (30, 24, 28, 255))
    c.rect(8, 44, 96, 8, wood)
    for x0, x1 in ((34, 38), (76, 72)):
        for y in range(52, 80):
            c.rect(x0 + (x1 - x0) * (y - 52) / 28, y, 2, 1, rope)
    for radius, color in ((44, (84, 58, 38, 255)), (40, (134, 96, 54, 255)),
                          (30, (112, 80, 48, 255)), (27, (146, 108, 60, 255)),
                          (12, (100, 70, 42, 255)), (8, (176, 138, 78, 255))):
        c.disc(56, 114, radius, color)
    for a in range(200, 250):
        c.disc(56 + 36 * math.cos(math.radians(a)), 114 + 36 * math.sin(math.radians(a)), 1,
               (190, 152, 92, 255))
    return c


def spout():
    """A carved stone head pouring into the dark: the water falls to the bottom."""
    c = Canvas(96, 172)
    stone, dark, lip = (70, 88, 70, 255), (24, 36, 30, 255), (88, 108, 84, 255)
    c.disc(48, 34, 33, stone)
    c.disc(48, 34, 24, (58, 76, 60, 255))
    for x in (36, 60):
        c.disc(x, 26, 5, dark)
        c.rect(x - 7, 18, 14, 3, lip)
    c.disc(48, 46, 10, dark)
    c.poly([(36, 48), (60, 48), (54, 58), (42, 58)], lip)
    for y in range(52, 172):
        half = 4 + (y - 52) // 40
        for x in range(48 - half, 48 + half):
            wave = (x * 3 + y) % 11
            color = (170, 208, 190, 150) if wave < 3 else (118, 168, 156, 105)
            c.put(x, y, color)
    for dx, dy in ((-12, 168), (11, 165), (-7, 160), (15, 170), (-16, 171), (7, 170)):
        c.rect(48 + dx, dy, 2, 2, (170, 208, 190, 120))
    return c


def hearth():
    """A great arched furnace mouth with banked embers."""
    c = Canvas(196, 166)
    brick, mouth = (30, 24, 40, 255), (8, 6, 12, 255)
    c.disc(98, 97, 97, brick)
    c.rect(1, 97, 195, 69, brick)
    for a in range(180, 361, 15):
        for d in range(76, 96):
            c.put(int(98 + d * math.cos(math.radians(a))), int(97 + d * math.sin(math.radians(a))),
                  (16, 12, 24, 255))
    c.disc(98, 100, 74, mouth)
    c.rect(24, 100, 149, 66, mouth)
    rng = random.Random("hearth")
    for radius, alpha in ((64, 22), (46, 30), (28, 40)):
        for y in range(166 - radius, 166):
            for x in range(98 - radius, 98 + radius):
                if (x - 98) ** 2 + (y - 166) ** 2 <= radius * radius:
                    r, g, b, _ = c.px[y * 196 + x]
                    t = alpha / 255
                    c.put(x, y, (int(r + (255 - r) * t), int(g + (140 - g) * t),
                                 int(b + (50 - b) * t), 255))
    for _ in range(70):
        x, y = int(rng.gauss(98, 30)), 166 - int(abs(rng.gauss(0, 20))) - 1
        c.put(x, y, (255, 180, 80, 255))
    return c


def ember_sun():
    c = Canvas(112, 112)
    for radius, alpha in ((55, 18), (46, 30), (36, 60), (30, 120)):
        c.disc(56, 56, radius, (196, 104, 52, alpha))
    for y in (50, 62, 70):
        c.rect(27, y, 58, 2, (150, 74, 46, 130))
    return c


PROPS = (moon, moon_window, shrine_window, tall_window, skylight, lantern, banner, gong, spout,
         hearth, ember_sun)

if __name__ == "__main__":
    for folder in ("backdrops", "props"):
        (ROOT / folder).mkdir(parents=True, exist_ok=True)
    for theme in ("cave", "stone", "mossy", "ruins", "hub"):
        far(theme).save(ROOT / "backdrops" / f"{theme}_far.png")
        near(theme).save(ROOT / "backdrops" / f"{theme}_near.png")
    for prop in PROPS:
        prop().save(ROOT / "props" / f"{prop.__name__}.png")
