"""A tiny pixel canvas for authoring sprites as letter grids (see docs/sprites.md).

One character is one art pixel. '.' is empty. Colors and their meanings follow
docs/art-direction.md. Standard library only.
"""

# Letter -> "rrggbb" or "rrggbbaa".
PALETTE = {
    "#": "07060f",  # body
    "^": "1d2140",  # rim light on top edges
    "c": "45e0d8",  # player
    "C": "1f8f9a",  # player shade
    "e": "aefcff",  # player eyes
    "b": "3f8f98",  # player eyes, half closed
    "k": "26343c",  # player eye surround
    "d": "ff4f6d",  # danger
    "D": "4b1a29",  # danger, dim
    "y": "fff0c0",  # danger eye core
    "w": "ffd6de",  # warning flash
    "1": "45e0d837",  # player glow
    "2": "45e0d816",
    "3": "ff4f6d46",  # danger glow
    "4": "ff4f6d22",
    "5": "ffd6de50",  # warning glow
    "6": "ffd6de26",
    "W": "ffffff",  # tinted by the game (projectiles)
    "7": "ffffff60",
    "8": "ffffff30",
    "g": "ffd45c",  # reward
    "G": "fff6cf",  # reward core
    "o": "b8842a",  # reward shade
    "m": "b48cff",  # magic
    "M": "6a4fb0",  # magic shade
    "n": "eadcff",  # magic light
    "u": "ffe9b0",  # usable
    "U": "a88c58",  # usable shade
    "s": "c9c6d9",  # breakable
    "S": "6f6c86",  # breakable shade
    "t": "3a3852",  # worked stone and metal
    "9": "ffd45c46",  # reward glow
    "0": "ffd45c1c",
    "j": "b48cff46",  # magic glow
    "J": "b48cff1c",
    "q": "ffe9b040",  # usable glow
    "Q": "ffe9b01a",
    "L": "b9cbe0",  # worked metal, lit
}

# Accent letter -> (near halo, faint outer halo).
GLOW = {"c": ("1", "2"), "d": ("3", "4"), "w": ("5", "6"), "g": ("9", "0"), "m": ("j", "J"), "u": ("q", "Q")}


class Grid:
    def __init__(self, width, height):
        self.w, self.h = width, height
        self.cells = [["."] * width for _ in range(height)]

    def get(self, x, y):
        if 0 <= x < self.w and 0 <= y < self.h:
            return self.cells[y][x]
        return "."

    def put(self, x, y, ch):
        x, y = int(x), int(y)
        if 0 <= x < self.w and 0 <= y < self.h:
            self.cells[y][x] = ch

    def blit(self, rows, ox=0, oy=0):
        """Stamps a letter block; '.' leaves what is there, '_' erases."""
        for y, row in enumerate(rows):
            for x, ch in enumerate(row):
                if ch != ".":
                    self.put(ox + x, oy + y, "." if ch == "_" else ch)

    def ellipse(self, cx, cy, rx, ry, ch="#"):
        for y in range(self.h):
            for x in range(self.w):
                dx, dy = (x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry
                if dx * dx + dy * dy <= 1.0:
                    self.cells[y][x] = ch

    def poly(self, points, ch="#"):
        for y in range(self.h):
            py = y + 0.5
            crossings = []
            for i, (x1, y1) in enumerate(points):
                x2, y2 = points[(i + 1) % len(points)]
                if (y1 <= py < y2) or (y2 <= py < y1):
                    crossings.append(x1 + (py - y1) * (x2 - x1) / (y2 - y1))
            crossings.sort()
            for left, right in zip(crossings[::2], crossings[1::2]):
                for x in range(self.w):
                    if left <= x + 0.5 < right:
                        self.cells[y][x] = ch

    def line(self, a, b, ch="#", width=1):
        """A pixel line from a to b; width 2 or 3 stamps a small square along it."""
        x0, y0 = int(round(a[0])), int(round(a[1]))
        x1, y1 = int(round(b[0])), int(round(b[1]))
        dx, dy = abs(x1 - x0), -abs(y1 - y0)
        sx, sy = 1 if x0 < x1 else -1, 1 if y0 < y1 else -1
        err = dx + dy
        low = -((width - 1) // 2)
        while True:
            for oy in range(low, low + width):
                for ox in range(low, low + width):
                    self.put(x0 + ox, y0 + oy, ch)
            if x0 == x1 and y0 == y1:
                return
            twice = 2 * err
            if twice >= dy:
                err += dy
                x0 += sx
            if twice <= dx:
                err += dx
                y0 += sy

    def path(self, points, ch="#", width=1):
        for a, b in zip(points, points[1:]):
            self.line(a, b, ch, width)

    def layer(self, part, lit=True):
        """Stamps a limb drawn on its own grid, lit along the edge that crosses the body."""
        for y in range(self.h):
            for x in range(self.w):
                ch = part.get(x, y)
                if ch == ".":
                    continue
                edge = any(part.get(x + a, y + b) == "." for a, b in ((-1, 0), (1, 0), (0, -1)))
                if ch == "#" and lit and edge and self.get(x, y) != ".":
                    ch = "^"
                self.put(x, y, ch)

    def recolor(self, old, new):
        for row in self.cells:
            for x, ch in enumerate(row):
                if ch in old:
                    row[x] = new

    def copy(self):
        other = Grid(self.w, self.h)
        other.cells = [row[:] for row in self.cells]
        return other

    def rim(self):
        """Light from above: body pixels with nothing over them."""
        lit = [
            (x, y)
            for y in range(self.h)
            for x in range(self.w)
            if self.get(x, y) == "#" and self.get(x, y - 1) == "."
        ]
        for x, y in lit:
            self.cells[y][x] = "^"

    def glow(self):
        """A baked halo of 1 px around accents, fainter on the diagonals."""
        near, far = {}, {}
        for y in range(self.h):
            for x in range(self.w):
                accent = {"C": "c", "G": "g", "n": "m"}.get(self.cells[y][x], self.cells[y][x])
                if accent not in GLOW:
                    continue
                inner, outer = GLOW[accent]
                for ox, oy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    near[(x + ox, y + oy)] = inner
                for ox, oy in ((1, 1), (-1, 1), (1, -1), (-1, -1), (2, 0), (-2, 0), (0, -2)):
                    far[(x + ox, y + oy)] = outer
        for cells in (near, far):
            for (x, y), ch in cells.items():
                if 0 <= x < self.w and 0 <= y < self.h and self.cells[y][x] == ".":
                    self.cells[y][x] = ch

    def finish(self):
        self.rim()
        self.glow()
        return self

    def rows(self):
        return ["".join(row) for row in self.cells]


class Sheet:
    """Named animations of same-sized frames, anchored at the bottom center."""

    def __init__(self, name, width, height, anchor=None):
        self.name, self.w, self.h = name, width, height
        self.anchor = anchor or (width // 2, height)
        self.animations = []

    def grid(self):
        return Grid(self.w, self.h)

    def add(self, name, ms, frames, loops=True):
        if isinstance(ms, int):
            ms = [ms] * len(frames)
        assert len(ms) == len(frames), (self.name, name)
        self.animations.append((name, ms, loops, frames))

    def to_ron(self):
        used = {ch for _, _, _, frames in self.animations for f in frames for row in f.rows() for ch in row}
        used.discard(".")
        out = [
            f"// Sprite source for '{self.name}': one letter per art pixel, '.' is empty.",
            "// Edit a letter, then run `cargo run --example make_sprites`. See docs/sprites.md.",
            "(",
            f"    size: ({self.w}, {self.h}),",
            f"    anchor: ({self.anchor[0]}, {self.anchor[1]}),",
            "    palette: {",
        ]
        out += [f"        '{ch}': \"{PALETTE[ch]}\"," for ch in PALETTE if ch in used]
        out += ["    },", "    animations: {"]
        for name, ms, loops, frames in self.animations:
            out.append(f"        \"{name}\": (")
            out.append(f"            ms: [{', '.join(map(str, ms))}],")
            out.append(f"            loops: {'true' if loops else 'false'},")
            out.append("            frames: [")
            for frame in frames:
                out.append('"')
                out += frame.rows()
                out.append('",')
            out.append("            ],")
            out.append("        ),")
        out += ["    },", ")", ""]
        return "\n".join(out)
