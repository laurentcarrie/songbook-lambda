# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.62]

### Fixed

- `--ticks` failed on a song with a column break or a rule in its chart ("cannot count its bars"): they are not sections, they are skipped

## [0.0.61]

### Fixed

- The title of a section is no longer left alone at the bottom of a column or a page: `\basecouplet` forbids the break between the title and the first line of the lyrics

## [0.0.60]

### Added

- The warnings of LilyPond (bar check, ...) are shown when the build of a .ly succeeds too, with their line and column

## [0.0.59]

### Changed

- The mark of a `\songwordfb` takes no space any more: the lyrics are laid out as without it. It is a red background which overflows the word a little, without the black frame

## [0.0.58]

### Added

- `band-songbook --ticks <song dir>`: writes the song's `clicks-def.yml` from the section labels of its Audacity project (label track "ticks"). With `--create`, first makes those labels from the tempo and the number of bars, in the running Audacity (mod-script-pipe)

## [0.0.57]

### Changed

- A bar of four chords is cut in four by its two diagonals instead of four quarters; the chords are read clockwise from the left triangle: left, top, right, bottom

## [0.0.56]

### Changed

- Sharp and flat chords: the suffix (6, 7, 7M, 9, sus2, sus, 7sus, dim, 5, m6, m7, m7M, m9) is drawn to the right of the sharp or flat sign, the size it has on the natural chord, instead of small under the sign. Fonts rebuilt with `fonts/make_accidental_seven_glyphs.py` and `fonts/make_accidental_suffix_glyphs.py`
- 7sus chords: "sus" is the size of the "sus" of the sus chords

## [0.0.55]

### Added

- The chord `F7Msus2` (major seventh with a suspended second), natural, flat and sharp, with a bass note (`F7Msus2/C`): drawn as the 7M glyph followed by a small "sus2". A minor one (`Fm7Msus2`) is refused

## [0.0.54]

### Added

- A bar of four chords is drawn as four quarters, read left to right then top to bottom; only the first two were drawn before

## [0.0.53]

### Added

- `files.verbatim-mp3` in song.yml: ready-made mp3 files of the song directory (e.g. `solo-playalong.mp3`), copied as they are to `mp3-renders/<song>-<name>.mp3` and listed in `world.yml`, so the apk shows a button for each

## [0.0.52]

### Added

- Minor major seventh chords (`Am7M`): new font `songbook_minormajor.ttf` (fonts/make_minor_major_glyphs.py) and macros in chords.tex; the parser already accepted them but the build failed on the missing macro

## [0.0.51]

### Added

- Sharp diminished chords (A#dim..G#dim): glyphs in the sharp chord fonts (fonts/make_dim_glyphs.py) and macros in chords.tex

## [0.0.50]

### Fixed
- Five chord macros of `chords.tex` (`Gm7`, `G♭m7`, `G♯m7`, `Gm9`, `Gm6`) wrote `\ ~`, a TeX control-space, instead of `\char92  ~`: the glyph was not drawn. Found by `make chords-pdf`.

### Added
- `make chords-pdf` (in `band-songbook`): `sandbox/chords/chords.pdf`, every chord of `chords.tex`: a table per accidental (natural, flat, sharp), a row per letter A..G, a column per kind of chord. Built by `tools/chords_sheet.py`, which lists in an "others" table a chord macro it does not know

### Changed
- A sus4 is drawn "sus" without the 4, and a 7sus4 "7sus": a bare sus is a sus4, and the 4 cluttered the chart. A sus2 keeps its 2. `Gsus` and `G7sus` are now accepted in the chord rows, as `Gsus4` and `G7sus4` still are. `fonts/songbook_sus.ttf`, its mac copy and `songbook_sevensus.ttf` are rebuilt: install them again in `~/.fonts`

### Added
- 7sus4 chords (`G7sus4`, `Bf7sus4`, `Fs7sus4/C`), natural, flat and sharp. A minor 7sus4 (`Gm7sus4`) is refused, there is no glyph for it. New font `songbook_sevensus.ttf`, built by `fonts/make_sevensus_glyphs.py`, and the macros `\chordG..septsusfour` in `chords.tex`. Like the other songbook fonts, install it in `~/.fonts` (the Dockerfile copies `fonts/` for the lambda)

### Fixed
- The author (and the book titles) are drawn with the OpenType version of the frcursive font, `fonts/songbook_author.otf`, instead of the embedded Type 1 font: PDFium, the PDF renderer of Android, drew only the first letters of it ("Les Innocents" came out "Le" on the tablet). The letters that start with an entry stroke (m, n, p, s, v, w, y, ...) had a gap of 120 to 230 units in front of them (the TeX font corrected it with kerning): their left bearing is tightened.

## [0.0.49]

### Added
- Ninth chords (`C9`, `F#9`, `Bb9`, `Am9`, `Gsm9`), natural, flat and sharp: the parser understands them and a new font `songbook_nine.ttf` draws them (macros `\chordCnine`, `\chordCmnine`, ...; `fonts/make_nine_glyphs.py` rebuilds the font).

## [0.0.48]

### Added
- Power chords (`C5`, `F#5`, `Bb5`) and sixth chords (`C6`, `Cm6`, `Gsm6`), natural, flat and sharp: the parser understands them and new fonts `songbook_five.ttf` and `songbook_six.ttf` draw them (macros `\chordCnofith`, `\chordCsix`, `\chordCmsix`, ...). A minor power chord (`Cm5`) is rejected.
- sus2 and sus4 have their own glyphs, in `songbook_sus.ttf`, for natural, flat and sharp chords (sus2 used to be drawn as sus4). "sus" is stacked over the number.
- Glyphs added to the sharp font (7, m7, maj7 chords, eighth rest and dotted half rest) and to the flat font (maj7 and dim chords). `fonts/make_*_glyphs.py` rebuild the generated ones.
- `pdfcellpositions`: each bar has a `lyric` field (the `\songwordfb` syllable of its first beat, `[pickup] syllable`) and a `syllables:` list gives the position of each syllable on the lyrics page. The k-th `\songwordfb` of a section is its k-th bar.
- `world.yml`: a song has `warnings:` when the lyrics of a section have `\songwordfb` tags that do not match its number of bars.
- `pdfcellpositions`: each bar has a `chords` field (space separated, e.g. `G A`, `Fxm7`, `B/Dx`; `x` sharp, `b` flat, `r` rest), also for the passes of a repeat and for Ref sections, so the apk can play them.

### Changed
- The `x2`, `x3` and `x4` repeat glyphs and macros are removed: repeats are drawn as dots by the TikZ code.

### Fixed
- Flat minor-seventh macros were named `\chordAmfsept` while the code builds `\chordAfmsept`; renamed.
- Flat `F` and `G` minor-seventh glyphs had no flat sign.
- Several flat and sharp chord glyphs were missing, empty or broken (A flat maj7 was only a triangle).

## [0.0.47]

### Added
- `pdfcellpositions`: a `dots:` list gives the position of each dot of a repeat marker (`first`/`last` bars of the pass it stands for, `page`, `x`, `y`, `r` in PDF points), so the apk can mark the pass being played.

## [0.0.46]

### Added

- `delivery/pdfcellpositions/<song>.yml`: the page position of every bar of the
  chord chart in `delivery/pdf/<song>.pdf`, so a viewer can locate bar `n`.
  `page_width_pt` and `page_height_pt` give the page size; each entry of `cells`
  has `bar` (the number printed on the chart, one entry per played bar, repeats
  included), `page`, `section` (the title of its section), and the cell rectangle
  `x`, `y`, `w`, `h`, in PDF points
  (1/72 inch) from the top-left corner of the page. A bar of a reference
  section (`refrain 3`) is the whole box of the reference.

### Changed

- The chord chart is scaled to the text width by the build instead of
  `adjustbox`; the layout is unchanged.

## [0.0.45]

### Added

- `world.yml`: each song carries its `tempo` (beats per minute, from `song.yml`).

## [0.0.44]

### Added

- `world.yml`: each song lists its delivered mp3 files (`mp3`: `name` and `path`),
  the recording (`mp3/<id>.mp3`) and the renders (`mp3-renders/<id>-<name>.mp3`).

## [0.0.43]

### Added

- `world.yml`: an index of the delivery, written at the root of the delivery
  next to `pdf/`. It lists the tags, the songs (id, author, title, tags, pdf)
  and the books (name, tags, songs, pdf). Only written when the build succeeds.
- Raw songs: a `song.yml` can name a ready-made pdf with `raw:`; it is
  delivered as is to the `raw/` folder.

### Changed

- `structure` is optional in `song.yml`: a song without a structure gets no
  generated pdf (it is not usable in a book).

## [0.0.41]

### Added

- Slash chords: `B/D#`, `Bs/Ds`, `Em/B`, `C/Gf` in a chord row. The bass note is
  drawn small under the chord (new `\chordbass` macro in `chords.tex`).

### Changed

- Repeat marks (`x2`, `x3`...) are now a number in a circle, without the `x`.

## [0.0.40]

### Fixed

- Articulations (staccato, accent...) now print on tab staves: `songbook.ily`
  reverts `Script.stencil` on every `TabStaff`, so `c4-.` shows its dot even
  with the rhythm-only tab setups.

### Removed

- `\mypull`, `\mypulled` and `\myrelease`: the guitar articulation macros
  were no longer used by any song.

## [0.0.39]

### Added

- A song can carry an `external_id` in its `info` section, the id of the song
  on an external music service: `external_id: !Deezer "3135556"` or
  `external_id: !Youtube "dQw4w9WgXcQ"`. The field is optional.

## [0.0.38]

### Added

- Every song has an `add.tikz` beside `song.yml`: TikZ drawings mounted into
  the sandbox and inserted at the end of the chord chart. The file is required.
- The chord chart defines a coordinate `BAR_<n>` at the center of every bar;
  `\BAR{n}` names it, e.g. `\path (\BAR{4}) ...`. Repeated rows reuse the
  cells of their first pass, and a Ref section's bars sit at the center of its
  box.
- The chord chart defines a coordinate `SECTION_<id>` for every section, on
  the right edge of its bar grid and halfway down it; `\SECTION{id}` names it.

### Changed

- Section headers in the song PDF show the section's first and last bar
  (`17 → 28`), right-aligned in small type.

### Fixed

- Chord-chart cells no longer change size from song to song. The chart is
  scaled against a fixed two-column frame, the title and author shrink to fit
  it, and `add.tikz` drawings no longer count toward the chart's size.
- The `\include`s of a `.ly` reached only through `files.mp3` (not listed
  under `files.lilypond`) were never mounted, so its MIDI render failed.
- `songbook.ily` is compiled into the binary and always installed in the
  sandbox, so a corpus without its own copy still gets the macros. A
  `songbook.ily` beside the corpus `settings.yml` replaces it.
- `songbookBeatMarks` marks beats 1 and 3 with a square and 2 and 4 with a
  cross.
- `make install` installs the binary; `make run` passes the drum pattern
  library only when it exists.

## [0.0.37]

### Fixed

- A `.ly` file reached only through `\include` was never mounted into the
  sandbox, so lilypond could not resolve the include and the build died with
  "unknown escaped string" on whatever the included file defined. The includes
  are now collected from the sources - the sandbox is still empty when the
  graph is built, so scanning it there finds nothing - and mounted as source
  nodes, without the lytex/PDF chain they have no `\score` for.

## [0.0.36]

### Added

- Books. A yaml file in the directory given by the new `--books-srcdir` lists a
  `name`, its `tags` and its `songs`, each song given by its normalized
  `<author>--@--<title>` stem. Each book builds a `main.tex` in the sandbox that
  imports the listed songs from their own build directories, and delivers
  `pdf/book-<name>.pdf`. A book whose songs are not all built (because of
  `--pattern`) is skipped; a book listing an unknown song fails the build. No
  books are built when `--books-srcdir` is not given.
- A book opens on its setlist, whose entries link to the page their song starts
  on, and every song page carries `précédent` / `table des matières` /
  `suivant` links in the footer. The first and last songs grey out the link
  they have no target for.

### Changed

- `--srcdir` is now `--songs-srcdir`, next to the new `--books-srcdir`. The
  lambda request field is `songs_srcdir`, still accepting `srcdir` as an alias.

### Fixed

- lualatex was never run a second time: the rerun check looked for "Rerun to get
  the references right", which LaTeX does not print — it says "Rerun to get
  cross-references right". Any document needing two passes was delivered a pass
  stale, which is how a book came out numbering its pages against the previous
  build.

## [0.0.33]

### Fixed

- A negative click time lost its sign when the minutes were zero: `-00:02.00`
  parsed as `+2.0` seconds, because the minutes field was parsed on its own and
  `-00` is just `-0`. The sign is now taken from the whole string before
  splitting, so `-00:02.00` is -2 s. A sign inside the value (`00:-02.00`) is
  rejected with a message pointing at the `-mm:ss.ms` form, and surrounding
  whitespace is trimmed.

- `clicks.yml` did not depend on `song.yml` in the build graph, so a
  `section_id` anchor kept its old bar number after the section it points at
  changed length. The edge is now declared and the clicks are re-pinned on
  rebuild.

### Removed

- `go.sh`, `start-aws.sh` and `start.json`: local dev helpers that still
  referred to the `software/` directory and the `legendary-memory` repository,
  neither of which exists.

## [0.0.32]

### Added

- `.mp3` renders for sections listed under `files.mp3` in `song.yml` (the field
  was previously `files.wav` and unused). A new `MidiOfLilypond` node runs
  `lilypond` directly on `<stem>.ly` to get a predictable `<stem>.midi`, and a
  new `Mp3Render` node synthesises it with `fluidsynth` and encodes it with
  `ffmpeg`. The soundfont is taken from `soundfont:` in `settings.yml`, then
  `BAND_SONGBOOK_SOUNDFONT`, then the usual system paths. Declaring a render
  does not put the score in the PDF. Renders are delivered under
  `mp3-renders/<author>--@--<title>-<section>.mp3`.

- A standalone cropped PDF per LilyPond file, so a single score can be shown on
  its own. A new `PdfOfLilypond` node runs `lilypond -dcrop`, and the result is
  delivered under `pdf-snippets/<author>--@--<title>-<section>.pdf`.

- `clicks-def.yml` entries can reference a section instead of a bar:
  `section_id: couplet1` resolves to that section's first bar, so a click
  definition survives edits to the sections above it. `bar_number` and
  `section_id` are mutually exclusive, and exactly one of them is required.

- `\mypull`, `\mypulled` and `\myrelease` in `macros.ly`, for guitar
  articulation marks.

### Fixed

- Accented letters in a song's author or title no longer become `_` in delivered
  file names: they fold to their ASCII base, so "Noir Desir / Marlene" is
  `noir_desir--@--marlene` and not `noir_d_sir--@--marl_ne`. This renames
  existing delivery artifacts for songs with accents.

- `files.lilypond` in `song.yml` was parsed but never used. Declared `.ly` files
  are now build dependencies, so editing one rebuilds the song PDF even when no
  tex file references it. A declared file that does not exist is skipped with a
  warning.

- The chord chart printed a hardcoded `140 BPM` instead of the song's own
  `info.tempo`.

### Changed

- `\basecouplet` no longer reserves a line of vertical space for a section whose
  lyrics file is empty, so a run of lyric-less sections stacks tightly

- `clicks-def.yml` is rejected when its times are not strictly increasing. The
  click times are interpolated from the gap between consecutive entries, so
  equal or backwards times used to produce garbage silently.

- The `files.wav` field in `song.yml` is now `files.mp3`. Nothing ever read
  `files.wav`, so this only matters for song.yml files that set it.

## [0.0.1] - 2026-02-03

### Added

- Initial release
- Song discovery from `song.yml` files
- Chord parsing with support for major, minor, 7th, dim, sus2, sus4 chords
- Sharp and flat accidentals
- Rest notation (HRest)
- Repeat markers (x2, x3, etc.)
- LaTeX/TikZ chord chart generation
- LilyPond integration via `lilypond-book`
- Incremental builds using yamake dependency graph
- Fuzzy pattern matching for selective builds
- Configurable section colors via `settings.yml`
- Handlebars templating for LaTeX output
- Support for lyrics files per section
- Mermaid graph output for build visualization

### Dependencies

- yamake v0.1.9 for build system
- handlebars for templating
- serde/serde_yaml for configuration parsing
- argh for CLI argument parsing

[Unreleased]: https://github.com/laurentcarrie/songbook-lambda/compare/band-songbook-v0.0.33...HEAD
[0.0.33]: https://github.com/laurentcarrie/songbook-lambda/releases/tag/band-songbook-v0.0.33
[0.0.32]: https://github.com/laurentcarrie/songbook-lambda/releases/tag/band-songbook-v0.0.32
[0.0.1]: https://github.com/laurentcarrie/songbook-lambda/releases/tag/band-songbook-v0.0.1
