//! Reports for people, and for services that read lines or XML.

use std::collections::BTreeMap;

use super::{JsonDiagnostic, Report, Severity, count};

/// One line per diagnostic: `file:line:column: rule: message`.
pub fn render_lines(diagnostics: &[JsonDiagnostic]) -> String {
    let mut out = String::new();
    for diagnostic in diagnostics {
        let start = &diagnostic.range.start;
        out.push_str(&format!(
            "{}:{}:{}: {}: {}{}\n",
            diagnostic.file,
            start.line,
            start.column,
            diagnostic.rule,
            diagnostic.message,
            if diagnostic.fix.is_some() {
                " [fixable]"
            } else {
                ""
            },
        ));
    }
    out
}

/// The diagnostics and, under them, how many there are.
pub fn render_text(report: &Report) -> String {
    render_lines(&report.diagnostics) + &totals(report)
}

/// How many diagnostics each rule has, most first.
pub fn render_summary(report: &Report) -> String {
    let mut rules: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for diagnostic in &report.diagnostics {
        let (found, fixable) = rules.entry(diagnostic.rule).or_default();
        *found += 1;
        *fixable += usize::from(diagnostic.fix.is_some());
    }
    let mut rules: Vec<_> = rules.into_iter().collect();
    rules.sort_by_key(|(_, (found, _))| std::cmp::Reverse(*found));
    let mut out = String::new();
    for (rule, (found, fixable)) in rules {
        out.push_str(&format!("{found:>7}  {rule}"));
        if fixable > 0 {
            out.push_str(&format!(" ({fixable} fixable)"));
        }
        out.push('\n');
    }
    out + &totals(report)
}

fn totals(report: &Report) -> String {
    let summary = &report.summary;
    let mut out = String::new();
    if summary.fixed > 0 {
        out.push_str(&format!("Fixed {}.\n", count(summary.fixed, "problem")));
    }
    if summary.diagnostics == 0 {
        out.push_str(&format!(
            "No problems in {}.\n",
            count(summary.files_checked, "file")
        ));
        return out;
    }
    out.push_str(&format!(
        "Found {} in {}",
        count(summary.diagnostics, "problem"),
        count(summary.files_with_diagnostics, "file")
    ));
    if summary.fixable > 0 {
        out.push_str(&format!(" ({} fixable with `--fix`)", summary.fixable));
    }
    if summary.failing < summary.diagnostics {
        let failing = match summary.failing {
            0 => "none".to_string(),
            failing => failing.to_string(),
        };
        out.push_str(&format!("; {failing} severe enough to fail"));
    }
    out + ".\n"
}

/// GitHub Actions' workflow commands, which show up as annotations on the
/// lines of a pull request.
pub fn render_github(report: &Report) -> String {
    let message = |text: &str| {
        text.replace('%', "%25")
            .replace('\r', "%0D")
            .replace('\n', "%0A")
    };
    let property = |text: &str| message(text).replace(':', "%3A").replace(',', "%2C");
    let mut out = String::new();
    for diagnostic in &report.diagnostics {
        let command = match diagnostic.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "notice",
        };
        let (start, end) = (&diagnostic.range.start, &diagnostic.range.end);
        out.push_str(&format!(
            "::{command} file={},line={},endLine={}",
            property(&slashes(&diagnostic.file)),
            start.line,
            end.line
        ));
        // Columns only mean something to GitHub within one line.
        if start.line == end.line {
            out.push_str(&format!(",col={},endColumn={}", start.column, end.column));
        }
        out.push_str(&format!(
            ",title=weavejig ({})::{}\n",
            diagnostic.rule,
            message(&diagnostic.message)
        ));
    }
    for error in &report.errors {
        out.push_str(&format!(
            "::error file={},title=weavejig::{}\n",
            property(&slashes(&error.file)),
            message(&error.message)
        ));
    }
    out
}

/// The XML that Checkstyle's `-f xml` writes.
pub fn render_checkstyle(report: &Report) -> String {
    let mut files: BTreeMap<&str, String> = BTreeMap::new();
    for diagnostic in &report.diagnostics {
        let start = &diagnostic.range.start;
        let severity = match diagnostic.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        };
        files
            .entry(&diagnostic.file)
            .or_default()
            .push_str(&format!(
                "<error line=\"{}\" column=\"{}\" severity=\"{severity}\" message=\"{}\" \
                 source=\"weavejig.{}\"/>\n",
                start.line,
                start.column,
                xml(&diagnostic.message),
                diagnostic.rule
            ));
    }
    for error in &report.errors {
        files.entry(&error.file).or_default().push_str(&format!(
            "<exception>\n{}\n</exception>\n",
            xml(&error.message)
        ));
    }
    let mut out =
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<checkstyle version=\"8.0\">\n".to_string();
    for (file, errors) in files {
        out.push_str(&format!("<file name=\"{}\">\n{errors}</file>\n", xml(file)));
    }
    out + "</checkstyle>\n"
}

/// A path as URLs and GitHub write it.
pub(super) fn slashes(path: &str) -> String {
    if cfg!(windows) {
        path.replace('\\', "/")
    } else {
        path.to_string()
    }
}

fn xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\n' => out.push_str("&#10;"),
            // XML has no way to write the other control characters.
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}
