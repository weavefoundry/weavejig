//! `weavejig migrate`: turning the configuration of Checkstyle and PMD into
//! a `weavejig.toml`.
//!
//! A Checkstyle configuration is a tree of modules with properties. Each
//! module that names a check WeaveJig has a rule for becomes a selected
//! rule, and its properties the rule's options. Checks about layout are
//! left to the formatter. A suppressions file becomes `[[lint.suppressions]]`
//! entries. Whatever has no counterpart is listed in the notes, so that
//! nothing is dropped silently.
//!
//! A PMD ruleset is a list of references to rules, or to whole categories
//! of them. Each rule WeaveJig mirrors is selected, and its properties
//! become the rule's options: a property is the option of the same name in
//! kebab case, unless the tables below say otherwise. Three things differ
//! from Checkstyle. PMD requires a pattern to match the whole of a name,
//! so patterns are anchored. Where a rule mirrors a Checkstyle check too
//! and has that check's defaults, PMD's defaults are written out. And a
//! rule that is referred to twice is configured by the later reference
//! alone, as it is in PMD. Rules that need the types of the program are
//! listed apart from rules that are merely not written yet.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use regex::Regex;
use roxmltree::{Document, Node, ParsingOptions};
use weavejig_linter::{
    CHECKSTYLE_LAYOUT_CHECKS, OptionDefault, PMD_NEAR_RULES, PMD_TYPE_RULES, RuleMeta, all_rules,
};

/// The result of a migration.
#[derive(Debug, Default, PartialEq)]
pub struct Migration {
    /// The text of a `weavejig.toml`.
    pub toml: String,
    /// What could not be carried over, and what to know about what was.
    pub notes: Vec<String>,
    /// The checks and rules of the input that WeaveJig has no rule for,
    /// sorted. They are in the notes too.
    pub without_rule: Vec<String>,
}

/// A value of an option, as it is written in TOML.
#[derive(Debug, Clone, PartialEq)]
enum Value {
    Bool(bool),
    Int(i64),
    Str(String),
    List(Vec<String>),
}

/// The options of one run of a rule, in the order they were given.
type Instance = Vec<(&'static str, Value)>;

#[derive(Debug, Default)]
struct Plan {
    /// By rule id: the options of each time the rule runs.
    rules: BTreeMap<&'static str, Vec<Instance>>,
    /// The `id` a configuration gave a module, and the rule that module is.
    /// Only modules that were converted are here.
    ids: Vec<(String, &'static str)>,
    /// The `tabWidth` of the `Checker` being converted, which its file
    /// checks such as `LineLength` measure with.
    tab_width: Option<i64>,
    suppressions: Vec<(String, Vec<String>)>,
    /// Suppressions files to read once every module has been seen, since
    /// they may name modules by `id`.
    suppression_files: Vec<String>,
    layout: BTreeSet<String>,
    no_rule: BTreeSet<String>,
    /// The PMD rules converted so far, each with the options it was given.
    pmd: Vec<(String, Instance)>,
    /// Rules of PMD that cannot be had without the types of the program.
    needs_types: BTreeSet<String>,
    notes: Vec<String>,
    messages: bool,
    severities: bool,
}

impl Plan {
    fn note(&mut self, note: impl Into<String>) {
        let note = note.into();
        if !self.notes.contains(&note) {
            self.notes.push(note);
        }
    }
}

/// Reads a file that a configuration refers to. `None` if it cannot be
/// read.
pub type ReadFile<'a> = &'a dyn Fn(&Path) -> Option<String>;

/// Converts configuration files of Checkstyle and PMD, each given with its
/// path, into one `weavejig.toml`.
pub fn migrate(inputs: &[(PathBuf, String)], read: ReadFile<'_>) -> Result<Migration> {
    let mut plan = Plan::default();
    for (path, text) in inputs {
        let options = ParsingOptions {
            allow_dtd: true,
            ..ParsingOptions::default()
        };
        let document = Document::parse_with_options(text, options)
            .with_context(|| format!("{} is not well-formed XML", path.display()))?;
        let root = document.root_element();
        match root.tag_name().name() {
            "module" => {
                checkstyle_module(root, path, &mut plan);
                for file in std::mem::take(&mut plan.suppression_files) {
                    suppressions_file(&file, path, read, &mut plan);
                }
            }
            "ruleset" => pmd_ruleset(root, &mut plan),
            "suppressions" => bail!(
                "{} is a Checkstyle suppressions file; pass the configuration that refers to it",
                path.display()
            ),
            other => bail!(
                "{} is neither a Checkstyle configuration nor a PMD ruleset: its root element is `{other}`",
                path.display()
            ),
        }
    }
    Ok(render(inputs, plan))
}

// --- Checkstyle ---------------------------------------------------------------

/// A module's name without its package and the `Check` suffix:
/// `com.puppycrawl.tools.checkstyle.checks.regexp.RegexpSinglelineJavaCheck`
/// is `RegexpSinglelineJava`.
fn check_name(module: Node<'_, '_>) -> String {
    let name = module.attribute("name").unwrap_or_default();
    let name = name.rsplit('.').next().unwrap_or(name);
    name.strip_suffix("Check").unwrap_or(name).to_string()
}

fn rule_for_check(check: &str) -> Option<&'static RuleMeta> {
    all_rules()
        .iter()
        .map(|rule| rule.meta())
        .find(|meta| meta.checkstyle == Some(check))
}

/// The properties of a module, with `${config_loc}` replaced by the
/// directory of the configuration file, and any other `${...}` by the
/// property's `default`, if it has one.
fn properties(module: Node<'_, '_>, path: &Path, plan: &mut Plan) -> Vec<(String, String)> {
    let config_loc = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .display()
        .to_string();
    let mut found = Vec::new();
    for property in module
        .children()
        .filter(|child| child.has_tag_name("property"))
    {
        let (Some(name), Some(value)) = (property.attribute("name"), property.attribute("value"))
        else {
            continue;
        };
        let mut value = value.replace("${config_loc}", &config_loc);
        if value.contains("${") {
            match property.attribute("default") {
                Some(default) => value = default.to_string(),
                None => plan.note(format!(
                    "`{}` of `{}` is `{value}`, which depends on a property that is set where Checkstyle is run; it was taken as written",
                    name,
                    check_name(module)
                )),
            }
        }
        found.push((name.to_string(), value));
    }
    found
}

fn checkstyle_module(module: Node<'_, '_>, path: &Path, plan: &mut Plan) {
    let name = check_name(module);
    let children = || {
        module
            .children()
            .filter(|child| child.has_tag_name("module"))
    };
    match name.as_str() {
        "Checker" | "TreeWalker" => {
            // The properties are read before the modules inside, which
            // some of them apply to.
            let outer_tab_width = plan.tab_width;
            for (property, value) in properties(module, path, plan) {
                match property.as_str() {
                    "severity" if value.eq_ignore_ascii_case("ignore") => plan.note(format!(
                        "`{name}` has severity `ignore`, which switches its checks off unless they say otherwise; they were converted all the same"
                    )),
                    "severity" => {}
                    // `LineLength` is a file check under `Checker`, and
                    // measures with its tab width.
                    "tabWidth" if name == "Checker" => match value.trim().parse() {
                        Ok(width) => plan.tab_width = Some(width),
                        Err(_) => plan.note(format!(
                            "the value `{value}` of `Checker.tabWidth` is not a number; it was left out"
                        )),
                    },
                    _ => plan.note(format!(
                        "the property `{property}` of `{name}` (`{value}`) has no counterpart; it was left out"
                    )),
                }
            }
            for child in children() {
                checkstyle_module(child, path, plan);
            }
            plan.tab_width = outer_tab_width;
        }
        // What WeaveJig does without being told: `@SuppressWarnings` and
        // `CHECKSTYLE:OFF` comments.
        "SuppressWarningsFilter" | "SuppressWarningsHolder" | "SuppressionCommentFilter" => {
            if !properties(module, path, plan).is_empty() {
                plan.note(format!(
                    "`{name}` is built in, but without its properties: only `@SuppressWarnings` and `CHECKSTYLE:OFF` / `CHECKSTYLE:ON` comments suppress"
                ));
            }
        }
        "SuppressionFilter" => {
            let file = properties(module, path, plan)
                .into_iter()
                .find(|(name, _)| name == "file");
            if let Some((_, file)) = file {
                plan.suppression_files.push(file);
            }
        }
        "BeforeExecutionExclusionFileFilter" => {
            for (property, value) in properties(module, path, plan) {
                if property == "fileNamePattern" && usable_regex(&value, "fileNamePattern", plan) {
                    plan.suppressions.push((value, vec!["all".to_string()]));
                }
            }
        }
        _ if name.ends_with("Filter") => plan.note(format!(
            "`{name}` has no counterpart; what it suppresses will be reported"
        )),
        _ if CHECKSTYLE_LAYOUT_CHECKS.contains(&name.as_str()) => {
            plan.layout.insert(name);
        }
        _ => match rule_for_check(&name) {
            Some(meta) => check(module, meta, path, plan),
            None => {
                plan.no_rule.insert(name);
            }
        },
    }
}

/// `fooBar` as `foo-bar`.
fn kebab(camel: &str) -> String {
    let mut out = String::new();
    for c in camel.chars() {
        if c.is_ascii_uppercase() {
            if !out.is_empty() {
                out.push('-');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// Properties whose option has another name than the property's in kebab
/// case.
const ALIASES: [(&str, &str, &str); 2] = [
    ("IllegalImport", "illegalPkgs", "packages"),
    ("IllegalImport", "illegalClasses", "classes"),
];

/// Options that are regular expressions which Checkstyle requires to match
/// the whole of a name, where WeaveJig looks for a match anywhere.
const WHOLE_MATCH: [(&str, &str); 2] = [
    ("javadoc-variable", "ignore-name-pattern"),
    ("missing-javadoc-method", "ignore-method-names-regex"),
];

/// Where a rule's default is deliberately not the check's: what the check
/// has when the configuration says nothing.
const CHECKSTYLE_DEFAULTS: [(&str, &str, i64); 1] = [("line-length", "max", 80)];

/// Checkstyle's names for kinds of tokens, as the options that take them
/// call them.
fn token_name(rule: &str, option: &str, token: &str) -> Option<&'static str> {
    Some(match (rule, option, token) {
        ("atclause-order", "target", "CLASS_DEF") => "class",
        ("atclause-order", "target", "INTERFACE_DEF") => "interface",
        ("atclause-order", "target", "ENUM_DEF") => "enum",
        ("atclause-order", "target", "RECORD_DEF") => "record",
        ("atclause-order", "target", "ANNOTATION_DEF") => "annotation",
        ("atclause-order", "target", "METHOD_DEF") => "method",
        ("atclause-order", "target", "CTOR_DEF" | "COMPACT_CTOR_DEF") => "constructor",
        ("atclause-order", "target", "VARIABLE_DEF") => "field",
        ("atclause-order", "target", "ENUM_CONSTANT_DEF") => "enum-constant",
        ("atclause-order", "target", "ANNOTATION_FIELD_DEF") => "annotation-element",
        ("atclause-order", "target", "PACKAGE_DEF") => "package",
        ("illegal-token-text", "tokens", "STRING_LITERAL") => "string-literal",
        ("illegal-token-text", "tokens", "CHAR_LITERAL") => "char-literal",
        ("illegal-token-text", "tokens", "TEXT_BLOCK_CONTENT") => "text-block",
        ("illegal-token-text", "tokens", "NUM_INT") => "int-literal",
        ("illegal-token-text", "tokens", "NUM_LONG") => "long-literal",
        ("illegal-token-text", "tokens", "NUM_FLOAT") => "float-literal",
        ("illegal-token-text", "tokens", "NUM_DOUBLE") => "double-literal",
        ("illegal-token-text", "tokens", "IDENT") => "identifier",
        ("illegal-token-text", "tokens", "COMMENT_CONTENT") => "comment",
        ("cyclomatic-complexity", "tokens", "LITERAL_WHILE") => "while",
        ("cyclomatic-complexity", "tokens", "LITERAL_DO") => "do",
        ("cyclomatic-complexity", "tokens", "LITERAL_FOR") => "for",
        ("cyclomatic-complexity", "tokens", "LITERAL_IF") => "if",
        ("cyclomatic-complexity", "tokens", "LITERAL_SWITCH") => "switch",
        ("cyclomatic-complexity", "tokens", "LITERAL_CASE") => "case",
        ("cyclomatic-complexity", "tokens", "LITERAL_CATCH") => "catch",
        ("cyclomatic-complexity", "tokens", "QUESTION") => "conditional",
        ("cyclomatic-complexity", "tokens", "LAND") => "and",
        ("cyclomatic-complexity", "tokens", "LOR") => "or",
        ("cyclomatic-complexity", "tokens", "LITERAL_WHEN") => "when",
        ("illegal-type", "member-modifiers", "LITERAL_PUBLIC") => "public",
        ("illegal-type", "member-modifiers", "LITERAL_PROTECTED") => "protected",
        ("illegal-type", "member-modifiers", "LITERAL_PRIVATE") => "private",
        ("illegal-type", "member-modifiers", "LITERAL_STATIC") => "static",
        ("illegal-type", "member-modifiers", "FINAL") => "final",
        ("illegal-type", "member-modifiers", "ABSTRACT") => "abstract",
        _ => return None,
    })
}

/// Whether an option takes Checkstyle token names.
fn takes_tokens(rule: &str, option: &str) -> bool {
    matches!(
        (rule, option),
        ("atclause-order", "target")
            | ("illegal-token-text", "tokens")
            | ("cyclomatic-complexity", "tokens")
            | ("illegal-type", "member-modifiers")
    )
}

/// Whether a pattern written for Java can be used as it is. Rust's regular
/// expressions have no look-around and no backreferences.
fn usable_regex(pattern: &str, what: &str, plan: &mut Plan) -> bool {
    match Regex::new(pattern) {
        Ok(_) => true,
        Err(_) => {
            plan.note(format!(
                "the pattern `{pattern}` of `{what}` uses syntax WeaveJig's regular expressions do not have (look-around or backreferences, most likely); it was left out"
            ));
            false
        }
    }
}

fn list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect()
}

/// A module that names a check with a rule: selects the rule, and turns
/// the module's properties into the rule's options.
fn check(module: Node<'_, '_>, meta: &'static RuleMeta, path: &Path, plan: &mut Plan) {
    let check = check_name(module);
    let mut instance: Instance = Vec::new();
    // Recorded only once the module is converted, so that a suppression
    // by `id` of a module that was left out does not suppress the rule.
    let mut id = None;
    if module.children().any(|child| child.has_tag_name("message")) {
        plan.messages = true;
    }
    for (property, value) in properties(module, path, plan) {
        match property.as_str() {
            "severity" if value.eq_ignore_ascii_case("ignore") => {
                plan.note(format!(
                    "`{check}` has severity `ignore`, which switches it off; it was left out"
                ));
                return;
            }
            "severity" => {
                plan.severities = true;
                continue;
            }
            "id" => {
                id = Some(value);
                continue;
            }
            // A file check's extensions; WeaveJig checks Java files only.
            "fileExtensions" => continue,
            _ => {}
        }
        let name = ALIASES
            .iter()
            .find(|(of, from, _)| *of == check && *from == property)
            .map_or_else(|| kebab(&property), |(_, _, to)| (*to).to_string());
        let Some(spec) = meta.options.iter().find(|spec| spec.name == name) else {
            plan.note(match property.as_str() {
                "tokens" | "javadocTokens" => format!(
                    "`{check}` is limited to some kinds of token (`{value}`); `{}` checks all the kinds it knows",
                    meta.id
                ),
                _ => format!(
                    "`{}` has no option for the property `{property}` of `{check}` (`{value}`)",
                    meta.id
                ),
            });
            continue;
        };
        let converted = match spec.default {
            OptionDefault::Bool(_) => match value.trim() {
                "true" => Some(Value::Bool(true)),
                "false" => Some(Value::Bool(false)),
                _ => None,
            },
            OptionDefault::Int(_) => value.trim().parse().ok().map(Value::Int),
            OptionDefault::Regex(_) => {
                let whole = WHOLE_MATCH.contains(&(meta.id, spec.name));
                let pattern = if whole && !value.is_empty() {
                    format!("^(?:{value})$")
                } else {
                    value.clone()
                };
                // Without its pattern the check would look for something
                // else than was meant; better not to run it.
                if Regex::new(&pattern).is_err() {
                    plan.note(format!(
                        "the pattern `{pattern}` of `{check}.{property}` uses syntax WeaveJig's regular expressions do not have (look-around or backreferences, most likely); the check was left out"
                    ));
                    return;
                }
                Some(Value::Str(pattern))
            }
            OptionDefault::Str(_) => Some(Value::Str(match (meta.id, spec.name) {
                // Names that Checkstyle writes as constants.
                ("javadoc-content-location", "location") | ("empty-block", "option") => {
                    value.trim().to_ascii_lowercase().replace('_', "-")
                }
                (_, "scope" | "exclude-scope") => value.trim().to_ascii_lowercase(),
                _ => value.clone(),
            })),
            OptionDefault::List(_) if takes_tokens(meta.id, spec.name) => {
                let mut names = Vec::new();
                for token in list(&value) {
                    match token_name(meta.id, spec.name, &token) {
                        Some(name) if !names.iter().any(|known| known == name) => {
                            names.push(name.to_string());
                        }
                        Some(_) => {}
                        None => plan.note(format!(
                            "`{}` does not know the token `{token}` of `{check}.{property}`",
                            meta.id
                        )),
                    }
                }
                Some(Value::List(names))
            }
            OptionDefault::List(_) => Some(Value::List(list(&value))),
        };
        match converted {
            Some(converted) => instance.push((spec.name, converted)),
            None => plan.note(format!(
                "the value `{value}` of `{check}.{property}` is not what `{}` takes for `{}`",
                meta.id, spec.name
            )),
        }
    }
    for (rule, option, value) in CHECKSTYLE_DEFAULTS {
        if rule == meta.id && !instance.iter().any(|(name, _)| *name == option) {
            instance.push((option, Value::Int(value)));
        }
    }
    if let Some(width) = plan.tab_width
        && meta.options.iter().any(|spec| spec.name == "tab-width")
        && !instance.iter().any(|(name, _)| *name == "tab-width")
    {
        instance.push(("tab-width", Value::Int(width)));
    }
    // A check that is configured twice the same way is one rule.
    let instances = plan.rules.entry(meta.id).or_default();
    if !instances.contains(&instance) {
        instances.push(instance);
    }
    if let Some(id) = id {
        plan.ids.push((id, meta.id));
    }
}

/// Reads the suppressions file a `SuppressionFilter` names.
fn suppressions_file(file: &str, path: &Path, read: ReadFile<'_>, plan: &mut Plan) {
    // As written, which is relative to where Checkstyle runs, or next to
    // the configuration.
    let beside = path.parent().map(|dir| dir.join(file));
    let Some(text) = read(Path::new(file)).or_else(|| beside.and_then(|path| read(&path))) else {
        plan.note(format!(
            "the suppressions file `{file}` could not be read; its suppressions are missing"
        ));
        return;
    };
    let options = ParsingOptions {
        allow_dtd: true,
        ..ParsingOptions::default()
    };
    let Ok(document) = Document::parse_with_options(&text, options) else {
        plan.note(format!(
            "the suppressions file `{file}` is not well-formed XML; its suppressions are missing"
        ));
        return;
    };
    for suppress in document
        .root_element()
        .children()
        .filter(|child| child.has_tag_name("suppress"))
    {
        let files = suppress.attribute("files").unwrap_or(".*");
        let what = suppress
            .attribute("checks")
            .or(suppress.attribute("id"))
            .unwrap_or("?");
        // A range of lines that takes in any file is no limit at all.
        let whole_file = suppress.attribute("columns").is_none()
            && suppress
                .attribute("lines")
                .is_none_or(|lines| match lines.trim().split_once('-') {
                    Some((from, to)) => {
                        from.trim().parse::<u32>().is_ok_and(|from| from <= 1)
                            && to.trim().parse::<u32>().is_ok_and(|to| to >= 9999)
                    }
                    None => false,
                });
        if !whole_file {
            plan.note(format!(
                "the suppression of `{what}` in `{files}` is for some lines only, which has no counterpart; it was left out"
            ));
            continue;
        }
        if suppress.attribute("message").is_some() || suppress.attribute("query").is_some() {
            plan.note(format!(
                "the suppression of `{what}` in `{files}` is by message or XPath query, which has no counterpart; it was left out"
            ));
            continue;
        }
        if !usable_regex(files, "a suppression's `files`", plan) {
            continue;
        }
        let mirrored: Vec<&'static str> = all_rules()
            .iter()
            .map(|rule| rule.meta())
            .filter(|meta| meta.checkstyle.is_some())
            .map(|meta| meta.id)
            .collect();
        // The rules whose check `checks` matches. The pattern is looked for
        // in the check's class name, so `JavadocMethod` is found in
        // `MissingJavadocMethodCheck` too, as it is by Checkstyle.
        let by_checks: Option<BTreeSet<&'static str>> = match suppress.attribute("checks") {
            Some(checks) => {
                let Ok(checks) = Regex::new(checks) else {
                    usable_regex(checks, "a suppression's `checks`", plan);
                    continue;
                };
                Some(
                    all_rules()
                        .iter()
                        .map(|rule| rule.meta())
                        .filter(|meta| {
                            meta.checkstyle
                                .is_some_and(|check| checks.is_match(&class_name(check)))
                        })
                        .map(|meta| meta.id)
                        .collect(),
                )
            }
            None => None,
        };
        // The rules of the converted modules with that `id`.
        let by_id: Option<BTreeSet<&'static str>> = suppress.attribute("id").map(|id| {
            plan.ids
                .iter()
                .filter(|(known, _)| known == id)
                .map(|(_, rule)| *rule)
                .collect()
        });
        // Checkstyle suppresses what matches every part that is given, and
        // everything when no part is.
        let matched: BTreeSet<&'static str> = match (by_checks, by_id) {
            (Some(checks), Some(ids)) => checks.intersection(&ids).copied().collect(),
            (Some(rules), None) | (None, Some(rules)) => rules,
            (None, None) => mirrored.iter().copied().collect(),
        };
        if matched.is_empty() {
            plan.note(format!(
                "the suppression of `{what}` in `{files}` matches no rule WeaveJig has; it was left out"
            ));
            continue;
        }
        let rules = if matched.len() == mirrored.len() {
            vec!["all".to_string()]
        } else {
            matched.iter().map(|rule| (*rule).to_string()).collect()
        };
        plan.suppressions.push((files.to_string(), rules));
    }
}

/// The packages of Checkstyle's checks that rules mirror, under
/// `com.puppycrawl.tools.checkstyle.checks`. A test makes sure that each
/// mirrored check is here.
const CHECKSTYLE_PACKAGES: [(&str, &[&str]); 13] = [
    (
        "",
        &[
            "ArrayTypeStyle",
            "AvoidEscapedUnicodeCharacters",
            "FinalParameters",
            "MultilineCommentLeadingAsteriskPresence",
            "NewlineAtEndOfFile",
            "OuterTypeFilename",
            "TodoComment",
            "UpperEll",
        ],
    ),
    ("annotation", &["MissingDeprecated", "MissingOverride"]),
    (
        "blocks",
        &[
            "AvoidNestedBlocks",
            "EmptyBlock",
            "EmptyCatchBlock",
            "NeedBraces",
        ],
    ),
    (
        "coding",
        &[
            "AvoidInlineConditionals",
            "ConstructorsDeclarationGrouping",
            "CovariantEquals",
            "DeclarationOrder",
            "DefaultComesLast",
            "EmptyStatement",
            "EqualsAvoidNull",
            "EqualsHashCode",
            "ExplicitInitialization",
            "FallThrough",
            "HiddenField",
            "IllegalInstantiation",
            "IllegalTokenText",
            "IllegalType",
            "InnerAssignment",
            "MagicNumber",
            "MissingSwitchDefault",
            "MultipleVariableDeclarations",
            "NestedForDepth",
            "NestedIfDepth",
            "NestedTryDepth",
            "NoClone",
            "NoFinalizer",
            "OneStatementPerLine",
            "OverloadMethodsDeclarationOrder",
            "PackageDeclaration",
            "ReturnCount",
            "SimplifyBooleanExpression",
            "SimplifyBooleanReturn",
            "StringLiteralEquality",
            "SuperClone",
            "SuperFinalize",
            "UnnecessaryParentheses",
        ],
    ),
    (
        "design",
        &[
            "DesignForExtension",
            "FinalClass",
            "HideUtilityClassConstructor",
            "InterfaceIsType",
            "OneTopLevelClass",
            "ThrowsCount",
            "VisibilityModifier",
        ],
    ),
    (
        "imports",
        &[
            "AvoidStarImport",
            "AvoidStaticImport",
            "IllegalImport",
            "RedundantImport",
            "UnusedImports",
        ],
    ),
    (
        "javadoc",
        &[
            "AtclauseOrder",
            "InvalidJavadocPosition",
            "JavadocContentLocation",
            "JavadocLeadingAsteriskAlign",
            "JavadocMethod",
            "JavadocMissingLeadingAsterisk",
            "JavadocMissingWhitespaceAfterAsterisk",
            "JavadocPackage",
            "JavadocParagraph",
            "JavadocTagContinuationIndentation",
            "JavadocType",
            "JavadocVariable",
            "MissingJavadocMethod",
            "MissingJavadocType",
            "NonEmptyAtclauseDescription",
            "RequireEmptyLineBeforeBlockTagGroup",
            "SingleLineJavadoc",
            "SummaryJavadoc",
        ],
    ),
    (
        "metrics",
        &[
            "BooleanExpressionComplexity",
            "ClassDataAbstractionCoupling",
            "ClassFanOutComplexity",
            "CyclomaticComplexity",
            "JavaNCSS",
            "NPathComplexity",
        ],
    ),
    ("modifier", &["ModifierOrder", "RedundantModifier"]),
    (
        "naming",
        &[
            "AbbreviationAsWordInName",
            "CatchParameterName",
            "ClassTypeParameterName",
            "ConstantName",
            "GoogleMethodName",
            "GoogleNonConstantFieldName",
            "InterfaceTypeParameterName",
            "LambdaParameterName",
            "LocalFinalVariableName",
            "LocalVariableName",
            "MemberName",
            "MethodName",
            "MethodTypeParameterName",
            "PackageName",
            "ParameterName",
            "PatternVariableName",
            "RecordComponentName",
            "RecordTypeParameterName",
            "StaticVariableName",
            "TypeName",
        ],
    ),
    ("regexp", &["RegexpSingleline", "RegexpSinglelineJava"]),
    (
        "sizes",
        &[
            "AnonInnerLength",
            "ExecutableStatementCount",
            "FileLength",
            "LambdaBodyLength",
            "LineLength",
            "MethodCount",
            "MethodLength",
            "OuterTypeNumber",
            "ParameterNumber",
            "RecordComponentNumber",
        ],
    ),
    ("whitespace", &["FileTabCharacter"]),
];

/// What a suppression's `checks` pattern is matched against: the full name
/// of the check's class, as Checkstyle has it.
fn class_name(check: &str) -> String {
    let package = CHECKSTYLE_PACKAGES
        .iter()
        .find(|(_, checks)| checks.contains(&check))
        .map_or(String::new(), |(package, _)| {
            if package.is_empty() {
                String::new()
            } else {
                format!("{package}.")
            }
        });
    format!("com.puppycrawl.tools.checkstyle.checks.{package}{check}Check")
}

// --- PMD ----------------------------------------------------------------------

fn pmd_ruleset(ruleset: Node<'_, '_>, plan: &mut Plan) {
    for child in ruleset.children().filter(|child| child.is_element()) {
        match child.tag_name().name() {
            "rule" => pmd_rule(child, plan),
            "exclude-pattern" | "include-pattern" => plan.note(format!(
                "the ruleset's `{}` (`{}`) was not converted; use `exclude` or `[lint.per-file-ignores]`",
                child.tag_name().name(),
                child.text().unwrap_or_default().trim()
            )),
            _ => {}
        }
    }
}

/// PMD rules under the names they had before PMD 7 renamed them, and the
/// name each has now.
const PMD_RENAMED: [(&str, &str); 12] = [
    (
        "DefaultLabelNotLastInSwitchStmt",
        "DefaultLabelNotLastInSwitch",
    ),
    (
        "JUnit4TestShouldUseTestAnnotation",
        "UnitTestShouldUseTestAnnotation",
    ),
    (
        "JUnit5TestShouldBePackagePrivate",
        "JUnitJupiterTestShouldBePackagePrivate",
    ),
    (
        "JUnitAssertionsShouldIncludeMessage",
        "UnitTestAssertionsShouldIncludeMessage",
    ),
    (
        "JUnitTestContainsTooManyAsserts",
        "UnitTestContainsTooManyAsserts",
    ),
    (
        "JUnitTestsShouldIncludeAssert",
        "UnitTestShouldIncludeAssert",
    ),
    ("NonCaseLabelInSwitchStatement", "NonCaseLabelInSwitch"),
    (
        "PositionLiteralsFirstInComparisons",
        "LiteralsFirstInComparisons",
    ),
    ("SwitchStmtsShouldHaveDefault", "NonExhaustiveSwitch"),
    (
        "TooFewBranchesForASwitchStatement",
        "TooFewBranchesForSwitch",
    ),
    ("UnnecessaryLocalBeforeReturn", "VariableCanBeInlined"),
    ("UseUtilityClass", "InstantiableUtilityClass"),
];

/// Properties of PMD rules whose option has another name than the
/// property's in kebab case: the PMD rule, the property, the option.
const PMD_ALIASES: [(&str, &str, &str); 5] = [
    ("EmptyCatchBlock", "allowCommentedBlocks", "comment-format"),
    (
        "EmptyCatchBlock",
        "allowExceptionNameRegex",
        "exception-variable-name",
    ),
    (
        "MethodNamingConventions",
        "junit3TestPattern",
        "test-case-pattern",
    ),
    (
        "MethodNamingConventions",
        "junit4TestPattern",
        "junit-test-pattern",
    ),
    (
        "MethodNamingConventions",
        "junit5TestPattern",
        "jupiter-test-pattern",
    ),
];

/// Regular expressions that PMD looks for anywhere in the text, as WeaveJig
/// does. PMD requires every other pattern to match the whole of a name, so
/// those are anchored when they are converted.
const PMD_FIND: [(&str, &str); 2] = [
    ("EmptyCatchBlock", "allowExceptionNameRegex"),
    ("CommentDefaultAccessModifier", "regex"),
];

/// A pattern no text matches.
const NEVER: &str = r"[^\s\S]";

/// Where a rule that mirrors a check of Checkstyle as well has Checkstyle's
/// default: what PMD's rule has when the ruleset says nothing.
fn pmd_defaults(rule: &str) -> Vec<(&'static str, Value)> {
    let list = |items: &[&str]| Value::List(items.iter().map(|item| item.to_string()).collect());
    match rule {
        "EmptyCatchBlock" => vec![
            ("comment-format", Value::Str(NEVER.to_string())),
            (
                "exception-variable-name",
                Value::Str("^(ignored|expected)$".to_string()),
            ),
        ],
        "OnDemandImport" => vec![(
            "allow-static-imports-from",
            list(&["org.junit.jupiter.api", "org.junit", "org.testng"]),
        )],
        _ => Vec::new(),
    }
}

/// The name of an option or property with nothing but its letters and
/// digits, in lower case: `IgnoreJUnitCompletely` and
/// `ignore-junit-completely` are the same name.
fn bare(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// The properties a `<rule>` sets: `<property name="…" value="…"/>`, or
/// with the value in a `<value>` child.
fn pmd_properties(rule: Node<'_, '_>) -> Vec<(String, String)> {
    rule.descendants()
        .filter(|node| node.has_tag_name("property"))
        .filter_map(|property| {
            let name = property.attribute("name")?;
            let value = property
                .attribute("value")
                .map(str::to_string)
                .or_else(|| {
                    property
                        .children()
                        .find(|child| child.has_tag_name("value"))
                        .and_then(|value| value.text())
                        .map(|text| text.trim().to_string())
                })?;
            Some((name.to_string(), value))
        })
        .collect()
}

/// The items of a list property, which PMD separates with commas, and in
/// older rulesets with bars.
fn pmd_list(value: &str) -> Vec<String> {
    value
        .split([',', '|'])
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect()
}

/// Selects the rule that mirrors a PMD rule, with the rule's properties as
/// options.
fn pmd_select(
    meta: &'static RuleMeta,
    name: &str,
    properties: &[(String, String)],
    plan: &mut Plan,
) {
    let mut instance: Instance = Vec::new();
    for (property, value) in properties {
        if matches!(
            property.as_str(),
            "violationSuppressRegex" | "violationSuppressXPath"
        ) {
            plan.note(format!(
                "`{property}` of `{name}` was not converted; use `[lint.suppressions]` or a comment in the source"
            ));
            continue;
        }
        let aliased = PMD_ALIASES
            .iter()
            .find(|(of, from, _)| *of == name && from == property)
            .map(|(_, _, to)| *to);
        let spec = meta.options.iter().find(|spec| match aliased {
            Some(option) => spec.name == option,
            None => bare(spec.name) == bare(property),
        });
        let Some(spec) = spec else {
            plan.note(format!(
                "`{}` has no option for the property `{property}` of `{name}` (`{value}`)",
                meta.id
            ));
            continue;
        };
        let converted = match (name, property.as_str()) {
            // A yes or no in PMD, a pattern for the comment here.
            ("EmptyCatchBlock", "allowCommentedBlocks") => match value.trim() {
                "true" => Some(Value::Str(".*".to_string())),
                "false" => Some(Value::Str(NEVER.to_string())),
                _ => None,
            },
            ("AvoidUsingHardCodedIP", "checkAddressTypes") => Some(Value::List(
                pmd_list(value)
                    .iter()
                    .map(|kind| kind.to_ascii_lowercase().replace(' ', "-"))
                    .collect(),
            )),
            _ => match spec.default {
                OptionDefault::Bool(_) => match value.trim() {
                    "true" => Some(Value::Bool(true)),
                    "false" => Some(Value::Bool(false)),
                    _ => None,
                },
                OptionDefault::Int(_) => value.trim().parse().ok().map(Value::Int),
                OptionDefault::Regex(_) => {
                    let pattern = if PMD_FIND.contains(&(name, property.as_str())) {
                        value.clone()
                    } else {
                        format!("^(?:{value})$")
                    };
                    if Regex::new(&pattern).is_err() {
                        plan.note(format!(
                            "the pattern `{value}` of `{name}.{property}` uses syntax WeaveJig's regular expressions do not have (look-around or backreferences, most likely); the rule was left out"
                        ));
                        return;
                    }
                    Some(Value::Str(pattern))
                }
                OptionDefault::Str(_) => Some(Value::Str(value.clone())),
                OptionDefault::List(_) => Some(Value::List(pmd_list(value))),
            },
        };
        match converted {
            Some(converted) => {
                instance.retain(|(option, _)| *option != spec.name);
                instance.push((spec.name, converted));
            }
            None => plan.note(format!(
                "the value `{value}` of `{name}.{property}` is not what `{}` takes for `{}`",
                meta.id, spec.name
            )),
        }
    }
    for (option, value) in pmd_defaults(name) {
        if !instance.iter().any(|(set, _)| *set == option) {
            instance.push((option, value));
        }
    }
    let instances = plan.rules.entry(meta.id).or_default();
    // A ruleset has a rule once: a later reference to it, with other
    // properties, replaces the earlier one.
    if let Some(at) = plan.pmd.iter().position(|(earlier, _)| earlier == name) {
        let (_, replaced) = plan.pmd.remove(at);
        if let Some(index) = instances.iter().position(|known| *known == replaced) {
            instances.remove(index);
        }
    }
    plan.pmd.push((name.to_string(), instance.clone()));
    if !instances.contains(&instance) {
        instances.push(instance);
    }
}

/// The rule that mirrors the PMD rule `name`.
fn rule_for_pmd(name: &str) -> Option<&'static RuleMeta> {
    all_rules()
        .iter()
        .map(|rule| rule.meta())
        .find(|meta| meta.pmd.is_some_and(|pmd| pmd.name == name))
}

fn pmd_rule(rule: Node<'_, '_>, plan: &mut Plan) {
    let Some(reference) = rule.attribute("ref") else {
        plan.note(format!(
            "the rule `{}` is defined in the ruleset itself (an XPath or custom rule), which has no counterpart",
            rule.attribute("name").unwrap_or("?")
        ));
        return;
    };
    // `category/java/codestyle.xml/RuleName`, or a whole category.
    let Some(rest) = reference.strip_prefix("category/java/") else {
        plan.note(format!(
            "the reference `{reference}` is not to a category of PMD's Java rules; it was left out"
        ));
        return;
    };
    let (category, name) = match rest.split_once(".xml") {
        Some((category, name)) => (category, name.trim_start_matches('/')),
        None => (rest, ""),
    };
    if name.is_empty() {
        let excluded: Vec<&str> = rule
            .children()
            .filter(|child| child.has_tag_name("exclude"))
            .filter_map(|child| child.attribute("name"))
            .collect();
        let mut selected = 0;
        for meta in all_rules().iter().map(|rule| rule.meta()) {
            if let Some(pmd) = meta.pmd
                && pmd.category == category
                && !excluded.contains(&pmd.name)
            {
                // A rule the ruleset has already referred to keeps the
                // properties it was given there: a whole category adds
                // only the rules that are not yet in.
                if !plan.pmd.iter().any(|(earlier, _)| earlier == pmd.name) {
                    pmd_select(meta, pmd.name, &[], plan);
                }
                selected += 1;
            }
        }
        plan.note(format!(
            "of PMD's `{category}` category, the {selected} rules WeaveJig has were selected; the others have no rule"
        ));
        return;
    }
    // A rule keeps its name when PMD moves it to another category, so the
    // name alone finds it.
    let name = PMD_RENAMED
        .iter()
        .find(|(old, _)| *old == name)
        .map_or(name, |(_, new)| *new);
    let properties = pmd_properties(rule);
    if let Some(meta) = rule_for_pmd(name) {
        pmd_select(meta, name, &properties, plan);
        return;
    }
    if let Some((_, near)) = PMD_NEAR_RULES.iter().find(|(pmd, _)| *pmd == name) {
        for id in *near {
            if let Some(meta) = all_rules()
                .iter()
                .map(|rule| rule.meta())
                .find(|meta| meta.id == *id)
            {
                plan.rules.entry(meta.id).or_default();
            }
        }
        let ids: Vec<String> = near.iter().map(|id| format!("`{id}`")).collect();
        plan.note(format!(
            "PMD's `{name}` has no rule of its own; {} was selected instead, which is close but does not report exactly the same{}",
            ids.join(" and "),
            if properties.is_empty() {
                ""
            } else {
                ", and its properties were not converted"
            }
        ));
        return;
    }
    if PMD_TYPE_RULES.contains(&name) {
        plan.needs_types.insert(format!("PMD {name}"));
    } else {
        plan.no_rule.insert(format!("PMD {name}"));
    }
}

// --- Writing TOML ---------------------------------------------------------------

/// A string as TOML: literal (`'...'`) where that needs no escapes, which
/// keeps regular expressions readable.
fn toml_string(text: &str) -> String {
    if !text.contains('\'') && !text.chars().any(char::is_control) {
        return format!("'{text}'");
    }
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn toml_list(items: &[String]) -> String {
    let items: Vec<String> = items.iter().map(|item| toml_string(item)).collect();
    format!("[{}]", items.join(", "))
}

fn toml_value(value: &Value) -> String {
    match value {
        Value::Bool(value) => value.to_string(),
        Value::Int(value) => value.to_string(),
        Value::Str(value) => toml_string(value),
        Value::List(values) => toml_list(values),
    }
}

fn render(inputs: &[(PathBuf, String)], mut plan: Plan) -> Migration {
    let sources: Vec<String> = inputs
        .iter()
        .map(|(path, _)| path.display().to_string())
        .collect();
    let mut toml = format!(
        "# Converted from {} by `weavejig migrate`.\n\n[lint]\nselect = [\n",
        sources.join(" and ")
    );
    for rule in plan.rules.keys() {
        toml.push_str(&format!("  {},\n", toml_string(rule)));
    }
    toml.push_str("]\n");

    for (rule, instances) in &plan.rules {
        // A rule that runs once with no options needs no table.
        if instances.iter().all(Vec::is_empty) && instances.len() <= 1 {
            continue;
        }
        let header = if instances.len() > 1 {
            format!("[[lint.rules.{rule}]]")
        } else {
            format!("[lint.rules.{rule}]")
        };
        for instance in instances {
            toml.push_str(&format!("\n{header}\n"));
            for (option, value) in instance {
                toml.push_str(&format!("{option} = {}\n", toml_value(value)));
            }
        }
    }
    for (files, rules) in &plan.suppressions {
        toml.push_str(&format!(
            "\n[[lint.suppressions]]\nfiles = {}\nrules = {}\n",
            toml_string(files),
            toml_list(rules)
        ));
    }

    let mut notes = Vec::new();
    if !plan.layout.is_empty() {
        let layout: Vec<&str> = plan.layout.iter().map(String::as_str).collect();
        notes.push(format!(
            "left to the formatter, which settles layout: {}",
            layout.join(", ")
        ));
    }
    if !plan.no_rule.is_empty() {
        let missing: Vec<&str> = plan.no_rule.iter().map(String::as_str).collect();
        notes.push(format!("no rule yet for: {}", missing.join(", ")));
    }
    if !plan.needs_types.is_empty() {
        let missing: Vec<&str> = plan.needs_types.iter().map(String::as_str).collect();
        notes.push(format!(
            "no rule for, since they need the types of the whole program, which WeaveJig does not read: {}",
            missing.join(", ")
        ));
    }
    if plan.severities {
        plan.note("severities were not converted: every rule reports warnings");
    }
    if plan.messages {
        plan.note("custom messages (`<message>`) were not converted");
    }
    notes.append(&mut plan.notes);
    Migration {
        toml,
        notes,
        without_rule: plan
            .no_rule
            .into_iter()
            .chain(plan.needs_types)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, SelectionOverrides};

    fn run(xml: &str, files: &[(&str, &str)]) -> Migration {
        let read = |path: &Path| {
            files
                .iter()
                .find(|(name, _)| Path::new(name) == path)
                .map(|(_, text)| (*text).to_string())
        };
        migrate(
            &[(PathBuf::from("config/checkstyle.xml"), xml.to_string())],
            &read,
        )
        .unwrap()
    }

    const CHECKSTYLE: &str = r#"<?xml version="1.0"?>
<!DOCTYPE module PUBLIC "-//Checkstyle//DTD Checkstyle Configuration 1.3//EN"
  "https://checkstyle.org/dtds/configuration_1_3.dtd">
<module name="Checker">
  <property name="severity" value="error"/>
  <module name="RegexpSingleline">
    <property name="format" value="\s+$"/>
    <property name="message" value="Line has trailing spaces."/>
  </module>
  <module name="RegexpSingleline">
    <property name="format" value="@author"/>
    <property name="severity" value="warning"/>
  </module>
  <module name="LineLength"/>
  <module name="LineLengthCheck"/>
  <module name="SuppressionFilter">
    <property name="file" value="${config_loc}/suppressions.xml"/>
  </module>
  <module name="TreeWalker">
    <module name="com.puppycrawl.tools.checkstyle.checks.regexp.RegexpSinglelineJavaCheck">
      <property name="id" value="noFormat"/>
      <property name="format" value="String\.format"/>
      <property name="ignoreComments" value="true"/>
    </module>
    <module name="JavadocMethod">
      <property name="accessModifiers" value="public, protected"/>
      <property name="allowMissingParamTags" value="true"/>
    </module>
    <module name="JavadocVariable">
      <property name="ignoreNamePattern" value="log|logger"/>
    </module>
    <module name="AtclauseOrder">
      <property name="target" value="CLASS_DEF, METHOD_DEF, CTOR_DEF, COMPACT_CTOR_DEF"/>
    </module>
    <module name="ConstantName">
      <property name="format" value="^(?!^LOGGER$).*$"/>
    </module>
    <module name="IllegalImport">
      <property name="illegalPkgs" value="sun, org.jetbrains.annotations"/>
    </module>
    <module name="WhitespaceAround"/>
    <module name="Indentation"/>
    <module name="JavadocStyle"/>
    <module name="FinalLocalVariable">
      <property name="severity" value="ignore"/>
    </module>
    <module name="UpperEll">
      <property name="severity" value="ignore"/>
    </module>
    <module name="SuppressWarningsHolder"/>
    <module name="SuppressionXpathFilter"/>
  </module>
</module>
"#;

    const SUPPRESSIONS: &str = r#"<?xml version="1.0"?>
<suppressions>
  <suppress checks="JavadocMethod" files=".*[/\\]test[/\\].*"/>
  <suppress checks="[a-zA-Z0-9]*" files="generated"/>
  <suppress checks="RedundantModifier" files="FooTest" lines="0-99"/>
  <suppress checks="UpperEll" files="Everywhere" lines="0-99999"/>
  <suppress id="noFormat" files="Legacy"/>
  <suppress checks="NoHttp" files="x"/>
</suppressions>
"#;

    #[test]
    fn checkstyle() {
        let migration = run(CHECKSTYLE, &[("config/suppressions.xml", SUPPRESSIONS)]);
        let expected = r#"# Converted from config/checkstyle.xml by `weavejig migrate`.

[lint]
select = [
  'atclause-order',
  'illegal-import',
  'javadoc-method',
  'javadoc-variable',
  'line-length',
  'regexp-singleline',
  'regexp-singleline-java',
]

[lint.rules.atclause-order]
target = ['class', 'method', 'constructor']

[lint.rules.illegal-import]
packages = ['sun', 'org.jetbrains.annotations']

[lint.rules.javadoc-method]
access-modifiers = ['public', 'protected']
allow-missing-param-tags = true

[lint.rules.javadoc-variable]
ignore-name-pattern = '^(?:log|logger)$'

[lint.rules.line-length]
max = 80

[[lint.rules.regexp-singleline]]
format = '\s+$'
message = 'Line has trailing spaces.'

[[lint.rules.regexp-singleline]]
format = '@author'

[lint.rules.regexp-singleline-java]
format = 'String\.format'
ignore-comments = true

[[lint.suppressions]]
files = '.*[/\\]test[/\\].*'
rules = ['javadoc-method', 'missing-javadoc-method']

[[lint.suppressions]]
files = 'generated'
rules = ['all']

[[lint.suppressions]]
files = 'Everywhere'
rules = ['upper-ell']

[[lint.suppressions]]
files = 'Legacy'
rules = ['regexp-singleline-java']
"#;
        assert_eq!(migration.toml, expected);
        let notes = migration.notes.join("\n");
        assert!(notes.contains(
            "left to the formatter, which settles layout: Indentation, WhitespaceAround"
        ));
        assert!(notes.contains("no rule yet for: FinalLocalVariable, JavadocStyle"));
        assert_eq!(
            migration.without_rule,
            ["FinalLocalVariable", "JavadocStyle"]
        );
        assert!(notes.contains("`SuppressionXpathFilter` has no counterpart"));
        assert!(notes.contains("`^(?!^LOGGER$).*$` of `ConstantName.format`"));
        assert!(notes.contains("`UpperEll` has severity `ignore`"));
        assert!(notes.contains("for some lines only"));
        assert!(notes.contains("severities were not converted"));

        // What comes out is a configuration WeaveJig reads.
        let config = Config::parse(&migration.toml).unwrap();
        let rules = config.rules(&SelectionOverrides::default()).unwrap();
        assert_eq!(rules.len(), 8);
        config.per_file_ignores(Path::new(".")).unwrap();
    }

    #[test]
    fn checkstyle_tokens_are_renamed() {
        let xml = r#"<?xml version="1.0"?>
<module name="Checker">
  <module name="TreeWalker">
    <module name="CyclomaticComplexity">
      <property name="max" value="2"/>
      <property name="tokens" value="LITERAL_IF, LITERAL_WHILE, LAND, LOR, QUESTION, LITERAL_WHEN"/>
    </module>
  </module>
</module>
"#;
        let migration = run(xml, &[]);
        assert!(
            migration
                .toml
                .contains("tokens = ['if', 'while', 'and', 'or', 'conditional', 'when']"),
            "{}",
            migration.toml
        );
        // What comes out is a configuration WeaveJig reads.
        let config = Config::parse(&migration.toml).unwrap();
        config.rules(&SelectionOverrides::default()).unwrap();
    }

    #[test]
    fn suppressions_match_as_checkstyle_matches_them() {
        let xml = r#"<module name="Checker">
  <property name="tabWidth" value="4"/>
  <property name="charset" value="UTF-8"/>
  <module name="SuppressionFilter"><property name="file" value="supp.xml"/></module>
  <module name="LineLength"><property name="max" value="100"/></module>
  <module name="RegexpSingleline">
    <property name="id" value="dropped"/>
    <property name="format" value="x"/>
    <property name="severity" value="ignore"/>
  </module>
  <module name="RegexpSingleline">
    <property name="id" value="fooRule"/>
    <property name="format" value="foo"/>
  </module>
  <module name="TreeWalker">
    <module name="NonEmptyAtclauseDescription"/>
    <module name="JavadocMethod"/>
  </module>
</module>
"#;
        let suppressions = r#"<suppressions>
  <suppress checks="NonEmptyAtclauseDescription" id="fooRule" files="Both"/>
  <suppress checks="checks\.javadoc\.JavadocMethod" files="Qualified"/>
  <suppress id="dropped" files="Dropped"/>
  <suppress files="Generated"/>
</suppressions>
"#;
        let migration = migrate(
            &[(PathBuf::from("checkstyle.xml"), xml.to_string())],
            &|path| (path == Path::new("supp.xml")).then(|| suppressions.to_string()),
        )
        .unwrap();
        let toml = &migration.toml;
        // Both `checks` and `id` must match, and nothing does.
        assert!(!toml.contains("'Both'"), "{toml}");
        // The package of the check is part of its class name; the `.`
        // before `JavadocMethod` leaves out `MissingJavadocMethod`.
        assert!(
            toml.contains("files = 'Qualified'\nrules = ['javadoc-method']\n"),
            "{toml}"
        );
        // A module that was left out suppresses nothing by its `id`.
        assert!(!toml.contains("'Dropped'"), "{toml}");
        // A suppression of no checks in particular is of all of them.
        assert!(toml.contains("files = 'Generated'\nrules = ['all']"));
        // `LineLength` measures with the `Checker`'s tab width.
        assert!(toml.contains("[lint.rules.line-length]\nmax = 100\ntab-width = 4\n"));
        let notes = migration.notes.join("\n");
        assert!(notes.contains(
            "the suppression of `NonEmptyAtclauseDescription` in `Both` matches no rule"
        ));
        assert!(notes.contains("the suppression of `dropped` in `Dropped` matches no rule"));
        assert!(notes.contains("the property `charset` of `Checker`"));
        Config::parse(toml).unwrap();
    }

    #[test]
    fn every_mirrored_check_has_a_package() {
        for meta in all_rules().iter().map(|rule| rule.meta()) {
            if let Some(check) = meta.checkstyle {
                assert!(
                    CHECKSTYLE_PACKAGES
                        .iter()
                        .any(|(_, checks)| checks.contains(&check)),
                    "add `{check}` to CHECKSTYLE_PACKAGES"
                );
            }
        }
    }

    #[test]
    fn a_missing_suppressions_file_is_noted() {
        let migration = run(CHECKSTYLE, &[]);
        assert!(!migration.toml.contains("lint.suppressions"));
        assert!(
            migration
                .notes
                .iter()
                .any(|note| note.contains("config/suppressions.xml` could not be read"))
        );
    }

    #[test]
    fn pmd() {
        let xml = r#"<?xml version="1.0"?>
<ruleset name="ours" xmlns="http://pmd.sourceforge.net/ruleset/2.0.0">
  <description>Ours</description>
  <rule ref="category/java/codestyle.xml/ControlStatementBraces"/>
  <rule ref="category/java/errorprone.xml">
    <exclude name="ImplicitSwitchFallThrough"/>
  </rule>
  <rule ref="category/java/bestpractices.xml/NoSuchRule"/>
  <rule ref="category/java/errorprone.xml/CloseResource"/>
  <rule ref="category/java/codestyle.xml/UnnecessaryImport"/>
  <rule ref="category/java/design.xml/UseUtilityClass"/>
  <rule ref="category/java/documentation.xml/UncommentedEmptyConstructor">
    <properties><property name="ignoreExplicitConstructorInvocation" value="true"/></properties>
  </rule>
  <rule ref="category/java/errorprone.xml/AssignmentInOperand">
    <properties>
      <property name="allowWhile" value="true"/>
      <property name="violationSuppressXPath" value="//Foo"/>
    </properties>
  </rule>
  <rule ref="category/java/codestyle.xml/ClassNamingConventions">
    <properties>
      <property name="utilityClassPattern"><value>[A-Z][a-zA-Z0-9]+(Utils?|Helper)</value></property>
    </properties>
  </rule>
  <rule ref="category/java/bestpractices.xml/AvoidUsingHardCodedIP">
    <properties><property name="checkAddressTypes" value="IPv4|IPv4 mapped IPv6"/></properties>
  </rule>
  <rule ref="rulesets/java/quickstart.xml"/>
</ruleset>
"#;
        let migration = migrate(&[(PathBuf::from("pmd.xml"), xml.to_string())], &|_| None).unwrap();
        let toml = &migration.toml;
        assert!(toml.contains("  'need-braces',\n"));
        assert!(toml.contains("  'override-both-equals-and-hashcode',\n"));
        assert!(toml.contains("  'uncommented-empty-constructor',\n"));
        assert!(!toml.contains("fall-through"));
        // A rule under the name it had before PMD 7.
        assert!(toml.contains("  'instantiable-utility-class',\n"));
        // Rules that stand in for one WeaveJig does not have.
        assert!(toml.contains("  'unused-imports',\n"));
        assert!(toml.contains("  'redundant-import',\n"));
        // Properties become options: by name, anchored where PMD matches
        // the whole name, and in WeaveJig's spelling of the values.
        assert!(toml.contains("[lint.rules.assignment-in-operand]\nallow-while = true\n"));
        assert!(toml.contains(
            "[lint.rules.class-naming-conventions]\nutility-class-pattern = '^(?:[A-Z][a-zA-Z0-9]+(Utils?|Helper))$'\n"
        ));
        assert!(toml.contains("check-address-types = ['ipv4', 'ipv4-mapped-ipv6']"));
        // `EmptyCatchBlock` came in with its category, and with PMD's
        // defaults, which are not the ones of Checkstyle's check.
        assert!(toml.contains(
            "[lint.rules.empty-catch-block]\ncomment-format = '[^\\s\\S]'\nexception-variable-name = '^(ignored|expected)$'\n"
        ));
        let notes = migration.notes.join("\n");
        assert!(notes.contains("no rule yet for: PMD NoSuchRule"));
        assert!(notes.contains("need the types of the whole program"));
        assert!(notes.contains("PMD CloseResource"));
        assert!(notes.contains("PMD's `UnnecessaryImport` has no rule of its own"));
        assert!(notes.contains("`rulesets/java/quickstart.xml` is not to a category"));
        assert!(notes.contains(
            "no option for the property `ignoreExplicitConstructorInvocation` of `UncommentedEmptyConstructor`"
        ));
        assert!(
            notes.contains("`violationSuppressXPath` of `AssignmentInOperand` was not converted")
        );
        assert_eq!(
            migration.without_rule,
            ["PMD CloseResource", "PMD NoSuchRule"]
        );
        Config::parse(&migration.toml).unwrap();
    }

    #[test]
    fn a_pmd_category_keeps_the_rules_already_configured() {
        let xml = r#"<?xml version="1.0"?>
<ruleset name="probe" xmlns="http://pmd.sourceforge.net/ruleset/2.0.0">
  <description>A rule with a property, then its whole category.</description>
  <rule ref="category/java/errorprone.xml/AssignmentInOperand">
    <properties><property name="allowWhile" value="true"/></properties>
  </rule>
  <rule ref="category/java/errorprone.xml"/>
</ruleset>
"#;
        let migration = migrate(&[(PathBuf::from("pmd.xml"), xml.to_string())], &|_| None).unwrap();
        let toml = &migration.toml;
        assert!(
            toml.contains("[lint.rules.assignment-in-operand]\nallow-while = true\n"),
            "{toml}"
        );
        // The rest of the category comes in as before.
        assert!(toml.contains("  'avoid-calling-finalize',\n"), "{toml}");
    }

    #[test]
    fn other_files_are_refused() {
        let refused = |xml: &str| {
            migrate(&[(PathBuf::from("x.xml"), xml.to_string())], &|_| None)
                .unwrap_err()
                .to_string()
        };
        assert!(refused("<suppressions/>").contains("suppressions file"));
        assert!(refused("<project/>").contains("neither"));
        assert!(refused("<module").contains("not well-formed"));
    }

    #[test]
    fn strings() {
        assert_eq!(toml_string(r"\s+$"), r"'\s+$'");
        assert_eq!(toml_string("it's"), "\"it's\"");
        assert_eq!(toml_string("a'\\b\"c"), "\"a'\\\\b\\\"c\"");
        assert_eq!(kebab("allowMissingParamTags"), "allow-missing-param-tags");
    }
}
