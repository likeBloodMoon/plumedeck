"""Writes assets/icon.ico from the pictures the `icon` test draws.

    PLUME_SHOTS=shots cargo test icon && python tools/make_icon.py shots
"""
import io
import struct
import sys

from PIL import Image

sizes = [16, 20, 24, 32, 40, 48, 64, 256]
pngs = []
for size in sizes:
    black, white = (Image.open(f"{sys.argv[1]}/icon-{size}-{n}.ppm").convert("RGB") for n in ("black", "white"))
    out = Image.new("RGBA", (size, size))
    for y in range(size):
        for x in range(size):
            b, w = black.getpixel((x, y)), white.getpixel((x, y))
            a = max(0, min(255, 255 - max(p - q for p, q in zip(w, b))))
            out.putpixel((x, y), (*(min(255, round(v * 255 / a)) if a else 0 for v in b), a))
    if size == 256:
        f = io.BytesIO()
        out.save(f, "PNG")
        pngs.append(f.getvalue())
    else:
        # Every Windows part reads the plain form; some skip small PNGs.
        rows = [out.crop((0, y, size, y + 1)).tobytes("raw", "BGRA") for y in reversed(range(size))]
        mask = bytes((size + 31) // 32 * 4 * size)
        pngs.append(struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, 0, 0, 0, 0, 0) + b"".join(rows) + mask)
head, at = struct.pack("<HHH", 0, 1, len(sizes)), 6 + 16 * len(sizes)
for size, png in zip(sizes, pngs):
    head += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(png), at)
    at += len(png)
open("assets/icon.ico", "wb").write(head + b"".join(pngs))
