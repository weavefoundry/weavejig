//! google-java-format's output for the corpus, kept between runs.
//!
//! Its output for a file depends only on its version, the JDK it runs on and
//! the file's text, so each file's is kept under a hash of those. Changing
//! the formatter and scoring it again then costs no JVM.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};
use rayon::prelude::*;
use sha2::{Digest, Sha256};

use crate::java::{self, Jdk};
use crate::manifest::{Manifest, cache_dir};
use crate::score::{Source, scratch_dir};

/// Files per invocation, to stay under command-line limits.
const CHUNK: usize = 400;

/// What a cached output starts with when there is one, and all there is when
/// google-java-format rejected the file.
const FORMATTED: &str = "formatted\n";
const REJECTED: &str = "rejected\n";

pub struct Gjf {
    /// Name and version, as reports have it.
    pub name: String,
    jar: PathBuf,
    jdk: Jdk,
    cache: PathBuf,
}

impl Gjf {
    /// The pinned google-java-format, or why it cannot be run.
    pub fn locate(manifest: &Manifest) -> Result<Result<Gjf, String>> {
        let reference = manifest.reference("google-java-format")?;
        let name = format!("google-java-format {}", reference.version);
        let jar = reference.jar_path();
        if !jar.is_file() {
            return Ok(Err(
                "not downloaded; run `cargo xtask fetch references`".to_string()
            ));
        }
        Ok(java::locate(reference.min_jdk).map(|jdk| Gjf {
            cache: cache_dir()
                .join("cache")
                .join(format!("gjf-{}-jdk{}", reference.version, jdk.feature)),
            name,
            jar,
            jdk,
        }))
    }

    fn cache_path(&self, text: &str) -> PathBuf {
        let hash: String = Sha256::digest(text.as_bytes())[..16]
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        self.cache.join(&hash[..2]).join(&hash[2..])
    }

    /// The formatted text of each source, `None` for one google-java-format
    /// rejects. The outer error is ours, the inner one why the tool failed.
    pub fn format(
        &self,
        sources: &[Source],
        use_cache: bool,
    ) -> Result<Result<Vec<Option<String>>, String>> {
        let paths: Vec<PathBuf> = sources
            .par_iter()
            .map(|source| self.cache_path(&source.text))
            .collect();
        let mut seen = HashSet::new();
        let missing: Vec<usize> = (0..sources.len())
            .filter(|&i| !(use_cache && paths[i].is_file()) && seen.insert(&paths[i]))
            .collect();
        if !missing.is_empty() {
            let dir = scratch_dir("gjf")?;
            let outcome = self.run(sources, &paths, &missing, &dir);
            fs::remove_dir_all(&dir).ok();
            if let Err(why) = outcome? {
                return Ok(Err(why));
            }
        }
        paths
            .par_iter()
            .map(|path| {
                let kept = fs::read_to_string(path)
                    .with_context(|| format!("cannot read {}", path.display()))?;
                Ok(kept.strip_prefix(FORMATTED).map(str::to_string))
            })
            .collect::<Result<_>>()
            .map(Ok)
    }

    /// Formats the sources at the indices `missing` and keeps the results.
    fn run(
        &self,
        sources: &[Source],
        paths: &[PathBuf],
        missing: &[usize],
        dir: &Path,
    ) -> Result<Result<(), String>> {
        for chunk in missing.chunks(CHUNK) {
            // google-java-format rewrites copies of the files in place.
            let mut copies = Vec::with_capacity(chunk.len());
            for &i in chunk {
                let name = sources[i].path.file_name().unwrap_or_default();
                let copy = dir.join(i.to_string()).join(name);
                fs::create_dir_all(copy.parent().context("copy has a parent")?)?;
                fs::write(&copy, &sources[i].text)?;
                copies.push(copy);
            }
            let output = Command::new(&self.jdk.java)
                .arg("-jar")
                .arg(&self.jar)
                .arg("--replace")
                .args(&copies)
                .output()
                .context("cannot run google-java-format")?;
            let stderr = String::from_utf8_lossy(&output.stderr);
            let rejected = failures(&stderr);
            if !output.status.success() && rejected.is_empty() {
                let why = stderr.lines().next().unwrap_or("?");
                return Ok(Err(format!("google-java-format failed: {why}")));
            }
            for (&i, copy) in chunk.iter().zip(&copies) {
                let kept = if rejected.contains(&copy.display().to_string()) {
                    REJECTED.to_string()
                } else {
                    FORMATTED.to_string() + &fs::read_to_string(copy)?
                };
                if let Some(parent) = paths[i].parent() {
                    fs::create_dir_all(parent)?;
                }
                // Renamed into place, so that a run that is interrupted
                // leaves no half of a file behind.
                let partial = paths[i].with_extension("partial");
                fs::write(&partial, kept)?;
                fs::rename(&partial, &paths[i])?;
            }
        }
        Ok(Ok(()))
    }
}

/// The files google-java-format reported an error for, from its standard
/// error. Lines look like `/path/File.java:12:3: error: ...`.
fn failures(stderr: &str) -> HashSet<String> {
    stderr
        .lines()
        .filter_map(|line| {
            let (path, rest) = line.split_once(".java:")?;
            rest.contains("error").then(|| format!("{path}.java"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejected_files() {
        let rejected = failures(
            "/tmp/x/3/Bad.java:5:14: error: illegal start of expression\n\
             /tmp/x/7/Worse.java:1:1: error: class, interface, enum, or record expected\n\
             WARNING: something unrelated\n",
        );
        assert_eq!(rejected.len(), 2);
        assert!(rejected.contains("/tmp/x/3/Bad.java"));
        assert!(rejected.contains("/tmp/x/7/Worse.java"));
    }
}
