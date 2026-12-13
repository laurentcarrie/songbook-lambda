#!/usr/bin/env python3
"""Build songbook_minormajor.ttf: the minor major seventh chords (Am7M), natural, flat and sharp.

Layout (7 letters A..G per row):
  A..G  m7M          H..N  flat m7M          O..U  sharp m7M
A glyph is the minor seventh of the same chord (letter, dash, accidental and 7) with its 7 replaced by the
triangle of the major seventh.
The container is a copy of songbook_sus.ttf, reduced to these characters and renamed.
Usage (needs fontTools; /usr/bin/python3 has it): make_minor_major_glyphs.py
"""
import shutil
from fontTools.ttLib import TTFont
from fontTools import subset
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.recordingPen import RecordingPen

OUT = "songbook_minormajor.ttf"
# (source font, first character of the row in this font)
SOURCES = [("songbook.ttf", "A"), ("songbook_flat.ttf", "H"), ("songbook_sharp.ttf", "O")]


def contours(font, ch):
    """The contours of a character, each as (pen operations, bounding box)."""
    rec = RecordingPen()
    font.getGlyphSet()[font.getBestCmap()[ord(ch)]].draw(rec)
    out, ops = [], []
    for op, args in rec.value:
        ops.append((op, args))
        if op in ("closePath", "endPath"):
            pts = [p for _, a in ops for p in a if p is not None]
            xs, ys = [p[0] for p in pts], [p[1] for p in pts]
            out.append((ops, (min(xs), min(ys), max(xs), max(ys))))
            ops = []
    return out


def draw(pen, ops):
    for op, args in ops:
        getattr(pen, op)(*args)


def is_seven(box):
    x0, y0, x1, y1 = box
    return x0 >= 640 and 200 <= x1 - x0 <= 310 and 290 <= y1 - y0 <= 420


def build():
    shutil.copy("songbook_sus.ttf", OUT)
    f = TTFont(OUT); gl = f["glyf"]; hm = f["hmtx"]; cm = f.getBestCmap()
    for src_name, first in SOURCES:
        src = TTFont(src_name); src_cm = src.getBestCmap()
        # the two contours (outline and hole) of the triangle: the last ones of the A major seventh, "c"
        triangle = contours(src, "c")[-2:]
        for i, letter in enumerate("ABCDEFG"):
            minor7 = chr(ord("V") + i)                                  # V..\ : minor sevenths
            tx0 = min(b[0] for _, b in triangle); ty0 = min(b[1] for _, b in triangle)
            tx1 = max(b[2] for _, b in triangle); ty1 = max(b[3] for _, b in triangle)
            pen = TTGlyphPen(None); seven = None
            for ops, box in contours(src, minor7):
                if is_seven(box):
                    seven = box                                         # the 7 is left out
                else:
                    draw(pen, ops)
            assert seven is not None, (src_name, letter)
            # the triangle, centred where the 7 was, as wide as it
            s = min((seven[2] - seven[0]) / (tx1 - tx0), (seven[3] - seven[1]) / (ty1 - ty0))
            dx = (seven[0] + seven[2]) / 2 - s * (tx0 + tx1) / 2
            dy = (seven[1] + seven[3]) / 2 - s * (ty0 + ty1) / 2
            for ops, _ in triangle:
                draw(TransformPen(pen, (s, 0, 0, s, dx, dy)), ops)
            g = pen.glyph(); g.recalcBounds(gl); name = cm[ord(chr(ord(first) + i))]
            gl[name] = g; hm[name] = (src["hmtx"][src_cm[ord(minor7)]][0], g.xMin)
    f.save(OUT)
    f = TTFont(OUT)
    keep = [ord(c) for c in "ABCDEFGHIJKLMNOPQRSTU"] + [0x20]
    opts = subset.Options(); opts.glyph_names = True; opts.legacy_cmap = True; opts.notdef_outline = True; opts.notdef_glyph = True
    opts.name_IDs = ["*"]; opts.name_languages = ["*"]; opts.layout_features = ["*"]; opts.hinting = True; opts.drop_tables = []
    sub = subset.Subsetter(opts); sub.populate(unicodes=keep); sub.subset(f)
    for rec in f["name"].names:
        if rec.nameID in (1, 3, 4, 6, 16, 17):
            rec.string = "songbook_minormajor"
    f.save(OUT)
    print(OUT, "built:", len(f.getGlyphOrder()), "glyphs")


if __name__ == "__main__":
    build()
