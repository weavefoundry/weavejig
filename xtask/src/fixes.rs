//! Checks that code still compiles once every lint fix is applied to it.
//!
//! A corpus is compiled without the libraries it needs, so `javac` finds
//! plenty of errors to begin with. What counts is that it finds no others
//! in the fixed code.
//!
//! Code that compiles may still do something else than before. So where
//! there are no errors at all, the class files are compared, too. That some
//! differ is only reported: a few fixes are meant to change them, such as
//! that of `equals-avoid-null`.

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
fn errors(
    jdk: &Jdk,
    dir: &Path,
    files: &[PathBuf],
    class_path: Option<&str>,
) -> Result<HashMap<String, usize>> {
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
            .args(["-proc:none", "-nowarn", "-implicit:none", "-g:none"])
            .args(class_path.iter().flat_map(|path| ["-cp", *path]))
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

/// Whether a new error says nothing about the fixes: the methods of a class
/// that extends one the compiler cannot find override nothing to it, not even
/// `toString`.
fn is_for_missing_classes(error: &str, before: &HashMap<String, usize>) -> bool {
    let Some((file, message)) = error.split_once(": ") else {
        return false;
    };
    message.starts_with("method does not override")
        && before.keys().any(|earlier| {
            earlier.strip_prefix(file).is_some_and(|message| {
                message.starts_with(": cannot find symbol")
                    || message.starts_with(": package ") && message.ends_with(" does not exist")
            })
        })
}

/// The class files under `dir`, by their paths in it.
fn classes(dir: &Path) -> Result<BTreeMap<PathBuf, Vec<u8>>> {
    let mut found = BTreeMap::new();
    // Without a class to compile there is no directory.
    let mut dirs: Vec<PathBuf> = dir
        .exists()
        .then(|| dir.to_path_buf())
        .into_iter()
        .collect();
    while let Some(next) = dirs.pop() {
        for entry in std::fs::read_dir(next)? {
            let path = entry?.path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                found.insert(path.strip_prefix(dir)?.to_path_buf(), std::fs::read(&path)?);
            }
        }
    }
    Ok(found)
}

/// The classes that are not the same in the two directories.
fn changed_classes(before: &Path, after: &Path) -> Result<Vec<PathBuf>> {
    let (mut before, after) = (classes(before)?, classes(after)?);
    let mut changed = Vec::new();
    for (path, bytes) in after {
        if before.remove(&path) != Some(bytes) {
            changed.push(path);
        }
    }
    changed.extend(before.into_keys());
    Ok(changed)
}

/// Fixes `sources` with `rules`, compiles them before and after, and lists up
/// to `show` errors that are new. Returns whether there are none. Without
/// any errors, lists as many of the classes that come out different.
///
/// The files of each source directory are compiled together, since several
/// modules of a codebase may declare the same class.
pub fn check(
    sources: &[SourceFile],
    rules: &RuleSet,
    jdk: &Jdk,
    class_path: Option<&str>,
    show: usize,
) -> Result<bool> {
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
        let before = errors(jdk, &dirs[0], &written, class_path)?;
        let after = errors(jdk, &dirs[1], &written, class_path)?;
        if before.is_empty() && after.is_empty() {
            let [before, after] = dirs.each_ref().map(|dir| dir.join("classes"));
            let differ = changed_classes(&before, &after)?;
            if !differ.is_empty() {
                println!("{}: {} classes differ", root.display(), differ.len());
                for class in differ.iter().take(show) {
                    println!("  {}", class.display());
                }
            }
            continue;
        }
        let mut new: Vec<&String> = after
            .iter()
            .filter(|(error, count)| before.get(*error).is_none_or(|earlier| earlier < count))
            .map(|(error, _)| error)
            .filter(|error| !is_for_missing_classes(error, &before))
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
