"""Writes assets/type.bin: the outlines of the few letters the games use.

    npm i @fontsource/fraunces @fontsource/figtree @fontsource/noto-serif-tc
    pip install fonttools brotli
    python tools/make_type.py path/to/node_modules/@fontsource

Three faces, 1000 units to the em, quadratic curves:
  u16 glyph count, then per glyph:
  u8 face, u16 code point, u16 advance, u8 contours, per contour:
  u8 points, per point: i16 x*2 + on-curve bit, i16 y
"""
import glob
import struct
import sys

from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.ttLib import TTFont

root = sys.argv[1]
LATIN = "".join(map(chr, range(33, 127))) + "·×–’…‹›"
TILES = "一二三四五六七八九萬東南西北中發春夏秋冬梅蘭竹菊"
out, count = bytearray(), 0


def contours(font, name):
    """Every contour as (x, y, on) points, from TrueType quadratics."""
    glyphs = font.getGlyphSet()
    pen = DecomposingRecordingPen(glyphs)
    glyphs[name].draw(pen)
    k = 1000 / font["head"].unitsPerEm
    all_, cur = [], []
    for op, args in pen.value:
        if op == "moveTo":
            cur = [(*args[0], 1)]
        elif op == "lineTo":
            cur.append((*args[0], 1))
        elif op == "qCurveTo":
            if args[-1] is None:
                cur = [(*p, 0) for p in args[:-1]]
            else:
                cur += [(*p, 0) for p in args[:-1]] + [(*args[-1], 1)]
        elif op in ("closePath", "endPath"):
            if len(cur) > 1 and cur[0] == cur[-1]:
                cur.pop()
            all_.append([(round(x * k), round(y * k), on) for x, y, on in cur])
        else:
            raise ValueError(op)
    return all_


def add(face, path, chars):
    global count
    font = TTFont(path)
    cmap = font.getBestCmap()
    k = 1000 / font["head"].unitsPerEm
    for ch in chars:
        if ord(ch) not in cmap:
            continue
        name = cmap[ord(ch)]
        cs = contours(font, name)
        out.extend(struct.pack("<BHHB", face, ord(ch), round(font["hmtx"][name][0] * k), len(cs)))
        for c in cs:
            out.append(len(c))
            for x, y, on in c:
                out.extend(struct.pack("<hh", x * 2 + on, y))
        count += 1


add(0, f"{root}/fraunces/files/fraunces-latin-600-normal.woff2", LATIN + " ")
add(1, f"{root}/figtree/files/figtree-latin-500-normal.woff2", LATIN + " ")
left = set(TILES)
for f in sorted(glob.glob(f"{root}/noto-serif-tc/files/*700-normal*.woff2")):
    here = {c for c in left if ord(c) in TTFont(f).getBestCmap()}
    add(2, f, sorted(here))
    left -= here
assert not left, left
open("assets/type.bin", "wb").write(struct.pack("<H", count) + out)
print(count, "glyphs,", len(out), "bytes")
