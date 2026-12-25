//! `weavejig rules`.

use anyhow::{Result, bail};
use clap::{Args, ValueEnum};
use weavejig::reference;
use weavejig_linter::{OptionDefault, RuleMeta, all_rules, is_group, mirrors, selects, suggestion};

use super::EXIT_OK;

#[derive(Args)]
pub struct RulesArgs {
    /// Describe these rules, named by their id or by the Checkstyle check or PMD rule they mirror;
    /// or list a group, such as `pmd:errorprone`
    #[arg(value_name = "RULE")]
    rules: Vec<String>,

    #[arg(long, value_enum, default_value = "text", value_name = "FORMAT")]
    output_format: OutputFormat,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum OutputFormat {
    Text,
    Json,
}

pub fn run(args: RulesArgs) -> Result<u8> {
    let mut metas: Vec<&RuleMeta> = Vec::new();
    for name in &args.rules {
        let found = metas.len();
        metas.extend(
            all_rules()
                .iter()
                .map(|r| r.meta())
                .filter(|m| selects(name, m) || mirrors(name, m)),
        );
        if metas.len() == found {
            let hint = match suggestion(name) {
                Some(meant) => format!("did you mean `{meant}`?"),
                None => "`weavejig rules` lists them all".to_string(),
            };
            bail!("no rule is called or mirrors `{name}`; {hint}");
        }
    }
    let describe = args.rules.iter().any(|name| !is_group(name));
    if metas.is_empty() {
        metas = all_rules().iter().map(|rule| rule.meta()).collect();
    }
    super::print(&match args.output_format {
        OutputFormat::Json => {
            let rules: Vec<_> = metas.into_iter().map(json).collect();
            serde_json::to_string_pretty(&rules)? + "\n"
        }
        OutputFormat::Text if describe => {
            let rules: Vec<_> = metas.into_iter().map(description).collect();
            rules.join("\n")
        }
        OutputFormat::Text => list(&metas),
    })?;
    Ok(EXIT_OK)
}

fn list(metas: &[&RuleMeta]) -> String {
    let width = metas.iter().map(|meta| meta.id.len()).max().unwrap_or(0);
    let mut out = String::new();
    for meta in metas {
        let fixable = if meta.fixable { "fix" } else { "   " };
        // Rules that run only when selected are marked.
        let selected = if meta.default { "      " } else { "opt-in" };
        out.push_str(&format!(
            "{:width$}  {fixable}  {selected}  {}\n",
            meta.id, meta.summary
        ));
    }
    out
}

fn description(meta: &RuleMeta) -> String {
    let mut out = format!("{}\n  {}\n\n", meta.id, meta.summary);
    let mut line = |text: &str| out.push_str(&format!("  {text}\n"));
    line(if meta.default {
        "Runs by default."
    } else {
        "Runs when selected."
    });
    if meta.old_java {
        line("Not in the `pmd` groups, as PMD runs it for old versions of Java only.");
    }
    if meta.fixable {
        line("Has fixes.");
    }
    match (meta.checkstyle, meta.checkstyle_configured) {
        (Some(check), _) => line(&format!("Mirrors Checkstyle's {check}.")),
        (None, Some(check)) => line(&format!("Can be configured as Checkstyle's {check}.")),
        (None, None) => {}
    }
    if let Some(rule) = meta.pmd {
        line(&format!("Mirrors PMD's {} ({}).", rule.name, rule.category));
    }
    if !meta.options.is_empty() {
        out.push_str(&format!("\n  Options, under [lint.rules.{}]:\n", meta.id));
        for option in meta.options {
            out.push_str(&format!(
                "    {} = {}\n        {}\n",
                option.name,
                reference::default(&option.default),
                option.help
            ));
        }
    }
    out
}

fn default(default: &OptionDefault) -> serde_json::Value {
    match default {
        OptionDefault::Bool(value) => serde_json::json!(value),
        OptionDefault::Int(value) => serde_json::json!(value),
        OptionDefault::Str(value) | OptionDefault::Regex(value) => serde_json::json!(value),
        OptionDefault::List(values) => serde_json::json!(values),
    }
}

fn json(meta: &RuleMeta) -> serde_json::Value {
    let options: Vec<_> = meta
        .options
        .iter()
        .map(|option| {
            serde_json::json!({
                "name": option.name,
                "type": option.default.type_name(),
                "default": default(&option.default),
                "help": option.help,
            })
        })
        .collect();
    serde_json::json!({
        "id": meta.id,
        "summary": meta.summary,
        "fixable": meta.fixable,
        "default": meta.default,
        "checkstyle": meta.checkstyle_check(),
        "pmd": meta.pmd.map(|rule| rule.name),
        "options": options,
    })
}
