#!/usr/bin/env python3
"""Add the sharp diminished chords (A#dim..G#dim) to songbook_sharp.ttf and songbookmac_sharp.ttf.

Layout: the characters 1..7 are A#dim..G#dim.
Each glyph is the sharp chord (letter and # of the font itself, characters A..G) plus the diminished circle of the
flat diminished chords (songbook_flat.ttf, characters j..p), which sits below the accidental, clear of the #.
Running it again rebuilds the same glyphs.
Usage (needs fontTools; /usr/bin/python3 has it): make_dim_glyphs.py
"""
from fontTools.ttLib import TTFont
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.pens.recordingPen import RecordingPen

LETTERS = "ABCDEFG"
FLAT_DIM = "jklmnop"
SHARP_DIM = "1234567"


def contours(font, char):
    rec = RecordingPen()
    font.getGlyphSet()[font.getBestCmap()[ord(char)]].draw(rec)
    contour = []
    for op, args in rec.value:
        contour.append((op, args))
        if op in ("closePath", "endPath"):
            yield contour
            contour = []


def is_circle(contour):
    """The two rings of the diminished circle: about 201 and 117 units wide and high, to the right of the letter."""
    pts = [p for _, args in contour for p in args if p is not None]
    xs = [p[0] for p in pts]
    ys = [p[1] for p in pts]
    w, h = max(xs) - min(xs), max(ys) - min(ys)
    return min(xs) > 600 and any(abs(w - d) <= 5 and abs(h - d) <= 5 for d in (201, 117))


def build(path):
    flat = TTFont("songbook_flat.ttf")
    f = TTFont(path)
    gl, hm = f["glyf"], f["hmtx"]
    for letter, flat_char, char in zip(LETTERS, FLAT_DIM, SHARP_DIM):
        sharp_name = f.getBestCmap()[ord(letter)]
        circle = [c for c in contours(flat, flat_char) if is_circle(c)]
        assert len(circle) == 2, (flat_char, len(circle))
        pen = TTGlyphPen(None)
        for contour in list(contours(f, letter)) + circle:
            for op, args in contour:
                getattr(pen, op)(*args)
        name = f"{sharp_name}.dim"
        glyph = pen.glyph()
        glyph.recalcBounds(gl)
        if name not in f.getGlyphOrder():
            f.setGlyphOrder(f.getGlyphOrder() + [name])
            gl.glyphOrder = f.getGlyphOrder()
        gl[name] = glyph
        hm[name] = (hm[sharp_name][0], glyph.xMin)
        for table in f["cmap"].tables:
            table.cmap[ord(char)] = name
    f.save(path)
    print(path, "built:", len(f.getGlyphOrder()), "glyphs")


if __name__ == "__main__":
    for font in ("songbook_sharp.ttf", "songbookmac_sharp.ttf"):
        build(font)
