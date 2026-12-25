//! Checks that code still compiles once every lint fix is applied to it.
//!
//! A corpus is compiled without the libraries it needs, so `javac` finds
//! plenty of errors to begin with. What counts is that it finds no others
//! in the fixed code.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};
use rayon::prelude::*;
use weavejig_linter::{RuleSet, Source, fix_all};

use crate::java::Jdk;
use crate::manifest::repo_root;
use crate::score::Source as SourceFile;

/// The directory that the packages of `source` are in: `src/main/java` for
/// `src/main/java/com/example/A.java`. `None` for a file that says nothing of
/// its package, or is not where its package says.
fn source_root(source: &SourceFile) -> Option<PathBuf> {
    let package = source.text.lines().find_map(|line| {
        let name = line.trim().strip_prefix("package ")?.split(';').next()?;
        Some(name.trim().to_string())
    })?;
    let mut root = source.path.parent()?;
    for part in package.rsplit('.') {
        if root.file_name()?.to_str()? != part {
            return None;
        }
        root = root.parent()?;
    }
    Some(root.to_path_buf())
}

/// The errors `javac` finds in `files`, which are in `dir`, without the
/// numbers of their lines, and how often it finds each.
fn errors(jdk: &Jdk, dir: &Path, files: &[PathBuf]) -> Result<HashMap<String, usize>> {
    let list = dir.join("files");
    let quoted: Vec<String> = files
        .iter()
        .map(|file| format!("\"{}\"", file.display().to_string().replace('\\', "/")))
        .collect();
    std::fs::write(&list, quoted.join("\n"))?;
    // Look into method bodies even though there are errors elsewhere, as deep
    // as javac can go: with parts of the code unknown, it crashes at times.
    let mut text = String::new();
    let mut is_done = false;
    for depth in ["FLOW", "ATTR"] {
        let output = Command::new(&jdk.java)
            .args(["-Xmx3g", "-m", "jdk.compiler/com.sun.tools.javac.Main"])
            .arg(format!("-XDshould-stop.ifError={depth}"))
            .args(["-proc:none", "-nowarn", "-implicit:none"])
            .args(["-encoding", "UTF-8", "-Xmaxerrs", "1000000"])
            .arg("-d")
            .arg(dir.join("classes"))
            .arg(format!("@{}", list.display()))
            .current_dir(dir)
            .output()
            .context("cannot run javac")?;
        text = String::from_utf8_lossy(&output.stderr).into_owned();
        // 1 is for errors in the code.
        is_done = matches!(output.status.code(), Some(0 | 1));
        if is_done {
            break;
        }
    }
    if !is_done {
        let last: Vec<&str> = text.lines().rev().take(5).collect();
        println!("{}: javac fails: {}", dir.display(), last.join(" / "));
    }
    let mut errors = HashMap::new();
    for line in text.lines() {
        let Some((place, message)) = line.split_once(": error: ") else {
            continue;
        };
        let file = place.rsplit_once(':').map_or(place, |(file, _)| file);
        // A lambda that is an argument is quoted, and a fix may well change
        // how it is written.
        let message = match (message.find('('), message.rfind(')')) {
            (Some(open), Some(close)) if message.contains("->") && open < close => {
                format!("{}{}", &message[..=open], &message[close..])
            }
            _ => message.to_string(),
        };
        *errors.entry(format!("{file}: {message}")).or_default() += 1;
    }
    Ok(errors)
}

/// Fixes `sources` with `rules`, compiles them before and after, and lists up
/// to `show` errors that are new. Returns whether there are none.
///
/// The files of each source directory are compiled together, since several
/// modules of a codebase may declare the same class.
pub fn check(sources: &[SourceFile], rules: &RuleSet, jdk: &Jdk, show: usize) -> Result<bool> {
    let mut roots: BTreeMap<PathBuf, Vec<&SourceFile>> = BTreeMap::new();
    for source in sources {
        if let Some(root) = source_root(source) {
            roots.entry(root).or_default().push(source);
        }
    }
    let work = repo_root().join(".weavejig/fixes");
    let (mut files, mut changed, mut broken) = (0, 0, 0);
    for (root, sources) in &roots {
        let dirs = [work.join("before"), work.join("after")];
        for dir in &dirs {
            if dir.exists() {
                std::fs::remove_dir_all(dir)?;
            }
        }
        let fixed: Vec<String> = sources
            .par_iter()
            .map(|source| fix_all(Source::new(&source.text, Some(&source.path)), rules).text)
            .collect();
        let mut written = Vec::new();
        for (source, fixed) in sources.iter().zip(&fixed) {
            let path = source.path.strip_prefix(root)?.to_path_buf();
            for (dir, text) in dirs.iter().zip([&source.text, fixed]) {
                let file = dir.join(&path);
                std::fs::create_dir_all(file.parent().unwrap_or(dir))?;
                std::fs::write(file, text)?;
            }
            files += 1;
            changed += usize::from(*fixed != source.text);
            written.push(path);
        }
        let before = errors(jdk, &dirs[0], &written)?;
        let after = errors(jdk, &dirs[1], &written)?;
        let mut new: Vec<&String> = after
            .iter()
            .filter(|(error, count)| before.get(*error).is_none_or(|earlier| earlier < count))
            .map(|(error, _)| error)
            .collect();
        new.sort();
        if new.is_empty() {
            continue;
        }
        println!("{}", root.display());
        for error in new.iter().take(show.saturating_sub(broken)) {
            println!("  {error}");
        }
        broken += new.len();
    }
    println!(
        "{files} files in {} source directories, {changed} of them fixed: {broken} new errors",
        roots.len()
    );
    Ok(broken == 0)
}
