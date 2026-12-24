//! SARIF 2.1.0, the format of code scanning services.

use serde_json::{Value, json};
use weavejig_linter::all_rules;

use super::render::slashes;
use super::{JsonDiagnostic, JsonRange, Report, Severity};

pub fn sarif(report: &Report) -> Value {
    // Only the rules that found something are described; `rules` is in id
    // order so that the output only changes with the findings.
    let mut ids: Vec<&str> = report.diagnostics.iter().map(|d| d.rule).collect();
    ids.sort_unstable();
    ids.dedup();
    let rules: Vec<Value> = ids.iter().map(|id| rule(id)).collect();
    let results: Vec<Value> = report
        .diagnostics
        .iter()
        .map(|diagnostic| result(diagnostic, ids.binary_search(&diagnostic.rule).unwrap_or(0)))
        .collect();
    let notifications: Vec<Value> = report
        .errors
        .iter()
        .map(|error| {
            json!({
                "level": "error",
                "message": { "text": error.message },
                "locations": [{ "physicalLocation": { "artifactLocation": artifact(&error.file) } }],
            })
        })
        .collect();
    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": "WeaveJig",
                    "version": env!("CARGO_PKG_VERSION"),
                    "informationUri": env!("CARGO_PKG_REPOSITORY"),
                    "rules": rules,
                },
            },
            "columnKind": "unicodeCodePoints",
            "invocations": [{
                "executionSuccessful": report.errors.is_empty(),
                "toolExecutionNotifications": notifications,
            }],
            "results": results,
        }],
    })
}

fn rule(id: &str) -> Value {
    let summary = all_rules()
        .iter()
        .map(|rule| rule.meta())
        .find(|meta| meta.id == id)
        .map_or("The file is not valid Java", |meta| meta.summary);
    json!({ "id": id, "shortDescription": { "text": summary } })
}

fn result(diagnostic: &JsonDiagnostic, rule_index: usize) -> Value {
    let level = match diagnostic.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
        Severity::Info => "note",
    };
    let mut result = json!({
        "ruleId": diagnostic.rule,
        "ruleIndex": rule_index,
        "level": level,
        "message": { "text": diagnostic.message },
        "locations": [{
            "physicalLocation": {
                "artifactLocation": artifact(&diagnostic.file),
                "region": region(&diagnostic.range),
            },
        }],
    });
    if let Some(fix) = &diagnostic.fix {
        let replacements: Vec<Value> = fix
            .edits
            .iter()
            .map(|edit| {
                json!({
                    "deletedRegion": region(&edit.range),
                    "insertedContent": { "text": edit.replacement },
                })
            })
            .collect();
        result["fixes"] = json!([{
            "description": { "text": fix.description },
            "artifactChanges": [{
                "artifactLocation": artifact(&diagnostic.file),
                "replacements": replacements,
            }],
        }]);
    }
    result
}

fn region(range: &JsonRange) -> Value {
    json!({
        "startLine": range.start.line,
        "startColumn": range.start.column,
        "endLine": range.end.line,
        "endColumn": range.end.column,
    })
}

/// The file as a URI reference, which is relative if the path is.
fn artifact(file: &str) -> Value {
    json!({ "uri": uri(&slashes(file)) })
}

/// Percent-encodes what a URI's path cannot have.
fn uri(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for byte in path.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' => out.push(byte as char),
            b'/' | b'-' | b'.' | b'_' | b'~' | b'+' | b'@' | b'=' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}
