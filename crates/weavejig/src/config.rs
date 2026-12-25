//! `weavejig.toml`: the one configuration file.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use globset::{GlobBuilder, GlobMatcher};
use serde::Deserialize;
use weavejig_formatter::{FormatOptions, Style};
use weavejig_linter::{
    CommentFilter, Covers, Marks, Pattern, RawValue, RuleSet, Selection, SelectionError, Severity,
    is_selector,
};

pub const FILE_NAME: &str = "weavejig.toml";

#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct Config {
    /// Glob patterns, relative to the configuration file, for paths that are
    /// never checked or formatted.
    pub exclude: Vec<String>,
    pub format: FormatConfig,
    pub lint: LintConfig,
}

#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct FormatConfig {
    pub style: StyleName,
}

#[derive(Debug, Default, Clone, Copy, Deserialize, PartialEq, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum StyleName {
    #[default]
    Google,
    Aosp,
}

#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct LintConfig {
    /// Rules to run, or groups of them: `"all"`, `"pmd:errorprone"`. The
    /// default rules when absent.
    pub select: Option<Vec<String>>,
    /// Rules to run as well as those of `select`.
    pub extend_select: Vec<String>,
    /// Rules to skip, applied last.
    pub ignore: Vec<String>,
    /// Rules to skip in the files a glob matches, relative to this file.
    pub per_file_ignores: BTreeMap<String, Vec<String>>,
    /// Rules to skip in the files whose path a regular expression matches.
    pub suppressions: Vec<Suppression>,
    /// The comments that switch rules off in the source. When absent,
    /// `CHECKSTYLE:OFF` up to `CHECKSTYLE:ON` does.
    pub suppression_comments: Option<Vec<SuppressionComment>>,
    /// The severity of the rules that are not given their own: `info`,
    /// `warning` (the default) or `error`.
    pub severity: Option<SeverityName>,
    /// The least severity `check` fails for; `info`, any diagnostic at all,
    /// when absent.
    pub fail_on: Option<SeverityName>,
    /// Options of rules, by rule id and option name.
    pub rules: BTreeMap<String, RuleOptions>,
}

/// The options of a rule: one table, or several to run the rule once with
/// each (`[[lint.rules.regexp-singleline]]`).
#[derive(Debug, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum RuleOptions {
    Once(BTreeMap<String, toml::Value>),
    Each(Vec<BTreeMap<String, toml::Value>>),
}

impl RuleOptions {
    fn tables(&self) -> &[BTreeMap<String, toml::Value>] {
        match self {
            RuleOptions::Once(table) => std::slice::from_ref(table),
            RuleOptions::Each(tables) => tables,
        }
    }
}

/// Rules that are not reported in some files, as Checkstyle's suppression
/// files have it: by a regular expression that is looked for in the file's
/// path.
#[derive(Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Suppression {
    /// Looked for anywhere in the absolute path, which is written with the
    /// platform's separators: `[/\\]` matches either.
    pub files: String,
    /// The rules to skip; `"all"` for every rule.
    pub rules: Vec<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum SeverityName {
    Info,
    Warning,
    Error,
}

impl From<SeverityName> for Severity {
    fn from(name: SeverityName) -> Severity {
        match name {
            SeverityName::Info => Severity::Info,
            SeverityName::Warning => Severity::Warning,
            SeverityName::Error => Severity::Error,
        }
    }
}

/// Comments that switch rules off: from one comment to another (`off` and
/// `on`), or around one comment (`near`). All of them are regular
/// expressions that are looked for in a comment.
#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct SuppressionComment {
    pub off: Option<String>,
    pub on: Option<String>,
    pub near: Option<String>,
    /// With `near`: how many lines after the comment's (`+2`) or before it
    /// (`-1`) are covered as well. The comment's own line when absent.
    pub lines: Option<String>,
    /// The rules covered: a regular expression that must match the whole
    /// of a rule's id, or of the `id` a run of a rule was given. Every rule
    /// when neither this nor `checks` is given.
    pub rules: Option<String>,
    /// The rules covered, as Checkstyle names them: a regular expression
    /// that is looked for in the class name of the check a rule mirrors.
    pub checks: Option<String>,
    /// Only the runs of rules whose `id` this is found in.
    pub ids: Option<String>,
    /// Whether `//` comments count; they do when absent.
    pub line_comments: Option<bool>,
    /// Whether `/* */` comments count; they do when absent.
    pub block_comments: Option<bool>,
    /// Look in every line of the file, not only in its comments.
    #[serde(default)]
    pub text: bool,
}

impl SuppressionComment {
    fn filter(&self) -> Result<CommentFilter> {
        let pattern = |name: &str, text: &str| {
            Pattern::new(text).map_err(|error| {
                anyhow!("invalid `{name}` pattern `{text}` in `suppression-comments`: {error}")
            })
        };
        let marks = match (&self.off, &self.on, &self.near) {
            (Some(off), Some(on), None) => {
                if self.lines.is_some() {
                    bail!("`lines` in `suppression-comments` goes with `near`");
                }
                Marks::Pair {
                    off: pattern("off", off)?,
                    on: pattern("on", on)?,
                }
            }
            (None, None, Some(near)) => Marks::Near {
                comment: pattern("near", near)?,
                lines: self.lines.clone().unwrap_or_else(|| "0".to_string()),
            },
            _ => bail!("an entry of `suppression-comments` needs `off` and `on`, or `near`"),
        };
        let covers = match (&self.rules, &self.checks) {
            (Some(_), Some(_)) => {
                bail!("an entry of `suppression-comments` takes `rules` or `checks`, not both")
            }
            (None, Some(checks)) => Covers::Checks(checks.clone()),
            (Some(rules), None) => Covers::Rules(rules.clone()),
            (None, None) => Covers::Rules(".*".to_string()),
        };
        Ok(CommentFilter {
            marks,
            covers,
            ids: self.ids.clone(),
            line_comments: self.line_comments.unwrap_or(true),
            block_comments: self.block_comments.unwrap_or(true),
            text: self.text,
        })
    }
}

/// What the command line says about rule selection. Each part replaces the
/// configuration file's when given, and `select` replaces the file's
/// `extend-select` as well.
#[derive(Debug, Default)]
pub struct SelectionOverrides<'a> {
    pub select: &'a [String],
    pub extend_select: &'a [String],
    pub ignore: &'a [String],
}

/// The rules to skip in files matching a glob or a regular expression.
pub struct PerFileIgnores {
    entries: Vec<(GlobMatcher, Vec<String>)>,
    suppressions: Vec<(Pattern, Vec<String>)>,
    root: PathBuf,
}

impl PerFileIgnores {
    /// The rules to skip for `path`, which is relative to the current
    /// directory or absolute.
    pub fn for_path(&self, path: &Path) -> Vec<String> {
        if self.entries.is_empty() && self.suppressions.is_empty() {
            return Vec::new();
        }
        let absolute = crate::files::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        let relative = absolute.strip_prefix(&self.root).unwrap_or(&absolute);
        let whole = absolute.to_string_lossy();
        self.entries
            .iter()
            .filter(|(glob, _)| glob.is_match(relative))
            .map(|(_, rules)| rules)
            .chain(
                self.suppressions
                    .iter()
                    .filter(|(files, _)| files.is_match(&whole))
                    .map(|(_, rules)| rules),
            )
            .flat_map(|rules| rules.iter().cloned())
            .collect()
    }
}

/// A TOML value as a rule option.
fn raw_value(value: &toml::Value) -> Option<RawValue> {
    let scalar = |value: &toml::Value| match value {
        toml::Value::String(text) => Some(text.clone()),
        // Numbers in a list of strings, as in `ignore-numbers = [0, 1]`.
        toml::Value::Integer(number) => Some(number.to_string()),
        toml::Value::Float(number) => Some(number.to_string()),
        _ => None,
    };
    match value {
        toml::Value::Boolean(value) => Some(RawValue::Bool(*value)),
        toml::Value::Integer(value) => Some(RawValue::Int(*value)),
        toml::Value::String(value) => Some(RawValue::Str(value.clone())),
        toml::Value::Array(values) => values
            .iter()
            .map(scalar)
            .collect::<Option<_>>()
            .map(RawValue::List),
        _ => None,
    }
}

/// A loaded configuration and the directory its relative paths resolve from.
#[derive(Debug)]
pub struct Loaded {
    pub config: Config,
    pub root: PathBuf,
}

impl Config {
    pub fn parse(text: &str) -> Result<Config> {
        Ok(toml::from_str(text)?)
    }

    pub fn format_options(&self, style: Option<StyleName>) -> FormatOptions {
        let style = match style.unwrap_or(self.format.style) {
            StyleName::Google => Style::Google,
            StyleName::Aosp => Style::Aosp,
        };
        FormatOptions { style }
    }

    /// The enabled rules with their options. Command-line selections
    /// replace the file's.
    pub fn rules(&self, overrides: &SelectionOverrides<'_>) -> Result<RuleSet> {
        let or_file = |given: &[String], file: &[String]| {
            if given.is_empty() {
                file.to_vec()
            } else {
                given.to_vec()
            }
        };
        // What is skipped is a rule, or one run of a rule by its `id`.
        let ids = self.ids();
        let (by_id, by_rule): (Vec<String>, Vec<String>) =
            or_file(overrides.ignore, &self.lint.ignore)
                .into_iter()
                .partition(|name| ids.contains(&name.as_str()));
        let selection = Selection {
            select: if overrides.select.is_empty() {
                self.lint.select.clone()
            } else {
                Some(overrides.select.to_vec())
            },
            // `--select` means these rules and no others, so it replaces
            // the file's `extend-select` too.
            extend_select: if overrides.select.is_empty() {
                or_file(overrides.extend_select, &self.lint.extend_select)
            } else {
                overrides.extend_select.to_vec()
            },
            ignore: by_rule,
        };
        let mut rules = RuleSet::new(&selection)?;
        for (rule, options) in &self.lint.rules {
            for (index, table) in options.tables().iter().enumerate() {
                let mut values = Vec::new();
                for (option, value) in table {
                    let Some(value) = raw_value(value) else {
                        bail!(
                            "option `{option}` of rule `{rule}` must be a boolean, an integer, a string or a list of strings"
                        );
                    };
                    values.push((option.clone(), value));
                }
                // The first table is the rule's own options; each further
                // one runs the rule again.
                if index == 0 {
                    for (option, value) in values {
                        rules.set_option(rule, &option, value)?;
                    }
                } else {
                    rules.add_instance(rule, values)?;
                }
            }
        }
        if !by_id.is_empty() {
            rules = rules.without(&by_id);
        }
        if let Some(severity) = self.lint.severity {
            rules = rules.with_severity(severity.into());
        }
        if let Some(comments) = &self.lint.suppression_comments {
            let filters = comments
                .iter()
                .map(SuppressionComment::filter)
                .collect::<Result<_>>()?;
            rules = rules.with_comment_filters(filters);
        }
        Ok(rules)
    }

    /// The least severity that makes `check` fail.
    pub fn fail_on(&self) -> Severity {
        self.lint.fail_on.map_or(Severity::Info, Severity::from)
    }

    /// The `id`s the configuration gives to runs of rules.
    fn ids(&self) -> Vec<&str> {
        self.lint
            .rules
            .values()
            .flat_map(|options| options.tables())
            .filter_map(|table| table.get("id"))
            .filter_map(toml::Value::as_str)
            .collect()
    }

    /// The per-file ignores, with globs relative to `root`, and the
    /// suppressions.
    pub fn per_file_ignores(&self, root: &Path) -> Result<PerFileIgnores> {
        let ids = self.ids();
        let known = |rules: &[String], place: &str| -> Result<()> {
            if let Some(unknown) = rules
                .iter()
                .find(|rule| !is_selector(rule) && !ids.contains(&rule.as_str()))
            {
                let error = SelectionError::UnknownRule(unknown.clone());
                bail!("`{place}`: {error}");
            }
            Ok(())
        };
        let mut suppressions = Vec::new();
        for suppression in &self.lint.suppressions {
            known(&suppression.rules, "suppressions")?;
            let files = Pattern::new(&suppression.files).map_err(|error| {
                anyhow!(
                    "invalid `files` pattern `{}` in `suppressions`: {error}",
                    suppression.files
                )
            })?;
            suppressions.push((files, suppression.rules.clone()));
        }
        let mut entries = Vec::new();
        for (pattern, rules) in &self.lint.per_file_ignores {
            known(rules, "per-file-ignores")?;
            // As in `.gitignore`: `*` stays within a directory, `**` does not.
            let glob = GlobBuilder::new(pattern)
                .literal_separator(true)
                .build()
                .with_context(|| format!("invalid `per-file-ignores` pattern `{pattern}`"))?;
            entries.push((glob.compile_matcher(), rules.clone()));
        }
        // With `..` resolved, as the files' paths are, so that the two can
        // be compared.
        let root = crate::files::absolute(root).unwrap_or_else(|_| root.to_path_buf());
        Ok(PerFileIgnores {
            entries,
            suppressions,
            root,
        })
    }
}

/// The configuration file that applies in `start`: the nearest in it or above.
pub fn find(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .map(|dir| dir.join(FILE_NAME))
        .find(|path| path.is_file())
}

/// Loads `explicit` if given; otherwise the nearest `weavejig.toml` in
/// `start` or a directory above it; otherwise the defaults.
pub fn load(explicit: Option<&Path>, start: &Path) -> Result<Loaded> {
    let path = match explicit {
        Some(path) => Some(path.to_path_buf()),
        None => find(start),
    };
    let Some(path) = path else {
        return Ok(Loaded {
            config: Config::default(),
            root: start.to_path_buf(),
        });
    };
    let text = fs::read_to_string(&path)
        .with_context(|| format!("cannot read configuration file {}", path.display()))?;
    let config = Config::parse(&text)
        .with_context(|| format!("invalid configuration file {}", path.display()))?;
    let root = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => PathBuf::from("."),
    };
    Ok(Loaded { config, root })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_file_is_the_default() {
        assert_eq!(Config::parse("").unwrap(), Config::default());
    }

    #[test]
    fn full_file() {
        let config = Config::parse(
            r#"
            exclude = ["**/generated/**"]

            [format]
            style = "aosp"

            [lint]
            select = ["upper-ell", "need-braces"]
            ignore = ["need-braces"]
            "#,
        )
        .unwrap();
        assert_eq!(config.exclude, ["**/generated/**"]);
        assert_eq!(config.format_options(None).style, Style::Aosp);
        assert_eq!(
            config.format_options(Some(StyleName::Google)).style,
            Style::Google
        );
        let ids = |overrides: &SelectionOverrides<'_>| -> Vec<&'static str> {
            let rules = config.rules(overrides).unwrap();
            rules.iter().map(|r| r.meta().id).collect()
        };
        assert_eq!(ids(&SelectionOverrides::default()), ["upper-ell"]);
        // The command line replaces the file's selection.
        let overrides = SelectionOverrides {
            select: &["need-braces".to_string()],
            ignore: &["upper-ell".to_string()],
            ..SelectionOverrides::default()
        };
        assert_eq!(ids(&overrides), ["need-braces"]);
    }

    #[test]
    fn selection_extends_the_defaults() {
        let defaults = Config::default()
            .rules(&SelectionOverrides::default())
            .unwrap();
        assert!(defaults.meta("need-braces").is_some());
        // Opt-in rules are not in the default set.
        assert!(defaults.meta("magic-number").is_none());

        let config = Config::parse("[lint]\nextend-select = [\"magic-number\"]").unwrap();
        let extended = config.rules(&SelectionOverrides::default()).unwrap();
        assert_eq!(extended.len(), defaults.len() + 1);
        assert!(extended.meta("magic-number").is_some());

        // `--select` runs only what it names: the file's `extend-select`
        // goes with the file's `select`.
        let only = |overrides: &SelectionOverrides<'_>| -> Vec<&'static str> {
            let rules = config.rules(overrides).unwrap();
            rules.iter().map(|rule| rule.meta().id).collect()
        };
        let select = ["upper-ell".to_string()];
        let extend = ["need-braces".to_string()];
        assert_eq!(
            only(&SelectionOverrides {
                select: &select,
                ..SelectionOverrides::default()
            }),
            ["upper-ell"]
        );
        assert_eq!(
            only(&SelectionOverrides {
                select: &select,
                extend_select: &extend,
                ..SelectionOverrides::default()
            }),
            ["need-braces", "upper-ell"]
        );

        let config =
            Config::parse("[lint]\nselect = [\"all\"]\nignore = [\"magic-number\"]").unwrap();
        let all = config.rules(&SelectionOverrides::default()).unwrap();
        assert_eq!(all.len(), weavejig_linter::all_rules().len() - 1);
    }

    #[test]
    fn rule_options() {
        let config = Config::parse(
            r#"
            [lint]
            select = ["line-length", "magic-number"]

            [lint.rules.line-length]
            max = 120

            [lint.rules.magic-number]
            ignore-numbers = [0, 1, "0x10"]
            ignore-hash-code-method = true
            "#,
        )
        .unwrap();
        let rules = config.rules(&SelectionOverrides::default()).unwrap();
        let long = format!(
            "class A {{\n  // {}\n  int n = 16;\n  int m = 7;\n}}\n",
            "x".repeat(110)
        );
        let lines: Vec<_> = weavejig_linter::lint(&long, &rules)
            .iter()
            .map(|d| d.rule)
            .collect();
        // 115 columns fit in 120, and 16 is ignored as `0x10`.
        assert_eq!(lines, ["magic-number"]);

        let bad = |text: &str| {
            let config = Config::parse(text).unwrap();
            format!(
                "{:#}",
                config.rules(&SelectionOverrides::default()).unwrap_err()
            )
        };
        assert!(bad("[lint.rules.line-length]\nmaxx = 1").contains("has no option `maxx`"));
        assert!(bad("[lint.rules.line-length]\nmax = \"wide\"").contains("must be an integer"));
        assert!(bad("[lint.rules.no-such-rule]\nmax = 1").contains("unknown lint rule"));
        assert!(bad("[lint.rules.todo-comment]\nformat = \"(\"").contains("regular expression"));
    }

    #[test]
    fn per_file_ignores() {
        let config = Config::parse(
            "[lint.per-file-ignores]\n\"**/test/**\" = [\"magic-number\"]\n\"*.java\" = [\"all\"]",
        )
        .unwrap();
        let ignores = config.per_file_ignores(Path::new("/repo")).unwrap();
        assert_eq!(
            ignores.for_path(Path::new("/repo/src/test/java/FooTest.java")),
            ["magic-number"]
        );
        assert_eq!(ignores.for_path(Path::new("/repo/Top.java")), ["all"]);
        assert!(
            ignores
                .for_path(Path::new("/repo/src/main/Foo.java"))
                .is_empty()
        );

        // `..` in the root or in a path does not stop a glob from matching.
        let ignores = config.per_file_ignores(Path::new("/repo/sub/..")).unwrap();
        assert_eq!(
            ignores.for_path(Path::new("/repo/src/test/java/FooTest.java")),
            ["magic-number"]
        );
        assert_eq!(
            ignores.for_path(Path::new("/repo/sub/../Top.java")),
            ["all"]
        );

        let config = Config::parse("[lint.per-file-ignores]\n\"**\" = [\"nope\"]").unwrap();
        assert!(config.per_file_ignores(Path::new(".")).is_err());
    }

    #[test]
    fn a_rule_can_run_several_times() {
        let config = Config::parse(
            r#"
            [lint]
            select = ["regexp-singleline"]

            [[lint.rules.regexp-singleline]]
            format = "foo"
            message = "no foo"

            [[lint.rules.regexp-singleline]]
            format = "bar"
            "#,
        )
        .unwrap();
        let rules = config.rules(&SelectionOverrides::default()).unwrap();
        assert_eq!(rules.len(), 2);
        let source = "class A {} // foo\n// bar\n// baz\n";
        let found: Vec<_> = weavejig_linter::lint(source, &rules)
            .iter()
            .map(|d| (d.rule, d.message.clone()))
            .collect();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0], ("regexp-singleline", "no foo".to_string()));
        assert!(found[1].1.contains("`bar`"));

        // Further tables of a rule that is not selected are checked, and
        // then left out.
        let config = Config::parse(
            "[lint]\nselect = [\"upper-ell\"]\n[[lint.rules.todo-comment]]\n[[lint.rules.todo-comment]]\nformat = \"FIXME\"",
        )
        .unwrap();
        assert_eq!(
            config.rules(&SelectionOverrides::default()).unwrap().len(),
            1
        );
        let config =
            Config::parse("[[lint.rules.todo-comment]]\n[[lint.rules.todo-comment]]\nnope = 1")
                .unwrap();
        assert!(config.rules(&SelectionOverrides::default()).is_err());
    }

    #[test]
    fn suppressions() {
        let config = Config::parse(
            r#"
            [[lint.suppressions]]
            files = '[/\\]test[/\\]'
            rules = ["magic-number"]

            [[lint.suppressions]]
            files = 'Generated\w*\.java$'
            rules = ["all"]
            "#,
        )
        .unwrap();
        let ignores = config.per_file_ignores(Path::new("/repo")).unwrap();
        assert_eq!(
            ignores.for_path(Path::new("/repo/src/test/java/FooTest.java")),
            ["magic-number"]
        );
        assert_eq!(
            ignores.for_path(Path::new("/repo/src/main/GeneratedFoo.java")),
            ["all"]
        );
        assert!(
            ignores
                .for_path(Path::new("/repo/src/main/Foo.java"))
                .is_empty()
        );

        let bad = |text: &str| {
            Config::parse(text)
                .unwrap()
                .per_file_ignores(Path::new("."))
                .is_err()
        };
        assert!(bad("[[lint.suppressions]]\nfiles = '('\nrules = []"));
        assert!(bad(
            "[[lint.suppressions]]\nfiles = 'x'\nrules = [\"nope\"]"
        ));
    }

    #[test]
    fn mistakes_are_reported() {
        assert!(Config::parse("[lint]\nselcet = []").is_err());
        assert!(Config::parse("[format]\nstyle = \"sun\"").is_err());
        let config = Config::parse("[lint]\nselect = [\"no-such-rule\"]").unwrap();
        assert!(config.rules(&SelectionOverrides::default()).is_err());
    }
}
