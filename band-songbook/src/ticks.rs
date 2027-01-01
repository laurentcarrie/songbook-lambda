//! `band-songbook --ticks <song dir>`: writes a song's clicks-def.yml from the labels of its Audacity project, one
//! anchor per section start, and with `--create` makes those labels from the tempo and the bars.

use argh::FromArgs;
use band_songbook::chords::bar_numbering::barcount_map_of_structure;
use band_songbook::model::{SectionItem, Song, StructureItem};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

#[derive(FromArgs)]
/// Write a song's clicks-def.yml from the section labels of its Audacity project. With --create, first make the
/// labels from the tempo and the bars (Audacity running with the project, mod-script-pipe enabled; not saved).
pub struct TicksArgs {
    /// song directory (song.yml and the .aup3)
    #[argh(option)]
    ticks: PathBuf,

    /// label track (default: ticks)
    #[argh(option, default = "String::from(\"ticks\")")]
    track: String,

    /// audacity project (default: the only .aup3 of the song directory)
    #[argh(option)]
    aup3: Option<PathBuf>,

    /// file to write (default: <song dir>/clicks-def.yml)
    #[argh(option)]
    output: Option<PathBuf>,

    /// replace an existing output file
    #[argh(switch)]
    force: bool,

    /// make the labels in the track, which must have none
    #[argh(switch)]
    create: bool,

    /// with --create: time of bar 1, in seconds
    #[argh(option, default = "0.0")]
    offset: f64,

    /// with --create: beats per minute (default: song.yml)
    #[argh(option)]
    tempo: Option<f64>,

    /// with --create: beats per bar (default: the time signature of song.yml, else 4)
    #[argh(option)]
    beats: Option<u32>,
}

/// A section of the song: its id, its title and the number of its first bar.
struct Section {
    id: String,
    title: String,
    first_bar: i32,
}

/// The sections with bars: a column break or a rule of the chart is not one.
fn sections(structure: &[StructureItem]) -> Result<Vec<Section>, String> {
    let bars = barcount_map_of_structure(structure);
    let mut next = 1;
    structure
        .iter()
        .filter_map(|s| match &s.item {
            SectionItem::Chords(c) => Some((s, c.title.clone())),
            SectionItem::Ref(r) => Some((s, r.title.clone())),
            SectionItem::HRule(_) | SectionItem::NewColumn => None,
        })
        .map(|(s, title)| {
            let first_bar = next;
            next = bars.get(&s.id).ok_or_else(|| format!("section {}: cannot count its bars", s.id))?.1;
            Ok(Section { id: s.id.clone(), title, first_bar })
        })
        .collect()
}

#[derive(Debug, Default)]
struct Node {
    tag: String,
    attrs: HashMap<String, Attr>,
    kids: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq)]
enum Attr {
    Text(String),
    Number(f64),
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
    char_size: u8,
}

impl Reader<'_> {
    fn bytes<const N: usize>(&mut self) -> Result<[u8; N], String> {
        Ok(self.take(N)?.try_into().expect("N bytes"))
    }
    fn take(&mut self, n: usize) -> Result<&[u8], String> {
        let end = self.pos.checked_add(n).filter(|e| *e <= self.data.len()).ok_or("truncated project")?;
        let out = &self.data[self.pos..end];
        self.pos = end;
        Ok(out)
    }
    fn byte(&mut self) -> Result<u8, String> {
        Ok(self.bytes::<1>()?[0])
    }
    fn id(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.bytes()?))
    }
    fn length(&mut self) -> Result<usize, String> {
        usize::try_from(i32::from_le_bytes(self.bytes()?)).map_err(|_| "negative length".to_string())
    }
    fn text(&mut self, length: usize) -> Result<String, String> {
        let size = self.char_size;
        let raw = self.take(length)?;
        match size {
            1 => Ok(String::from_utf8_lossy(raw).into_owned()),
            2 => Ok(char::decode_utf16(raw.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])))
                .map(|c| c.unwrap_or('\u{fffd}'))
                .collect()),
            4 => Ok(raw
                .chunks_exact(4)
                .map(|c| char::from_u32(u32::from_le_bytes([c[0], c[1], c[2], c[3]])).unwrap_or('\u{fffd}'))
                .collect()),
            other => Err(format!("unknown character size {other}")),
        }
    }
}

/// Decodes Audacity's binary XML (ProjectSerializer): the dictionary followed by the document.
fn decode(data: &[u8]) -> Result<Node, String> {
    let mut r = Reader { data, pos: 0, char_size: 1 };
    let mut names: HashMap<u16, String> = HashMap::new();
    let mut stack: Vec<Node> = vec![Node::default()];
    let name = |names: &HashMap<u16, String>, id: u16| names.get(&id).cloned().ok_or(format!("unknown name {id}"));
    while r.pos < data.len() {
        let op = r.byte()?;
        match op {
            0 => r.char_size = r.byte()?,
            15 => {
                let id = r.id()?;
                let length = usize::from(r.id()?);
                let text = r.text(length)?;
                names.insert(id, text);
            }
            1 => {
                let tag = name(&names, r.id()?)?;
                stack.push(Node { tag, ..Node::default() });
            }
            2 => {
                r.id()?;
                let node = stack.pop().ok_or("unbalanced project")?;
                stack.last_mut().ok_or("unbalanced project")?.kids.push(node);
            }
            3..=10 => {
                let key = name(&names, r.id()?)?;
                let value = match op {
                    3 => {
                        let length = r.length()?;
                        Attr::Text(r.text(length)?)
                    }
                    4 | 6 => Attr::Number(f64::from(i32::from_le_bytes(r.bytes()?))),
                    5 => Attr::Number(f64::from(r.byte()?)),
                    7 => Attr::Number(i64::from_le_bytes(r.bytes()?) as f64),
                    8 => Attr::Number(f64::from(u32::from_le_bytes(r.bytes()?))),
                    9 => {
                        let v = f64::from(f32::from_le_bytes(r.bytes()?));
                        r.take(4)?; // number of digits
                        Attr::Number(v)
                    }
                    _ => {
                        let v = f64::from_le_bytes(r.bytes()?);
                        r.take(4)?; // number of digits
                        Attr::Number(v)
                    }
                };
                stack.last_mut().ok_or("unbalanced project")?.attrs.insert(key, value);
            }
            11 | 12 => {
                let length = r.length()?;
                r.take(length)?;
            }
            13 | 14 => {}
            other => return Err(format!("unknown opcode {other}: not an Audacity project this tool knows")),
        }
    }
    stack.pop().ok_or_else(|| "empty project".to_string())
}

/// The project tree of an .aup3. Unsaved changes (autosave) win over the saved project. A copy is read, so the
/// project may be open in Audacity.
fn read_project(aup3: &Path) -> Result<Node, String> {
    let tmp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let copy = tmp.path().join("project.aup3");
    std::fs::copy(aup3, &copy).map_err(|e| format!("{}: {e}", aup3.display()))?;
    let wal = PathBuf::from(format!("{}-wal", aup3.display()));
    if wal.exists() {
        std::fs::copy(&wal, tmp.path().join("project.aup3-wal")).map_err(|e| format!("{}: {e}", wal.display()))?;
    }
    let db = rusqlite::Connection::open(&copy).map_err(|e| e.to_string())?;
    for table in ["autosave", "project"] {
        let row = db.query_row(&format!("select dict, doc from {table} where id = 1"), [], |row| {
            Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, Vec<u8>>(1)?))
        });
        match row {
            Ok((mut dict, doc)) => {
                dict.extend(doc);
                return decode(&dict);
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => {}
            Err(e) => return Err(format!("{}: {e}", aup3.display())),
        }
    }
    Err(format!("no project in {}", aup3.display()))
}

/// The label tracks of the project: name and (start, text) of the labels, by time.
fn label_tracks(node: &Node, out: &mut Vec<(String, Vec<(f64, String)>)>) {
    let text = |n: &Node, key: &str| match n.attrs.get(key) {
        Some(Attr::Text(t)) => t.clone(),
        _ => String::new(),
    };
    if node.tag == "labeltrack" {
        let mut labels: Vec<(f64, String)> = node
            .kids
            .iter()
            .filter(|k| k.tag == "label")
            .filter_map(|k| match k.attrs.get("t") {
                Some(Attr::Number(t)) => Some((*t, text(k, "title"))),
                _ => None,
            })
            .collect();
        labels.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.push((text(node, "name"), labels));
    }
    for kid in &node.kids {
        label_tracks(kid, out);
    }
}

/// Lower case letters and digits only, without the French accents: "Pré refrain 1" is "prerefrain1".
fn normal(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .map(|c| match c {
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'à' | 'â' => 'a',
            'î' | 'ï' => 'i',
            'ô' => 'o',
            'û' | 'ù' => 'u',
            'ç' => 'c',
            other => other,
        })
        .filter(char::is_ascii_alphanumeric)
        .collect()
}

/// Each label takes the first section after the previous one that has its name (id, title, or title without its
/// number); an empty label takes the next section.
fn anchors<'a>(labels: &[(f64, String)], parts: &'a [Section]) -> Result<Vec<(&'a Section, f64)>, String> {
    let mut out = Vec::new();
    let mut start = 0;
    for (time, title) in labels {
        let wanted = normal(title);
        let found = parts[start..].iter().position(|s| {
            let name = normal(&s.title);
            wanted.is_empty()
                || wanted == normal(&s.id)
                || wanted == name
                || wanted == name.trim_end_matches(|c: char| c.is_ascii_digit())
        });
        let i = start
            + found.ok_or(format!("label \"{title}\" at {time:.2} s: no section of that name after the previous one"))?;
        out.push((&parts[i], *time));
        start = i + 1;
    }
    Ok(out)
}

/// mm:ss.cc
fn stamp(seconds: f64) -> String {
    let hundredths = (seconds * 100.0).round() as u64;
    format!("{:02}:{:02}.{:02}", hundredths / 6000, hundredths % 6000 / 100, hundredths % 100)
}

/// The mod-script-pipe of the running Audacity.
struct Audacity {
    to: File,
    back: BufReader<File>,
}

impl Audacity {
    fn connect() -> Result<Self, String> {
        let running = std::process::Command::new("pgrep")
            .args(["-x", "audacity"])
            .output()
            .is_ok_and(|o| o.status.success());
        if !running {
            return Err("Audacity is not running: open the project first".to_string());
        }
        let uid = std::fs::metadata("/proc/self").map_err(|e| e.to_string())?.uid();
        let pipe = |way: &str| PathBuf::from(format!("/tmp/audacity_script_pipe.{way}.{uid}"));
        let (to, back) = (pipe("to"), pipe("from"));
        if !to.exists() || !back.exists() {
            return Err("no Audacity script pipe: enable mod-script-pipe in Preferences > Modules".to_string());
        }
        let to = File::options().write(true).open(to).map_err(|e| e.to_string())?;
        let back = BufReader::new(File::open(back).map_err(|e| e.to_string())?);
        Ok(Self { to, back })
    }

    fn command(&mut self, line: &str) -> Result<String, String> {
        writeln!(self.to, "{line}").map_err(|e| e.to_string())?;
        let mut reply: Vec<String> = Vec::new();
        loop {
            let mut got = String::new();
            if self.back.read_line(&mut got).map_err(|e| e.to_string())? == 0 {
                return Err("Audacity closed the pipe".to_string());
            }
            if got == "\n" {
                if !reply.is_empty() {
                    break;
                }
            } else {
                reply.push(got);
            }
        }
        match reply.pop() {
            Some(status) if status.contains("BatchCommand finished: OK") => Ok(reply.concat()),
            _ => Err(format!("Audacity refused: {line}")),
        }
    }

    fn info(&mut self, what: &str) -> Result<Vec<Value>, String> {
        let json = self.command(&format!("GetInfo: Type={what} Format=JSON"))?;
        serde_json::from_str(&json).map_err(|e| format!("GetInfo {what}: {e}"))
    }

    /// (number of labels before the track's, number of labels of the track)
    fn labels_of(&mut self, track: usize) -> Result<(usize, usize), String> {
        let mut before = 0;
        for entry in self.info("Labels")? {
            let count = entry[1].as_array().map_or(0, Vec::len);
            // the number GetInfo gives is the index of the track, from 0
            if entry[0].as_u64() == Some(track as u64) {
                return Ok((before, count));
            }
            before += count;
        }
        Ok((before, 0))
    }
}

/// Adds a label at each (title, time) to the label track of that name, made if missing.
fn create(track: &str, starts: &[(&str, f64)], in_file: &[String]) -> Result<(), String> {
    let mut audacity = Audacity::connect()?;
    let tracks = audacity.info("Tracks")?;
    let is_labels = |t: &Value| t["kind"] == "label";
    let mut opened: Vec<&str> = tracks.iter().filter(|t| is_labels(t)).filter_map(|t| t["name"].as_str()).collect();
    let mut saved: Vec<&str> = in_file.iter().map(String::as_str).collect();
    opened.sort_unstable();
    saved.sort_unstable();
    if opened != saved {
        return Err(format!("the project open in Audacity is not this one (label tracks {opened:?} / {saved:?})"));
    }
    let index = match tracks.iter().position(|t| is_labels(t) && t["name"] == track) {
        Some(index) => index,
        None => {
            audacity.command("NewLabelTrack:")?;
            audacity.info("Tracks")?.len() - 1
        }
    };
    audacity.command(&format!("SelectTracks: Track={index} TrackCount=1 Mode=Set"))?;
    audacity.command(&format!("SetTrackStatus: Name=\"{track}\" Focused=1"))?;
    if audacity.labels_of(index)?.1 != 0 {
        return Err(format!("the track \"{track}\" already has labels: delete them in Audacity first"));
    }
    for (done, (title, time)) in starts.iter().enumerate() {
        audacity.command(&format!("SelectTime: Start={time:.3} End={time:.3} RelativeTo=ProjectStart"))?;
        audacity.command("AddLabel:")?;
        let (before, count) = audacity.labels_of(index)?;
        if count != done + 1 {
            return Err(format!("the label did not go to the track \"{track}\": undo (Ctrl+Z) in Audacity"));
        }
        let text = title.replace('"', "'");
        audacity.command(&format!("SetLabel: Label={} Text=\"{text}\"", before + done))?;
    }
    Ok(())
}

fn only_project(dir: &Path) -> Result<PathBuf, String> {
    let projects: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "aup3"))
        .collect();
    match projects.as_slice() {
        [one] => Ok(one.clone()),
        _ => Err(format!("{} .aup3 in {}: pass --aup3", projects.len(), dir.display())),
    }
}

pub fn run(args: TicksArgs) -> Result<(), String> {
    let song_yml = args.ticks.join("song.yml");
    let yaml = std::fs::read_to_string(&song_yml).map_err(|e| format!("{}: {e}", song_yml.display()))?;
    let song: Song = serde_yaml::from_str(&yaml).map_err(|e| format!("{}: {e}", song_yml.display()))?;
    let parts = sections(song.structure.as_deref().ok_or("song.yml has no structure")?)?;
    let aup3 = match &args.aup3 {
        Some(path) => path.clone(),
        None => only_project(&args.ticks)?,
    };
    let mut tracks = Vec::new();
    label_tracks(&read_project(&aup3)?, &mut tracks);
    let names: Vec<String> = tracks.iter().map(|(name, _)| name.clone()).collect();

    if args.create {
        let tempo = args.tempo.unwrap_or(f64::from(song.info.tempo));
        let beats = args
            .beats
            .or_else(|| song.info.time_signature.as_deref()?.split('/').next()?.trim().parse().ok())
            .unwrap_or(4);
        if tempo <= 0.0 {
            return Err("no tempo: pass --tempo".to_string());
        }
        println!("{tempo} BPM, {beats} beats per bar, bar 1 at {} s", args.offset);
        let starts: Vec<(&str, f64)> = parts
            .iter()
            .map(|s| {
                let time = args.offset + f64::from(s.first_bar - 1) * f64::from(beats) * 60.0 / tempo;
                println!("  bar {:3}  {}  {}", s.first_bar, stamp(time), s.title);
                (s.title.as_str(), time)
            })
            .collect();
        create(&args.track, &starts, &names)?;
        println!("{} labels added to the track \"{}\": check them, then save the project", starts.len(), args.track);
        return Ok(());
    }

    let labels = &tracks
        .iter()
        .find(|(name, _)| *name == args.track)
        .ok_or(format!("no label track \"{}\" (label tracks: {names:?})", args.track))?
        .1;
    if labels.is_empty() {
        let others: Vec<&str> = tracks.iter().filter(|(_, l)| !l.is_empty()).map(|(n, _)| n.as_str()).collect();
        return Err(format!("the track \"{}\" has no label (tracks with labels: {others:?})", args.track));
    }
    let found = anchors(labels, &parts)?;
    let output = args.output.unwrap_or_else(|| args.ticks.join("clicks-def.yml"));
    if output.exists() && !args.force {
        return Err(format!("{} exists: pass --force to replace it", output.display()));
    }
    let mut text = String::from("clicks:\n");
    for (s, time) in &found {
        text += &format!(
            "- section_id: {}\n  beat_in_bar_number: 1\n  time: \"{}\"\n  description: {}\n",
            s.id,
            stamp(*time),
            s.title
        );
    }
    std::fs::write(&output, text).map_err(|e| format!("{}: {e}", output.display()))?;
    println!("{}: {} anchors", output.display(), found.len());
    for (s, time) in &found {
        println!("  {}  {}", stamp(*time), s.title);
    }
    let missing: Vec<&str> = parts
        .iter()
        .filter(|s| !found.iter().any(|(f, _)| f.id == s.id))
        .map(|s| s.title.as_str())
        .collect();
    if !missing.is_empty() {
        println!("sections without a label: {}", missing.join(", "));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(id: &str, title: &str) -> Section {
        Section { id: id.to_string(), title: title.to_string(), first_bar: 1 }
    }

    #[test]
    fn column_breaks_and_rules_are_not_sections() {
        let yaml = r#"
- id: intro
  item: !Chords
    title: intro
    type: intro
    section_body: null
    rows:
      - Am | F | x2
- id: nc
  item: !NewColumn
- id: hr
  item: !HRule 80
- id: intro2
  item: !Ref
    title: intro 2
    type: intro
    section_body: null
    link: intro
"#;
        let structure: Vec<StructureItem> = serde_yaml::from_str(yaml).unwrap();
        let found: Vec<(String, i32)> =
            sections(&structure).unwrap().into_iter().map(|s| (s.id, s.first_bar)).collect();
        assert_eq!(found, [("intro".to_string(), 1), ("intro2".to_string(), 5)]);
    }

    #[test]
    fn labels_take_the_sections_in_order() {
        let parts = [part("intro", "intro"), part("prerefrain1", "pre-refrain 1"), part("prerefrain2", "pre-refrain 2")];
        let labels = [(1.0, "Intro".to_string()), (2.0, "pré refrain".to_string()), (3.0, String::new())];
        let ids: Vec<&str> = anchors(&labels, &parts).unwrap().iter().map(|(s, _)| s.id.as_str()).collect();
        assert_eq!(ids, ["intro", "prerefrain1", "prerefrain2"]);
        assert!(anchors(&[(1.0, "solo".to_string())], &parts).is_err());
    }

    #[test]
    fn times_are_minutes_seconds_hundredths() {
        assert_eq!(stamp(1.469), "00:01.47");
        assert_eq!(stamp(282.643), "04:42.64");
        assert_eq!(stamp(59.999), "01:00.00");
    }

    #[test]
    fn decodes_a_label_track() {
        let mut data = vec![0, 1];
        for (id, name) in [(0u8, "labeltrack"), (1, "name"), (2, "label"), (3, "t")] {
            data.extend([15, id, 0, name.len() as u8, 0]);
            data.extend(name.bytes());
        }
        data.extend([1, 0, 0]); // <labeltrack
        data.extend([3, 1, 0, 5, 0, 0, 0]); // name="ticks"
        data.extend(b"ticks");
        data.extend([1, 2, 0, 10, 3, 0]); // <label t=
        data.extend(2.5f64.to_le_bytes());
        data.extend([3, 0, 0, 0, 2, 2, 0, 2, 0, 0]); // digits, </label> </labeltrack>
        let mut tracks = Vec::new();
        label_tracks(&decode(&data).unwrap(), &mut tracks);
        assert_eq!(tracks, [("ticks".to_string(), vec![(2.5, String::new())])]);
        assert!(decode(&[32]).is_err());
    }
}
