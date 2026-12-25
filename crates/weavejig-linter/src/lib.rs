//! Syntax-level lint rules for Java, with automatic fixes.
//!
//! Rules are reimplemented from the documented and observed behaviour of
//! Checkstyle and PMD. Each rule records which reference check it mirrors so
//! the scoring harness can compare diagnostics rule by rule.
//!
//! A run is described by a [`RuleSet`]: which rules are on, and the value of
//! each of their options. [`lint`] parses a source file, offers every node
//! and token of its tree to every enabled rule, and drops the diagnostics
//! that the source itself suppresses (see [`suppress`]).

mod ast;
mod checkstyle;
mod classes;
mod context;
mod fix;
mod flow;
mod frames;
mod javadoc;
mod layout;
mod options;
mod pattern;
mod rules;
mod ruleset;
mod scope;
mod selector;
mod suppress;
mod types;
mod usages;

use weavejig_syntax::{
    LineIndex, NodeOrToken, SyntaxKind, SyntaxNode, SyntaxToken, TextRange, WalkEvent,
};

pub use crate::checkstyle::{CHECKSTYLE_FILE_CHECKS, checkstyle_class_name};
pub use crate::context::{Context, Source};
pub use crate::fix::{FixOutcome, apply_fixes, fix_all};
pub use crate::options::{OptionDefault, OptionError, OptionSpec, Options, RawValue};
pub use crate::pattern::{Flags, Pattern};
pub use crate::ruleset::{RuleSet, Selection, SelectionError, Settings};
pub use crate::selector::{is_group, is_selector, mirrors, selects, suggestion};
pub use crate::suppress::{CommentFilter, Covers, Marks, SuppressionNames};

/// Checkstyle's checks about layout: indentation, whitespace, and where
/// braces and line breaks go. Each has a rule that mirrors it, for a
/// project that keeps the layout it has instead of the formatter's; the
/// formatter needs none of them. Sorted.
pub const CHECKSTYLE_LAYOUT_CHECKS: [&str; 32] = [
    "AnnotationLocation",
    "ArrayBracketNoWhitespace",
    "ClassHeaderWrapOpenjdk",
    "CommentsIndentation",
    "CustomImportOrder",
    "EmptyForInitializerPad",
    "EmptyForIteratorPad",
    "EmptyLineSeparator",
    "EmptyLineWrappingInBlock",
    "GenericWhitespace",
    "GoogleRightCurly",
    "ImportOrder",
    "Indentation",
    "LeftCurly",
    "MethodParamPad",
    "NoLineWrap",
    "NoWhitespaceAfter",
    "NoWhitespaceBefore",
    "NoWhitespaceBeforeCaseDefaultColon",
    "OpenjdkAnnotationLocation",
    "OpenjdkMethodParameterAlignment",
    "OpenjdkMethodThrowsAlignment",
    "OperatorWrap",
    "ParenPad",
    "RightCurly",
    "SeparatorWrap",
    "SingleSpaceSeparator",
    "TextBlockGoogleStyleFormatting",
    "TypecastParenPad",
    "WhitespaceAfter",
    "WhitespaceAround",
    "WhitespaceBeforeEmptyBody",
];

/// The name the options of the layout rules have for one of Checkstyle's
/// kinds of token: `METHOD_DEF` is `method-def`. `None` for a kind that
/// no layout rule takes.
pub fn layout_token(checkstyle: &str) -> Option<&'static str> {
    layout::Cs::named(checkstyle).map(layout::Cs::name)
}

/// Checkstyle's checks of files that are not Java: property files, mostly.
/// WeaveJig reads Java only. Sorted.
pub const CHECKSTYLE_OTHER_FILE_CHECKS: [&str; 3] =
    ["OrderedProperties", "Translation", "UniqueProperties"];

/// PMD's rules against words that have since become keywords, for code from
/// before Java 1.4 and 1.5. WeaveJig reads the Java of today, in which what
/// they report is a syntax error. Sorted.
pub const PMD_KEYWORD_RULES: [&str; 2] = ["AvoidAssertAsIdentifier", "AvoidEnumAsIdentifier"];

/// PMD's rules that cannot be decided well from one file: what
/// `LawOfDemeter` reports hangs on the classes of other files and on how
/// PMD follows values through a method. Sorted.
pub const PMD_TYPE_RULES: [&str; 1] = ["LawOfDemeter"];

/// The rule id used for lexical and syntax errors.
pub const SYNTAX_ERROR: &str = "syntax-error";

/// How much a diagnostic matters. A run fails for the diagnostics that are
/// at least as severe as it was told to fail on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Info,
    #[default]
    Warning,
    Error,
}

impl Severity {
    pub const NAMES: [&'static str; 3] = ["info", "warning", "error"];

    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Info => "info",
            Severity::Warning => "warning",
            Severity::Error => "error",
        }
    }

    pub fn parse(name: &str) -> Option<Severity> {
        match name {
            "info" => Some(Severity::Info),
            "warning" => Some(Severity::Warning),
            "error" => Some(Severity::Error),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// Id of the rule that produced this diagnostic, or [`SYNTAX_ERROR`].
    pub rule: &'static str,
    /// One line.
    pub message: String,
    pub range: TextRange,
    pub fix: Option<Fix>,
    /// As the run's configuration has it for the rule; a syntax error is
    /// always an error.
    pub severity: Severity,
    /// Which entry of the [`RuleSet`] reported this: a rule that runs
    /// several times is several entries.
    pub entry: usize,
}

impl Diagnostic {
    pub fn new(
        meta: &'static RuleMeta,
        range: TextRange,
        message: impl Into<String>,
    ) -> Diagnostic {
        let mut message = message.into();
        // Code that a message quotes may go over several lines.
        if message.contains(['\n', '\r']) {
            message = message
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
        }
        Diagnostic {
            rule: meta.id,
            message,
            range,
            fix: None,
            severity: Severity::Warning,
            entry: 0,
        }
    }

    pub fn with_fix(mut self, description: impl Into<String>, edits: Vec<Edit>) -> Diagnostic {
        self.fix = Some(Fix {
            description: description.into(),
            edits,
        });
        self
    }
}

/// A set of edits that together resolve one diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fix {
    pub description: String,
    pub edits: Vec<Edit>,
}

/// Replaces the text in `range` with `replacement`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub range: TextRange,
    pub replacement: String,
}

impl Edit {
    pub fn replace(range: TextRange, replacement: impl Into<String>) -> Edit {
        Edit {
            range,
            replacement: replacement.into(),
        }
    }

    pub fn insert(offset: weavejig_syntax::TextSize, text: impl Into<String>) -> Edit {
        Edit {
            range: TextRange::empty(offset),
            replacement: text.into(),
        }
    }

    pub fn delete(range: TextRange) -> Edit {
        Edit {
            range,
            replacement: String::new(),
        }
    }
}

/// A PMD rule, by the category it is in and its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PmdRule {
    pub category: &'static str,
    pub name: &'static str,
}

#[derive(Debug)]
pub struct RuleMeta {
    /// Stable kebab-case identifier, used in configuration and output.
    pub id: &'static str,
    pub summary: &'static str,
    /// The Checkstyle check this rule mirrors, if any.
    pub checkstyle: Option<&'static str>,
    /// A Checkstyle check the rule does the work of once its options are
    /// set for it, as `weavejig migrate` sets them: with its defaults the
    /// rule is not that check.
    pub checkstyle_configured: Option<&'static str>,
    /// The PMD rule this rule mirrors, if any.
    pub pmd: Option<PmdRule>,
    /// Whether the rule can offer a fix for at least some violations.
    pub fixable: bool,
    /// Whether the rule runs when the configuration selects nothing. Rules
    /// that are a matter of taste, or noisy on ordinary code, are opt-in.
    pub default: bool,
    /// Whether the rule is about old versions of Java only, for which PMD
    /// does not run it on current ones either. Such a rule runs if it is
    /// named, but is in no group of PMD's rules.
    pub old_java: bool,
    pub options: &'static [OptionSpec],
}

impl RuleMeta {
    /// A rule that is on by default, mirrors nothing, and has no fix and no
    /// options. The methods below change that.
    pub const fn new(id: &'static str, summary: &'static str) -> RuleMeta {
        RuleMeta {
            id,
            summary,
            checkstyle: None,
            checkstyle_configured: None,
            pmd: None,
            fixable: false,
            default: true,
            old_java: false,
            options: &[],
        }
    }

    pub const fn checkstyle(mut self, check: &'static str) -> RuleMeta {
        self.checkstyle = Some(check);
        self
    }

    /// See [`RuleMeta::checkstyle_configured`].
    pub const fn checkstyle_configured(mut self, check: &'static str) -> RuleMeta {
        self.checkstyle_configured = Some(check);
        self
    }

    /// The Checkstyle check a configuration of Checkstyle's is converted
    /// from: the one the rule mirrors, or the one it can be set up as.
    pub fn checkstyle_check(&self) -> Option<&'static str> {
        self.checkstyle.or(self.checkstyle_configured)
    }

    /// `category` is the PMD rule category, as in its ruleset file's name:
    /// `codestyle` for `category/java/codestyle.xml`.
    pub const fn pmd(mut self, category: &'static str, name: &'static str) -> RuleMeta {
        self.pmd = Some(PmdRule { category, name });
        self
    }

    pub const fn fixable(mut self) -> RuleMeta {
        self.fixable = true;
        self
    }

    /// Leaves the rule out of the default selection.
    pub const fn opt_in(mut self) -> RuleMeta {
        self.default = false;
        self
    }

    /// Leaves the rule out of the default selection and of PMD's groups. See
    /// [`RuleMeta::old_java`].
    pub const fn old_java(mut self) -> RuleMeta {
        self.default = false;
        self.old_java = true;
        self
    }

    pub const fn options(mut self, options: &'static [OptionSpec]) -> RuleMeta {
        self.options = options;
        self
    }
}

/// A lint rule. The linter walks the tree once and offers every node and
/// token to every enabled rule.
pub trait Rule: Sync {
    fn meta(&self) -> &'static RuleMeta;

    /// Called once per file, before the tree is walked. For rules about the
    /// file as a whole, or that need to look at all of it at once.
    fn check_file(&self, _ctx: &Context<'_>, _out: &mut Vec<Diagnostic>) {}

    /// The kinds of node the rule looks at. It is not offered any other.
    fn kinds(&self) -> &'static [SyntaxKind] {
        &[]
    }

    /// Called for every node that is of one of the [`kinds`](Rule::kinds).
    fn check_node(&self, _node: &SyntaxNode, _ctx: &Context<'_>, _out: &mut Vec<Diagnostic>) {}

    /// Whether the rule looks at tokens. Most rules are about nodes, and
    /// most of a tree is tokens, so only the rules that ask are offered them.
    fn checks_tokens(&self) -> bool {
        false
    }

    /// Called for every token that is not whitespace or a comment, if
    /// [`checks_tokens`](Rule::checks_tokens) says so.
    fn check_token(&self, _token: &SyntaxToken, _ctx: &Context<'_>, _out: &mut Vec<Diagnostic>) {}
}

/// Every rule WeaveJig implements, in id order.
pub fn all_rules() -> &'static [&'static dyn Rule] {
    rules::ALL
}

/// Lints Java source text.
///
/// If the text does not parse, the result holds only [`SYNTAX_ERROR`]
/// diagnostics: rules are not run on trees that contain errors, since their
/// findings there would be unreliable.
pub fn lint<'a>(source: impl Into<Source<'a>>, rules: &RuleSet) -> Vec<Diagnostic> {
    let source = source.into();
    let parse = weavejig_syntax::parse(source.text);
    if !parse.is_ok() {
        return parse
            .errors()
            .iter()
            .map(|error| Diagnostic {
                rule: SYNTAX_ERROR,
                message: error.message.clone(),
                range: error.range,
                fix: None,
                severity: Severity::Error,
                entry: 0,
            })
            .collect();
    }
    lint_tree(&parse.syntax(), source, rules)
}

/// Runs `rules` over the error-free syntax tree of `source`.
pub fn lint_tree(root: &SyntaxNode, source: Source<'_>, rules: &RuleSet) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    if rules.is_empty() {
        return diagnostics;
    }
    let lines = LineIndex::new(source.text);
    let facts = context::Facts::default();
    let contexts: Vec<(&'static dyn Rule, Context<'_>)> = rules
        .entries()
        .map(|(rule, options)| {
            let ctx = Context::new(source, root, &lines, options, rules.base_dir(), &facts);
            (rule, ctx)
        })
        .collect();
    // Every diagnostic is marked with the entry that reported it, which
    // decides its severity and what may suppress it.
    let mark = |diagnostics: &mut Vec<Diagnostic>, from: usize, entry: usize| {
        for diagnostic in &mut diagnostics[from..] {
            diagnostic.entry = entry;
        }
    };
    for (entry, (rule, ctx)) in contexts.iter().enumerate() {
        let from = diagnostics.len();
        rule.check_file(ctx, &mut diagnostics);
        mark(&mut diagnostics, from, entry);
    }
    let token_rules: Vec<(usize, &(&'static dyn Rule, Context<'_>))> = contexts
        .iter()
        .enumerate()
        .filter(|(_, (rule, _))| rule.checks_tokens())
        .collect();
    // For each kind of node, the rules that look at it.
    let mut by_kind: Vec<Vec<usize>> = vec![Vec::new(); SyntaxKind::NODES.len()];
    let first_kind = SyntaxKind::NODES[0] as usize;
    for (entry, (rule, _)) in contexts.iter().enumerate() {
        for kind in rule.kinds() {
            by_kind[*kind as usize - first_kind].push(entry);
        }
    }
    for event in root.preorder_with_tokens() {
        let WalkEvent::Enter(element) = event else {
            continue;
        };
        match element {
            NodeOrToken::Node(node) => {
                for &entry in &by_kind[node.kind() as usize - first_kind] {
                    let (rule, ctx) = &contexts[entry];
                    let from = diagnostics.len();
                    rule.check_node(&node, ctx, &mut diagnostics);
                    mark(&mut diagnostics, from, entry);
                }
            }
            NodeOrToken::Token(token) if !token.kind().is_trivia() => {
                for (entry, (rule, ctx)) in &token_rules {
                    let from = diagnostics.len();
                    rule.check_token(&token, ctx, &mut diagnostics);
                    mark(&mut diagnostics, from, *entry);
                }
            }
            NodeOrToken::Token(_) => {}
        }
    }
    ast::forget_names();
    let suppressions = suppress::Suppressions::collect(
        root,
        &lines,
        source.text,
        rules.suppression_names(),
        rules.comment_filters(),
    );
    if !suppressions.is_empty() {
        diagnostics.retain(|diagnostic| {
            let Some(meta) = rules.meta(diagnostic.rule) else {
                return true;
            };
            let line = lines.line_col(source.text, diagnostic.range.start()).line;
            let id = rules.settings(diagnostic.entry).id.as_deref();
            !suppressions.covers(meta, id, diagnostic.range.start(), line)
        });
    }
    for diagnostic in &mut diagnostics {
        diagnostic
            .fix
            .take_if(|fix| fix::drops_comment(root, source.text, fix));
        let settings = rules.settings(diagnostic.entry);
        diagnostic.severity = settings.severity.unwrap_or(rules.severity());
        if let Some(message) = &settings.message {
            diagnostic.message.clone_from(message);
        }
    }
    diagnostics.sort_by_key(|d| (d.range.start(), d.range.end(), d.rule));
    diagnostics
}
