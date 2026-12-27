#!/usr/bin/env python3
"""Writes the interface's letter grids: the pixel font, the HUD icons and the menu frames.
the HUD icons and the menu frames).

    python3 tools/draw_ui.py
    cargo run --example make_sprites

This OVERWRITES the sources it writes. Standard library only.
"""

import pathlib

OUT = pathlib.Path(__file__).resolve().parent.parent / "assets" / "sprite_src"


def sheet(name, size, palette, frames):
    """frames: animation name to a list of rows."""
    w, h = size
    lines = [
        "// Written by tools/draw_ui.py, which overwrites it.",
        "(",
        f"    size: ({w}, {h}),",
        f"    anchor: ({w // 2}, {h}),",
        "    palette: { " + ", ".join(f"'{k}': \"{v}\"" for k, v in palette.items()) + " },",
        "    animations: {",
    ]
    for key, rows in frames.items():
        assert len(rows) == h and all(len(r) == w for r in rows), (name, key, rows)
        lines.append(f'        "{key}": (ms: [100], loops: false, frames: ["')
        lines += ["            " + r for r in rows]
        lines.append('        "]),')
    lines += ["    },", ")", ""]
    (OUT / f"{name}.ron").write_text("\n".join(lines), encoding="utf-8")


# The font: printable ASCII in a 5x9 cell. Rows 0 to 6 stand on the baseline, rows 7 and 8
# hang below it. A letter is as wide as its rightmost pixel; rows are split by "/", and
# trailing empty rows may be left out. "low" glyphs start at the x-height (row 2).
TALL = {
    "!": "#/#/#/#/#//#",
    '"': "#.#/#.#",
    "#": "/.#.#/#####/.#.#/#####/.#.#",
    "$": "..#/.####/#.#/.###/..#.#/####/..#",
    "%": "##..#/##.#/...#/..#/.#/#.##/#..##",
    "&": ".##/#..#/#.#/.#/#.#.#/#..#/.##.#",
    "'": "#/#",
    "(": ".#/#/#/#/#/#/.#",
    ")": "#/.#/.#/.#/.#/.#/#",
    "*": "/#.#/.#/#.#",
    "+": "//.#/###/.#",
    ",": "/////.#/.#/#",
    "-": "////###",
    ".": "//////#",
    "/": "..#/..#/.#/.#/.#/#/#",
    "0": ".##/#..#/#..#/#..#/#..#/#..#/.##",
    "1": ".#/##/.#/.#/.#/.#/###",
    "2": ".##/#..#/...#/..#/.#/#/####",
    "3": "###/...#/...#/.##/...#/...#/###",
    "4": "..#/.##/#.#/#.#/####/..#/..#",
    "5": "####/#/###/...#/...#/#..#/.##",
    "6": ".##/#/#/###/#..#/#..#/.##",
    "7": "####/...#/..#/..#/.#/.#/.#",
    "8": ".##/#..#/#..#/.##/#..#/#..#/.##",
    "9": ".##/#..#/#..#/.###/...#/...#/.##",
    ":": "//#////#",
    ";": "//.#////.#/#",
    "<": "/..#/.#/#/.#/..#",
    "=": "//###//###",
    ">": "/#/.#/..#/.#/#",
    "?": ".##/#..#/...#/..#/.#//.#",
    "@": ".###/#...#/#.###/#.#.#/#.###/#/.###",
    "A": ".###/#...#/#...#/#####/#...#/#...#/#...#",
    "B": "####/#...#/#...#/####/#...#/#...#/####",
    "C": ".###/#...#/#/#/#/#...#/.###",
    "D": "###/#..#/#...#/#...#/#...#/#..#/###",
    "E": "####/#/#/###/#/#/####",
    "F": "####/#/#/###/#/#/#",
    "G": ".###/#...#/#/#.###/#...#/#...#/.###",
    "H": "#...#/#...#/#...#/#####/#...#/#...#/#...#",
    "I": "###/.#/.#/.#/.#/.#/###",
    "J": "..##/...#/...#/...#/...#/#..#/.##",
    "K": "#...#/#..#/#.#/##/#.#/#..#/#...#",
    "L": "#/#/#/#/#/#/####",
    "M": "#...#/##.##/#.#.#/#.#.#/#...#/#...#/#...#",
    "N": "#...#/##..#/##..#/#.#.#/#..##/#..##/#...#",
    "O": ".###/#...#/#...#/#...#/#...#/#...#/.###",
    "P": "####/#...#/#...#/####/#/#/#",
    "Q": ".###/#...#/#...#/#...#/#.#.#/#..#/.##.#",
    "R": "####/#...#/#...#/####/#.#/#..#/#...#",
    "S": ".###/#...#/#/.###/....#/#...#/.###",
    "T": "#####/..#/..#/..#/..#/..#/..#",
    "U": "#...#/#...#/#...#/#...#/#...#/#...#/.###",
    "V": "#...#/#...#/#...#/#...#/#...#/.#.#/..#",
    "W": "#...#/#...#/#...#/#.#.#/#.#.#/##.##/#...#",
    "X": "#...#/#...#/.#.#/..#/.#.#/#...#/#...#",
    "Y": "#...#/#...#/.#.#/..#/..#/..#/..#",
    "Z": "#####/....#/...#/..#/.#/#/#####",
    "[": "##/#/#/#/#/#/##",
    "\\": "#/#/.#/.#/.#/..#/..#",
    "]": "##/.#/.#/.#/.#/.#/##",
    "^": ".#/#.#",
    "_": "///////####",
    "`": "#/.#",
    "b": "#/#/###/#..#/#..#/#..#/###",
    "d": "...#/...#/.###/#..#/#..#/#..#/.###",
    "f": ".##/#/###/#/#/#/#",
    "h": "#/#/###/#..#/#..#/#..#/#..#",
    "i": "#//#/#/#/#/#",
    "j": "..#//..#/..#/..#/..#/..#/..#/##",
    "k": "#/#/#..#/#.#/##/#.#/#..#",
    "l": "#/#/#/#/#/#/.#",
    "t": "/.#/###/.#/.#/.#/..#",
    "{": "..#/.#/.#/#/.#/.#/..#",
    "|": "#/#/#/#/#/#/#",
    "}": "#/.#/.#/..#/.#/.#/#",
    "~": "///.#.#/#.#",
}
LOW = {
    "a": ".##/...#/.###/#..#/.###",
    "c": ".###/#/#/#/.###",
    "e": ".##/#..#/####/#/.###",
    "g": ".###/#..#/#..#/#..#/.###/...#/###",
    "m": "##.#/#.#.#/#.#.#/#.#.#/#.#.#",
    "n": "###/#..#/#..#/#..#/#..#",
    "o": ".##/#..#/#..#/#..#/.##",
    "p": "###/#..#/#..#/#..#/###/#/#",
    "q": ".###/#..#/#..#/#..#/.###/...#/...#",
    "r": "#.##/##/#/#/#",
    "s": ".###/#/.##/...#/###",
    "u": "#..#/#..#/#..#/#..#/.###",
    "v": "#...#/#...#/.#.#/.#.#/..#",
    "w": "#...#/#...#/#.#.#/#.#.#/.#.#",
    "x": "#..#/#..#/.##/#..#/#..#",
    "y": "#..#/#..#/#..#/#..#/.###/...#/.##",
    "z": "####/..#/.#/#/####",
}


def font():
    frames = {}
    for code in range(32, 127):
        char = chr(code)
        if char == " ":
            rows = []
        elif char in LOW:
            rows = ["", ""] + LOW[char].split("/")
        else:
            rows = TALL[char].split("/")
        rows += [""] * (9 - len(rows))
        frames[f"u{code:03}"] = [r.ljust(5, ".") for r in rows]
    sheet("font", (5, 9), {"#": "ffffff"}, frames)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    font()


INK = {"k": "07060f", "c": "45e0d8", "d": "1f8f9a", "w": "aefcff", "v": "b48cff", "u": "6b4bb8",
       "l": "e6dcff"}
ICONS = {
    # Health: the wanderer's eyes and scarf colors as a small heart.
    "heart": [
        ".kk...kk..", "kcck.kcck.", "kcwckcccdk", "kcwcccccdk", "kcccccccdk",
        ".kcccccdk.", "..kcccdk..", "...kcdk...", "....kk....", "..........",
    ],
    # Mana: a wisp.
    "wisp": [
        "....kk....", "...kvk....", "...kvvk...", "..kvvvvk..", ".kvlvvvvk.",
        ".kvlvvvuk.", ".kvvvvvuk.", "..kvvvuk..", "...kkkk...", "..........",
    ],
}


def icons():
    sheet("icons", (10, 10), INK, ICONS)


if __name__ == "__main__":
    icons()


# Menu frames, 12x12 and cut into nine by `nine_slice`: 4 art pixels of border, and a middle
# that stretches, so every edge is the same along its length.
FRAME_COLORS = {
    "k": "07060f", "e": "5a6296", "s": "2c3158", "p": "110f22f5", "b": "1b1f36", "c": "45e0d8",
    "d": "1f8f9a", "t": "12343f", "w": "aefcff", "y": "ffe9b0", "o": "4a3a24", "z": "0a0a14", "u": "4a5080",
}


def frame(fill, top, side, stud=None, inner=None):
    """A cut-cornered box: a dark outline, a lit edge inside it, an optional inner line and
    a stud in each corner."""
    g = [["." for _ in range(12)] for _ in range(12)]
    for y in range(12):
        for x in range(12):
            dx, dy = min(x, 11 - x), min(y, 11 - y)
            if dx + dy < 2:
                continue
            if dx == 0 or dy == 0 or dx + dy == 2:
                g[y][x] = "k"
            elif dy == 1:
                g[y][x] = top if y < 6 else side
            elif dx == 1:
                g[y][x] = side
            elif inner and (dx == 2 or dy == 2):
                g[y][x] = inner
            else:
                g[y][x] = fill
    if stud:
        for x, y in [(3, 3), (8, 3), (3, 8), (8, 8)]:
            g[y][x] = stud
    return ["".join(row) for row in g]


def frames():
    sheet("frames", (12, 12), FRAME_COLORS, {
        "panel": frame("p", "e", "s", stud="e"),
        "button": frame("b", "e", "s"),
        "selected": frame("t", "c", "c", stud="w", inner="d"),
        "slim": frame("t", "c", "c"),
        "waiting": frame("o", "y", "y"),
        "unseen": frame("z", "u", "u"),
        "well": frame("z", "k", "s"),
        "fill": frame("d", "c", "d"),
        "banner": frame("p", "y", "y"),
    })


if __name__ == "__main__":
    frames()
