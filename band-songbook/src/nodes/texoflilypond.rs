use std::path::{Path, PathBuf};
use std::process::Command;
use yamake::model::GNode;

/// The warnings in the output of a successful lilypond run: each message with the two lines of
/// source which lilypond prints under it. Empty when there is none. The words depend on the
/// locale (`warning`, `avertissement`), and a message about a source line starts with its place.
fn lilypond_warnings(stderr: &str) -> String {
    let mut out = Vec::new();
    let mut context = 0;
    for line in stderr.lines() {
        let lower = line.to_lowercase();
        if has_source_place(line) {
            context = 2;
            out.push(line);
        } else if !line.starts_with("lilypond-book:")
            && (lower.contains("warning:") || lower.contains("avertissement"))
        {
            context = 0;
            out.push(line);
        } else if context > 0 && !line.trim().is_empty() {
            context -= 1;
            out.push(line);
        } else {
            context = 0;
        }
    }
    out.join("\n")
}

/// True for a line holding `<file>.ly:<line>:<column>:` (or `.ily`)
fn has_source_place(line: &str) -> bool {
    [".ly:", ".ily:"].iter().any(|ext| {
        line.match_indices(ext).any(|(i, _)| {
            let mut parts = line[i + ext.len()..].splitn(3, ':');
            let mut number = || {
                parts
                    .next()
                    .is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
            };
            number() && number()
        })
    })
}

/// Build node for the TeX output produced by LilyPond compilation.
pub struct TexOfLilypond {
    pub path: PathBuf,
}

impl TexOfLilypond {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl GNode for TexOfLilypond {
    fn tag(&self) -> String {
        "texoflilypond".to_string()
    }

    fn pathbuf(&self) -> PathBuf {
        self.path.clone()
    }

    fn build(&self, sandbox: &Path, predecessors: &[&(dyn GNode + Send + Sync)]) -> bool {
        // Find predecessors of type "lytex"
        let lytex_predecessors: Vec<_> =
            predecessors.iter().filter(|p| p.tag() == "lytex").collect();

        if lytex_predecessors.len() != 1 {
            log::error!(
                "TexOfLilypond {} expects exactly one lytex predecessor, found {}",
                self.path.display(),
                lytex_predecessors.len()
            );
            return false;
        }

        let lytex_file = lytex_predecessors[0];
        let lytex_pathbuf = lytex_file.pathbuf();
        let lytex_filename = lytex_pathbuf
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown.lytex");

        // self.path = parent/xxx.output/xxx.tex
        // output_dir = parent/xxx.output
        let output_dir = match self.path.parent() {
            Some(p) => p,
            None => {
                log::error!("TexOfLilypond path has no parent: {}", self.path.display());
                return false;
            }
        };

        let output_full_path = sandbox.join(output_dir);

        // Working directory is the parent of the output directory
        let workdir = output_full_path.parent().unwrap_or(sandbox);

        log::info!(
            "Running lilypond-book on {} in {}",
            lytex_filename,
            workdir.display()
        );

        // lilypond-book caches each snippet under a hash of its own source text.
        // For \lilypondfile that is the .ly alone, so a change to a file it
        // \include-s (defs.ly) leaves the hash, and the cached PDF, unchanged.
        // This node only runs once the graph found a stale input, so start from
        // a clean output dir to make lilypond-book recompile every snippet.
        let _ = std::fs::remove_dir_all(&output_full_path);

        let mut cmd = Command::new("lilypond-book");
        cmd.arg("--output")
            .arg(output_dir.file_name().unwrap_or_default())
            .arg("--pdf")
            .arg("--latex-program=lualatex")
            .arg(lytex_filename)
            .current_dir(workdir);

        let node_id = self.path.to_string_lossy();

        // Setup logging
        let stdout_path = sandbox.join("logs").join(format!("{}.stdout", &node_id));
        let stderr_path = sandbox.join("logs").join(format!("{}.stderr", &node_id));
        let logs_dir = stdout_path.parent().unwrap_or(Path::new(""));
        let _ = std::fs::create_dir_all(logs_dir);

        let output = cmd.output();

        match output {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout).to_string();
                let stderr = String::from_utf8_lossy(&out.stderr).to_string();

                // Save stdout and stderr for debugging
                let _ = std::fs::write(&stdout_path, &stdout);
                let _ = std::fs::write(&stderr_path, &stderr);

                if !out.status.success() {
                    log::error!(
                        "lilypond-book failed for {} (lytex: {})",
                        self.path.display(),
                        lytex_filename
                    );
                    if !stdout.is_empty() {
                        log::error!("lilypond-book stdout: {stdout}");
                    }
                    if !stderr.is_empty() {
                        log::error!("lilypond-book stderr: {stderr}");
                    }
                    return false;
                }
                let warnings = lilypond_warnings(&stderr);
                if !warnings.is_empty() {
                    log::warn!(
                        "lilypond warnings for {} (lytex: {}):\n{}",
                        self.path.display(),
                        lytex_filename,
                        warnings
                    );
                }
                true
            }
            Err(e) => {
                log::error!(
                    "Failed to run lilypond-book: {} for {}",
                    e,
                    self.path.display()
                );
                let _ = std::fs::write(&stderr_path, format!("Failed to run lilypond-book: {e}"));
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_warnings_and_their_source() {
        let stderr = "Processing `solo.ly'\nParsing...\nsolo.ly:34:132: warning: bar check failed at: 1/16\n  b'16\n      | c'4\nInterpreting music...\n";
        assert_eq!(
            lilypond_warnings(stderr),
            "solo.ly:34:132: warning: bar check failed at: 1/16\n  b'16\n      | c'4"
        );
    }

    #[test]
    fn nothing_without_a_warning() {
        assert_eq!(
            lilypond_warnings(
                "Processing `solo.ly'\nSuccess: compilation successfully completed\n"
            ),
            ""
        );
    }
}
