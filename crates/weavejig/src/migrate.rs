//! `weavejig migrate`: turning the configuration of Checkstyle and PMD into
//! a `weavejig.toml`.
//!
//! A Checkstyle configuration is a tree of modules with properties. Each
//! module that names a check WeaveJig has a rule for becomes a selected
//! rule, and its properties the rule's options. That goes for the checks
//! about layout too: a project that converts its configuration keeps the
//! layout it had. A suppressions file becomes `[[lint.suppressions]]`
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

use crate::files;
use anyhow::{Context, Result, bail};
use roxmltree::{Document, Node, ParsingOptions};

use weavejig_linter::{
    CHECKSTYLE_LAYOUT_CHECKS, CHECKSTYLE_OTHER_FILE_CHECKS, OptionDefault, PMD_KEYWORD_RULES,
    PMD_TYPE_RULES, Pattern, RuleMeta, all_rules, checkstyle_class_name, layout_token,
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
    /// The `tabWidth` of the `Checker` or `TreeWalker` being converted,
    /// which the checks in it such as `Indentation` measure with.
    tab_width: Option<i64>,
    suppressions: Vec<(String, Vec<String>)>,
    /// Suppressions files to read once every module has been seen, since
    /// they may name modules by `id`.
    /// With each, whether the configuration says it need not be there.
    suppression_files: Vec<(String, bool)>,
    /// Checks of files that are not Java.
    other_files: BTreeSet<String>,
    no_rule: BTreeSet<String>,
    /// Checks that ask Checkstyle's own syntax tree.
    tree_queries: BTreeSet<String>,
    /// The PMD rules converted so far, each with the options it was given.
    pmd: Vec<(String, Instance)>,
    /// Rules of PMD that cannot be had without the types of the program.
    needs_types: BTreeSet<String>,
    /// Checks with custom messages that their rules cannot take over.
    own_words: BTreeSet<String>,
    notes: Vec<String>,
    /// The severity the modules being converted have unless they say
    /// otherwise: that of the `Checker` or `TreeWalker` around them.
    severity: Option<String>,
    /// The comment filters, as tables of `suppression-comments`.
    comments: Vec<Instance>,
    /// The properties a configuration may refer to as `${name}`, as they
    /// are set where Checkstyle is run.
    properties: Vec<(String, String)>,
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
    migrate_with(inputs, &[], read)
}

/// As [`migrate`], with the properties that the build of a project gives
/// Checkstyle: a configuration can refer to them as `${name}`.
pub fn migrate_with(
    inputs: &[(PathBuf, String)],
    properties: &[(String, String)],
    read: ReadFile<'_>,
) -> Result<Migration> {
    let mut plan = Plan {
        properties: properties.to_vec(),
        ..Plan::default()
    };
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
                checkstyle_module(root, path, read, &mut plan);
                for (file, optional) in std::mem::take(&mut plan.suppression_files) {
                    suppressions_file(&file, optional, path, read, &mut plan);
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
        .find(|meta| meta.checkstyle_check() == Some(check))
}

/// `value` with each `${name}` that is known replaced by what it stands
/// for.
fn expanded(value: &str, known: &[(String, String)]) -> String {
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(at) = rest.find("${") {
        let Some(len) = rest[at..].find('}') else {
            break;
        };
        let name = &rest[at + 2..at + len];
        out.push_str(&rest[..at]);
        match known.iter().find(|(known, _)| known == name) {
            Some((_, value)) => out.push_str(value),
            None => out.push_str(&rest[at..=at + len]),
        }
        rest = &rest[at + len + 1..];
    }
    out.push_str(rest);
    out
}

/// The properties of a module, with each `${name}` replaced by the
/// property it names: those that were given, and `${config_loc}`, the
/// directory of the configuration file. A value that names another takes
/// the property's `default`, if it has one.
fn properties(module: Node<'_, '_>, path: &Path, plan: &mut Plan) -> Vec<(String, String)> {
    let config_loc = files::name(
        path.parent()
            .filter(|dir| !dir.as_os_str().is_empty())
            .unwrap_or(Path::new(".")),
    );
    let mut found = Vec::new();
    for property in module
        .children()
        .filter(|child| child.has_tag_name("property"))
    {
        let (Some(name), Some(value)) = (property.attribute("name"), property.attribute("value"))
        else {
            continue;
        };
        let mut value = expanded(value, &plan.properties);
        value = value.replace("${config_loc}", &config_loc);
        if value.contains("${") {
            match property.attribute("default") {
                Some(default) => value = default.to_string(),
                None => plan.note(format!(
                    "`{}` of `{}` is `{value}`, which depends on a property that is set where Checkstyle is run; it was taken as written (`--property name=value` sets one)",
                    name,
                    check_name(module)
                )),
            }
        }
        // A property that is given again adds to the value it has: Checkstyle
        // joins the two with a comma, which makes one list of them (and of a
        // number something it refuses to start with).
        match found
            .iter_mut()
            .find(|(known, _): &&mut (String, String)| known == name)
        {
            Some((_, whole)) => {
                whole.push(',');
                whole.push_str(&value);
            }
            None => found.push((name.to_string(), value)),
        }
    }
    found
}

fn checkstyle_module(module: Node<'_, '_>, path: &Path, read: ReadFile<'_>, plan: &mut Plan) {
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
            let outer_severity = plan.severity.clone();
            for (property, value) in properties(module, path, plan) {
                match property.as_str() {
                    "severity" => {
                        if let Some(severity) = severity_name(&value, &name, plan) {
                            plan.severity = Some(severity);
                        }
                    }
                    // `LineLength` is a file check under `Checker`, and
                    // measures with its tab width. The checks in a
                    // `TreeWalker` go by the `TreeWalker`'s, if it has one.
                    "tabWidth" => match value.trim().parse() {
                        Ok(width) => plan.tab_width = Some(width),
                        Err(_) => plan.note(format!(
                            "the value `{value}` of `{name}.tabWidth` is not a number; it was left out"
                        )),
                    },
                    // Which files are read is for `exclude` and the command
                    // line to say.
                    "fileExtensions" => {}
                    _ => plan.note(format!(
                        "the property `{property}` of `{name}` (`{value}`) has no counterpart; it was left out"
                    )),
                }
            }
            for child in children() {
                checkstyle_module(child, path, read, plan);
            }
            plan.tab_width = outer_tab_width;
            plan.severity = outer_severity;
        }
        // What WeaveJig does without being told: `@SuppressWarnings`.
        "SuppressWarningsFilter" | "SuppressWarningsHolder" => {
            if !properties(module, path, plan).is_empty() {
                plan.note(format!(
                    "`{name}` is built in, but without its properties: `@SuppressWarnings` suppresses by the names of checks only"
                ));
            }
        }
        "SuppressionCommentFilter"
        | "SuppressWithNearbyCommentFilter"
        | "SuppressWithPlainTextCommentFilter"
        | "SuppressWithNearbyTextFilter" => comment_filter(module, &name, path, plan),
        "SuppressionFilter" => {
            let properties = properties(module, path, plan);
            let optional = properties
                .iter()
                .any(|(name, value)| name == "optional" && value.trim() == "true");
            let file = properties.into_iter().find(|(name, _)| name == "file");
            if let Some((_, file)) = file {
                plan.suppression_files.push((file, optional));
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
        _ if CHECKSTYLE_OTHER_FILE_CHECKS.contains(&name.as_str()) => {
            plan.other_files.insert(name);
        }
        "DescendantToken" | "MatchXpath" => {
            plan.tree_queries.insert(name);
        }
        _ => match rule_for_check(&name) {
            Some(meta) => check(module, meta, path, read, plan),
            None => {
                plan.no_rule.insert(name);
            }
        },
    }
}

/// A filter that suppresses by what comments say: an entry of
/// `suppression-comments`.
fn comment_filter(module: Node<'_, '_>, name: &str, path: &Path, plan: &mut Plan) {
    let text = matches!(
        name,
        "SuppressWithPlainTextCommentFilter" | "SuppressWithNearbyTextFilter"
    );
    let near = matches!(
        name,
        "SuppressWithNearbyCommentFilter" | "SuppressWithNearbyTextFilter"
    );
    // The patterns, with Checkstyle's defaults.
    let (mut off, mut on) = if text {
        (
            "// CHECKSTYLE:OFF".to_string(),
            "// CHECKSTYLE:ON".to_string(),
        )
    } else {
        ("CHECKSTYLE:OFF".to_string(), "CHECKSTYLE:ON".to_string())
    };
    let mut comment = r"SUPPRESS CHECKSTYLE (\w+)".to_string();
    let mut checks = ".*".to_string();
    let mut lines = "0".to_string();
    let mut ids = None;
    let mut line_comments = true;
    let mut block_comments = true;
    for (property, value) in properties(module, path, plan) {
        match property.as_str() {
            "offCommentFormat" => off = value,
            "onCommentFormat" => on = value,
            "commentFormat" | "nearbyTextPattern" => comment = value,
            "checkFormat" | "checkPattern" => checks = value,
            "influenceFormat" | "lineRange" => lines = value,
            "idFormat" | "idPattern" => ids = Some(value),
            "checkCPP" => line_comments = value.trim() != "false",
            "checkC" => block_comments = value.trim() != "false",
            // What a rule says is its own; a filter cannot go by it.
            "messageFormat" | "messagePattern" => {
                plan.note(format!(
                    "`{name}` suppresses by message (`{value}`), which has no counterpart; it was left out"
                ));
                return;
            }
            _ => plan.note(format!(
                "the property `{property}` of `{name}` (`{value}`) has no counterpart; it was left out"
            )),
        }
    }
    let patterns: &[&String] = if near { &[&comment] } else { &[&off, &on] };
    if !patterns
        .iter()
        .all(|pattern| usable_regex(pattern, name, plan))
    {
        return;
    }
    let mut entry: Instance = if near {
        let mut entry = vec![("near", Value::Str(comment))];
        if lines.trim() != "0" {
            entry.push(("lines", Value::Str(lines)));
        }
        entry
    } else {
        vec![("off", Value::Str(off)), ("on", Value::Str(on))]
    };
    entry.push(("checks", Value::Str(checks)));
    if let Some(ids) = ids {
        entry.push(("ids", Value::Str(ids)));
    }
    if !line_comments {
        entry.push(("line-comments", Value::Bool(false)));
    }
    if !block_comments {
        entry.push(("block-comments", Value::Bool(false)));
    }
    if text {
        entry.push(("text", Value::Bool(true)));
    }
    if !plan.comments.contains(&entry) {
        plan.comments.push(entry);
    }
}

/// A module's `severity`, if it is one of Checkstyle's: `ignore`, `info`,
/// `warning` or `error`. Anything else, such as a property that was not
/// given, is noted and left out, and the module keeps the severity it
/// would have had without it.
fn severity_name(value: &str, module: &str, plan: &mut Plan) -> Option<String> {
    let name = value.trim().to_ascii_lowercase();
    if matches!(name.as_str(), "ignore" | "info" | "warning" | "error") {
        return Some(name);
    }
    plan.note(format!(
        "the severity `{value}` of `{module}` is not one of `ignore`, `info`, `warning` or `error`; it was left out"
    ));
    None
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
const ALIASES: [(&str, &str, &str); 3] = [
    (
        "VisibilityModifier",
        "ignoreAnnotationCanonicalNames",
        "ignore-annotations",
    ),
    ("IllegalImport", "illegalPkgs", "packages"),
    ("IllegalImport", "illegalClasses", "classes"),
];

/// Options that are regular expressions which Checkstyle requires to match
/// the whole of a name, where WeaveJig looks for a match anywhere.
const WHOLE_MATCH: [(&str, &str); 5] = [
    ("unused-private-field-checkstyle", "ignored-field-pattern"),
    (
        "variable-declaration-usage-distance",
        "ignore-variable-pattern",
    ),
    ("javadoc-variable", "ignore-name-pattern"),
    ("mutable-exception", "extended-class-name-format"),
    ("missing-javadoc-method", "ignore-method-names-regex"),
];

/// Where a rule's default is deliberately not the check's: what the check
/// has when the configuration says nothing.
const CHECKSTYLE_DEFAULTS: [(&str, &str, i64); 1] = [("line-length", "max", 80)];

/// The options that make a rule the check it is converted from, where the
/// rule mirrors a rule of PMD's by default.
fn checkstyle_options(check: &str) -> Vec<(&'static str, Value)> {
    match check {
        // Checkstyle goes by neither the name of a variable nor
        // `@SuppressWarnings("unused")`, leaves the resources of a `try`
        // alone, and takes `x += 1` for a use of `x`.
        "UnusedLocalVariable" => vec![
            ("ignored-names", Value::Str(NEVER.to_string())),
            ("respect-suppress-warnings", Value::Bool(false)),
            ("check-resources", Value::Bool(false)),
            ("compound-assignment-is-use", Value::Bool(true)),
        ],
        _ => Vec::new(),
    }
}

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
        ("illegal-token-text" | "illegal-symbol", "tokens", "STRING_LITERAL") => "string-literal",
        ("illegal-token-text" | "illegal-symbol", "tokens", "CHAR_LITERAL") => "char-literal",
        ("illegal-token-text" | "illegal-symbol", "tokens", "TEXT_BLOCK_CONTENT") => "text-block",
        ("illegal-token-text", "tokens", "NUM_INT") => "int-literal",
        ("illegal-token-text", "tokens", "NUM_LONG") => "long-literal",
        ("illegal-token-text", "tokens", "NUM_FLOAT") => "float-literal",
        ("illegal-token-text", "tokens", "NUM_DOUBLE") => "double-literal",
        ("illegal-token-text" | "illegal-symbol", "tokens", "IDENT") => "identifier",
        ("illegal-token-text" | "illegal-symbol", "tokens", "COMMENT_CONTENT") => "comment",
        ("annotation-on-same-line", "tokens", "TYPECAST") => "cast",
        ("annotation-on-same-line", "tokens", "IMPLEMENTS_CLAUSE") => "implements",
        ("annotation-on-same-line", "tokens", "LITERAL_NEW") => "new",
        ("annotation-on-same-line", "tokens", "DOT") => "qualified-name",
        ("annotation-on-same-line", "tokens", "LITERAL_THROWS") => "throws",
        ("annotation-on-same-line", "tokens", "TYPE_ARGUMENT") => "type-argument",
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
        ("boolean-expression-complexity", "tokens", "LAND") => "land",
        ("boolean-expression-complexity", "tokens", "BAND") => "band",
        ("boolean-expression-complexity", "tokens", "LOR") => "lor",
        ("boolean-expression-complexity", "tokens", "BOR") => "bor",
        ("boolean-expression-complexity", "tokens", "BXOR") => "bxor",
        ("empty-block", "tokens", "LITERAL_WHILE") => "while",
        ("empty-block", "tokens", "LITERAL_TRY") => "try",
        ("empty-block", "tokens", "LITERAL_CATCH") => "catch",
        ("empty-block", "tokens", "LITERAL_FINALLY") => "finally",
        ("empty-block", "tokens", "LITERAL_DO") => "do",
        ("empty-block", "tokens", "LITERAL_IF") => "if",
        ("empty-block", "tokens", "LITERAL_ELSE") => "else",
        ("empty-block", "tokens", "LITERAL_FOR") => "for",
        ("empty-block", "tokens", "INSTANCE_INIT") => "instance-init",
        ("empty-block", "tokens", "STATIC_INIT") => "static-init",
        ("empty-block", "tokens", "LITERAL_SWITCH") => "switch",
        ("empty-block", "tokens", "LITERAL_SYNCHRONIZED") => "synchronized",
        ("empty-block", "tokens", "LITERAL_CASE") => "case",
        ("empty-block", "tokens", "LITERAL_DEFAULT") => "default",
        // Checkstyle takes it, and reports nothing for it.
        ("empty-block", "tokens", "ARRAY_INIT") => "array-init",
        ("need-braces", "tokens", "LITERAL_DO") => "do",
        ("need-braces", "tokens", "LITERAL_ELSE") => "else",
        ("need-braces", "tokens", "LITERAL_FOR") => "for",
        ("need-braces", "tokens", "LITERAL_IF") => "if",
        ("final-parameters" | "redundant-modifier", "tokens", "LITERAL_CATCH") => "catch",
        ("final-parameters", "tokens", "FOR_EACH_CLAUSE") => "for-each",
        ("need-braces", "tokens", "LITERAL_WHILE") => "while",
        ("need-braces", "tokens", "LITERAL_CASE") => "case",
        ("need-braces", "tokens", "LITERAL_DEFAULT") => "default",
        ("need-braces", "tokens", "LAMBDA") => "lambda",
        ("illegal-type", "tokens", "METHOD_CALL") => "method-call",
        ("illegal-type", "tokens", "METHOD_REF") => "method-ref",
        ("illegal-type", "tokens", "RECORD_PATTERN_DEF") => "record-pattern",
        ("illegal-type", "member-modifiers", "LITERAL_PUBLIC") => "public",
        ("illegal-type", "member-modifiers", "LITERAL_PROTECTED") => "protected",
        ("illegal-type", "member-modifiers", "LITERAL_PRIVATE") => "private",
        ("illegal-type", "member-modifiers", "LITERAL_STATIC") => "static",
        ("illegal-type", "member-modifiers", "FINAL") => "final",
        ("illegal-type", "member-modifiers", "ABSTRACT") => "abstract",
        // The layout rules take Checkstyle's names, in lower case.
        _ if is_layout_rule(rule) => return layout_token(token),
        _ => return general_token(rule, token),
    })
}

/// Whether a rule mirrors one of Checkstyle's checks about layout.
fn is_layout_rule(rule: &str) -> bool {
    all_rules().iter().any(|known| {
        known.meta().id == rule
            && known
                .meta()
                .checkstyle
                .is_some_and(|check| CHECKSTYLE_LAYOUT_CHECKS.contains(&check))
    })
}

/// The keywords of Java, which `illegal-token` knows by their own names.
const KEYWORDS: [&str; 51] = [
    "abstract",
    "assert",
    "boolean",
    "break",
    "byte",
    "case",
    "catch",
    "char",
    "class",
    "continue",
    "default",
    "do",
    "double",
    "else",
    "enum",
    "extends",
    "false",
    "final",
    "finally",
    "float",
    "for",
    "goto",
    "if",
    "implements",
    "import",
    "instanceof",
    "int",
    "interface",
    "long",
    "native",
    "new",
    "null",
    "package",
    "private",
    "protected",
    "public",
    "return",
    "short",
    "static",
    "strictfp",
    "super",
    "switch",
    "synchronized",
    "this",
    "throw",
    "throws",
    "transient",
    "true",
    "try",
    "void",
    "volatile",
];

/// A token that means the same to every rule that takes it: a kind of
/// declaration, mostly. `illegal-token` takes words and signs instead.
fn general_token(rule: &str, token: &str) -> Option<&'static str> {
    if rule == "unnecessary-parentheses" {
        // The rule takes Checkstyle's names, in lower case.
        const NAMES: [&str; 48] = [
            "expr",
            "ident",
            "num-double",
            "num-float",
            "num-int",
            "num-long",
            "string-literal",
            "literal-null",
            "literal-false",
            "literal-true",
            "assign",
            "band-assign",
            "bor-assign",
            "bsr-assign",
            "bxor-assign",
            "div-assign",
            "minus-assign",
            "mod-assign",
            "plus-assign",
            "sl-assign",
            "sr-assign",
            "star-assign",
            "lambda",
            "text-block-literal-begin",
            "land",
            "lor",
            "literal-instanceof",
            "gt",
            "lt",
            "ge",
            "le",
            "equal",
            "not-equal",
            "unary-minus",
            "unary-plus",
            "inc",
            "dec",
            "lnot",
            "bnot",
            "post-inc",
            "post-dec",
            "bor",
            "band",
            "bxor",
            "question",
            "dot",
            "index-op",
            "typecast",
        ];
        let name = token.to_ascii_lowercase().replace('_', "-");
        return NAMES.iter().find(|known| **known == name).copied();
    }
    if rule == "magic-number" {
        // The rule takes Checkstyle's names, in lower case.
        const NAMES: [&str; 34] = [
            "num-double",
            "num-float",
            "num-int",
            "num-long",
            "array-init",
            "assign",
            "band",
            "bnot",
            "bor",
            "bsr",
            "bxor",
            "colon",
            "div",
            "elist",
            "equal",
            "expr",
            "ge",
            "gt",
            "le",
            "literal-new",
            "lt",
            "method-call",
            "minus",
            "mod",
            "not-equal",
            "plus",
            "question",
            "rparen",
            "sl",
            "sr",
            "star",
            "typecast",
            "unary-minus",
            "unary-plus",
        ];
        let name = token.to_ascii_lowercase().replace('_', "-");
        return NAMES.iter().find(|known| **known == name).copied();
    }
    if rule == "multiple-string-literals" {
        // The rule takes Checkstyle's names, in lower case.
        const NAMES: [&str; 18] = [
            "annotation",
            "plus",
            "assign",
            "method-call",
            "literal-new",
            "literal-return",
            "literal-throw",
            "literal-case",
            "static-init",
            "instance-init",
            "variable-def",
            "method-def",
            "ctor-def",
            "class-def",
            "enum-constant-def",
            "lambda",
            "question",
            "array-init",
        ];
        let name = token.to_ascii_lowercase().replace('_', "-");
        return NAMES.iter().find(|known| **known == name).copied();
    }
    if rule == "non-empty-atclause-description" {
        return Some(match token {
            "PARAM_BLOCK_TAG" => "param",
            "RETURN_BLOCK_TAG" => "return",
            "THROWS_BLOCK_TAG" => "throws",
            "EXCEPTION_BLOCK_TAG" => "exception",
            "DEPRECATED_BLOCK_TAG" => "deprecated",
            "SINCE_BLOCK_TAG" => "since",
            _ => return None,
        });
    }
    if rule == "illegal-token" {
        return Some(match token {
            "LABELED_STAT" => "label",
            "POST_INC" => "post-increment",
            "POST_DEC" => "post-decrement",
            "INC" => "increment",
            "DEC" => "decrement",
            "QUESTION" => "conditional",
            "LITERAL_WHILE" => "while",
            _ => {
                let word = token
                    .strip_prefix("LITERAL_")
                    .unwrap_or(token)
                    .to_ascii_lowercase();
                return KEYWORDS.iter().find(|keyword| **keyword == word).copied();
            }
        });
    }
    Some(match token {
        "CLASS_DEF" => "class",
        "INTERFACE_DEF" => "interface",
        "ENUM_DEF" => "enum",
        "ANNOTATION_DEF" => "annotation",
        "RECORD_DEF" => "record",
        "ANNOTATION_FIELD_DEF" => "annotation-field",
        "ENUM_CONSTANT_DEF" => "enum-constant",
        "PARAMETER_DEF" => "parameter",
        "VARIABLE_DEF" => "variable",
        "METHOD_DEF" => "method",
        "CTOR_DEF" => "constructor",
        "COMPACT_CTOR_DEF" => "compact-constructor",
        "PATTERN_VARIABLE_DEF" => "pattern-variable",
        "RECORD_COMPONENT_DEF" => "record-component",
        "RESOURCE" => "resource",
        "LAMBDA" => "lambda",
        "PACKAGE_DEF" => "package",
        "STATIC_INIT" => "static-init",
        "INSTANCE_INIT" => "instance-init",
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
            | ("need-braces", "tokens")
            | ("empty-block", "tokens")
            | ("magic-number", "constant-waiver-parent-token")
            | ("non-empty-atclause-description", "javadoc-tokens")
            | ("multiple-string-literals", "ignore-occurrence-context")
    ) || option == "tokens"
}

/// Whether a pattern written for Java can be used as it is.
fn usable_regex(pattern: &str, what: &str, plan: &mut Plan) -> bool {
    match Pattern::new(pattern) {
        Ok(_) => true,
        Err(_) => {
            plan.note(format!(
                "the pattern `{pattern}` of `{what}` is not a regular expression WeaveJig can read; it was left out"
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
fn check(
    module: Node<'_, '_>,
    meta: &'static RuleMeta,
    path: &Path,
    read: ReadFile<'_>,
    plan: &mut Plan,
) {
    let check = check_name(module);
    let mut instance: Instance = Vec::new();
    // Recorded only once the module is converted, so that a suppression
    // by `id` of a module that was left out does not suppress the rule.
    let mut id = None;
    let mut severity = plan.severity.clone();
    for (property, value) in properties(module, path, plan) {
        match property.as_str() {
            "severity" => {
                if let Some(named) = severity_name(&value, &check, plan) {
                    severity = Some(named);
                }
                continue;
            }
            "id" => {
                id = Some(value);
                continue;
            }
            // A header is given as a file, or in a line with `\n` written
            // out for its line breaks. Either way the rule has its text.
            "headerFile" if matches!(check.as_str(), "Header" | "RegexpHeader") => {
                let Some(text) = header_file(&value, path, read) else {
                    plan.note(format!(
                        "the header file `{value}` of `{check}` could not be read; the check was left out"
                    ));
                    return;
                };
                instance.push(("header", Value::Str(text)));
                continue;
            }
            // Checkstyle comes with a header that any file starts with.
            "headerFiles" if value.ends_with("/checkstyle/any.header") => return,
            "headerFiles" if check == "MultiFileRegexpHeader" => {
                let mut headers = Vec::new();
                for file in value.split(',').map(str::trim).filter(|f| !f.is_empty()) {
                    let Some(text) = header_file(file, path, read) else {
                        // Files that match this one would be reported.
                        plan.note(format!(
                            "the header file `{file}` of `{check}` could not be read; the check was left out"
                        ));
                        return;
                    };
                    headers.push(text);
                }
                instance.push(("headers", Value::List(headers)));
                continue;
            }
            "header" if matches!(check.as_str(), "Header" | "RegexpHeader") => {
                instance.push(("header", Value::Str(value.replace("\\n", "\n"))));
                continue;
            }
            "charset" if matches!(check.as_str(), "Header" | "RegexpHeader") => continue,
            // A file check's extensions; WeaveJig checks Java files only,
            // so a check of other files has nothing to do here.
            "fileExtensions" => {
                let mut extensions = value
                    .split(',')
                    .map(|extension| extension.trim().trim_start_matches('.'))
                    .filter(|extension| !extension.is_empty())
                    .peekable();
                if extensions.peek().is_some() && !extensions.any(|extension| extension == "java") {
                    plan.note(format!(
                        "`{check}` is for `{value}` files, which WeaveJig does not check; it was left out"
                    ));
                    return;
                }
                continue;
            }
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
            // A version of Java may be written the old way: `1.8`.
            OptionDefault::Int(_) if spec.name == "jdk-version" => {
                let version = value.trim();
                version
                    .strip_prefix("1.")
                    .unwrap_or(version)
                    .parse()
                    .ok()
                    .map(Value::Int)
            }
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
                if Pattern::new(&pattern).is_err() {
                    plan.note(format!(
                        "the pattern `{pattern}` of `{check}.{property}` is not a regular expression WeaveJig can read; the check was left out"
                    ));
                    return;
                }
                Some(Value::Str(pattern))
            }
            OptionDefault::Str(_) => Some(Value::Str(match (meta.id, spec.name) {
                // Names that Checkstyle writes as constants.
                ("javadoc-content-location", "location")
                | ("newline-at-end-of-file", "line-separator")
                | ("line-ending", "line-ending")
                | (_, "option")
                | (
                    "annotation-use-style",
                    "element-style" | "closing-parens" | "trailing-array-comma",
                ) => value.trim().to_ascii_lowercase().replace('_', "-"),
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
            // The groups of imports, which Checkstyle writes as constants
            // with `###` between them.
            OptionDefault::List(_)
                if (meta.id, spec.name) == ("custom-import-order", "custom-import-order-rules") =>
            {
                Some(Value::List(
                    value
                        .split([',', '#'])
                        .map(str::trim)
                        .filter(|rule| !rule.is_empty())
                        .map(|rule| rule.to_ascii_lowercase().replace('_', "-"))
                        .collect(),
                ))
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
    let severity = severity.unwrap_or_else(|| "error".to_string());
    if severity == "ignore" {
        plan.note(format!(
            "`{check}` has severity `ignore`, which switches it off; it was left out"
        ));
        return;
    }
    for (rule, option, value) in CHECKSTYLE_DEFAULTS {
        if rule == meta.id && !instance.iter().any(|(name, _)| *name == option) {
            instance.push((option, Value::Int(value)));
        }
    }
    for (option, value) in checkstyle_options(&check) {
        if !instance.iter().any(|(name, _)| *name == option) {
            instance.push((option, value));
        }
    }
    if let Some(width) = plan.tab_width
        && meta.options.iter().any(|spec| spec.name == "tab-width")
        && !instance.iter().any(|(name, _)| *name == "tab-width")
    {
        instance.push(("tab-width", Value::Int(width)));
    }
    // What every rule can be given. `severity` is here for every module,
    // and taken out again where it is the configuration's usual one.
    let own_message = meta.options.iter().any(|spec| spec.name == "message");
    let messages: Vec<&str> = module
        .children()
        .filter(|child| child.has_tag_name("message"))
        .filter_map(|message| message.attribute("value"))
        .collect();
    match messages.as_slice() {
        [] => {}
        // One message that stands on its own is what the rule says. One
        // with places for what was found (`{0}`) cannot be.
        [message] if !own_message && !message.contains('{') => {
            instance.push(("message", Value::Str((*message).to_string())));
        }
        _ => {
            plan.own_words.insert(check.to_string());
        }
    }
    if let Some(id) = &id {
        instance.push(("id", Value::Str(id.clone())));
    }
    instance.push(("severity", Value::Str(severity)));
    // A check that is configured twice the same way is one rule.
    let instances = plan.rules.entry(meta.id).or_default();
    if !instances.contains(&instance) {
        instances.push(instance);
    }
    if let Some(id) = id {
        plan.ids.push((id, meta.id));
    }
}

/// The text of a file with a header, which is named as from the working
/// directory or from the directory of the configuration at `path`.
fn header_file(file: &str, path: &Path, read: ReadFile<'_>) -> Option<String> {
    let text = read(Path::new(file)).or_else(|| read(&path.parent()?.join(file)))?;
    Some(text.replace("\r\n", "\n"))
}

/// Reads the suppressions file a `SuppressionFilter` names.
fn suppressions_file(file: &str, optional: bool, path: &Path, read: ReadFile<'_>, plan: &mut Plan) {
    // As written, which is relative to where Checkstyle runs, or next to
    // the configuration.
    let beside = path.parent().map(|dir| dir.join(file));
    let Some(text) = read(Path::new(file)).or_else(|| beside.and_then(|path| read(&path))) else {
        // A file the configuration marks `optional` may well not be there.
        if !optional {
            plan.note(format!(
                "the suppressions file `{file}` could not be read; its suppressions are missing"
            ));
        }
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
            .filter(|meta| meta.checkstyle_check().is_some())
            .map(|meta| meta.id)
            .collect();
        // The rules whose check `checks` matches. The pattern is looked for
        // in the check's class name, so `JavadocMethod` is found in
        // `MissingJavadocMethodCheck` too, as it is by Checkstyle.
        let by_checks: Option<BTreeSet<&'static str>> = match suppress.attribute("checks") {
            Some(checks) => {
                let Ok(checks) = Pattern::new(checks) else {
                    usable_regex(checks, "a suppression's `checks`", plan);
                    continue;
                };
                Some(
                    all_rules()
                        .iter()
                        .map(|rule| rule.meta())
                        .filter(|meta| {
                            meta.checkstyle_check()
                                .is_some_and(|check| checks.is_match(&checkstyle_class_name(check)))
                        })
                        .map(|meta| meta.id)
                        .collect(),
                )
            }
            None => None,
        };
        // The converted modules with that `id`: each is a run of a rule
        // that carries the id, which a suppression can name.
        let by_id: Option<Vec<String>> = suppress.attribute("id").map(|id| {
            plan.ids
                .iter()
                .filter(|(known, rule)| {
                    known == id && by_checks.as_ref().is_none_or(|rules| rules.contains(rule))
                })
                .map(|(known, _)| known.clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect()
        });
        // Checkstyle suppresses what matches every part that is given, and
        // everything when no part is.
        let rules: Vec<String> = match (by_checks, by_id) {
            (_, Some(ids)) => ids,
            (Some(rules), None) if rules.len() == mirrored.len() => vec!["all".to_string()],
            (Some(rules), None) => rules.iter().map(|rule| (*rule).to_string()).collect(),
            (None, None) => vec!["all".to_string()],
        };
        if rules.is_empty() {
            plan.note(format!(
                "the suppression of `{what}` in `{files}` matches no rule WeaveJig has; it was left out"
            ));
            continue;
        }
        plan.suppressions.push((files.to_string(), rules));
    }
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

/// PMD rules under the names they had before PMD renamed them, most in
/// PMD 7, and the name each has now.
const PMD_RENAMED: [(&str, &str); 18] = [
    ("BadComparison", "ComparisonWithNaN"),
    (
        "DefaultLabelNotLastInSwitchStmt",
        "DefaultLabelNotLastInSwitch",
    ),
    ("DoNotCallSystemExit", "DoNotTerminateVM"),
    ("InvalidSlf4jMessageFormat", "InvalidLogMessageFormat"),
    (
        "JUnit4TestShouldUseAfterAnnotation",
        "UnitTestShouldUseAfterAnnotation",
    ),
    (
        "JUnit4TestShouldUseBeforeAnnotation",
        "UnitTestShouldUseBeforeAnnotation",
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
    (
        "UnsynchronizedStaticDateFormatter",
        "UnsynchronizedStaticFormatter",
    ),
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
            // One of a few words, which are in kebab case here.
            ("ModifierOrder", "typeAnnotations")
            | ("CommentRequired", _)
            | ("LocalVariableDeclarationShouldBeAtStartOfBlock", "sortBy") => {
                Some(Value::Str(kebab(value.trim())))
            }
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
                    if Pattern::new(&pattern).is_err() {
                        plan.note(format!(
                            "the pattern `{value}` of `{name}.{property}` is not a regular expression WeaveJig can read; the rule was left out"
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
                && !meta.old_java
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
        if meta.old_java {
            plan.note(format!(
                "PMD's `{name}` is for old versions of Java and does nothing on current ones; `{}` was left out",
                meta.id
            ));
        } else {
            pmd_select(meta, name, &properties, plan);
        }
        return;
    }
    if PMD_KEYWORD_RULES.contains(&name) {
        plan.note(format!(
            "PMD's `{name}` needs no rule: what it reports is a syntax error, which WeaveJig always reports"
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
    let sources: Vec<String> = inputs.iter().map(|(path, _)| files::name(path)).collect();
    let mut toml = format!(
        "# Converted from {} by `weavejig migrate`.\n\n[lint]\nselect = [\n",
        sources.join(" and ")
    );
    for rule in plan.rules.keys() {
        toml.push_str(&format!("  {},\n", toml_string(rule)));
    }
    toml.push_str("]\n");

    // Checkstyle fails for errors only, and every check reports errors
    // unless it is told otherwise. Where they all do, nothing needs saying:
    // any diagnostic fails. Otherwise the severity most of them have is the
    // configuration's, and the others keep theirs.
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for instance in plan.rules.values().flatten() {
        if let Some((_, Value::Str(severity))) =
            instance.iter().find(|(name, _)| *name == "severity")
        {
            *counts.entry(severity.clone()).or_default() += 1;
        }
    }
    let usual = counts
        .iter()
        .max_by_key(|(severity, count)| (**count, severity.as_str() == "error"))
        .map_or_else(|| "error".to_string(), |(severity, _)| severity.clone());
    let uniform = counts.len() <= 1 && usual == "error";
    // PMD fails for whatever its rules find. Where the configuration's
    // severity is one that does not fail, its rules say so for themselves:
    // they are those without a severity, which every module of
    // Checkstyle's has by now.
    if usual != "error" {
        for instances in plan.rules.values_mut() {
            if instances.is_empty() {
                instances.push(Vec::new());
            }
            for instance in instances.iter_mut() {
                if !instance.iter().any(|(name, _)| *name == "severity") {
                    instance.push(("severity", Value::Str("error".to_string())));
                }
            }
        }
    }
    for instance in plan.rules.values_mut().flatten() {
        instance.retain(|(name, value)| {
            *name != "severity" || !matches!(value, Value::Str(severity) if *severity == usual)
        });
    }
    if !uniform {
        toml.push_str(&format!(
            "severity = {}\nfail-on = 'error'\n",
            toml_string(&usual)
        ));
    }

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
    for entry in &plan.comments {
        toml.push_str("\n[[lint.suppression-comments]]\n");
        for (name, value) in entry {
            toml.push_str(&format!("{name} = {}\n", toml_value(value)));
        }
    }

    let mut notes = Vec::new();
    if !plan.other_files.is_empty() {
        let other: Vec<&str> = plan.other_files.iter().map(String::as_str).collect();
        notes.push(format!(
            "left out, being about files that are not Java: {}",
            other.join(", ")
        ));
    }
    if !plan.no_rule.is_empty() {
        let missing: Vec<&str> = plan.no_rule.iter().map(String::as_str).collect();
        notes.push(format!("no rule yet for: {}", missing.join(", ")));
    }
    if !plan.tree_queries.is_empty() {
        let queries: Vec<&str> = plan.tree_queries.iter().map(String::as_str).collect();
        notes.push(format!(
            "no rule for, since they are about the syntax tree Checkstyle makes, which WeaveJig does not have: {}",
            queries.join(", ")
        ));
    }
    if !plan.needs_types.is_empty() {
        let missing: Vec<&str> = plan.needs_types.iter().map(String::as_str).collect();
        notes.push(format!(
            "no rule for, since they need the types of the whole program, which WeaveJig does not read: {}",
            missing.join(", ")
        ));
    }
    notes.append(&mut plan.notes);
    if !plan.own_words.is_empty() {
        let checks: Vec<&str> = plan.own_words.iter().map(String::as_str).collect();
        notes.push(format!(
            "custom messages with `{{0}}` in them, or several for one check, were not converted; these report in WeaveJig's words: {}",
            checks.join(", ")
        ));
    }
    Migration {
        toml,
        notes,
        without_rule: plan
            .no_rule
            .into_iter()
            .chain(plan.tree_queries)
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
    <module name="MatchXpath">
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
  'constant-name',
  'illegal-import',
  'indentation',
  'javadoc-method',
  'javadoc-variable',
  'line-length',
  'regexp-singleline',
  'regexp-singleline-java',
  'whitespace-around',
]
severity = 'error'
fail-on = 'error'

[lint.rules.atclause-order]
target = ['class', 'method', 'constructor']

[lint.rules.constant-name]
format = '^(?!^LOGGER$).*$'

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
severity = 'warning'

[lint.rules.regexp-singleline-java]
format = 'String\.format'
ignore-comments = true
id = 'noFormat'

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
rules = ['noFormat']
"#;
        assert_eq!(migration.toml, expected);
        let notes = migration.notes.join("\n");
        assert!(notes.contains("no rule yet for: JavadocStyle"));
        assert!(notes.contains("which WeaveJig does not have: MatchXpath"));
        assert_eq!(migration.without_rule, ["JavadocStyle", "MatchXpath"]);
        assert!(notes.contains("`SuppressionXpathFilter` has no counterpart"));
        assert!(notes.contains("`UpperEll` has severity `ignore`"));
        assert!(notes.contains("for some lines only"));

        // What comes out is a configuration WeaveJig reads.
        let config = Config::parse(&migration.toml).unwrap();
        let rules = config.rules(&SelectionOverrides::default()).unwrap();
        assert_eq!(rules.len(), 11);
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
    fn a_tree_walker_has_a_tab_width_of_its_own() {
        let xml = r#"<?xml version="1.0"?>
<module name="Checker">
  <property name="tabWidth" value="2"/>
  <module name="TreeWalker">
    <property name="tabWidth" value="4"/>
    <module name="Indentation"/>
  </module>
  <module name="LineLength"/>
</module>
"#;
        let migration = run(xml, &[]);
        let toml = &migration.toml;
        assert!(
            toml.contains("[lint.rules.indentation]\ntab-width = 4\n"),
            "{toml}"
        );
        // What is outside the `TreeWalker` keeps the `Checker`'s.
        assert!(
            toml.contains("[lint.rules.line-length]\nmax = 80\ntab-width = 2\n"),
            "{toml}"
        );
        assert!(
            migration
                .notes
                .iter()
                .all(|note| !note.contains("tabWidth")),
            "{:?}",
            migration.notes
        );
    }

    #[test]
    fn layout_checks_keep_their_settings() {
        let xml = r#"<?xml version="1.0"?>
<module name="Checker">
  <property name="tabWidth" value="4"/>
  <module name="TreeWalker">
    <module name="Indentation">
      <property name="basicOffset" value="2"/>
      <property name="lineWrappingIndentation" value="4"/>
      <property name="forceStrictCondition" value="true"/>
    </module>
    <module name="LeftCurly">
      <property name="option" value="NL"/>
      <property name="tokens" value="CLASS_DEF, METHOD_DEF, LITERAL_IF"/>
    </module>
    <module name="RightCurly">
      <property name="option" value="alone_or_singleline"/>
    </module>
    <module name="OperatorWrap">
      <property name="option" value="eol"/>
      <property name="tokens" value="PLUS, LAND, QUESTION"/>
    </module>
    <module name="ImportOrder">
      <property name="groups" value="java,javax,/^org\\./"/>
      <property name="option" value="TOP"/>
      <property name="separated" value="true"/>
    </module>
    <module name="CustomImportOrder">
      <property name="customImportOrderRules" value="STATIC###SAME_PACKAGE(3)###THIRD_PARTY_PACKAGE"/>
      <property name="specialImportsRegExp" value="^com\\.example\\."/>
    </module>
  </module>
</module>
"#;
        let migration = run(xml, &[]);
        for expected in [
            "[lint.rules.indentation]\nbasic-offset = 2\nline-wrapping-indentation = 4\nforce-strict-condition = true\ntab-width = 4\n",
            "[lint.rules.left-curly]\noption = 'nl'\ntokens = ['class-def', 'method-def', 'literal-if']\n",
            "[lint.rules.right-curly]\noption = 'alone-or-singleline'\n",
            "[lint.rules.operator-wrap]\noption = 'eol'\ntokens = ['plus', 'land', 'question']\n",
            "option = 'top'\nseparated = true\n",
            "custom-import-order-rules = ['static', 'same-package(3)', 'third-party-package']\n",
        ] {
            assert!(
                migration.toml.contains(expected),
                "{expected}\n{}",
                migration.toml
            );
        }
        // Nothing about layout is left out.
        assert!(
            migration.without_rule.is_empty(),
            "{:?}",
            migration.without_rule
        );
        assert!(
            migration.notes.iter().all(|note| !note.contains("layout")),
            "{:?}",
            migration.notes
        );
        let config = Config::parse(&migration.toml).unwrap();
        config.rules(&SelectionOverrides::default()).unwrap();
    }

    #[test]
    fn tokens_of_operators_and_of_declarations_are_renamed() {
        let xml = r#"<?xml version="1.0"?>
<module name="Checker">
  <module name="TreeWalker">
    <module name="BooleanExpressionComplexity">
      <property name="tokens" value="LAND, LOR"/>
    </module>
    <module name="ExecutableStatementCount">
      <property name="tokens" value="METHOD_DEF, CTOR_DEF, STATIC_INIT"/>
    </module>
  </module>
</module>
"#;
        let migration = run(xml, &[]);
        assert!(
            migration.toml.contains("tokens = ['land', 'lor']"),
            "{}",
            migration.toml
        );
        assert!(
            migration
                .toml
                .contains("tokens = ['method', 'constructor', 'static-init']"),
            "{}",
            migration.toml
        );
        assert!(
            !migration
                .notes
                .join("\n")
                .contains("does not know the token")
        );
    }

    #[test]
    fn pmd_rules_still_fail_beside_checks_that_warn() {
        let checkstyle = r#"<?xml version="1.0"?>
<module name="Checker">
  <property name="severity" value="warning"/>
  <module name="TreeWalker">
    <module name="UpperEll"/>
  </module>
</module>
"#;
        let pmd = r#"<?xml version="1.0"?>
<ruleset name="ours" xmlns="http://pmd.sourceforge.net/ruleset/2.0.0">
  <rule ref="category/java/bestpractices.xml/AvoidUsingHardCodedIP"/>
  <rule ref="category/java/codestyle.xml/ModifierOrder">
    <properties><property name="typeAnnotations" value="onType"/></properties>
  </rule>
  <rule ref="category/java/errorprone.xml/AvoidEnumAsIdentifier"/>
</ruleset>
"#;
        let migration = migrate(
            &[
                (PathBuf::from("checkstyle.xml"), checkstyle.to_string()),
                (PathBuf::from("pmd.xml"), pmd.to_string()),
            ],
            &|_| None,
        )
        .unwrap();
        assert!(
            migration
                .toml
                .contains("severity = 'warning'\nfail-on = 'error'\n"),
            "{}",
            migration.toml
        );
        let config = Config::parse(&migration.toml).unwrap();
        let rules = config.rules(&SelectionOverrides::default()).unwrap();
        let severity_of = |id: &str| {
            let entry = rules.iter().position(|rule| rule.meta().id == id).unwrap();
            rules.settings(entry).severity.unwrap_or(rules.severity())
        };
        let ip = rule_for_pmd("AvoidUsingHardCodedIP").unwrap().id;
        assert_eq!(severity_of(ip), weavejig_linter::Severity::Error);
        assert_eq!(
            severity_of("modifier-order-pmd"),
            weavejig_linter::Severity::Error
        );
        assert_eq!(severity_of("upper-ell"), weavejig_linter::Severity::Warning);
    }

    #[test]
    fn a_severity_checkstyle_does_not_have_is_left_out() {
        let xml = r#"<?xml version="1.0"?>
<module name="Checker">
  <property name="severity" value="${checkstyle.severity}"/>
  <module name="TreeWalker">
    <module name="UpperEll">
      <property name="severity" value="loud"/>
    </module>
  </module>
</module>
"#;
        let migration = run(xml, &[]);
        let notes = migration.notes.join("\n");
        assert!(
            notes.contains("the severity `${checkstyle.severity}` of `Checker` is not one of"),
            "{notes}"
        );
        assert!(
            notes.contains("the severity `loud` of `UpperEll`"),
            "{notes}"
        );
        // The check is an error, as it is without a severity, and the
        // configuration loads.
        assert!(!migration.toml.contains("severity"), "{}", migration.toml);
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
    fn a_property_given_twice_is_one_list() {
        let migration = run(
            r#"<module name="Checker"><module name="TreeWalker">
              <module name="IllegalImport">
                <property name="illegalPkgs" value="java.sql"/>
                <property name="illegalPkgs" value="java.awt, sun"/>
              </module>
            </module></module>"#,
            &[],
        );
        assert!(
            migration
                .toml
                .contains("packages = ['java.sql', 'java.awt', 'sun']"),
            "{}",
            migration.toml
        );
        // And the result is a configuration: no key is there twice.
        Config::parse(&migration.toml).unwrap();
    }

    #[test]
    fn header_files_are_read() {
        let config = |files: &str| {
            format!(
                r#"<module name="Checker"><module name="MultiFileRegexpHeader">
                     <property name="headerFiles" value="{files}"/>
                   </module></module>"#
            )
        };
        let files = [("a.header", "^// A$\r\n"), ("b.header", "^// B$")];
        let migration = run(&config("a.header, b.header"), &files);
        assert!(
            migration
                .toml
                .contains(r#"headers = ["^// A$\n", '^// B$']"#),
            "{}",
            migration.toml
        );
        let migration = run(&config("a.header, c.header"), &files);
        assert!(!migration.toml.contains("header"), "{}", migration.toml);
        assert!(
            migration.notes[0].contains("`c.header`"),
            "{:?}",
            migration.notes
        );
        let any = "/com/puppycrawl/tools/checkstyle/any.header";
        assert!(run(&config(any), &files).notes.is_empty());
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
  <rule ref="category/java/design.xml/LawOfDemeter"/>
  <rule ref="category/java/codestyle.xml/UnnecessaryImport"/>
  <rule ref="category/java/codestyle.xml/ModifierOrder">
    <properties><property name="typeAnnotations" value="onType"/></properties>
  </rule>
  <rule ref="category/java/errorprone.xml/AvoidEnumAsIdentifier"/>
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
        assert!(toml.contains("  'unnecessary-import',\n"));
        assert!(toml.contains("[lint.rules.modifier-order-pmd]\ntype-annotations = 'on-type'\n"));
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
        assert!(notes.contains("PMD LawOfDemeter"));
        assert!(notes.contains("PMD's `AvoidEnumAsIdentifier` needs no rule"));
        assert!(notes.contains("`rulesets/java/quickstart.xml` is not to a category"));
        assert!(notes.contains(
            "no option for the property `ignoreExplicitConstructorInvocation` of `UncommentedEmptyConstructor`"
        ));
        assert!(
            notes.contains("`violationSuppressXPath` of `AssignmentInOperand` was not converted")
        );
        assert_eq!(
            migration.without_rule,
            ["PMD LawOfDemeter", "PMD NoSuchRule"]
        );
        Config::parse(&migration.toml).unwrap();
    }

    #[test]
    fn pmd_rules_for_old_java_are_left_out() {
        let xml = r#"<?xml version="1.0"?>
<ruleset name="probe" xmlns="http://pmd.sourceforge.net/ruleset/2.0.0">
  <rule ref="category/java/bestpractices.xml"/>
  <rule ref="category/java/bestpractices.xml/AccessorClassGeneration"/>
</ruleset>
"#;
        let migration = migrate(&[(PathBuf::from("pmd.xml"), xml.to_string())], &|_| None).unwrap();
        assert!(migration.toml.contains("'avoid-reassigning-parameters'"));
        assert!(!migration.toml.contains("'accessor-"), "{}", migration.toml);
        let notes = migration.notes.join("\n");
        assert!(
            notes.contains("`accessor-class-generation` was left out"),
            "{notes}"
        );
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
