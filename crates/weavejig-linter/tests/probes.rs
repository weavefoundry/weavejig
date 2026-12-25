//! The lint probes in `corpus/smoke/lint`: what every rule reports for them
//! is recorded in `diagnostics.txt`, which the scoring harness has checked
//! against Checkstyle and PMD. See the README there.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use weavejig_linter::{RuleSet, Source, all_rules, lint};
use weavejig_syntax::LineIndex;

fn probes_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/smoke/lint")
}

/// Rules the probes cannot trip with default options: a file would have to
/// be thousands of lines long, the rule does nothing until configured, or
/// what it reports does not compile. They are tested in `rules.rs`,
/// `takeover.rs` and `pmd_types.rs`.
const NOT_PROBED: [&str; 16] = [
    "file-length",
    "header",
    "illegal-block-tag",
    "illegal-instantiation",
    "illegal-token-text",
    "import-control",
    "invalid-java-bean",
    "method-length",
    "multi-file-regexp-header",
    "package-annotation",
    "regexp-header",
    "regexp-multiline",
    "regexp-on-filename",
    "regexp-singleline",
    "regexp-singleline-java",
    "write-tag",
];

/// The Java files in `dir` and the directories under it.
fn java_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            java_files(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "java") {
            found.push(path);
        }
    }
}

#[test]
fn probes_report_what_is_recorded() {
    let dir = probes_dir();
    let mut files = Vec::new();
    java_files(&dir, &mut files);
    files.sort();
    assert!(!files.is_empty());

    let rules = RuleSet::all();
    let mut actual = String::new();
    let mut reported = BTreeSet::new();
    for path in &files {
        let text = fs::read_to_string(path).unwrap();
        let index = LineIndex::new(&text);
        let name = path
            .strip_prefix(&dir)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        // A line for each rule, with all the places it reports: a line for
        // each place would make a file of many megabytes.
        let mut places: BTreeMap<&str, String> = BTreeMap::new();
        for diagnostic in lint(Source::new(&text, Some(path)), &rules) {
            let at = index.line_col(&text, diagnostic.range.start());
            places
                .entry(diagnostic.rule)
                .or_default()
                .push_str(&format!(" {}:{}", at.line, at.column));
        }
        actual.push_str(&format!("{name}\n"));
        for (rule, places) in &places {
            actual.push_str(&format!("  {rule}{places}\n"));
        }
        reported.extend(places.into_keys());
    }

    let recorded = dir.join("diagnostics.txt");
    if std::env::var_os("WEAVEJIG_UPDATE_FIXTURES").is_some() {
        fs::write(&recorded, &actual).unwrap();
    }
    let expected = fs::read_to_string(&recorded).unwrap_or_default();
    assert!(
        actual == expected,
        "the lint probes report something else than `diagnostics.txt` records;\n\
         see corpus/smoke/lint/README.md\n{}",
        first_difference(&expected, &actual)
    );

    // A rule the probes never trip is a rule nothing would notice breaking.
    for rule in all_rules() {
        let id = rule.meta().id;
        assert!(
            reported.contains(id) || NOT_PROBED.contains(&id),
            "no probe in corpus/smoke/lint trips `{id}`"
        );
    }
}

/// The first line that differs, by file and rule, and the places that only
/// one side has.
fn first_difference(expected: &str, actual: &str) -> String {
    let (mut expected, mut actual) = (expected.lines(), actual.lines());
    let mut file = "";
    loop {
        match (expected.next(), actual.next()) {
            (None, None) => return String::new(),
            (Some(e), Some(a)) if e == a => {
                if !a.starts_with(' ') {
                    file = a;
                }
            }
            (e, a) => {
                let (e, a) = (e.unwrap_or_default(), a.unwrap_or_default());
                let rule = |line: &str| line.split(' ').nth(2).unwrap_or("nothing").to_string();
                if rule(e) != rule(a) {
                    return format!(
                        "{file}: recorded is `{}`, reported is `{}`",
                        rule(e),
                        rule(a)
                    );
                }
                let only = |line: &str, other: &str| {
                    let other: BTreeSet<&str> = other.split(' ').collect();
                    let only: Vec<_> = line.split(' ').filter(|at| !other.contains(at)).collect();
                    only.join(" ")
                };
                return format!(
                    "{file}: {}\n  only recorded: {}\n  only reported: {}",
                    rule(a),
                    only(e, a),
                    only(a, e)
                );
            }
        }
    }
}
