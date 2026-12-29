//! The reference of the lint rules, as `docs/rules.md` has it.

use std::fmt::Write;

use weavejig_linter::{OptionDefault, RuleMeta, all_rules};

/// What the generated part of `docs/rules.md` comes after.
pub const MARKER: &str = "<!-- `cargo xtask docs` writes what follows. -->\n";

/// Every rule in one table, and then each with its options.
pub fn rules_markdown() -> String {
    let mut out = String::from("\n| Rule | Mirrors | Default | Fix |\n|---|---|---|---|\n");
    for rule in all_rules() {
        let meta = rule.meta();
        let yes = |is: bool| if is { "yes" } else { "" };
        // Writing to a string does not fail.
        let _ = writeln!(
            out,
            "| [`{0}`](#{0}) | {1} | {2} | {3} |",
            meta.id,
            mirrors(meta),
            yes(meta.default),
            yes(meta.fixable)
        );
    }
    for rule in all_rules() {
        let meta = rule.meta();
        let _ = write!(out, "\n### {}\n\n{}.\n", meta.id, sentence(meta.summary));
        if !meta.options.is_empty() {
            out.push_str("\n| Option | Default | |\n|---|---|---|\n");
        }
        for option in meta.options {
            let _ = writeln!(
                out,
                "| `{}` | {} | {} |",
                option.name,
                code(&default(&option.default)),
                cell(option.help)
            );
        }
    }
    out
}

/// A default as TOML writes it.
pub fn default(default: &OptionDefault) -> String {
    match default {
        OptionDefault::Bool(value) => value.to_string(),
        OptionDefault::Int(value) => value.to_string(),
        OptionDefault::Str(value) | OptionDefault::Regex(value) => string(value),
        OptionDefault::List(values) => {
            let values: Vec<String> = values.iter().map(|value| string(value)).collect();
            format!("[{}]", values.join(", "))
        }
    }
}

fn string(value: &str) -> String {
    if value.contains('\\') && !value.contains(['\'', '\n']) {
        format!("'{value}'")
    } else {
        serde_json::json!(value).to_string()
    }
}

fn mirrors(meta: &RuleMeta) -> String {
    let checkstyle = match (meta.checkstyle, meta.checkstyle_configured) {
        (Some(check), _) => Some(format!("Checkstyle {check}")),
        (None, Some(check)) => Some(format!("Checkstyle {check}, once configured")),
        (None, None) => None,
    };
    let pmd = meta.pmd.map(|rule| format!("PMD {}", rule.name));
    let mirrors: Vec<String> = checkstyle.into_iter().chain(pmd).collect();
    mirrors.join(", ")
}

fn sentence(text: &str) -> String {
    let mut chars = text.chars();
    let first = chars.next().map(|first| first.to_uppercase().to_string());
    first.unwrap_or_default() + chars.as_str()
}

/// Text in a cell of a table.
fn cell(text: &str) -> String {
    text.replace('|', "\\|")
}

fn code(text: &str) -> String {
    let fence = if text.contains('`') { "``" } else { "`" };
    cell(&format!("{fence}{text}{fence}"))
}
