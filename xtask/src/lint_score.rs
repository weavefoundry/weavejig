//! The linter scores: WeaveJig's diagnostics against Checkstyle's and PMD's.
//!
//! Each reference tool is run with exactly the checks WeaveJig mirrors, set
//! up to behave as WeaveJig's rules do by default. A diagnostic matches when
//! both tools report the same rule on the same line of the same file.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};
use rayon::prelude::*;
use serde::Serialize;
use sha2::{Digest, Sha256};
use weavejig::config::{Config, PerFileIgnores, SelectionOverrides};
use weavejig_linter::{PmdRule, RuleMeta, RuleSet, SuppressionNames, all_rules, lint_tree};
use weavejig_syntax::{LineIndex, parse};

use crate::java::{self, Jdk};
use crate::manifest::{Codebase, Manifest, cache_dir};
use crate::score::{CHUNK, Score, Source, display, scratch_dir};

/// How one rule compares with the check it mirrors.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct RuleScore {
    pub rule: &'static str,
    /// The reference tool's name for it.
    pub mirrors: &'static str,
    pub matched: usize,
    /// Reported by the reference only.
    pub missed: usize,
    /// Reported by WeaveJig only.
    pub extra: usize,
}

impl RuleScore {
    pub fn percent(&self) -> Option<f64> {
        let total = self.matched + self.missed + self.extra;
        (total > 0).then_some(100.0 * self.matched as f64 / total as f64)
    }
}

/// What a reference tool reported.
#[derive(Debug, Default, PartialEq)]
pub struct Report {
    /// (index of the source file, the tool's name for the check, line).
    pub violations: Vec<(usize, String, u32)>,
    /// Files the tool could not process.
    pub failed: BTreeSet<usize>,
}

impl Report {
    /// Checkstyle's report without the files whose findings cannot be
    /// trusted: when a check crashes on a file, what the others found in
    /// that file so far is reported for the next one.
    fn without_spills(mut self) -> Report {
        self.failed = self
            .failed
            .iter()
            .flat_map(|file| [*file, file + 1])
            .collect();
        self
    }
}

pub struct Settings<'a> {
    /// Reuse a reference tool's earlier output for the same checks and files.
    pub use_cache: bool,
    /// Score this rule only.
    pub only_rules: &'a [String],
}

impl Settings<'_> {
    fn wants(&self, meta: &RuleMeta) -> bool {
        self.only_rules.is_empty() || self.only_rules.iter().any(|only| only == meta.id)
    }
}

// --- Caching ----------------------------------------------------------------
//
// A reference tool's output depends only on its version, its configuration
// and the files, so it is kept between runs: starting a JVM on a whole
// corpus is most of what scoring the linter costs.

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Part of every cache key. Change it when a change to this file makes
/// reports cached earlier wrong, such as reading a tool's output differently.
const CACHE_VERSION: &str = "5";

/// Identifies a run of `tool` with `config` over `sources`.
fn cache_key(tool: &str, config: &str, sources: &[Source]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(CACHE_VERSION.as_bytes());
    hasher.update([0]);
    hasher.update(tool.as_bytes());
    hasher.update([0]);
    hasher.update(config.as_bytes());
    for source in sources {
        hasher.update([0]);
        hasher.update(source.path.as_os_str().as_encoded_bytes());
        hasher.update([0]);
        hasher.update(Sha256::digest(source.text.as_bytes()));
    }
    hex(&hasher.finalize()[..16])
}

/// Identifies `sources`: their paths and texts.
fn sources_digest(sources: &[Source]) -> String {
    let mut hasher = Sha256::new();
    for source in sources {
        hasher.update(source.path.as_os_str().as_encoded_bytes());
        hasher.update([0]);
        hasher.update(Sha256::digest(source.text.as_bytes()));
    }
    hex(&hasher.finalize()[..16])
}

/// Identifies a run of `tool` with `config` over the sources `digest` is of.
/// For keys that are made many times over the same sources.
fn cache_key_for(tool: &str, config: &str, digest: &str) -> String {
    let mut hasher = Sha256::new();
    for part in [CACHE_VERSION, "one check", tool, config, digest] {
        hasher.update(part.as_bytes());
        hasher.update([0]);
    }
    hex(&hasher.finalize()[..16])
}

fn cache_path(key: &str) -> PathBuf {
    cache_dir().join("cache").join(format!("{key}.tsv"))
}

fn read_cache(path: &Path) -> Option<Report> {
    let text = fs::read_to_string(path).ok()?;
    let mut report = Report::default();
    for line in text.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        match fields.as_slice() {
            ["failed", file] => {
                report.failed.insert(file.parse().ok()?);
            }
            ["violation", file, check, line] => {
                report.violations.push((
                    file.parse().ok()?,
                    (*check).to_string(),
                    line.parse().ok()?,
                ));
            }
            _ => return None,
        }
    }
    Some(report)
}

fn write_cache(path: &Path, report: &Report) -> Result<()> {
    let mut text = String::new();
    for file in &report.failed {
        text.push_str(&format!("failed\t{file}\n"));
    }
    for (file, check, line) in &report.violations {
        text.push_str(&format!("violation\t{file}\t{check}\t{line}\n"));
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, text).with_context(|| format!("cannot write {}", path.display()))
}

/// Runs `run`, or returns what it reported last time for the same `key`.
fn cached(
    key: &str,
    settings: &Settings<'_>,
    run: impl FnOnce() -> Result<Result<Report, String>>,
) -> Result<Result<Report, String>> {
    let path = cache_path(key);
    if settings.use_cache
        && let Some(report) = read_cache(&path)
    {
        return Ok(Ok(report));
    }
    let outcome = run()?;
    if let Ok(report) = &outcome {
        write_cache(&path, report)?;
    }
    Ok(outcome)
}

// --- Comparing --------------------------------------------------------------

/// Which line of a WeaveJig diagnostic a reference diagnostic must be on.
///
/// Checkstyle and PMD often report the same finding on different lines:
/// for an `if` without braces, Checkstyle names the `if` and PMD the
/// statement under it. WeaveJig's diagnostics start where Checkstyle's are
/// and cover where PMD's are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineMatch {
    /// The line the diagnostic starts on.
    Start,
    /// Any line the diagnostic covers.
    Within,
}

/// A WeaveJig diagnostic: the lines it covers.
type Ours = (u32, u32);

/// Scores WeaveJig's `rules` against what a reference tool reported.
/// `rule_for` maps the tool's check names to WeaveJig's rules.
fn compare(
    sources: &[Source],
    reference: String,
    report: &Report,
    rule_for: &HashMap<&'static str, &'static RuleMeta>,
    rules: &RuleSet,
    line_match: LineMatch,
    settings: &Settings<'_>,
) -> Score {
    compare_with(
        "Linter", sources, reference, report, rule_for, rules, None, line_match, settings,
    )
    .score
}

/// A comparison, and over how many files it was made.
struct Comparison {
    score: Score,
    /// Files both tools could process, by their index in the sources.
    files: BTreeSet<usize>,
    /// Those on which the two do not report the same.
    differing: BTreeSet<usize>,
}

/// As [`compare`], for a part of the scores named `part`, and leaving out
/// of each file the rules that `ignores` has for it.
#[allow(clippy::too_many_arguments)]
fn compare_with(
    part: &'static str,
    sources: &[Source],
    reference: String,
    report: &Report,
    rule_for: &HashMap<&'static str, &'static RuleMeta>,
    rules: &RuleSet,
    ignores: Option<&PerFileIgnores>,
    line_match: LineMatch,
    settings: &Settings<'_>,
) -> Comparison {
    // Only files both tools could process are compared.
    let ours_per_file: Vec<Option<Vec<(&'static str, Ours)>>> = sources
        .par_iter()
        .enumerate()
        .map(|(i, source)| {
            let parse = parse(&source.text);
            if !parse.is_ok() || report.failed.contains(&i) {
                return None;
            }
            let lines = LineIndex::new(&source.text);
            let line = |offset| lines.line_col(&source.text, offset).line;
            let source_file = weavejig_linter::Source::new(&source.text, Some(&source.path));
            let ignored = ignores.map_or_else(Vec::new, |ignores| ignores.for_path(&source.path));
            let narrowed;
            let rules = if ignored.is_empty() {
                rules
            } else {
                narrowed = rules.without(&ignored);
                &narrowed
            };
            let diagnostics = lint_tree(&parse.syntax(), source_file, rules);
            Some(
                diagnostics
                    .iter()
                    .map(|d| (d.rule, (line(d.range.start()), line(d.range.end()))))
                    .collect(),
            )
        })
        .collect();

    // Per file and rule: our diagnostics by starting line, and the lines
    // the reference reports. Several diagnostics on one line count once.
    let mut ours: BTreeMap<(usize, &'static str), BTreeMap<u32, u32>> = BTreeMap::new();
    for (i, diagnostics) in ours_per_file.iter().enumerate() {
        for (rule, (start, end)) in diagnostics.iter().flatten() {
            let last = ours
                .entry((i, *rule))
                .or_default()
                .entry(*start)
                .or_insert(*end);
            *last = (*last).max(*end);
        }
    }
    let mut theirs: BTreeMap<(usize, &'static str), BTreeSet<u32>> = BTreeMap::new();
    for (file, check, line) in &report.violations {
        let Some(meta) = rule_for.get(check.as_str()) else {
            continue;
        };
        if ours_per_file.get(*file).is_some_and(Option::is_some) {
            theirs.entry((*file, meta.id)).or_default().insert(*line);
        }
    }

    let mut per_rule: BTreeMap<&'static str, RuleScore> = rule_for
        .iter()
        .map(|(check, meta)| {
            let score = RuleScore {
                rule: meta.id,
                mirrors: check,
                matched: 0,
                missed: 0,
                extra: 0,
            };
            (meta.id, score)
        })
        .collect();
    let mut mismatches = Vec::new();
    let mut differing: BTreeSet<usize> = BTreeSet::new();
    let listed = |rule: &str| {
        settings.only_rules.is_empty() || settings.only_rules.iter().any(|only| only == rule)
    };
    let keys: BTreeSet<(usize, &'static str)> = ours.keys().chain(theirs.keys()).copied().collect();
    for key @ (i, rule) in keys {
        let Some(score) = per_rule.get_mut(rule) else {
            continue;
        };
        let mut unmatched = ours.remove(&key).unwrap_or_default();
        let reference_lines = theirs.remove(&key).unwrap_or_default();
        let mut missed = Vec::new();
        // Exact lines first, so that a diagnostic covering several lines
        // does not take the match of one that starts on the line itself.
        for line in &reference_lines {
            if unmatched.remove(line).is_some() {
                score.matched += 1;
            } else {
                missed.push(*line);
            }
        }
        if line_match == LineMatch::Within {
            missed.retain(|line| {
                let covering = unmatched
                    .iter()
                    .find(|(start, end)| *start <= line && line <= *end)
                    .map(|(start, _)| *start);
                match covering {
                    Some(start) => {
                        unmatched.remove(&start);
                        score.matched += 1;
                        false
                    }
                    None => true,
                }
            });
        }
        score.missed += missed.len();
        score.extra += unmatched.len();
        if !missed.is_empty() || !unmatched.is_empty() {
            differing.insert(i);
        }
        if listed(rule) {
            let path = display(&sources[i].path);
            for line in missed {
                mismatches.push(format!(
                    "{path}:{line}: {rule}: only the reference reports this"
                ));
            }
            for line in unmatched.keys() {
                mismatches.push(format!("{path}:{line}: {rule}: only WeaveJig reports this"));
            }
        }
    }
    mismatches.sort();

    let rules: Vec<RuleScore> = per_rule.into_values().collect();
    let (matched, missed, extra) = rules.iter().fold((0, 0, 0), |(a, b, c), rule| {
        (a + rule.matched, b + rule.missed, c + rule.extra)
    });
    let total = matched + missed + extra;
    let detail = format!(
        "{matched}/{total} diagnostics match over {} rules ({missed} missed, {extra} extra)",
        rules.len()
    );
    let mut score = Score::measured(part, reference, matched, total, detail, mismatches);
    score.rules = rules;
    Comparison {
        score,
        files: ours_per_file
            .iter()
            .enumerate()
            .filter(|(_, ours)| ours.is_some())
            .map(|(i, _)| i)
            .collect(),
        differing,
    }
}

/// The rules that mirror a check of one tool, by the tool's name for it.
fn mirrored(
    name_of: impl Fn(&RuleMeta) -> Option<&'static str>,
) -> HashMap<&'static str, &'static RuleMeta> {
    all_rules()
        .iter()
        .filter_map(|rule| Some((name_of(rule.meta())?, rule.meta())))
        .collect()
}

/// Exactly the rules in `rule_for`, with their default options.
fn rule_set(
    rule_for: &HashMap<&'static str, &'static RuleMeta>,
    names: SuppressionNames,
) -> Result<RuleSet> {
    let ids: Vec<String> = rule_for.values().map(|meta| meta.id.to_string()).collect();
    Ok(RuleSet::from_selection(Some(&ids), &[])?.with_suppression_names(names))
}

// --- Checkstyle ---------------------------------------------------------------

fn xml_unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn xml_attribute(tag: &str, name: &str) -> Option<String> {
    let start = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    let end = start + tag[start..].find('"')?;
    Some(xml_unescape(&tag[start..end]))
}

#[derive(Debug, Default, PartialEq)]
struct CheckstyleReport {
    /// (file, check name without the `Check` suffix, line).
    violations: Vec<(String, String, u32)>,
    /// Files Checkstyle could not process.
    failed: HashSet<String>,
    /// Files the report mentions at all.
    seen: HashSet<String>,
}

/// Reads Checkstyle's XML report (`-f xml`).
fn parse_checkstyle_xml(xml: &str, report: &mut CheckstyleReport) {
    let mut file = String::new();
    for tag in xml.split('<').skip(1) {
        if tag.starts_with("file ") {
            file = xml_attribute(tag, "name").unwrap_or_default();
            report.seen.insert(file.clone());
        } else if tag.starts_with("exception") {
            report.failed.insert(file.clone());
        } else if tag.starts_with("error ") {
            // A module that was given an id is `...LeftCurlyCheck#LeftCurlyNl`.
            let source = xml_attribute(tag, "source").unwrap_or_default();
            let class = source.split('#').next().unwrap_or(&source);
            let check = class
                .rsplit('.')
                .next()
                .and_then(|name| name.strip_suffix("Check"));
            let line = xml_attribute(tag, "line").and_then(|line| line.parse().ok());
            // Checks that read Javadoc report a comment they cannot parse
            // under their own name. That is not a finding of the check.
            let message = xml_attribute(tag, "message").unwrap_or_default();
            if message.starts_with("Javadoc comment at column") && message.contains("parse error") {
                continue;
            }
            match (check, line) {
                (Some(check), Some(line)) => {
                    report
                        .violations
                        .push((file.clone(), check.to_string(), line));
                }
                // An error that is not from a check means the file failed.
                _ => {
                    report.failed.insert(file.clone());
                }
            }
        }
    }
}

use weavejig_linter::CHECKSTYLE_FILE_CHECKS as FILE_CHECKS;

/// Properties that make a Checkstyle check behave as the WeaveJig rule that
/// mirrors it does by default, where WeaveJig's default is deliberately not
/// Checkstyle's.
const CHECK_PROPERTIES: [(&str, &[(&str, &str)]); 1] = [
    // WeaveJig's limit is the formatter's line width.
    ("LineLength", &[("max", "100")]),
];

/// A Checkstyle configuration enabling exactly the checks WeaveJig mirrors.
/// The filters make Checkstyle honour the suppressions WeaveJig honours:
/// `@SuppressWarnings("checkstyle:...")` and `CHECKSTYLE:OFF` comments.
fn checkstyle_config(checks: &[&str]) -> String {
    let module = |check: &str, indent: &str| {
        let properties = CHECK_PROPERTIES
            .iter()
            .find(|(name, _)| *name == check)
            .map_or(&[][..], |(_, properties)| properties);
        if properties.is_empty() {
            return format!("{indent}<module name=\"{check}\"/>\n");
        }
        let mut xml = format!("{indent}<module name=\"{check}\">\n");
        for (name, value) in properties {
            xml.push_str(&format!(
                "{indent}  <property name=\"{name}\" value=\"{}\"/>\n",
                xml_escape(value)
            ));
        }
        xml.push_str(&format!("{indent}</module>\n"));
        xml
    };
    let mut xml = String::from(
        "<?xml version=\"1.0\"?>\n<!DOCTYPE module PUBLIC\n  \
         \"-//Checkstyle//DTD Checkstyle Configuration 1.3//EN\"\n  \
         \"https://checkstyle.org/dtds/configuration_1_3.dtd\">\n\
         <module name=\"Checker\">\n  \
         <property name=\"haltOnException\" value=\"false\"/>\n  \
         <module name=\"SuppressWarningsFilter\"/>\n",
    );
    for check in checks.iter().filter(|check| FILE_CHECKS.contains(check)) {
        xml.push_str(&module(check, "  "));
    }
    xml.push_str(
        "  <module name=\"TreeWalker\">\n    <module name=\"SuppressWarningsHolder\"/>\n    \
         <module name=\"SuppressionCommentFilter\"/>\n",
    );
    for check in checks.iter().filter(|check| !FILE_CHECKS.contains(check)) {
        xml.push_str(&module(check, "    "));
    }
    xml.push_str("  </module>\n</module>\n");
    xml
}

/// A Checkstyle configuration: one written for the run, or one of those
/// that come inside Checkstyle's jar.
#[derive(Clone, Copy)]
enum CheckstyleConfig<'a> {
    Xml(&'a str),
    /// By its resource path, such as `/sun_checks.xml`.
    Bundled(&'a str),
    /// A project's own configuration: run from the project's directory,
    /// which the paths in it are relative to, with the properties it uses.
    Project {
        xml: &'a str,
        root: &'a Path,
        properties: &'a str,
    },
}

fn run_checkstyle(
    sources: &[Source],
    jar: &Path,
    jdk: &Jdk,
    config: CheckstyleConfig<'_>,
) -> Result<Result<Report, String>> {
    let dir = scratch_dir("checkstyle")?;
    let mut project = None;
    let config = match config {
        CheckstyleConfig::Xml(xml) => {
            let file = dir.join("config.xml");
            fs::write(&file, xml)?;
            file
        }
        CheckstyleConfig::Bundled(resource) => PathBuf::from(resource),
        CheckstyleConfig::Project {
            xml,
            root,
            properties,
        } => {
            let file = dir.join("config.xml");
            fs::write(&file, xml)?;
            let properties_file = dir.join("config.properties");
            fs::write(&properties_file, properties)?;
            project = Some((root, properties_file));
            file
        }
    };
    let chunks: Vec<(usize, &[Source])> = sources.chunks(CHUNK).enumerate().collect();
    let reports: Vec<Result<Result<CheckstyleReport, String>>> = chunks
        .par_iter()
        .map(|(i, chunk)| {
            let out = dir.join(format!("report-{i}.xml"));
            // Checkstyle exits non-zero when it finds violations, so the exit
            // status says nothing; the report file is what matters.
            let mut command = Command::new(&jdk.java);
            command.arg("-jar").arg(jar).arg("-c").arg(&config);
            if let Some((root, properties)) = &project {
                command.current_dir(root).arg("-p").arg(properties);
            }
            let output = command
                .args(["-f", "xml", "-o"])
                .arg(&out)
                .args(chunk.iter().map(|source| &source.path))
                .output()
                .context("cannot run Checkstyle")?;
            let Ok(xml) = fs::read_to_string(&out) else {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Ok(Err(format!(
                    "Checkstyle failed: {}",
                    stderr.lines().next().unwrap_or("?")
                )));
            };
            let mut report = CheckstyleReport::default();
            parse_checkstyle_xml(&xml, &mut report);
            // A file the report says nothing about was not checked.
            for source in chunk.iter() {
                let path = source.path.display().to_string();
                if !report.seen.contains(&path) {
                    report.failed.insert(path);
                }
            }
            Ok(Ok(report))
        })
        .collect();
    fs::remove_dir_all(&dir).ok();

    let index_of: HashMap<String, usize> = sources
        .iter()
        .enumerate()
        .map(|(i, s)| (s.path.display().to_string(), i))
        .collect();
    let mut merged = Report::default();
    for report in reports {
        let report = match report? {
            Ok(report) => report,
            Err(why) => return Ok(Err(why)),
        };
        for (file, check, line) in report.violations {
            if let Some(&i) = index_of.get(&file) {
                merged.violations.push((i, check, line));
            }
        }
        merged
            .failed
            .extend(report.failed.iter().filter_map(|file| index_of.get(file)));
    }
    merged.violations.sort();
    // A package without documentation is reported at the first file of its
    // directory in a run. The corpus is run in chunks, so a directory that
    // spans two of them is reported in both; only the first is real.
    let mut reported = HashSet::new();
    merged.violations.retain(|(file, check, _)| {
        check != "JavadocPackage" || reported.insert(sources[*file].path.parent())
    });
    Ok(Ok(merged))
}

/// What Checkstyle reports for `checks` with the options WeaveJig's rules
/// have by default.
///
/// Each check's findings are cached on their own, and Checkstyle is run
/// with only the checks that have none yet: a new rule costs one check over
/// the corpus, not all of them.
fn checkstyle_report(
    sources: &[Source],
    jar: &Path,
    jdk: &Jdk,
    tool: &str,
    checks: &[&str],
    settings: &Settings<'_>,
) -> Result<Result<Report, String>> {
    let digest = sources_digest(sources);
    let key = |check: &str| cache_key_for(tool, &checkstyle_config(&[check]), &digest);
    let mut merged = Report::default();
    let mut absent = Vec::new();
    for check in checks {
        match settings
            .use_cache
            .then(|| read_cache(&cache_path(&key(check))))
            .flatten()
        {
            Some(report) => {
                merged.violations.extend(report.violations);
                merged.failed.extend(report.failed);
            }
            None => absent.push(*check),
        }
    }
    if !absent.is_empty() {
        let config = checkstyle_config(&absent);
        let report = match run_checkstyle(sources, jar, jdk, CheckstyleConfig::Xml(&config))? {
            Ok(report) => report,
            Err(why) => return Ok(Err(why)),
        };
        for check in &absent {
            let part = Report {
                violations: report
                    .violations
                    .iter()
                    .filter(|(_, name, _)| name == check)
                    .cloned()
                    .collect(),
                failed: report.failed.clone(),
            };
            write_cache(&cache_path(&key(check)), &part)?;
        }
        merged.violations.extend(report.violations);
        merged.failed.extend(report.failed);
    }
    merged.violations.sort();
    Ok(Ok(merged.without_spills()))
}

/// Share of diagnostics on which WeaveJig and Checkstyle agree by rule and
/// line: matched / (matched + reported by only one of them).
pub fn checkstyle(
    sources: &[Source],
    manifest: &Manifest,
    settings: &Settings<'_>,
) -> Result<Score> {
    const PART: &str = "Linter";
    let reference = manifest.reference("checkstyle")?;
    let name = format!("Checkstyle {}", reference.version);
    let jar = reference.jar_path();
    if !jar.is_file() {
        return Ok(Score::unavailable(
            PART,
            name,
            "not downloaded; run `cargo xtask fetch references`",
        ));
    }
    let jdk = match java::locate(reference.min_jdk) {
        Ok(jdk) => jdk,
        Err(why) => return Ok(Score::unavailable(PART, name, why)),
    };

    let rule_for = mirrored(|meta| meta.checkstyle.filter(|_| settings.wants(meta)));
    if rule_for.is_empty() {
        return Ok(Score::unavailable(PART, name, "has no such rule"));
    }
    let mut checks: Vec<&str> = rule_for.keys().copied().collect();
    checks.sort_unstable();
    let report = match checkstyle_report(sources, &jar, &jdk, &name, &checks, settings)? {
        Ok(report) => report,
        Err(why) => return Ok(Score::unavailable(PART, name, why)),
    };
    let rules = rule_set(&rule_for, SuppressionNames::CHECKSTYLE)?;
    Ok(compare(
        sources,
        name,
        &report,
        &rule_for,
        &rules,
        LineMatch::Start,
        settings,
    ))
}

use weavejig_linter::CHECKSTYLE_LAYOUT_CHECKS as LAYOUT_CHECKS;

/// How much of what one of Checkstyle's own configurations reports comes
/// from checks WeaveJig has a rule for.
///
/// The other linter score says how well the rules WeaveJig has agree with
/// the checks they mirror. This one says how many rules it has: of the
/// diagnostics a team running `config` would see, the share WeaveJig could
/// report at all. It counts checks, not lines, since the configuration sets
/// options that WeaveJig's rules are not run with here.
pub fn coverage(
    sources: &[Source],
    manifest: &Manifest,
    settings: &Settings<'_>,
    config: &'static str,
) -> Result<Score> {
    const PART: &str = "Coverage";
    let reference = manifest.reference("checkstyle")?;
    let name = format!("Checkstyle {config}");
    let jar = reference.jar_path();
    if !jar.is_file() {
        return Ok(Score::unavailable(
            PART,
            name,
            "not downloaded; run `cargo xtask fetch references`",
        ));
    }
    let jdk = match java::locate(reference.min_jdk) {
        Ok(jdk) => jdk,
        Err(why) => return Ok(Score::unavailable(PART, name, why)),
    };
    let resource = format!("/{config}.xml");
    let tool = format!("Checkstyle {}", reference.version);
    let key = cache_key(&tool, &resource, sources);
    let report = match cached(&key, settings, || {
        run_checkstyle(sources, &jar, &jdk, CheckstyleConfig::Bundled(&resource))
    })? {
        Ok(report) => report,
        Err(why) => return Ok(Score::unavailable(PART, name, why)),
    };

    let mirrored_checks = mirrored(|meta| meta.checkstyle_check());
    let (mut mirrored, mut layout, mut other) = (0, 0, 0);
    let mut missing: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, check, _) in &report.violations {
        if mirrored_checks.contains_key(check.as_str()) {
            mirrored += 1;
            if LAYOUT_CHECKS.contains(&check.as_str()) {
                layout += 1;
            }
        } else {
            other += 1;
            *missing.entry(check).or_default() += 1;
        }
    }
    let considered = mirrored + other;
    let detail = format!(
        "{mirrored}/{considered} diagnostics are from checks WeaveJig mirrors \
         ({layout} of them are about layout)"
    );
    // The checks most worth adding next.
    let mut missing: Vec<(&str, usize)> = missing.into_iter().collect();
    missing.sort_by_key(|(check, count)| (std::cmp::Reverse(*count), *check));
    let mismatches = missing
        .iter()
        .map(|(check, count)| format!("{check}: {count} diagnostics, no rule"))
        .collect();
    Ok(Score::measured(
        PART, name, mirrored, considered, detail, mismatches,
    ))
}

/// A sample of about `about` of the sources: every nth directory, in path
/// order, so the same files on every run. Directories are taken whole
/// because some checks are about one: a package without documentation is
/// reported at the first file of its directory, which a sample of files
/// would mostly leave out.
fn whole_directories<'a>(sources: impl Iterator<Item = &'a Source>, about: usize) -> Vec<Source> {
    let mut directories: Vec<Vec<&Source>> = Vec::new();
    let mut total = 0usize;
    for source in sources {
        total += 1;
        match directories.last_mut() {
            Some(files) if files[0].path.parent() == source.path.parent() => files.push(source),
            _ => directories.push(vec![source]),
        }
    }
    let step = total.div_ceil(about.max(1)).max(1);
    directories
        .into_iter()
        .step_by(step)
        .flatten()
        .map(|source| Source {
            path: source.path.clone(),
            text: source.text.clone(),
        })
        .collect()
}

// --- Options --------------------------------------------------------------------

/// About how many files the settings of checks are tried on.
const OPTIONS_SAMPLE: usize = 2500;

/// A module of a Checkstyle configuration: a check with properties.
fn module_xml(check: &str, properties: &[(&str, &str)]) -> String {
    let mut xml = format!("<module name=\"{check}\">");
    for (name, value) in properties {
        xml.push_str(&format!(
            "<property name=\"{name}\" value=\"{}\"/>",
            xml_escape(value)
        ));
    }
    xml.push_str("</module>");
    xml
}

/// A configuration of the modules given, each where it belongs: under
/// `Checker` or under `TreeWalker`.
fn modules_config(modules: &[(&str, String)]) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\"?>\n<!DOCTYPE module PUBLIC\n  \
         \"-//Checkstyle//DTD Checkstyle Configuration 1.3//EN\"\n  \
         \"https://checkstyle.org/dtds/configuration_1_3.dtd\">\n\
         <module name=\"Checker\">\n  \
         <property name=\"haltOnException\" value=\"false\"/>\n",
    );
    for (check, module) in modules {
        if FILE_CHECKS.contains(check) {
            xml.push_str(&format!("  {module}\n"));
        }
    }
    xml.push_str("  <module name=\"TreeWalker\">\n");
    for (check, module) in modules {
        if !FILE_CHECKS.contains(check) {
            xml.push_str(&format!("    {module}\n"));
        }
    }
    xml.push_str("  </module>\n</module>\n");
    xml
}

/// How a setting is named in the table of rules and in disagreements.
fn variant_label(check: &str, properties: &[(&str, &str)]) -> String {
    let settings: Vec<String> = properties
        .iter()
        .map(|(name, value)| {
            let short: String = value.chars().take(24).collect();
            let more = if short.len() < value.len() { "…" } else { "" };
            format!("{name}={short}{more}")
        })
        .collect();
    format!("{check} {}", settings.join(" "))
}

/// How well rules follow their options: each setting in
/// [`variants::CHECKSTYLE`](crate::variants::CHECKSTYLE) is run by
/// Checkstyle over a sample of the corpus, and compared with the rule
/// configured by what `weavejig migrate` makes of the same module. So it
/// scores the conversion of each property and what the rule does with it.
pub fn options(sources: &[Source], manifest: &Manifest, settings: &Settings<'_>) -> Result<Score> {
    const PART: &str = "Options";
    let reference = manifest.reference("checkstyle")?;
    let name = format!("Checkstyle {}, options set", reference.version);
    let jar = reference.jar_path();
    if !jar.is_file() {
        return Ok(Score::unavailable(
            PART,
            name,
            "not downloaded; run `cargo xtask fetch references`",
        ));
    }
    let jdk = match java::locate(reference.min_jdk) {
        Ok(jdk) => jdk,
        Err(why) => return Ok(Score::unavailable(PART, name, why)),
    };
    let sources = whole_directories(sources.iter(), OPTIONS_SAMPLE);
    let rule_for_check = mirrored(|meta| meta.checkstyle_check());
    // With `--rule`, only that rule's settings: one rule is being worked on.
    let variants: Vec<&crate::variants::Variant> = crate::variants::CHECKSTYLE
        .iter()
        .filter(|(check, _)| {
            rule_for_check
                .get(check)
                .is_some_and(|meta| settings.wants(meta))
        })
        .collect();

    // Checkstyle's side. A report names the check a diagnostic is from and
    // not the module, so the settings of one check go into separate runs:
    // each run has one setting of every check that still lacks a report.
    let tool = format!("Checkstyle {}", reference.version);
    let digest = sources_digest(&sources);
    let key = |variant: &crate::variants::Variant| {
        cache_key_for(&tool, &module_xml(variant.0, variant.1), &digest)
    };
    let mut reports: Vec<Option<Report>> = variants
        .iter()
        .map(|variant| {
            settings
                .use_cache
                .then(|| read_cache(&cache_path(&key(variant))))
                .flatten()
        })
        .collect();
    loop {
        let mut round: Vec<usize> = Vec::new();
        for (i, variant) in variants.iter().enumerate() {
            if reports[i].is_none() && !round.iter().any(|j| variants[*j].0 == variant.0) {
                round.push(i);
            }
        }
        if round.is_empty() {
            break;
        }
        let modules: Vec<(&str, String)> = round
            .iter()
            .map(|i| (variants[*i].0, module_xml(variants[*i].0, variants[*i].1)))
            .collect();
        let config = modules_config(&modules);
        let report = match run_checkstyle(&sources, &jar, &jdk, CheckstyleConfig::Xml(&config))? {
            Ok(report) => report,
            Err(why) => return Ok(Score::unavailable(PART, name, why)),
        };
        for i in round {
            let part = Report {
                violations: report
                    .violations
                    .iter()
                    .filter(|(_, check, _)| check == variants[i].0)
                    .cloned()
                    .collect(),
                failed: report.failed.clone(),
            };
            write_cache(&cache_path(&key(variants[i])), &part)?;
            reports[i] = Some(part);
        }
    }

    // WeaveJig's side: each module, converted.
    let mut rules_scores = Vec::new();
    let mut mismatches = Vec::new();
    for (variant, report) in variants.iter().zip(reports) {
        let (check, properties) = **variant;
        let report = report
            .expect("every setting has a report by now")
            .without_spills();
        let meta = rule_for_check[check];
        let label: &'static str = Box::leak(variant_label(check, properties).into_boxed_str());
        let config = modules_config(&[(check, module_xml(check, properties))]);
        let migration =
            weavejig::migrate::migrate(&[(PathBuf::from("config.xml"), config)], &|_| None)?;
        let converted = Config::parse(&migration.toml)
            .ok()
            .and_then(|config| config.rules(&SelectionOverrides::default()).ok());
        let Some(rules) = converted else {
            mismatches.push(format!(
                "[{label}] what `weavejig migrate` makes of this is not a configuration"
            ));
            rules_scores.push(RuleScore {
                rule: meta.id,
                mirrors: label,
                matched: 0,
                missed: report.violations.len(),
                extra: 0,
            });
            continue;
        };
        let rule_for: HashMap<&'static str, &'static RuleMeta> = HashMap::from([(check, meta)]);
        let compared = compare_with(
            PART,
            &sources,
            name.clone(),
            &report,
            &rule_for,
            &rules.with_suppression_names(SuppressionNames::NONE),
            None,
            LineMatch::Start,
            settings,
        );
        for mut score in compared.score.rules {
            score.mirrors = label;
            rules_scores.push(score);
        }
        mismatches.extend(
            compared
                .score
                .mismatches
                .into_iter()
                .map(|mismatch| format!("[{label}] {mismatch}")),
        );
    }

    let (matched, missed, extra) = rules_scores.iter().fold((0, 0, 0), |(a, b, c), rule| {
        (a + rule.matched, b + rule.missed, c + rule.extra)
    });
    let total = matched + missed + extra;
    let checks: BTreeSet<&str> = variants.iter().map(|variant| variant.0).collect();
    let detail = format!(
        "{matched}/{total} diagnostics match over {} settings of {} rules in {} files ({missed} missed, {extra} extra)",
        variants.len(),
        checks.len(),
        sources.len(),
    );
    let mut score = Score::measured(PART, name, matched, total, detail, mismatches);
    score.rules = rules_scores;
    Ok(score)
}

// --- Taking over a project's configuration --------------------------------------

/// What is between `start` and the next `end` in `text`.
fn between<'a>(text: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let from = text.find(start)? + start.len();
    let len = text[from..].find(end)?;
    Some(&text[from..from + len])
}

/// The name a module is given by, without its package and the `Check`
/// suffix a name may be written with.
fn short_check_name(name: &str) -> &str {
    let name = name.rsplit('.').next().unwrap_or(name);
    name.strip_suffix("Check").unwrap_or(name)
}

/// `xml` without the modules whose name `gone` holds for. They are checks,
/// which have no modules inside them.
fn without_modules(xml: &str, gone: impl Fn(&str) -> bool) -> String {
    let open = "<module name=\"";
    let mut out = String::new();
    let mut rest = xml;
    while let Some(at) = rest.find(open) {
        let name_start = at + open.len();
        let name_end = rest[name_start..]
            .find('"')
            .map_or(rest.len(), |end| name_start + end);
        if !gone(&rest[name_start..name_end]) {
            out.push_str(&rest[..name_end]);
            rest = &rest[name_end..];
            continue;
        }
        out.push_str(&rest[..at]);
        let tag_end = rest[at..].find('>').map_or(rest.len(), |end| at + end + 1);
        rest = if rest[..tag_end].ends_with("/>") {
            &rest[tag_end..]
        } else {
            let close = "</module>";
            let end = rest[tag_end..]
                .find(close)
                .map_or(rest.len(), |end| tag_end + end + close.len());
            &rest[end..]
        };
    }
    out.push_str(rest);
    out
}

/// `xml` without the modules named `name`.
fn without_module(xml: &str, name: &str) -> String {
    without_modules(xml, |module| module == name)
}

/// `xml` without the property `property` of the modules named `name`.
fn without_property(xml: &str, name: &str, property: &str) -> String {
    let open = format!("<module name=\"{name}\"");
    let tag = format!("<property name=\"{property}\"");
    let mut out = String::new();
    let mut rest = xml;
    while let Some(at) = rest.find(&open) {
        let end = rest[at..]
            .find("</module>")
            .map_or(rest.len(), |end| at + end);
        out.push_str(&rest[..at]);
        let mut module = &rest[at..end];
        while let Some(found) = module.find(&tag) {
            out.push_str(&module[..found]);
            let close = module[found..]
                .find('>')
                .map_or(module.len(), |c| found + c + 1);
            module = &module[close..];
        }
        out.push_str(module);
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// The properties Maven's Checkstyle plugin gives a configuration: where
/// the header and the suppressions are, as the project's `pom.xml` has
/// them. A project built another way says its own in `scoring.toml`.
fn maven_properties(root: &Path) -> Vec<(String, String)> {
    let Ok(pom) = fs::read_to_string(root.join("pom.xml")) else {
        return Vec::new();
    };
    let here = root.display().to_string();
    [
        ("headerLocation", "checkstyle.header.file"),
        ("suppressionsLocation", "checkstyle.suppressions.file"),
    ]
    .into_iter()
    .filter_map(|(tag, property)| {
        let value = between(&pom, &format!("<{tag}>"), &format!("</{tag}>"))?.trim();
        let mut value = value.to_string();
        for base in [
            "${basedir}",
            "${project.basedir}",
            "${maven.multiModuleProjectDirectory}",
        ] {
            value = value.replace(base, &here);
        }
        (!value.contains("${")).then(|| (property.to_string(), value))
    })
    .collect()
}

/// A project's configuration may be for another version of Checkstyle than
/// the reference: it may name checks that are gone, or properties that
/// are. This runs the reference with it on an empty class and takes out
/// what the reference refuses, until it starts. Returns the configuration
/// it accepts and what was taken out.
fn accepted_config(
    xml: &str,
    root: &Path,
    properties: &str,
    jar: &Path,
    jdk: &Jdk,
) -> Result<Result<(String, Vec<String>), String>> {
    let dir = scratch_dir("checkstyle-config")?;
    let probe = dir.join("Probe.java");
    fs::write(&probe, "class Probe {}\n")?;
    let config = dir.join("config.xml");
    let properties_file = dir.join("config.properties");
    fs::write(&properties_file, properties)?;
    let mut xml = xml.to_string();
    let mut removed = Vec::new();
    let mut outcome = Err("it could not be made to load".to_string());
    for _ in 0..40 {
        fs::write(&config, &xml)?;
        let output = Command::new(&jdk.java)
            .current_dir(root)
            .arg("-jar")
            .arg(jar)
            .arg("-c")
            .arg(&config)
            .arg("-p")
            .arg(&properties_file)
            .arg(&probe)
            .output()
            .context("cannot run Checkstyle")?;
        let said = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        if let Some(module) = between(&said, "Unable to instantiate '", "'") {
            removed.push(module.to_string());
            xml = without_module(&xml, module);
        } else if let Some(property) = between(&said, "Property '", "' does not exist") {
            // The module is the last one named before it: on the same line
            // or, each cause having its own, on one above.
            let before = &said[..said.find("Property '").unwrap_or(0)];
            let module = before
                .rsplit("cannot initialize module ")
                .next()
                .unwrap_or("")
                .split(|c: char| c.is_whitespace() || c == '-')
                .next()
                .unwrap_or("");
            removed.push(format!("{module}.{property}"));
            xml = without_property(&xml, module, property);
        } else if said.contains("CheckstyleException") {
            let why = said
                .lines()
                .find(|line| line.contains("CheckstyleException"))
                .unwrap_or("?");
            outcome = Err(why.to_string());
            break;
        } else {
            outcome = Ok((xml, removed));
            break;
        }
    }
    fs::remove_dir_all(&dir).ok();
    Ok(outcome)
}

/// Which code a configuration is taken over on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Over {
    /// The codebase the configuration is from. It passes its own checks,
    /// more or less, so this mostly says that WeaveJig reports nothing
    /// where the reference reports nothing.
    Own,
    /// A sample of the other codebases of the set, which were not written
    /// to pass these checks: here there is plenty to report, with the
    /// options the configuration sets.
    Others,
}

/// About how many files a configuration is run over on other code.
const OTHERS_SAMPLE: usize = 3000;

/// The sources a takeover of the configuration of the codebase in `root`
/// is scored on.
fn takeover_sources(sources: &[Source], root: &Path, over: Over) -> Vec<Source> {
    let copy = |source: &Source| Source {
        path: source.path.clone(),
        text: source.text.clone(),
    };
    match over {
        Over::Own => sources
            .iter()
            .filter(|source| source.path.starts_with(root))
            .map(copy)
            .collect(),
        Over::Others => {
            let others: Vec<&Source> = sources
                .iter()
                .filter(|source| !source.path.starts_with(root))
                .collect();
            whole_directories(others.into_iter(), OTHERS_SAMPLE)
        }
    }
}

fn takeover_name(tool: &str, codebase: &Codebase, over: Over) -> String {
    match over {
        Over::Own => format!("{tool} as {} configures it", codebase.name),
        Over::Others => format!("{tool} as {} configures it, on other code", codebase.name),
    }
}

/// What a takeover found, for [`takeover_score`].
struct Taken {
    compared: Comparison,
    /// How many rules were compared.
    rules: usize,
    /// What the reference reported from checks without a rule: the file,
    /// and the check.
    uncovered: Vec<(usize, String)>,
    /// The checks of the configuration that have no rule.
    without_rule: Vec<String>,
    /// What to say when every check has one.
    all_covered: &'static str,
    /// Further remarks for the detail.
    remarks: Vec<String>,
}

/// The score of a takeover. On the configuration's own code it is over
/// files: the share on which WeaveJig reports exactly what the reference
/// reports, which is mostly nothing. On other code it is over diagnostics.
/// Either way, what the reference reports from a check without a rule
/// counts against WeaveJig: it is something the reference says and
/// WeaveJig does not.
fn takeover_score(part: &'static str, name: String, over: Over, taken: Taken) -> Score {
    let Taken {
        compared,
        rules,
        uncovered,
        without_rule,
        all_covered,
        remarks,
    } = taken;
    let (matched, missed, extra) = compared
        .score
        .rules
        .iter()
        .fold((0, 0, 0), |(a, b, c), rule| {
            (a + rule.matched, b + rule.missed, c + rule.extra)
        });
    let uncovered: Vec<&(usize, String)> = uncovered
        .iter()
        .filter(|(file, _)| compared.files.contains(file))
        .collect();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, check) in &uncovered {
        *counts.entry(check.as_str()).or_default() += 1;
    }
    let checks: BTreeSet<&str> = without_rule
        .iter()
        .map(String::as_str)
        .chain(counts.keys().copied())
        .collect();
    let checks: Vec<String> = checks
        .into_iter()
        .map(|check| match counts.get(check) {
            Some(count) => format!("{check} ({count})"),
            None => check.to_string(),
        })
        .collect();
    let checks = if checks.is_empty() {
        all_covered.to_string()
    } else {
        format!("no rule for {}", checks.join(", "))
    };
    let (numerator, denominator, mut detail) = match over {
        Over::Own => {
            let mut differing = compared.differing.clone();
            differing.extend(uncovered.iter().map(|(file, _)| *file));
            let files = compared.files.len();
            let same = files - differing.len();
            let detail = format!(
                "{same}/{files} files get the same diagnostics from {rules} rules ({matched} match, {missed} missed, {extra} extra); {checks}"
            );
            (same, files, detail)
        }
        Over::Others => {
            let total = matched + missed + extra + uncovered.len();
            let detail = format!(
                "{matched}/{total} diagnostics match over {rules} rules in {} files ({missed} missed, {extra} extra, {} from checks without a rule); {checks}",
                compared.files.len(),
                uncovered.len(),
            );
            (matched, total, detail)
        }
    };
    for remark in remarks {
        detail.push_str("; ");
        detail.push_str(&remark);
    }
    let mut score = Score::measured(
        part,
        name,
        numerator,
        denominator,
        detail,
        compared.score.mismatches,
    );
    score.rules = compared.score.rules;
    score
}

/// How well WeaveJig takes over a codebase's own Checkstyle configuration:
/// `weavejig migrate` converts it, and what WeaveJig then reports is
/// compared with what Checkstyle reports with the original, by rule and
/// line: for the codebase itself, or for a sample of the others.
pub fn takeover(
    codebase: &Codebase,
    config: &str,
    sources: &[Source],
    manifest: &Manifest,
    settings: &Settings<'_>,
    over: Over,
) -> Result<Score> {
    const PART: &str = "Takeover";
    let name = takeover_name("Checkstyle", codebase, over);
    let reference = manifest.reference("checkstyle")?;
    let jar = reference.jar_path();
    if !jar.is_file() {
        return Ok(Score::unavailable(
            PART,
            name,
            "not downloaded; run `cargo xtask fetch references`",
        ));
    }
    let jdk = match java::locate(reference.min_jdk) {
        Ok(jdk) => jdk,
        Err(why) => return Ok(Score::unavailable(PART, name, why)),
    };
    // Sources are read by their canonical paths.
    let root = fs::canonicalize(codebase.checkout_dir())?;
    let config_path = root.join(config);
    let Ok(xml) = fs::read_to_string(&config_path) else {
        return Ok(Score::unavailable(
            PART,
            name,
            format!("{config} is not in the checkout"),
        ));
    };
    let sources = takeover_sources(sources, &root, over);

    // What the project's build tells Checkstyle, both sides are told.
    let config_dir = config_path.parent().unwrap_or(&root);
    let mut given = vec![
        ("config_loc".to_string(), config_dir.display().to_string()),
        ("basedir".to_string(), root.display().to_string()),
    ];
    for (name, value) in maven_properties(&root)
        .into_iter()
        .chain(codebase.checkstyle_properties.clone())
    {
        given.retain(|(known, _)| *known != name);
        given.push((name, value));
    }
    // A cache of what passed last time is the build's business.
    let xml = without_property(&xml, "Checker", "cacheFile");

    // WeaveJig's side: the configuration, converted.
    let migration =
        weavejig::migrate::migrate_with(&[(config_path.clone(), xml.clone())], &given, &|path| {
            fs::read_to_string(root.join(path)).ok()
        })?;
    let converted = Config::parse(&migration.toml)
        .with_context(|| format!("the configuration migrated from {config} is not valid"))?;
    // The filters that make Checkstyle honour suppressions in the source
    // are part of a configuration; WeaveJig honours them only if it has
    // them. The comments that suppress are converted with it, and without
    // any there are none.
    let names = if xml.contains("SuppressWarningsFilter") {
        SuppressionNames::CHECKSTYLE
    } else {
        SuppressionNames::NONE
    };
    let mut rules = converted
        .rules(&SelectionOverrides::default())?
        .with_suppression_names(names)
        // The files a configuration names are in the checkout.
        .with_base_dir(&root);
    if rules.comment_filters().is_none() {
        rules = rules.with_comment_filters(Vec::new());
    }
    let ignores = converted.per_file_ignores(&root)?;

    // Checkstyle's side: the configuration as the project has it, less what
    // the reference version no longer knows.
    let properties: String = given
        .iter()
        .map(|(name, value)| format!("{name}={}\n", value.replace('\\', "\\\\")))
        .collect();
    let (mut accepted, removed) = match accepted_config(&xml, &root, &properties, &jar, &jdk)? {
        Ok(accepted) => accepted,
        Err(why) => return Ok(Score::unavailable(PART, name, why)),
    };
    // Code in another style breaks a project's layout checks on every
    // line. Each check is compared with its rule over all the corpus
    // already, with its defaults; here they are left out rather than have
    // Checkstyle write a diagnostic down for every line.
    if over == Over::Others {
        accepted = without_modules(&accepted, |module| {
            LAYOUT_CHECKS.contains(&short_check_name(module))
        });
    }
    let tool = format!("Checkstyle {} in {}", reference.version, root.display());
    let key = cache_key(&tool, &accepted, &sources);
    let report = match cached(&key, settings, || {
        run_checkstyle(
            &sources,
            &jar,
            &jdk,
            CheckstyleConfig::Project {
                xml: &accepted,
                root: &root,
                properties: &properties,
            },
        )
    })? {
        Ok(report) => report.without_spills(),
        Err(why) => return Ok(Score::unavailable(PART, name, why)),
    };

    let rule_for: HashMap<&'static str, &'static RuleMeta> =
        mirrored(|meta| meta.checkstyle_check())
            .into_iter()
            .filter(|(_, meta)| rules.meta(meta.id).is_some())
            // Checkstyle is not asked about layout on other code, so the
            // rules for it have nothing to be compared with there.
            .filter(|(check, _)| over != Over::Others || !LAYOUT_CHECKS.contains(check))
            .collect();
    let mut layout = 0;
    let mut uncovered = Vec::new();
    for (file, check, _) in &report.violations {
        if LAYOUT_CHECKS.contains(&check.as_str()) {
            layout += 1;
        }
        if !rule_for.contains_key(check.as_str()) {
            uncovered.push((*file, check.clone()));
        }
    }
    let compared = compare_with(
        PART,
        &sources,
        name.clone(),
        &report,
        &rule_for,
        &rules,
        Some(&ignores),
        LineMatch::Start,
        settings,
    );
    let mut remarks = Vec::new();
    if over == Over::Own {
        remarks.push(format!("{layout} diagnostics are about layout"));
    }
    if !removed.is_empty() {
        remarks.push(format!(
            "not in Checkstyle {}: {}",
            reference.version,
            removed.join(", ")
        ));
    }
    Ok(takeover_score(
        PART,
        name,
        over,
        Taken {
            compared,
            rules: rule_for.len(),
            uncovered,
            without_rule: migration
                .without_rule
                .iter()
                .filter(|check| !removed.contains(check))
                .cloned()
                .collect(),
            all_covered: "every check of the configuration has a rule",
            remarks,
        },
    ))
}

// --- PMD ----------------------------------------------------------------------

/// Properties that make a PMD rule behave as the WeaveJig rule that mirrors
/// it does by default, where the two tools' defaults differ.
const PMD_PROPERTIES: [(&str, &[(&str, &str)]); 2] = [
    // `empty-catch-block` has Checkstyle's defaults: a comment excuses the
    // block, and no name of the exception does.
    (
        "EmptyCatchBlock",
        &[
            ("allowCommentedBlocks", "true"),
            ("allowExceptionNameRegex", "^$"),
        ],
    ),
    // `avoid-star-import` allows no wildcard by default, as Checkstyle.
    ("OnDemandImport", &[("allowStaticImportsFrom", "")]),
];

/// A PMD ruleset enabling exactly the rules WeaveJig mirrors.
fn pmd_ruleset(rules: &[PmdRule]) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\"?>\n\
         <ruleset name=\"weavejig\"\n    \
         xmlns=\"http://pmd.sourceforge.net/ruleset/2.0.0\"\n    \
         xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\"\n    \
         xsi:schemaLocation=\"http://pmd.sourceforge.net/ruleset/2.0.0 \
         https://pmd.sourceforge.io/ruleset_2_0_0.xsd\">\n  \
         <description>The PMD rules WeaveJig mirrors</description>\n",
    );
    for rule in rules {
        let reference = format!("category/java/{}.xml/{}", rule.category, rule.name);
        let properties = PMD_PROPERTIES
            .iter()
            .find(|(name, _)| *name == rule.name)
            .map_or(&[][..], |(_, properties)| properties);
        if properties.is_empty() {
            xml.push_str(&format!("  <rule ref=\"{reference}\"/>\n"));
            continue;
        }
        xml.push_str(&format!("  <rule ref=\"{reference}\">\n    <properties>\n"));
        for (name, value) in properties {
            xml.push_str(&format!(
                "      <property name=\"{name}\" value=\"{}\"/>\n",
                xml_escape(value)
            ));
        }
        xml.push_str("    </properties>\n  </rule>\n");
    }
    xml.push_str("</ruleset>\n");
    xml
}

/// Reads PMD's XML report (`-f xml`): violations by file, rule and line, and
/// the files it could not process.
fn parse_pmd_xml(xml: &str) -> (Vec<(String, String, u32)>, HashSet<String>) {
    let mut violations = Vec::new();
    let mut failed = HashSet::new();
    let mut file = String::new();
    for tag in xml.split('<').skip(1) {
        if tag.starts_with("file ") {
            file = xml_attribute(tag, "name").unwrap_or_default();
        } else if tag.starts_with("violation ") {
            let rule = xml_attribute(tag, "rule");
            let line = xml_attribute(tag, "beginline").and_then(|line| line.parse().ok());
            if let (Some(rule), Some(line)) = (rule, line) {
                violations.push((file.clone(), rule, line));
            }
        } else if tag.starts_with("error ") {
            failed.extend(xml_attribute(tag, "filename"));
        }
    }
    (violations, failed)
}

/// A PMD ruleset: one written for the run, or one PMD finds by name, such
/// as those inside its jars (`rulesets/java/quickstart.xml`) or a file.
#[derive(Clone, Copy)]
enum PmdRuleset<'a> {
    Xml(&'a str),
    Named(&'a str),
}

fn run_pmd(
    sources: &[Source],
    lib: &Path,
    jdk: &Jdk,
    ruleset: PmdRuleset<'_>,
) -> Result<Result<Report, String>> {
    let dir = scratch_dir("pmd")?;
    let ruleset = match ruleset {
        PmdRuleset::Xml(xml) => {
            let file = dir.join("ruleset.xml");
            fs::write(&file, xml)?;
            file
        }
        PmdRuleset::Named(name) => PathBuf::from(name),
    };
    let list = dir.join("files.txt");
    let paths: Vec<String> = sources
        .iter()
        .map(|source| source.path.display().to_string())
        .collect();
    fs::write(&list, paths.join("\n") + "\n")?;
    let out = dir.join("report.xml");
    // PMD exits with 4 when it finds violations and with 5 when some file
    // could not be processed; both come with a report. Anything else is a
    // failure, whatever was written: a ruleset PMD rejects leaves an empty
    // report behind.
    let output = Command::new(&jdk.java)
        .arg("-cp")
        .arg(lib.join("*"))
        .arg("net.sourceforge.pmd.cli.PmdCli")
        .args(["check", "--no-cache", "--no-progress", "-f", "xml"])
        // A file's violations do not depend on which thread reads it.
        .arg("--threads")
        .arg(
            std::thread::available_parallelism()
                .map_or(1, usize::from)
                .to_string(),
        )
        .arg("-R")
        .arg(&ruleset)
        .arg("--file-list")
        .arg(&list)
        .arg("-r")
        .arg(&out)
        .output()
        .context("cannot run PMD")?;
    let xml = fs::read_to_string(&out);
    fs::remove_dir_all(&dir).ok();
    // PMD also ends with 1 when a file's names cannot be told apart
    // without the classpath: it gives up on that file, says so in the
    // report, and finishes the rest. A report that is all there is one to
    // read.
    let ran = |xml: &str| match output.status.code() {
        Some(0 | 4 | 5) => true,
        Some(1) => xml.trim_end().ends_with("</pmd>"),
        _ => false,
    };
    let Some(xml) = xml.ok().filter(|xml| ran(xml)) else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let why = stderr
            .lines()
            .find(|line| line.contains("ERROR"))
            .or_else(|| stderr.lines().next())
            .unwrap_or("?");
        return Ok(Err(format!("PMD failed: {why}")));
    };
    let (violations, failed) = parse_pmd_xml(&xml);
    let index_of: HashMap<&str, usize> = paths
        .iter()
        .enumerate()
        .map(|(i, path)| (path.as_str(), i))
        .collect();
    let mut report = Report::default();
    for (file, rule, line) in violations {
        if let Some(&i) = index_of.get(file.as_str()) {
            report.violations.push((i, rule, line));
        }
    }
    report
        .failed
        .extend(failed.iter().filter_map(|file| index_of.get(file.as_str())));
    report.violations.sort();
    Ok(Ok(report))
}

/// The directory of PMD's jars inside its unpacked distribution.
fn pmd_lib(unpacked: &Path) -> Option<PathBuf> {
    fs::read_dir(unpacked)
        .ok()?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path().join("lib"))
        .find(|lib| lib.is_dir())
}

/// What PMD reports for `rules` with the properties WeaveJig's rules have
/// by default.
///
/// As with Checkstyle, each rule's findings are cached on their own, and
/// PMD is run with only the rules that have none yet.
fn pmd_report(
    sources: &[Source],
    lib: &Path,
    jdk: &Jdk,
    tool: &str,
    rules: &[PmdRule],
    settings: &Settings<'_>,
) -> Result<Result<Report, String>> {
    let digest = sources_digest(sources);
    let key = |rule: &PmdRule| cache_key_for(tool, &pmd_ruleset(&[*rule]), &digest);
    let mut merged = Report::default();
    let mut absent = Vec::new();
    for rule in rules {
        match settings
            .use_cache
            .then(|| read_cache(&cache_path(&key(rule))))
            .flatten()
        {
            Some(report) => {
                merged.violations.extend(report.violations);
                merged.failed.extend(report.failed);
            }
            None => absent.push(*rule),
        }
    }
    if !absent.is_empty() {
        let ruleset = pmd_ruleset(&absent);
        let report = match run_pmd(sources, lib, jdk, PmdRuleset::Xml(&ruleset))? {
            Ok(report) => report,
            Err(why) => return Ok(Err(why)),
        };
        for rule in &absent {
            let part = Report {
                violations: report
                    .violations
                    .iter()
                    .filter(|(_, name, _)| name == rule.name)
                    .cloned()
                    .collect(),
                failed: report.failed.clone(),
            };
            write_cache(&cache_path(&key(rule)), &part)?;
        }
        merged.violations.extend(report.violations);
        merged.failed.extend(report.failed);
    }
    merged.violations.sort();
    Ok(Ok(merged))
}

/// Share of diagnostics on which WeaveJig and PMD agree by rule and line.
pub fn pmd(sources: &[Source], manifest: &Manifest, settings: &Settings<'_>) -> Result<Score> {
    const PART: &str = "Linter";
    let reference = manifest.reference("pmd")?;
    let name = format!("PMD {}", reference.version);
    let Some(lib) = pmd_lib(&reference.unpacked_dir()) else {
        return Ok(Score::unavailable(
            PART,
            name,
            "not downloaded; run `cargo xtask fetch references`",
        ));
    };
    let jdk = match java::locate(reference.min_jdk) {
        Ok(jdk) => jdk,
        Err(why) => return Ok(Score::unavailable(PART, name, why)),
    };

    // PMD does not run the rules for old versions of Java on this code.
    let mut rule_for = mirrored(|meta| {
        meta.pmd
            .filter(|_| settings.wants(meta) && !meta.old_java)
            .map(|rule| rule.name)
    });
    let left_out = if settings.only_rules.is_empty() {
        let all = rule_for.len();
        rule_for.retain(|_, meta| !NEEDS_JUNIT.contains(&meta.id));
        all - rule_for.len()
    } else {
        0
    };
    if rule_for.is_empty() {
        return Ok(Score::unavailable(PART, name, "has no such rule"));
    }
    let mut rules: Vec<PmdRule> = rule_for.values().filter_map(|meta| meta.pmd).collect();
    rules.sort_unstable_by_key(|rule| (rule.category, rule.name));
    let report = match pmd_report(sources, &lib, &jdk, &name, &rules, settings)? {
        Ok(report) => report,
        Err(why) => return Ok(Score::unavailable(PART, name, why)),
    };
    let rules = rule_set(&rule_for, SuppressionNames::PMD)?;
    let mut score = compare(
        sources,
        name,
        &report,
        &rule_for,
        &rules,
        LineMatch::Within,
        settings,
    );
    if left_out > 0 {
        score.detail.push_str(&format!(
            "; {left_out} rules left out, which PMD needs JUnit for"
        ));
    }
    Ok(score)
}

/// Rules that report nothing in PMD unless the libraries that define the
/// assertions are on its class path. They are only scored when asked for by
/// name.
const NEEDS_JUNIT: [&str; 3] = [
    "assert-equals-argument-order",
    "simplifiable-test-assertion",
    "unit-test-assertions-should-include-message",
];

/// How much of what PMD's `quickstart` ruleset reports comes from rules
/// WeaveJig has a rule for. `quickstart` is the ruleset PMD's documentation
/// starts a project with, as `sun_checks` is Checkstyle's.
///
/// Rules that need to know the types of expressions, or how values flow,
/// are counted apart: WeaveJig reads one file's syntax, and has no rules
/// for them by design.
pub fn pmd_coverage(
    sources: &[Source],
    manifest: &Manifest,
    settings: &Settings<'_>,
) -> Result<Score> {
    const PART: &str = "Coverage";
    const RULESET: &str = "rulesets/java/quickstart.xml";
    let reference = manifest.reference("pmd")?;
    let name = "PMD quickstart".to_string();
    let Some(lib) = pmd_lib(&reference.unpacked_dir()) else {
        return Ok(Score::unavailable(
            PART,
            name,
            "not downloaded; run `cargo xtask fetch references`",
        ));
    };
    let jdk = match java::locate(reference.min_jdk) {
        Ok(jdk) => jdk,
        Err(why) => return Ok(Score::unavailable(PART, name, why)),
    };
    let tool = format!("PMD {}", reference.version);
    let key = cache_key(&tool, RULESET, sources);
    let report = match cached(&key, settings, || {
        run_pmd(sources, &lib, &jdk, PmdRuleset::Named(RULESET))
    })? {
        Ok(report) => report,
        Err(why) => return Ok(Score::unavailable(PART, name, why)),
    };

    let mirrored_rules = mirrored(|meta| meta.pmd.map(|rule| rule.name));
    let (mut mirrored, mut other) = (0, 0);
    let mut missing: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, rule, _) in &report.violations {
        if mirrored_rules.contains_key(rule.as_str()) {
            mirrored += 1;
        } else {
            other += 1;
            *missing.entry(rule).or_default() += 1;
        }
    }
    let considered = mirrored + other;
    let detail = format!("{mirrored}/{considered} diagnostics are from rules WeaveJig mirrors");
    let mut missing: Vec<(&str, usize)> = missing.into_iter().collect();
    missing.sort_by_key(|(rule, count)| (std::cmp::Reverse(*count), *rule));
    let mismatches = missing
        .iter()
        .map(|(rule, count)| format!("{rule}: {count} diagnostics, no rule"))
        .collect();
    Ok(Score::measured(
        PART, name, mirrored, considered, detail, mismatches,
    ))
}

/// How well WeaveJig takes over a codebase's own PMD ruleset: `weavejig
/// migrate` converts it, and what WeaveJig then reports is compared with
/// what PMD reports with the original, by rule and line: for the codebase
/// itself, or for a sample of the others.
pub fn pmd_takeover(
    codebase: &Codebase,
    ruleset: &str,
    sources: &[Source],
    manifest: &Manifest,
    settings: &Settings<'_>,
    over: Over,
) -> Result<Score> {
    const PART: &str = "Takeover";
    let name = takeover_name("PMD", codebase, over);
    let reference = manifest.reference("pmd")?;
    let Some(lib) = pmd_lib(&reference.unpacked_dir()) else {
        return Ok(Score::unavailable(
            PART,
            name,
            "not downloaded; run `cargo xtask fetch references`",
        ));
    };
    let jdk = match java::locate(reference.min_jdk) {
        Ok(jdk) => jdk,
        Err(why) => return Ok(Score::unavailable(PART, name, why)),
    };
    let root = fs::canonicalize(codebase.checkout_dir())?;
    let ruleset_path = root.join(ruleset);
    let Ok(xml) = fs::read_to_string(&ruleset_path) else {
        return Ok(Score::unavailable(
            PART,
            name,
            format!("{ruleset} is not in the checkout"),
        ));
    };
    let sources = takeover_sources(sources, &root, over);

    let migration = weavejig::migrate::migrate(&[(ruleset_path.clone(), xml.clone())], &|path| {
        fs::read_to_string(root.join(path)).ok()
    })?;
    let converted = Config::parse(&migration.toml)
        .with_context(|| format!("the configuration migrated from {ruleset} is not valid"))?;
    let rules = converted
        .rules(&SelectionOverrides::default())?
        .with_suppression_names(SuppressionNames::PMD);
    let ignores = converted.per_file_ignores(&root)?;

    let tool = format!("PMD {} in {}", reference.version, root.display());
    let key = cache_key(&tool, &xml, &sources);
    let named = ruleset_path.display().to_string();
    let report = match cached(&key, settings, || {
        run_pmd(&sources, &lib, &jdk, PmdRuleset::Named(&named))
    })? {
        Ok(report) => report,
        Err(why) => return Ok(Score::unavailable(PART, name, why)),
    };

    let rule_for: HashMap<&'static str, &'static RuleMeta> =
        mirrored(|meta| meta.pmd.map(|rule| rule.name))
            .into_iter()
            .filter(|(_, meta)| rules.meta(meta.id).is_some())
            .collect();
    let uncovered: Vec<(usize, String)> = report
        .violations
        .iter()
        .filter(|(_, rule, _)| !rule_for.contains_key(rule.as_str()))
        .map(|(file, rule, _)| (*file, rule.clone()))
        .collect();
    let compared = compare_with(
        PART,
        &sources,
        name.clone(),
        &report,
        &rule_for,
        &rules,
        Some(&ignores),
        LineMatch::Within,
        settings,
    );
    Ok(takeover_score(
        PART,
        name,
        over,
        Taken {
            compared,
            rules: rule_for.len(),
            uncovered,
            without_rule: migration
                .without_rule
                .iter()
                .map(|rule| rule.trim_start_matches("PMD ").to_string())
                .collect(),
            all_covered: "every rule of the ruleset has a rule",
            remarks: Vec::new(),
        },
    ))
}

/// The per-rule table printed under the scores.
pub fn render_rules(score: &Score) -> String {
    if score.rules.is_empty() {
        return String::new();
    }
    let id_width = score
        .rules
        .iter()
        .map(|r| r.rule.len())
        .max()
        .unwrap_or(0)
        .max(4);
    let name_width = score
        .rules
        .iter()
        .map(|r| r.mirrors.len())
        .max()
        .unwrap_or(0)
        .max(7);
    let mut out = format!(
        "\nLinter rules against {}:\n  {:<id_width$}  {:<name_width$}  {:>7}  {:>7}  {:>6}  {:>6}\n",
        score.reference, "Rule", "Mirrors", "Matched", "Missed", "Extra", "Score"
    );
    for rule in &score.rules {
        let percent = match rule.percent() {
            Some(percent) => format!("{percent:.1}%"),
            None => "-".to_string(),
        };
        out.push_str(&format!(
            "  {:<id_width$}  {:<name_width$}  {:>7}  {:>7}  {:>6}  {percent:>6}\n",
            rule.rule, rule.mirrors, rule.matched, rule.missed, rule.extra
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use weavejig_linter::{PMD_KEYWORD_RULES, PMD_TYPE_RULES};

    use super::*;

    #[test]
    fn checkstyle_xml() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<checkstyle version="14.4.0">
<file name="/src/A.java">
<error line="6" column="33" severity="error" message="Should use uppercase &apos;L&apos;." source="com.puppycrawl.tools.checkstyle.checks.UpperEllCheck"/>
<error line="11" column="5" severity="error" message="&apos;if&apos; construct must use &apos;{}&apos;s." source="com.puppycrawl.tools.checkstyle.checks.blocks.NeedBracesCheck"/>
<error line="20" severity="error" message="Javadoc comment at column 8 has parse error. Details: no viable alternative" source="com.puppycrawl.tools.checkstyle.checks.imports.UnusedImportsCheck"/>
<error line="30" column="3" severity="warning" message="&apos;{&apos; at column 3 should be on the previous line." source="com.puppycrawl.tools.checkstyle.checks.blocks.LeftCurlyCheck#LeftCurlyEol"/>
</file>
<file name="/src/B&amp;C.java">
<error line="1" severity="error" message="IllegalStateException occurred while parsing file /src/B&amp;C.java." source="com.puppycrawl.tools.checkstyle.Checker"/>
</file>
<file name="/src/D.java">
</file>
</checkstyle>
"#;
        let mut report = CheckstyleReport::default();
        parse_checkstyle_xml(xml, &mut report);
        assert_eq!(
            report.violations,
            [
                ("/src/A.java".to_string(), "UpperEll".to_string(), 6),
                ("/src/A.java".to_string(), "NeedBraces".to_string(), 11),
                // By the check's name, whatever id its module has.
                ("/src/A.java".to_string(), "LeftCurly".to_string(), 30),
            ]
        );
        assert_eq!(report.failed, HashSet::from(["/src/B&C.java".to_string()]));
        assert_eq!(report.seen.len(), 3);
    }

    #[test]
    fn checkstyle_config_places_checks() {
        let xml = checkstyle_config(&["LineLength", "NeedBraces", "UpperEll"]);
        let walker = xml.find("<module name=\"TreeWalker\">").unwrap();
        // File checks are children of `Checker`, with their properties.
        let line_length = xml.find("<module name=\"LineLength\">").unwrap();
        assert!(line_length < walker);
        assert!(xml.contains("<property name=\"max\" value=\"100\"/>"));
        assert!(xml.find("<module name=\"NeedBraces\"/>").unwrap() > walker);
        assert!(xml.find("<module name=\"UpperEll\"/>").unwrap() > walker);
        assert!(xml.contains("<module name=\"SuppressWarningsHolder\"/>"));
    }

    #[test]
    fn layout_checks_have_rules() {
        // Each is a rule a project can keep its layout with, and none
        // runs unless asked for: the formatter settles layout otherwise.
        let mirrored = mirrored(|meta| meta.checkstyle);
        for check in LAYOUT_CHECKS {
            let meta = mirrored.get(check).unwrap_or_else(|| panic!("{check}"));
            assert!(!meta.default, "{check}");
        }
        assert!(LAYOUT_CHECKS.is_sorted());
    }

    #[test]
    fn pmd_rules_set_aside_have_no_rule() {
        // A PMD rule is mirrored, or set aside: one of the two.
        let mirrored = mirrored(|meta| meta.pmd.map(|pmd| pmd.name));
        for rules in [&PMD_TYPE_RULES[..], &PMD_KEYWORD_RULES] {
            for rule in rules {
                assert!(!mirrored.contains_key(rule), "{rule}");
            }
            assert!(rules.is_sorted());
        }
    }

    #[test]
    fn pmd_properties_are_of_mirrored_rules() {
        let mirrored = mirrored(|meta| meta.pmd.map(|pmd| pmd.name));
        for (rule, properties) in PMD_PROPERTIES {
            assert!(mirrored.contains_key(rule), "{rule}");
            assert!(!properties.is_empty(), "{rule}");
        }
    }

    #[test]
    fn configurations_are_trimmed_to_what_the_reference_knows() {
        let xml = r#"<module name="Checker">
  <module name="TreeWalker">
    <module name="JavadocStyle">
      <property name="checkFirstSentence" value="false"/>
    </module>
    <module name="JavadocMethod">
      <property name="scope" value="protected"/>
      <property name="validateThrows" value="true"/>
    </module>
    <module name="JavadocStyle"/>
    <module name="UpperEll"/>
  </module>
</module>
"#;
        let trimmed = without_module(xml, "JavadocStyle");
        assert!(!trimmed.contains("JavadocStyle") && !trimmed.contains("checkFirstSentence"));
        assert!(trimmed.contains("<module name=\"UpperEll\"/>"));
        assert!(trimmed.contains("<module name=\"JavadocMethod\">"));
        assert_eq!(trimmed.matches("</module>").count(), 3);

        let trimmed = without_property(xml, "JavadocMethod", "scope");
        assert!(!trimmed.contains("\"scope\""));
        assert!(trimmed.contains("validateThrows") && trimmed.contains("checkFirstSentence"));

        let said = "cannot initialize module TreeWalker - cannot initialize module JavadocMethod - \
                    Property 'scope' does not exist, please check the documentation";
        assert_eq!(
            between(said, " - Property '", "' does not exist"),
            Some("scope")
        );
        assert_eq!(between(said, "Unable to instantiate '", "'"), None);
    }

    #[test]
    fn every_mirrored_rule_names_a_distinct_check() {
        for name_of in [
            (|meta: &RuleMeta| meta.checkstyle) as fn(&RuleMeta) -> Option<&'static str>,
            |meta: &RuleMeta| meta.pmd.map(|rule| rule.name),
        ] {
            let checks: Vec<_> = all_rules()
                .iter()
                .filter_map(|r| name_of(r.meta()))
                .collect();
            let distinct: HashSet<_> = checks.iter().collect();
            assert_eq!(checks.len(), distinct.len());
        }
    }

    #[test]
    fn pmd_xml() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<pmd xmlns="http://pmd.sourceforge.net/report/2.0.0" version="7.29.0">
<file name="/src/A.java">
<violation beginline="53" endline="54" begincolumn="14" endcolumn="29" rule="ControlStatementBraces" ruleset="Code Style" priority="3">
This statement should have braces
</violation>
</file>
<error filename="/src/B&amp;C.java" msg="ParseException: Parse exception in file">
<![CDATA[stack trace]]>
</error>
<suppressedviolation filename="/src/A.java" suppressiontype="nopmd" msg="x" usermsg=""/>
</pmd>
"#;
        let (violations, failed) = parse_pmd_xml(xml);
        assert_eq!(
            violations,
            [(
                "/src/A.java".to_string(),
                "ControlStatementBraces".to_string(),
                53
            )]
        );
        assert_eq!(failed, HashSet::from(["/src/B&C.java".to_string()]));
    }

    #[test]
    fn pmd_ruleset_names_rules_by_category() {
        let xml = pmd_ruleset(&[PmdRule {
            category: "codestyle",
            name: "ControlStatementBraces",
        }]);
        assert!(xml.contains("<rule ref=\"category/java/codestyle.xml/ControlStatementBraces\"/>"));
    }

    #[test]
    fn cache_round_trip() {
        let report = Report {
            violations: vec![
                (0, "NeedBraces".to_string(), 7),
                (3, "UpperEll".to_string(), 1),
            ],
            failed: BTreeSet::from([2]),
        };
        let path =
            std::env::temp_dir().join(format!("weavejig-cache-test-{}.tsv", std::process::id()));
        write_cache(&path, &report).unwrap();
        assert_eq!(read_cache(&path), Some(report));
        fs::write(&path, "nonsense\n").unwrap();
        assert_eq!(read_cache(&path), None);
        fs::remove_file(&path).ok();
    }

    #[test]
    fn cache_key_depends_on_everything() {
        let source = |path: &str, text: &str| Source {
            path: PathBuf::from(path),
            text: text.to_string(),
        };
        let base = cache_key("tool 1", "config", &[source("A.java", "class A {}")]);
        assert_eq!(
            base,
            cache_key("tool 1", "config", &[source("A.java", "class A {}")])
        );
        assert_ne!(
            base,
            cache_key("tool 2", "config", &[source("A.java", "class A {}")])
        );
        assert_ne!(
            base,
            cache_key("tool 1", "other", &[source("A.java", "class A {}")])
        );
        assert_ne!(
            base,
            cache_key("tool 1", "config", &[source("B.java", "class A {}")])
        );
        assert_ne!(
            base,
            cache_key("tool 1", "config", &[source("A.java", "class B {}")])
        );
    }

    #[test]
    fn comparison_counts_by_rule() {
        let sources = [Source {
            path: PathBuf::from("A.java"),
            text: "class A {\n  long a = 1l;\n  long b = 2l;\n}\n".to_string(),
        }];
        let rule_for = mirrored(|meta| meta.checkstyle);
        let rules = rule_set(&rule_for, SuppressionNames::CHECKSTYLE).unwrap();
        let report = Report {
            violations: vec![
                (0, "UpperEll".to_string(), 2),
                (0, "NeedBraces".to_string(), 9),
            ],
            failed: BTreeSet::new(),
        };
        let settings = Settings {
            use_cache: false,
            only_rules: &["upper-ell".to_string()],
        };
        let compared = |line_match| {
            compare(
                &sources,
                "ref".into(),
                &report,
                &rule_for,
                &rules,
                line_match,
                &settings,
            )
        };
        let score = compared(LineMatch::Start);
        let rule = |id: &str| score.rules.iter().find(|r| r.rule == id).unwrap().clone();
        assert_eq!((rule("upper-ell").matched, rule("upper-ell").extra), (1, 1));
        assert_eq!(rule("need-braces").missed, 1);
        // Only the selected rule's disagreements are listed.
        assert_eq!(
            score.mismatches,
            ["A.java:3: upper-ell: only WeaveJig reports this"]
        );
        assert_eq!(compared(LineMatch::Within).mismatches, score.mismatches);
    }

    #[test]
    fn a_reference_line_may_be_inside_a_diagnostic() {
        // The `if` without braces is on line 3, its statement on line 4.
        let sources = [Source {
            path: PathBuf::from("A.java"),
            text: "class A {\n  void m(int n) {\n    if (n > 0)\n      n++;\n  }\n}\n".to_string(),
        }];
        let rule_for = mirrored(|meta| meta.checkstyle);
        let rules = rule_set(&rule_for, SuppressionNames::NONE).unwrap();
        let report = Report {
            violations: vec![(0, "NeedBraces".to_string(), 4)],
            failed: BTreeSet::new(),
        };
        let settings = Settings {
            use_cache: false,
            only_rules: &["need-braces".to_string()],
        };
        let matched = |line_match| {
            let score = compare(
                &sources,
                "ref".into(),
                &report,
                &rule_for,
                &rules,
                line_match,
                &settings,
            );
            score
                .rules
                .iter()
                .find(|r| r.rule == "need-braces")
                .unwrap()
                .matched
        };
        assert_eq!(matched(LineMatch::Start), 0);
        assert_eq!(matched(LineMatch::Within), 1);
    }
}
