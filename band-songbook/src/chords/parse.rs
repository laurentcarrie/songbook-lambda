use super::model::{Accidental, Alteration, Bar, BarItem, Bass, Chord, ParsedRow, Repeat, Rest};

/// Error type for chord parsing
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    InvalidChord(String),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::InvalidChord(s) => write!(f, "Invalid chord: {s}"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parses a chord string into a BarItem
/// Valid formats: [A-G][m]?[5|6|7[M|sus|sus4]|9|dim|sus2|sus|sus4]? (e.g., C, Am, G7, Em7, C7M, C5)
fn parse_item(s: &str) -> Result<BarItem, ParseError> {
    let s = s.trim();

    // Check for HRest
    if s == "HRest" {
        return Ok(BarItem::Rest(Rest { duration: 1 }));
    }

    // Check for half-bar marker
    if s == "2/4" {
        return Ok(BarItem::HalfBar);
    }

    // Slash chord: <chord>/<bass note>, e.g. B/D# or Bs/Ds
    if let Some((chord_part, bass_part)) = s.split_once('/') {
        let bass = parse_bass(bass_part).ok_or_else(|| ParseError::InvalidChord(s.to_string()))?;
        return match parse_item(chord_part)? {
            BarItem::Chord(chord) => Ok(BarItem::Chord(Chord {
                bass: Some(bass),
                ..chord
            })),
            _ => Err(ParseError::InvalidChord(s.to_string())),
        };
    }

    let mut chars = s.chars().peekable();

    // First letter must be A-G
    let name = chars
        .next()
        .filter(|c| ('A'..='G').contains(c))
        .map(|c| c.to_string())
        .ok_or_else(|| ParseError::InvalidChord(s.to_string()))?;

    // Check for accidental (# or s for sharp, b or f for flat)
    // Note: 's' for sharp must not be followed by 'u' (to avoid confusion with 'sus')
    let accidental = match chars.peek() {
        Some('#') => {
            chars.next();
            Accidental::Sharp
        }
        Some('s') => {
            let mut lookahead = chars.clone();
            lookahead.next();
            if lookahead.peek() == Some(&'u') {
                Accidental::None // It's 'sus', not sharp
            } else {
                chars.next();
                Accidental::Sharp
            }
        }
        Some('b') | Some('f') => {
            chars.next();
            Accidental::Flat
        }
        _ => Accidental::None,
    };

    // Check for minor 'm'
    let minor = if chars.peek() == Some(&'m') {
        chars.next();
        true
    } else {
        false
    };

    // Check for alteration: '5' (power chord), '6', '7' optionally followed by 'M' or 'sus4', 'dim', 'sus2', 'sus4'; a bare 'sus' is a sus4
    let alteration = if chars.peek() == Some(&'5') {
        chars.next();
        Alteration::Nofith
    } else if chars.peek() == Some(&'6') {
        chars.next();
        Alteration::Six
    } else if chars.peek() == Some(&'9') {
        chars.next();
        Alteration::Nine
    } else if chars.peek() == Some(&'7') {
        chars.next();
        if chars.peek() == Some(&'M') {
            chars.next();
            // F7Msus2: the only thing that can follow the 7M
            if chars.peek() == Some(&'s') {
                let suffix: String = chars.by_ref().collect();
                if suffix != "sus2" {
                    return Err(ParseError::InvalidChord(s.to_string()));
                }
                Alteration::MajorSevenSus2
            } else {
                Alteration::MajorSeven
            }
        } else if chars.peek() == Some(&'s') {
            // G7sus4 or G7sus: the only things that can follow the 7 starting with an s
            let suffix: String = chars.by_ref().collect();
            if suffix != "sus4" && suffix != "sus" {
                return Err(ParseError::InvalidChord(s.to_string()));
            }
            Alteration::SevenSus4
        } else {
            Alteration::Seven
        }
    } else if chars.peek() == Some(&'d') || chars.peek() == Some(&'s') {
        let suffix: String = chars.by_ref().collect();
        match suffix.as_str() {
            "dim" => Alteration::Dim,
            "sus2" => Alteration::Sus2,
            "sus4" | "sus" => Alteration::Sus4,
            _ => return Err(ParseError::InvalidChord(s.to_string())),
        }
    } else {
        Alteration::None
    };

    // A power chord has no third: C5 is understood, Cm5 is not
    if minor && alteration == Alteration::Nofith {
        return Err(ParseError::InvalidChord(s.to_string()));
    }

    // There is no glyph for a minor 7sus4 (Gm7sus4): it is refused, not drawn wrong
    if minor && alteration == Alteration::SevenSus4 {
        return Err(ParseError::InvalidChord(s.to_string()));
    }

    // There is no glyph for a minor 7Msus2 (Fm7Msus2): it is refused, not drawn wrong
    if minor && alteration == Alteration::MajorSevenSus2 {
        return Err(ParseError::InvalidChord(s.to_string()));
    }

    // If there are remaining characters, it's invalid
    if chars.next().is_some() {
        return Err(ParseError::InvalidChord(s.to_string()));
    }

    Ok(BarItem::Chord(Chord {
        name,
        accidental,
        minor,
        alteration,
        bass: None,
    }))
}

/// Parses the bass note of a slash chord: [A-G] optionally followed by
/// # or s (sharp), b or f (flat)
fn parse_bass(s: &str) -> Option<Bass> {
    let mut chars = s.chars();
    let name = chars.next().filter(|c| ('A'..='G').contains(c))?;
    let accidental = match chars.next() {
        None => Accidental::None,
        Some('#') | Some('s') => Accidental::Sharp,
        Some('b') | Some('f') => Accidental::Flat,
        Some(_) => return None,
    };
    if chars.next().is_some() {
        return None;
    }
    Some(Bass {
        name: name.to_string(),
        accidental,
    })
}

/// Parses a repeat marker: `x2` (this row twice) or `x2,3` (the 3 rows ending
/// at this one, twice). The number of rows must be at least 1.
fn parse_repeat(s: &str) -> Option<Repeat> {
    let s = s.strip_prefix('x')?;
    let (n, rows) = match s.split_once(',') {
        Some((n, rows)) => (n.trim().parse().ok()?, rows.trim().parse().ok()?),
        None => (s.trim().parse().ok()?, 1),
    };
    if rows == 0 {
        return None;
    }
    Some(Repeat { n, rows })
}

/// Parses a string of chords separated by | into a ParsedRow
/// Each bar contains chords separated by spaces
/// Empty bars are filtered out
/// Repeat markers (xN) at the end are parsed
pub fn parse(input: &str) -> Result<ParsedRow, ParseError> {
    let parts: Vec<&str> = input.split('|').collect();

    // Check if the last part is a repeat marker (xN or xN,M)
    let no_repeat = Repeat { n: 1, rows: 1 };
    let (bar_parts, repeat) = match parts.last().and_then(|l| parse_repeat(l.trim())) {
        Some(repeat) => (&parts[..parts.len() - 1], repeat),
        None => (&parts[..], no_repeat),
    };

    let bars: Result<Vec<Bar>, ParseError> = bar_parts
        .iter()
        .map(|bar_str| {
            let items: Result<Vec<BarItem>, ParseError> =
                bar_str.split_whitespace().map(parse_item).collect();
            Ok(Bar { items: items? })
        })
        .collect();

    let bars = bars?
        .into_iter()
        .filter(|bar| !bar.items.is_empty())
        .collect();

    Ok(ParsedRow { bars, repeat })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_major_seventh_sus2() {
        let result = parse("F7Msus2/C|F7M|Bf7Msus2").unwrap();
        let chords: Vec<(Alteration, bool)> = result
            .bars
            .iter()
            .flat_map(|b| b.items.iter())
            .filter_map(|i| match i {
                BarItem::Chord(c) => Some((c.alteration.clone(), c.bass.is_some())),
                _ => None,
            })
            .collect();
        assert_eq!(
            chords,
            [
                (Alteration::MajorSevenSus2, true),
                (Alteration::MajorSeven, false),
                (Alteration::MajorSevenSus2, false)
            ]
        );
        assert!(parse("Fm7Msus2").is_err());
        assert!(parse("F7Msus4").is_err());
    }

    #[test]
    fn test_parse_seventh_sus4() {
        let result = parse("G7sus4|Bf7sus4|Fs7sus4/C|G7sus4 C|G7|Gsus4").unwrap();
        let alterations: Vec<(String, Accidental, Alteration, bool)> = result
            .bars
            .iter()
            .flat_map(|b| b.items.iter())
            .filter_map(|i| match i {
                BarItem::Chord(c) => Some((
                    c.name.clone(),
                    c.accidental.clone(),
                    c.alteration.clone(),
                    c.bass.is_some(),
                )),
                _ => None,
            })
            .collect();
        assert_eq!(
            alterations,
            [
                (
                    "G".to_string(),
                    Accidental::None,
                    Alteration::SevenSus4,
                    false
                ),
                (
                    "B".to_string(),
                    Accidental::Flat,
                    Alteration::SevenSus4,
                    false
                ),
                (
                    "F".to_string(),
                    Accidental::Sharp,
                    Alteration::SevenSus4,
                    true
                ),
                (
                    "G".to_string(),
                    Accidental::None,
                    Alteration::SevenSus4,
                    false
                ),
                ("C".to_string(), Accidental::None, Alteration::None, false),
                ("G".to_string(), Accidental::None, Alteration::Seven, false),
                ("G".to_string(), Accidental::None, Alteration::Sus4, false),
            ]
        );
    }

    #[test]
    fn test_parse_bare_sus_is_sus4() {
        // the 4 of a sus4 is optional: G7sus is G7sus4, Gsus is Gsus4
        let alt = |input: &str| match &parse(input).unwrap().bars[0].items[0] {
            BarItem::Chord(c) => (c.alteration.clone(), c.accidental.clone()),
            _ => panic!("Expected Chord"),
        };
        assert_eq!(alt("G7sus"), alt("G7sus4"));
        assert_eq!(alt("Gsus"), alt("Gsus4"));
        assert_eq!(alt("Fssus"), alt("Fssus4"));
        assert_eq!(alt("Bfsus"), (Alteration::Sus4, Accidental::Flat));
        assert_eq!(alt("Fs7sus/C"), (Alteration::SevenSus4, Accidental::Sharp));
    }

    #[test]
    fn test_parse_seventh_sus4_invalid() {
        // no glyph for a minor 7sus4, and nothing but sus4 may follow the 7
        for bad in [
            "Gm7sus4", "Gm7sus", "G7sus2", "G7sus44", "G7s", "Gsu", "Gsus5",
        ] {
            assert!(parse(bad).is_err(), "{bad} should be refused");
        }
    }

    #[test]
    fn test_parse_basic() {
        let input = "Em | Em|C7|G|HRest";
        let result = parse(input).unwrap();
        assert_eq!(result.bars.len(), 5);
        assert_eq!(result.repeat.n, 1);

        // Em - minor chord
        if let BarItem::Chord(chord) = &result.bars[0].items[0] {
            assert_eq!(chord.name, "E");
            assert!(chord.minor);
            assert_eq!(chord.alteration, Alteration::None);
        } else {
            panic!("Expected Chord");
        }

        // C7 - seventh
        if let BarItem::Chord(chord) = &result.bars[2].items[0] {
            assert_eq!(chord.name, "C");
            assert!(!chord.minor);
            assert_eq!(chord.alteration, Alteration::Seven);
        } else {
            panic!("Expected Chord");
        }

        // G - major chord
        if let BarItem::Chord(chord) = &result.bars[3].items[0] {
            assert_eq!(chord.name, "G");
            assert!(!chord.minor);
            assert_eq!(chord.alteration, Alteration::None);
        } else {
            panic!("Expected Chord");
        }

        // HRest
        if let BarItem::Rest(rest) = &result.bars[4].items[0] {
            assert_eq!(rest.duration, 1);
        } else {
            panic!("Expected Rest");
        }
    }

    #[test]
    fn test_parse_with_repeat() {
        let input = "Em|G|Am|C7|x2";
        let result = parse(input).unwrap();
        assert_eq!(result.bars.len(), 4);
        assert_eq!(result.repeat.n, 2);
    }

    #[test]
    fn test_parse_with_block_repeat() {
        let result = parse("Em|G|x2,3").unwrap();
        assert_eq!(result.bars.len(), 2);
        assert_eq!(result.repeat.n, 2);
        assert_eq!(result.repeat.rows, 3);
        let result = parse("Em|G|x3").unwrap();
        assert_eq!((result.repeat.n, result.repeat.rows), (3, 1));
    }

    #[test]
    fn test_parse_slash_chord() {
        let result = parse("B/D#|Em/B|C/Gf|G").unwrap();
        assert_eq!(result.bars.len(), 4);
        if let BarItem::Chord(chord) = &result.bars[0].items[0] {
            assert_eq!(chord.name, "B");
            let bass = chord.bass.as_ref().unwrap();
            assert_eq!(bass.name, "D");
            assert_eq!(bass.accidental, Accidental::Sharp);
        } else {
            panic!("Expected Chord");
        }
        if let BarItem::Chord(chord) = &result.bars[2].items[0] {
            assert_eq!(chord.bass.as_ref().unwrap().accidental, Accidental::Flat);
        } else {
            panic!("Expected Chord");
        }
        assert!(parse("B/H").is_err());
    }

    #[test]
    fn test_parse_power_chord() {
        let result = parse("C5|Fs5|Bb5|Gf5|D#5|Am|x2").unwrap();
        let chord = |i: usize| match &result.bars[i].items[0] {
            BarItem::Chord(c) => c.clone(),
            _ => panic!("Expected Chord"),
        };
        let c = chord(0);
        assert_eq!(c.name, "C");
        assert_eq!(c.accidental, Accidental::None);
        assert_eq!(c.alteration, Alteration::Nofith);
        assert_eq!(chord(1).accidental, Accidental::Sharp);
        assert_eq!(chord(1).alteration, Alteration::Nofith);
        assert_eq!(chord(2).accidental, Accidental::Flat);
        assert_eq!(chord(3).accidental, Accidental::Flat);
        assert_eq!(chord(4).accidental, Accidental::Sharp);
        assert_eq!(chord(5).alteration, Alteration::None);
        assert_eq!(result.repeat.n, 2);
        // slash chords too
        assert!(parse("C5/G").is_ok());
        // a power chord has no third: no minor 5, and 5 must come last
        assert!(parse("Cm5").is_err());
        assert!(parse("C57").is_err());
        assert!(parse("C5x").is_err());
    }

    #[test]
    fn test_parse_sixth_chord() {
        let result = parse("C6|Fs6|Bb6|Am6|Gsm6|Bfm6|Cm6/Bb|x2").unwrap();
        let chord = |i: usize| match &result.bars[i].items[0] {
            BarItem::Chord(c) => c.clone(),
            _ => panic!("Expected Chord"),
        };
        for i in 0..7 {
            assert_eq!(chord(i).alteration, Alteration::Six, "bar {i}");
        }
        assert!(!chord(0).minor);
        assert_eq!(chord(1).accidental, Accidental::Sharp);
        assert_eq!(chord(2).accidental, Accidental::Flat);
        assert!(chord(3).minor);
        assert!(chord(4).minor && chord(4).accidental == Accidental::Sharp);
        assert!(chord(5).minor && chord(5).accidental == Accidental::Flat);
        assert!(chord(6).minor && chord(6).bass.is_some());
        assert_eq!(result.repeat.n, 2);
        assert!(parse("C66").is_err());
        assert!(parse("C6x").is_err());
    }

    #[test]
    fn test_parse_ninth_chord() {
        let result = parse("C9|Fs9|Bb9|Am9|Gsm9|Bfm9|F9/A|x2").unwrap();
        let chord = |i: usize| match &result.bars[i].items[0] {
            BarItem::Chord(c) => c.clone(),
            _ => panic!("Expected Chord"),
        };
        for i in 0..7 {
            assert_eq!(chord(i).alteration, Alteration::Nine, "bar {i}");
        }
        assert!(!chord(0).minor);
        assert_eq!(chord(1).accidental, Accidental::Sharp);
        assert_eq!(chord(2).accidental, Accidental::Flat);
        assert!(chord(3).minor);
        assert!(chord(4).minor && chord(4).accidental == Accidental::Sharp);
        assert!(chord(5).minor && chord(5).accidental == Accidental::Flat);
        assert!(chord(6).bass.is_some());
        assert_eq!(result.repeat.n, 2);
        assert!(parse("C99").is_err());
        assert!(parse("C9x").is_err());
    }

    #[test]
    fn test_parse_invalid() {
        let input = "X";
        let result = parse(input);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            ParseError::InvalidChord("X".to_string())
        );
    }
}
