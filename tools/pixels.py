"""A tiny RGBA canvas for tools/draw_backdrops.py: circles, polygons, lines, PNG output.
Standard library only."""

import struct
import zlib


class Canvas:
    def __init__(self, width, height, wrap_x=False, wrap_y=False):
        self.w, self.h, self.wrap_x, self.wrap_y = width, height, wrap_x, wrap_y
        self.px = [(0, 0, 0, 0)] * (width * height)

    def put(self, x, y, color):
        if self.wrap_x:
            x %= self.w
        if self.wrap_y:
            y %= self.h
        if 0 <= x < self.w and 0 <= y < self.h:
            self.px[y * self.w + x] = color

    def rect(self, x, y, w, h, color):
        for j in range(int(y), int(y + h)):
            for i in range(int(x), int(x + w)):
                self.put(i, j, color)

    def disc(self, cx, cy, radius, color):
        r = int(radius) + 1
        for j in range(-r, r + 1):
            for i in range(-r, r + 1):
                if i * i + j * j <= radius * radius:
                    self.put(int(cx) + i, int(cy) + j, color)

    def poly(self, points, color):
        ys = [p[1] for p in points]
        for y in range(int(min(ys)), int(max(ys)) + 1):
            at = y + 0.5
            cuts = []
            for (x0, y0), (x1, y1) in zip(points, points[1:] + points[:1]):
                if (y0 <= at < y1) or (y1 <= at < y0):
                    cuts.append(x0 + (at - y0) * (x1 - x0) / (y1 - y0))
            cuts.sort()
            for left, right in zip(cuts[::2], cuts[1::2]):
                for x in range(round(left), round(right)):
                    self.put(x, y, color)

    def save(self, path):
        rows = b"".join(
            b"\0" + bytes(c for p in self.px[y * self.w:(y + 1) * self.w] for c in p)
            for y in range(self.h)
        )

        def chunk(tag, data):
            body = tag + data
            return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

        header = struct.pack(">IIBBBBB", self.w, self.h, 8, 6, 0, 0, 0)
        path.write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
                         + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b""))
