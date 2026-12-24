//! What WeaveJig reports: the JSON shape of it, which the other output formats
//! are made from.
//!
//! This is a public interface for editors, CI and coding agents: change it
//! only by adding fields, and bump [`FORMAT_VERSION`] if a change could break
//! a consumer.

use serde::Serialize;
use weavejig_linter::{Diagnostic, SYNTAX_ERROR};
use weavejig_syntax::{LineIndex, SyntaxError, TextRange, TextSize};

mod render;
mod sarif;

pub use render::{render_checkstyle, render_github, render_lines, render_summary, render_text};
pub use sarif::sarif;

pub const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Serialize)]
pub struct Report {
    pub version: u32,
    pub diagnostics: Vec<JsonDiagnostic>,
    /// The files that could not be checked.
    pub errors: Vec<FileError>,
    pub summary: Summary,
}

impl Report {
    /// `files` has the diagnostics of each file that was checked, `fixed` is
    /// how many more were fixed, and the least severe of them that should
    /// fail the run is `fail_on`.
    pub fn new(
        files: Vec<Vec<JsonDiagnostic>>,
        errors: Vec<FileError>,
        fixed: usize,
        fail_on: weavejig_linter::Severity,
    ) -> Report {
        let least = Severity::from(fail_on);
        let files_checked = files.len();
        let files_with_diagnostics = files.iter().filter(|file| !file.is_empty()).count();
        let diagnostics: Vec<JsonDiagnostic> = files.into_iter().flatten().collect();
        let summary = Summary {
            files_checked,
            files_with_diagnostics,
            diagnostics: diagnostics.len(),
            fixable: diagnostics.iter().filter(|d| d.fix.is_some()).count(),
            fixed,
            failing: diagnostics.iter().filter(|d| d.severity >= least).count(),
        };
        Report {
            version: FORMAT_VERSION,
            diagnostics,
            errors,
            summary,
        }
    }
}

/// A file that could not be read, written or worked on.
#[derive(Debug, Serialize)]
pub struct FileError {
    pub file: String,
    pub message: String,
}

/// What `format` did, or with `--check` would do.
#[derive(Debug, Serialize)]
pub struct FormatReport {
    pub version: u32,
    /// The files whose formatting changes.
    pub changed: Vec<String>,
    /// The syntax errors of the files that are not Java.
    pub diagnostics: Vec<JsonDiagnostic>,
    /// The files that could not be formatted for another reason.
    pub errors: Vec<FileError>,
    pub summary: FormatSummary,
}

impl Default for FormatReport {
    fn default() -> FormatReport {
        FormatReport {
            version: FORMAT_VERSION,
            changed: Vec::new(),
            diagnostics: Vec::new(),
            errors: Vec::new(),
            summary: FormatSummary::default(),
        }
    }
}

#[derive(Debug, Default, Serialize)]
pub struct FormatSummary {
    pub changed: usize,
    pub unchanged: usize,
    pub failed: usize,
}

#[derive(Debug, Default, Serialize)]
pub struct Summary {
    pub files_checked: usize,
    pub files_with_diagnostics: usize,
    pub diagnostics: usize,
    /// How many of `diagnostics` carry a fix.
    pub fixable: usize,
    /// Fixes applied by this run (`--fix`); their diagnostics are not listed.
    pub fixed: usize,
    /// How many of `diagnostics` are severe enough to fail the run: all of
    /// them unless the configuration's `fail-on` says otherwise.
    pub failing: usize,
}

#[derive(Debug, Serialize)]
pub struct JsonDiagnostic {
    pub file: String,
    pub rule: &'static str,
    pub severity: Severity,
    pub message: String,
    pub range: JsonRange,
    pub fix: Option<JsonFix>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Warning,
    Error,
}

impl From<weavejig_linter::Severity> for Severity {
    fn from(severity: weavejig_linter::Severity) -> Severity {
        match severity {
            weavejig_linter::Severity::Info => Severity::Info,
            weavejig_linter::Severity::Warning => Severity::Warning,
            weavejig_linter::Severity::Error => Severity::Error,
        }
    }
}

/// A half-open range: `end` is the position just past the last character.
#[derive(Debug, Serialize)]
pub struct JsonRange {
    pub start: Position,
    pub end: Position,
}

#[derive(Debug, Serialize)]
pub struct Position {
    /// 1-based line number.
    pub line: u32,
    /// 1-based column, counted in Unicode code points.
    pub column: u32,
    /// 0-based byte offset into the UTF-8 file.
    pub offset: u32,
}

#[derive(Debug, Serialize)]
pub struct JsonFix {
    pub description: String,
    /// Non-overlapping replacements. Apply them all, or none.
    pub edits: Vec<JsonEdit>,
}

#[derive(Debug, Serialize)]
pub struct JsonEdit {
    pub range: JsonRange,
    pub replacement: String,
}

fn position(text: &str, index: &LineIndex, offset: TextSize) -> Position {
    let line_col = index.line_col(text, offset);
    Position {
        line: line_col.line,
        column: line_col.column,
        offset: offset.into(),
    }
}

fn range(text: &str, index: &LineIndex, range: TextRange) -> JsonRange {
    JsonRange {
        start: position(text, index, range.start()),
        end: position(text, index, range.end()),
    }
}

/// Converts the diagnostics of one file, whose contents are `text`.
pub fn convert(file: &str, text: &str, diagnostics: &[Diagnostic]) -> Vec<JsonDiagnostic> {
    let index = LineIndex::new(text);
    diagnostics
        .iter()
        .map(|diagnostic| JsonDiagnostic {
            file: file.to_string(),
            rule: diagnostic.rule,
            severity: diagnostic.severity.into(),
            message: diagnostic.message.clone(),
            range: range(text, &index, diagnostic.range),
            fix: diagnostic.fix.as_ref().map(|fix| JsonFix {
                description: fix.description.clone(),
                edits: fix
                    .edits
                    .iter()
                    .map(|edit| JsonEdit {
                        range: range(text, &index, edit.range),
                        replacement: edit.replacement.clone(),
                    })
                    .collect(),
            }),
        })
        .collect()
}

/// The errors that keep `text` from being Java.
pub fn syntax_errors(file: &str, text: &str, errors: &[SyntaxError]) -> Vec<JsonDiagnostic> {
    let index = LineIndex::new(text);
    errors
        .iter()
        .map(|error| JsonDiagnostic {
            file: file.to_string(),
            rule: SYNTAX_ERROR,
            severity: Severity::Error,
            message: error.message.clone(),
            range: range(text, &index, error.range),
            fix: None,
        })
        .collect()
}

pub fn count(n: usize, noun: &str) -> String {
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
}
