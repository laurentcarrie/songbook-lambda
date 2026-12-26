#!/usr/bin/env python3
"""Draw the suffix of the sharp and flat chords (6, 7M, 9, sus2, sus, 7sus, dim, 5, m6, m7M, m9) to the right of
the sharp or flat sign, the size it has on the natural chord. It was drawn small, under the sign.

A glyph is rebuilt from: the sharp or flat major chord (letter and sign), the suffix of the natural chord moved
right of the sign, and for a minor chord the dash of the sharp or flat m7. The characters and fonts are read from
chords.tex. The 7 and m7 are done by make_accidental_seven_glyphs.py. Run this after that script, and again after
any other make_*_glyphs.py. Running it twice changes nothing.
Usage (needs fontTools; /usr/bin/python3 has it): make_accidental_suffix_glyphs.py, from this directory
"""
import os
import re

from fontTools.ttLib import TTFont
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.ttGlyphPen import TTGlyphPen

CHORDS_TEX = "../src/resources/texfiles/chords.tex"
# kind of the sharp or flat chord: kind of the natural chord whose suffix it takes
SUFFIXES = {k: k for k in ("six", "septM", "nine", "sustwo", "susfour", "septsusfour", "dim", "nofith")}
SUFFIXES.update({"msix": "six", "mseptM": "septM", "mnine": "nine"})
GAP = 35  # between the sharp or flat sign and the suffix
ADVANCE_MARGIN = 480  # how far the drawing may stick out of the advance width
MACRO = re.compile(r"\\newcommand\\chord([A-G][A-Za-z]*)\{\{\\songbookfont([a-z]*)\\fontsize\{[^}]*\}\{[^}]*\}"
                   r"\\selectfont (\\char\s*\d+|\\.|\S) *~")


def macros():
    """{(letter, accidental, kind): (font name, character)}"""
    found = {}
    for name, font, char in MACRO.findall(open(CHORDS_TEX).read()):
        if char.startswith("\\char"):
            char = chr(int(char[5:]))
        elif len(char) == 2:
            char = char[1]
        acc = name[1] if name[1:2] in ("f", "s") and not name[1:].startswith(("six", "sept", "sus")) else ""
        kind = name[1 + len(acc):]
        found[name[0], acc, kind] = ("songbook_" + font if font else "songbook", char)
    return found


class Fonts:
    def __init__(self):
        self.fonts = {}

    def font(self, name):
        if name not in self.fonts:
            self.fonts[name] = TTFont(name + ".ttf")
        return self.fonts[name]

    def contours(self, ref):
        name, char = ref
        font = self.font(name)
        glyph_set = font.getGlyphSet()
        pen = DecomposingRecordingPen(glyph_set)
        glyph_set[font.getBestCmap()[ord(char)]].draw(pen)
        out, contour = [], []
        for op, args in pen.value:
            contour.append((op, args))
            if op in ("closePath", "endPath"):
                out.append(contour)
                contour = []
        return out


def bbox(contours):
    pts = [p for c in contours for _, args in c for p in args if p is not None]
    xs = [x for x, _ in pts]
    ys = [y for _, y in pts]
    return min(xs), min(ys), max(xs), max(ys)


def size(contour):
    x0, y0, x1, y1 = bbox([contour])
    return x1 - x0, y1 - y0


def without_letter(contours, letter):
    """The contours of a chord but those of its letter, found by their size: some chords draw the letter elsewhere."""
    rest = list(contours)
    for part in letter:
        found = [c for c in rest if all(abs(i - j) <= 12 for i, j in zip(size(c), size(part)))]
        assert found, ("letter not found", size(part), [size(c) for c in rest])
        rest.remove(found[0])
    return rest


def is_dash(contour):
    x0, y0, x1, y1 = bbox([contour])
    return x0 > 600 and 280 <= x1 - x0 <= 400 and y1 - y0 <= 115


def main():
    chords, fonts = macros(), Fonts()
    new = {}
    for (letter, acc, kind), target in chords.items():
        if not acc or kind not in SUFFIXES:
            continue
        natural = chords[letter, "", SUFFIXES[kind]]
        letter_only = fonts.contours(chords[letter, "", ""])
        suffix = without_letter(fonts.contours(natural), letter_only)
        assert suffix, (letter, acc, kind, natural)
        base = fonts.contours(chords[letter, acc, ""])
        dx = round(bbox(base)[2] + GAP - bbox(suffix)[0])
        parts = [(c, 0) for c in base] + [(c, dx) for c in suffix]
        if kind.startswith("m"):
            dashes = [c for c in fonts.contours(chords[letter, acc, "msept"]) if is_dash(c)]
            assert len(dashes) == 1, (letter, acc, kind, len(dashes))
            parts.append((dashes[0], 0))
        pen = TTGlyphPen(None)
        for contour, shift in parts:
            for op, args in contour:
                getattr(pen, op)(*[(p[0] + shift, p[1]) if p is not None else None for p in args])
        new[target] = pen.glyph()

    changed = set()
    for (name, char), glyph in new.items():
        font = fonts.font(name)
        glyph_name = font.getBestCmap()[ord(char)]
        glyph.recalcBounds(font["glyf"])
        font["glyf"][glyph_name] = glyph
        advance, _ = font["hmtx"][glyph_name]
        font["hmtx"][glyph_name] = (max(advance, glyph.xMax - ADVANCE_MARGIN), glyph.xMin)
        changed.add(name)
    for name in sorted(changed):
        fonts.font(name).save(name + ".ttf")
        mac = name.replace("songbook", "songbookmac", 1) + ".ttf"
        if os.path.exists(mac):
            fonts.font(name).save(mac)
    print(len(new), "glyphs drawn in", ", ".join(sorted(changed)))


if __name__ == "__main__":
    main()
