//! Checks what must hold for any input, whatever the reference tools say:
//! nothing panics, a parsed file has the text it was parsed from, formatting
//! settles, and lint fixes come to an end and leave Java behind, with every
//! comment.

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

use std::path::{Path, PathBuf};

use rayon::prelude::*;
use weavejig_formatter::{FormatError, FormatOptions, Style, format};
use weavejig_linter::{RuleSet, Source, fix_all, lint};

use crate::manifest::repo_root;
use crate::mutate::{mutate_seeded, with_comments};
use crate::score::Source as SourceFile;
use crate::scramble::fnv1a;

/// How many times each file is changed anew.
const MUTATIONS: u64 = 3;

/// How often a file may be formatted before nothing changes any more. Once
/// should do, but google-java-format takes a second pass over some comments,
/// and WeaveJig does what it does.
const FORMAT_PASSES: usize = 4;

/// Something that must never happen, and where it did.
struct Failure {
    what: String,
    file: PathBuf,
}

/// Writes a changed copy of a file that fails, for a look at why.
fn keep(source: &SourceFile, change: &str, seed: u64, text: &str) -> PathBuf {
    let name = source
        .path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy();
    let id = fnv1a(source.path.to_string_lossy().as_bytes()) as u16;
    let dir = repo_root().join(".weavejig/robustness");
    let file = dir.join(format!("{name}-{id:04x}-{change}{seed}.java"));
    // Without the copy, the failure is still reported.
    let _ = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&file, text));
    file
}

/// What is wrong, in words; nothing if all is well.
type Check<'a> = &'a dyn Fn() -> Vec<String>;

/// Runs every check over `sources` and lists up to `show` failures of each
/// kind. Returns whether all of them held.
pub fn check(sources: &[SourceFile], show: usize) -> bool {
    let every_rule = RuleSet::all();
    // A panic is one of the failures; its message is kept, not printed.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let failures: Vec<Failure> = sources
        .par_iter()
        .flat_map_iter(|source| {
            let mut found = Vec::new();
            let mut guarded = |stage: &str, copy: Option<(&str, u64, &str)>, check: Check<'_>| {
                let whats = catch_unwind(AssertUnwindSafe(check)).unwrap_or_else(|panic| {
                    let message = panic
                        .downcast_ref::<String>()
                        .cloned()
                        .or_else(|| panic.downcast_ref::<&str>().map(ToString::to_string))
                        .unwrap_or_default();
                    let first = message.lines().next().unwrap_or_default();
                    vec![format!("panics: {first}")]
                });
                if whats.is_empty() {
                    return;
                }
                let file = copy.map_or_else(
                    || source.path.clone(),
                    |(change, seed, text)| keep(source, change, seed, text),
                );
                found.extend(whats.into_iter().map(|what| Failure {
                    what: format!("{stage}: {what}"),
                    file: file.clone(),
                }));
            };
            guarded("parsing", None, &|| parsing(&source.text));
            guarded("formatting", None, &|| formatting(&source.text));
            guarded("linting", None, &|| {
                linting(Source::new(&source.text, Some(&source.path)), &every_rule)
            });
            for seed in 0..MUTATIONS {
                if let Some((broken, _)) = mutate_seeded(&source.text, seed) {
                    let copy = Some(("broken", seed, broken.as_str()));
                    guarded("parsing broken code", copy, &|| parsing(&broken));
                    guarded("formatting broken code", copy, &|| formatting(&broken));
                    guarded("linting broken code", copy, &|| {
                        lint(Source::new(&broken, Some(&source.path)), &every_rule);
                        Vec::new()
                    });
                }
                if let Some(commented) = with_comments(&source.text, seed) {
                    let copy = Some(("commented", seed, commented.as_str()));
                    guarded("formatting commented code", copy, &|| {
                        formatting(&commented)
                    });
                    guarded("linting commented code", copy, &|| {
                        linting(Source::new(&commented, Some(&source.path)), &every_rule)
                    });
                }
            }
            found
        })
        .collect();
    std::panic::set_hook(hook);

    let mut kinds: BTreeMap<&str, Vec<&Path>> = BTreeMap::new();
    for failure in &failures {
        kinds.entry(&failure.what).or_default().push(&failure.file);
    }
    println!(
        "{} files, each also changed {MUTATIONS} times: {} failures",
        sources.len(),
        failures.len()
    );
    for (what, files) in kinds {
        println!("\n{what}: {}", files.len());
        for file in files.iter().take(show) {
            println!("  {}", file.display());
        }
    }
    failures.is_empty()
}

fn parsing(text: &str) -> Vec<String> {
    let parse = weavejig_syntax::parse(text);
    if parse.syntax().text() == text {
        Vec::new()
    } else {
        vec!["the tree lost text".to_string()]
    }
}

fn formatting(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for style in [Style::Google, Style::Aosp] {
        let options = FormatOptions { style };
        let mut text = std::borrow::Cow::Borrowed(text);
        let mut settled = false;
        for pass in 0..FORMAT_PASSES {
            match format(&text, &options) {
                Ok(formatted) if formatted == text => {
                    settled = true;
                    break;
                }
                Ok(formatted) => text = formatted.into(),
                Err(FormatError::Syntax(_)) if pass == 0 => return found,
                Err(error) => {
                    found.push(error.to_string());
                    return found;
                }
            }
        }
        if !settled {
            found.push(format!("does not settle ({style:?})"));
        }
    }
    found
}

fn linting(source: Source<'_>, rules: &RuleSet) -> Vec<String> {
    if !weavejig_syntax::parse(source.text).is_ok() {
        return Vec::new();
    }
    let mut fixable: Vec<&str> = lint(source, rules)
        .iter()
        .filter(|diagnostic| diagnostic.fix.is_some())
        .map(|diagnostic| diagnostic.rule)
        .collect();
    fixable.sort_unstable();
    fixable.dedup();
    let mut found = Vec::new();
    // Each rule by itself, then all of them, which may undo each other.
    for rule in fixable {
        let alone = RuleSet::from_selection(Some(&[rule.to_string()]), &[]);
        if let Ok(alone) = alone {
            fixing(
                source,
                &alone,
                &format!("fixes of {rule} alone"),
                &mut found,
            );
        }
    }
    fixing(source, rules, "fixes of all rules", &mut found);
    found
}

/// Applies the fixes of `rules`, and notes if they break the code or if
/// there are always more of them.
fn fixing(source: Source<'_>, rules: &RuleSet, what: &str, found: &mut Vec<String>) {
    // In a debug build, a fix that breaks the code panics.
    let Ok(outcome) = catch_unwind(AssertUnwindSafe(|| fix_all(source, rules))) else {
        found.push(format!("{what} break the code"));
        return;
    };
    if !outcome.breaking.is_empty() {
        let breaking = outcome.breaking.join(", ");
        found.push(format!("{what} break the code: {breaking}"));
    }
    if fix_all(Source::new(&outcome.text, source.path), rules).text != outcome.text {
        found.push(format!("{what} do not come to an end"));
    }
    let after = comments(&outcome.text);
    if comments(source.text)
        .iter()
        .any(|(text, count)| after.get(text).is_none_or(|left| left < count))
    {
        found.push(format!("{what} lose a comment"));
    }
}

/// The words of each comment, save for Javadoc, whose tags the fixes of some
/// rules change, and how often it is there.
fn comments(text: &str) -> BTreeMap<String, usize> {
    let mut found = BTreeMap::new();
    for token in weavejig_syntax::parse(text)
        .syntax()
        .descendants_with_tokens()
    {
        let Some(comment) = token.into_token().filter(|token| token.kind().is_comment()) else {
            continue;
        };
        if !comment.text().starts_with("/**") && !comment.text().starts_with("///") {
            let words = comment.text().chars().filter(|c| c.is_alphanumeric());
            *found.entry(words.collect()).or_default() += 1;
        }
    }
    found
}
