#!/usr/bin/env python3
"""Move the 7 of the sharp and flat 7 and m7 chords (C#7, Ebm7) to the right of the accidental.

It was drawn small, under the accidental, and hard to read. It is now about the size of the 7 of C7, to the right of
the sharp or flat sign; the dash of the minor chords stays under that sign. songbook_sharp.ttf and songbook_flat.ttf
(and their songbookmac_ copies) are changed in place; running it again changes nothing.
Layout: O..U  sharp or flat 7        V..\\  sharp or flat m7
Usage (needs fontTools; /usr/bin/python3 has it): make_accidental_seven_glyphs.py, from this directory
"""
from fontTools.ttLib import TTFont
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.ttGlyphPen import TTGlyphPen

# font: (box of the new 7, box of the dash of the minor chords; None: the dash does not move)
FONTS = {
    "songbook_sharp": ((1090, 420, 1440, 886), (652, 120, 958, 203)),
    "songbook_flat": ((850, 420, 1200, 886), (648, 120, 1040, 227)),
}
ADVANCE_MARGIN = 480  # how far the drawing may stick out of the advance width


def contours(glyph_set, name):
    pen = DecomposingRecordingPen(glyph_set)
    glyph_set[name].draw(pen)
    contour = []
    for op, args in pen.value:
        contour.append((op, args))
        if op in ("closePath", "endPath"):
            yield contour
            contour = []


def bbox(contour):
    pts = [p for _, args in contour for p in args if p is not None]
    xs = [x for x, _ in pts]
    ys = [y for _, y in pts]
    return min(xs), min(ys), max(xs), max(ys)


def is_old_seven(box):
    x0, y0, x1, y1 = box
    return 690 <= x0 <= 750 and y1 <= 660 and 200 <= x1 - x0 <= 305 and 290 <= y1 - y0 <= 420


def is_new_seven(box, target):
    x0, y0, x1, y1 = box
    return y1 >= target[3] - 15 and x0 >= target[0] - 15 and x1 <= target[2] + 15


def is_dash(box):
    x0, y0, x1, y1 = box
    return x0 > 600 and 280 <= x1 - x0 <= 400 and y1 - y0 <= 115


def fit(src, dst):
    """The transform that puts the box src, scaled without distortion, in the middle of the box dst."""
    s = min((dst[2] - dst[0]) / (src[2] - src[0]), (dst[3] - dst[1]) / (src[3] - src[1]))
    cx, cy = (dst[0] + dst[2]) / 2, (dst[1] + dst[3]) / 2
    mx, my = (src[0] + src[2]) / 2, (src[1] + src[3]) / 2
    return lambda p: (round(cx + s * (p[0] - mx)), round(cy + s * (p[1] - my)))


def convert(path, seven_box, dash_box):
    font = TTFont(path)
    cmap = font.getBestCmap()
    glyph_set = font.getGlyphSet()
    new = {}
    for chars, minor in (("OPQRSTU", False), ("VWXYZ[\\", True)):
        for ch in chars:
            name = cmap[ord(ch)]
            parts = list(contours(glyph_set, name))
            if any(is_new_seven(bbox(c), seven_box) for c in parts):
                continue  # already done
            pen = TTGlyphPen(None)
            sevens = dashes = 0
            for contour in parts:
                box = bbox(contour)
                move = lambda p: p
                if is_old_seven(box):
                    move = fit(box, seven_box)
                    sevens += 1
                elif minor and is_dash(box):
                    move = fit(box, dash_box)
                    dashes += 1
                for op, args in contour:
                    getattr(pen, op)(*[move(p) if p is not None else None for p in args])
            assert sevens == 1 and dashes == int(minor), (path, ch, sevens, dashes, [bbox(c) for c in parts])
            new[name] = pen.glyph()
    for name, glyph in new.items():
        glyph.recalcBounds(font["glyf"])
        font["glyf"][name] = glyph
        advance, _ = font["hmtx"][name]
        font["hmtx"][name] = (max(advance, glyph.xMax - ADVANCE_MARGIN), glyph.xMin)
    if new:
        font.save(path)
    print(path, ":", len(new), "glyphs changed")


if __name__ == "__main__":
    for font_name, (seven_box, dash_box) in FONTS.items():
        for path in (font_name + ".ttf", font_name.replace("songbook_", "songbookmac_") + ".ttf"):
            convert(path, seven_box, dash_box)
