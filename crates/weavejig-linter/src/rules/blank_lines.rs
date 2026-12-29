//! The rule about the empty lines between declarations.
//!
//! An empty line is a line with nothing but whitespace in it. The rule
//! counts them in the text between two tokens, comments included: a
//! comment above a declaration belongs to it, so the empty line that
//! separates the declaration from the one before may be above the comment.

use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, TextSize, child_token,
    first_token, last_token, next_significant_token,
};

use crate::layout::{Cs, indentation, is_whitespace};
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// Declarations are separated by an empty line: the `package` statement,
/// the imports as a group, and each type, method, constructor, initializer
/// and field.
///
/// The empty line is asked for before what follows a declaration, which
/// may be a statement after a local class or a stray `;`. Enum constants
/// follow each other as they like. With `allow-no-empty-line-between-fields`
/// fields may too.
///
/// `allow-multiple-empty-lines = false` also reports more than one empty
/// line before a declaration or before the `}` that follows the last one,
/// and `allow-multiple-empty-lines-inside-class-members = false` more than
/// one inside a method, a constructor or an initializer.
pub(crate) struct EmptyLineSeparator;

static META: RuleMeta = RuleMeta::new(
    "empty-line-separator",
    "declarations should be separated by an empty line",
)
.checkstyle("EmptyLineSeparator")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "allow-multiple-empty-lines",
        default: OptionDefault::Bool(true),
        help: "accept more than one empty line between declarations",
    },
    OptionSpec {
        name: "allow-multiple-empty-lines-inside-class-members",
        default: OptionDefault::Bool(true),
        help: "accept more than one empty line inside a method, a constructor or an initializer",
    },
    OptionSpec {
        name: "allow-no-empty-line-between-fields",
        default: OptionDefault::Bool(false),
        help: "accept fields that follow each other with no empty line between them",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "package-def",
            "import",
            "static-import",
            "module-import",
            "class-def",
            "interface-def",
            "enum-def",
            "enum-constant-def",
            "static-init",
            "instance-init",
            "method-def",
            "ctor-def",
            "variable-def",
            "record-def",
            "compact-ctor-def",
        ]),
        help: "the declarations to check, by Checkstyle's names in lower case",
    },
]);

/// What a declaration is to the rule, if the rule looks at it. The methods
/// of an annotation type are not looked at, and of fields only those of a
/// type that has a name.
fn declared(node: &SyntaxNode) -> Option<Cs> {
    let owner = || {
        node.parent()
            .filter(|body| body.kind() == CLASS_BODY)
            .and_then(|body| body.parent())
            .map(|owner| owner.kind())
    };
    Some(match node.kind() {
        PACKAGE_DECL => Cs::PackageDef,
        IMPORT_DECL if child_token(node, STATIC_KW).is_some() => Cs::StaticImport,
        IMPORT_DECL => Cs::Import,
        CLASS_DECL => Cs::ClassDef,
        INTERFACE_DECL => Cs::InterfaceDef,
        ENUM_DECL => Cs::EnumDef,
        RECORD_DECL => Cs::RecordDef,
        ENUM_CONSTANT => Cs::EnumConstantDef,
        INITIALIZER_BLOCK if is_static_initializer(node) => Cs::StaticInit,
        INITIALIZER_BLOCK => Cs::InstanceInit,
        METHOD_DECL if owner() != Some(ANNOTATION_TYPE_DECL) => Cs::MethodDef,
        CONSTRUCTOR_DECL if node.children().any(|child| child.kind() == PARAM_LIST) => Cs::CtorDef,
        CONSTRUCTOR_DECL => Cs::CompactCtorDef,
        FIELD_DECL
            if matches!(
                owner(),
                Some(CLASS_DECL | INTERFACE_DECL | ENUM_DECL | RECORD_DECL | ANNOTATION_TYPE_DECL)
            ) =>
        {
            Cs::VariableDef
        }
        _ => return None,
    })
}

fn is_static_initializer(node: &SyntaxNode) -> bool {
    node.kind() == INITIALIZER_BLOCK && crate::ast::has_modifier(node, STATIC_KW)
}

/// Whether a declaration has a body the rule counts empty lines in.
fn has_statements(kind: Cs) -> bool {
    matches!(
        kind,
        Cs::MethodDef | Cs::CtorDef | Cs::CompactCtorDef | Cs::StaticInit | Cs::InstanceInit
    )
}

/// A word for what a node is, for a message.
fn noun(node: &SyntaxNode) -> &'static str {
    match node.kind() {
        PACKAGE_DECL => "the `package` statement",
        IMPORT_DECL => "the import",
        CLASS_DECL => "the class",
        INTERFACE_DECL => "the interface",
        ENUM_DECL => "the enum",
        RECORD_DECL => "the record",
        ANNOTATION_TYPE_DECL => "the annotation type",
        ENUM_CONSTANT => "the enum constant",
        INITIALIZER_BLOCK => "the initializer",
        METHOD_DECL => "the method",
        CONSTRUCTOR_DECL => "the constructor",
        FIELD_DECL => "the field",
        EMPTY_DECL | EMPTY_STMT => "the `;`",
        _ => "the statement",
    }
}

/// Whether a 1-based line is there and has nothing but whitespace in it.
fn blank(ctx: &Context<'_>, line: u32) -> bool {
    line >= 1 && line <= ctx.line_count() && ctx.line_text(line).chars().all(is_whitespace)
}

/// Whether the two lines above a line are empty.
fn two_above(ctx: &Context<'_>, line: u32) -> bool {
    line > 2 && blank(ctx, line - 1) && blank(ctx, line - 2)
}

/// Whether two empty lines follow each other somewhere in a range of
/// lines.
fn two_together(ctx: &Context<'_>, lines: std::ops::Range<u32>) -> bool {
    let mut run = 0;
    for line in lines {
        run = if blank(ctx, line) { run + 1 } else { 0 };
        if run == 2 {
            return true;
        }
    }
    false
}

/// The token after another that is not whitespace: a comment counts.
fn next_shown(token: &SyntaxToken) -> Option<SyntaxToken> {
    let mut at = token.next_token();
    while let Some(token) = at {
        if token.kind() != WHITESPACE {
            return Some(token);
        }
        at = token.next_token();
    }
    None
}

/// The comments between a token and the token before it, in their order.
fn comments_before(first: &SyntaxToken) -> Vec<SyntaxToken> {
    let mut comments = Vec::new();
    let mut at = first.prev_token();
    while let Some(token) = at.filter(|token| token.kind().is_trivia()) {
        if token.kind() != WHITESPACE {
            comments.push(token.clone());
        }
        at = token.prev_token();
    }
    comments.reverse();
    comments
}

fn ending(text: &str) -> &'static str {
    if text.contains("\r\n") { "\r\n" } else { "\n" }
}

/// The edit that leaves one empty line of those in the whitespace before a
/// token, if there are more.
fn collapse(before: &SyntaxToken) -> Option<Edit> {
    let space = before
        .prev_token()
        .filter(|space| space.kind() == WHITESPACE)?;
    let text = space.text();
    let last = text.rfind('\n')?;
    // The first line break ends the line of the token before, if there
    // is one.
    let kept = if space.prev_token().is_some() {
        text.find('\n')? + 1
    } else {
        0
    };
    if text[kept..=last].matches('\n').count() < 2 {
        return None;
    }
    let start = space.text_range().start();
    Some(Edit::replace(
        TextRange::new(
            start + TextSize::new(kept as u32),
            start + TextSize::new(last as u32 + 1),
        ),
        if text[..=last].ends_with("\r\n") {
            "\r\n"
        } else {
            "\n"
        },
    ))
}

/// A diagnostic with the edits that there are, if there are any.
fn with_edits(diagnostic: Diagnostic, description: &str, edits: Vec<Edit>) -> Diagnostic {
    if edits.is_empty() {
        diagnostic
    } else {
        diagnostic.with_fix(description, edits)
    }
}

const REMOVE: &str = "remove the extra empty lines";

/// How the comments above a declaration count when empty lines are
/// counted before it. It depends on what the declaration starts with.
#[derive(Clone, Copy, PartialEq)]
enum Lead {
    /// Each comment is looked at for itself, and so is the declaration.
    Each,
    /// The comments are part of the declaration.
    Part,
    /// The first comment stands for the declaration it touches.
    First,
    /// The comments are not looked at.
    Skipped,
}

fn lead(node: &SyntaxNode, kind: Cs, first: &SyntaxToken) -> Lead {
    let annotated = first.kind() == AT;
    if !matches!(kind, Cs::MethodDef | Cs::VariableDef) {
        return if annotated { Lead::Skipped } else { Lead::Each };
    }
    if annotated {
        return Lead::First;
    }
    let Some(start) = node.children().next() else {
        return Lead::Each;
    };
    match start.kind() {
        MODIFIERS => Lead::Each,
        TYPE_PARAMS => Lead::Skipped,
        _ => {
            let named = if start.kind() == ARRAY_TYPE {
                start.children().next()
            } else {
                Some(start)
            };
            let qualified = named.is_some_and(|named| child_token(&named, DOT).is_some());
            if qualified { Lead::Skipped } else { Lead::Part }
        }
    }
}

impl EmptyLineSeparator {
    /// An empty line before what follows a declaration.
    fn separation(node: &SyntaxNode, kind: Cs, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let (Some(first), Some(last)) = (first_token(node), last_token(node)) else {
            return;
        };
        if kind == Cs::PackageDef {
            EmptyLineSeparator::before_package(node, &first, ctx, out);
        }
        if kind == Cs::EnumConstantDef {
            return;
        }
        let Some(next) = node.next_sibling() else {
            return;
        };
        if node.kind() == IMPORT_DECL && next.kind() == IMPORT_DECL {
            return;
        }
        if kind == Cs::VariableDef
            && next.kind() == FIELD_DECL
            && ctx.options.bool("allow-no-empty-line-between-fields")
        {
            return;
        }
        let (Some(target), Some(after)) = (first_token(&next), next_shown(&last)) else {
            return;
        };
        let end_line = ctx.line(last.text_range().end());
        let (separated, at) = if kind == Cs::PackageDef {
            // What follows the `package` statement is what is asked for an
            // empty line, even a comment: but not one at the end of its
            // line.
            let mut at = after;
            while at.kind().is_trivia() && ctx.line_of(&at) == end_line {
                match next_shown(&at) {
                    Some(later) => at = later,
                    None => return,
                }
            }
            (ctx.line_of(&at) > end_line + 1, at)
        } else if matches!(next.kind(), IMPORT_DECL | EMPTY_DECL | EMPTY_STMT)
            || is_static_initializer(&next)
        {
            // A comment before one of these does not belong to it. The
            // empty line is right after the declaration, or between the
            // comment that follows it and what comes next.
            let separated = ctx.line_of(&after) > end_line + 1
                || after.kind().is_trivia()
                    && next_shown(&after).is_some_and(|later| {
                        (ctx.line_of(&after) + 1..ctx.line_of(&later)).any(|line| blank(ctx, line))
                    });
            (separated, target)
        } else {
            let separated = (end_line + 1..ctx.line_of(&target)).any(|line| blank(ctx, line));
            (separated, target)
        };
        if separated {
            return;
        }
        let what = if at.kind().is_trivia() {
            "the comment"
        } else {
            noun(&next)
        };
        let diagnostic = Diagnostic::new(
            &META,
            at.text_range(),
            format!("{what} should be separated from the line before by an empty line"),
        );
        out.push(with_edits(
            diagnostic,
            "add an empty line",
            EmptyLineSeparator::separate(ctx, &first, &last)
                .into_iter()
                .collect(),
        ));
    }

    /// The edit that puts an empty line after the line a declaration ends
    /// on.
    fn separate(ctx: &Context<'_>, first: &SyntaxToken, last: &SyntaxToken) -> Option<Edit> {
        let end_line = ctx.line(last.text_range().end());
        let ending = ending(ctx.text);
        let mut at = next_shown(last)?;
        loop {
            if ctx.line_of(&at) > end_line {
                return Some(Edit::insert(ctx.line_range(end_line + 1).start(), ending));
            }
            if !at.kind().is_trivia() {
                break;
            }
            // A comment that ends on a later line has the rest of that
            // line after it.
            if ctx.line(at.text_range().end()) > end_line {
                return None;
            }
            at = next_shown(&at)?;
        }
        // What follows is on the same line: it moves down, if nothing but
        // whitespace is between.
        let between = TextRange::new(last.text_range().end(), at.text_range().start());
        ctx.text[between].chars().all(is_whitespace).then(|| {
            Edit::replace(
                between,
                format!(
                    "{ending}{ending}{}",
                    indentation(ctx.text, first.text_range().start())
                ),
            )
        })
    }

    /// The `package` statement has an empty line above it, unless it starts
    /// the file. In `package-info.java` its documentation comment may touch
    /// it.
    fn before_package(
        node: &SyntaxNode,
        first: &SyntaxToken,
        ctx: &Context<'_>,
        out: &mut Vec<Diagnostic>,
    ) {
        let line = ctx.line_of(first);
        if line == 1 || blank(ctx, line - 1) {
            return;
        }
        let documented = ctx
            .path
            .and_then(|path| path.file_name())
            .is_some_and(|name| name == "package-info.java")
            && comments_before(first)
                .last()
                .is_some_and(|comment| comment.text().starts_with("/**"));
        if documented {
            return;
        }
        let at = child_token(node, PACKAGE_KW).unwrap_or_else(|| first.clone());
        out.push(
            Diagnostic::new(
                &META,
                at.text_range(),
                "the `package` statement should be separated from the line before by an empty line",
            )
            .with_fix(
                "add an empty line",
                vec![Edit::insert(ctx.line_range(line).start(), ending(ctx.text))],
            ),
        );
    }

    /// No more than one empty line before a declaration, and before the
    /// `}` after the last one.
    fn multiples(node: &SyntaxNode, kind: Cs, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let (Some(first), Some(last)) = (first_token(node), last_token(node)) else {
            return;
        };
        let line = ctx.line_of(&first);
        let comments = comments_before(&first);
        let report = |at: &SyntaxToken, what: &str, spaces: &[&SyntaxToken]| {
            with_edits(
                Diagnostic::new(
                    &META,
                    at.text_range(),
                    format!("{what} has more than one empty line before it"),
                ),
                REMOVE,
                spaces
                    .iter()
                    .filter_map(|before| collapse(before))
                    .collect(),
            )
        };
        let after_two: Vec<&SyntaxToken> = comments
            .iter()
            .chain([&first])
            .filter(|token| two_above(ctx, ctx.line_of(token)))
            .collect();
        match lead(node, kind, &first) {
            Lead::Each => {
                for token in &after_two {
                    let what = if token.kind().is_trivia() {
                        "the comment"
                    } else {
                        noun(node)
                    };
                    out.push(report(token, what, &[token]));
                }
            }
            Lead::Part => {
                if !after_two.is_empty() {
                    out.push(report(&first, noun(node), &after_two));
                }
            }
            Lead::First => {
                // A comment that touches the declaration stands for it, and
                // the first one is the one that is looked at.
                let stands = if blank(ctx, line - 1) {
                    Some(&first)
                } else {
                    comments.first()
                };
                if let Some(stands) = stands.filter(|token| two_above(ctx, ctx.line_of(token))) {
                    out.push(report(&first, noun(node), &[stands]));
                }
            }
            Lead::Skipped => {
                if two_above(ctx, line) {
                    out.push(report(&first, noun(node), &[&first]));
                }
            }
        }
        // Empty lines among the modifiers of a method or a field count as
        // before it.
        if matches!(kind, Cs::MethodDef | Cs::VariableDef)
            && let Some(modifiers) = node.children().find(|child| child.kind() == MODIFIERS)
            && let Some(end) = last_token(&modifiers).and_then(|last| next_significant_token(&last))
        {
            let mut spaced = Vec::new();
            let mut at = first.next_token();
            while let Some(token) =
                at.filter(|token| token.text_range().start() < end.text_range().start())
            {
                at = token.next_token();
                if token.kind() == WHITESPACE && token.text().matches('\n').count() > 2 {
                    spaced.extend(at.clone());
                }
            }
            if !spaced.is_empty()
                && !out
                    .last()
                    .is_some_and(|last| last.range == first.text_range())
            {
                out.push(report(
                    &first,
                    noun(node),
                    &spaced.iter().collect::<Vec<_>>(),
                ));
            }
        }
        // The `}` after the last declaration of a body. A field is let
        // off, and so is whatever a `;` follows.
        let closes = !matches!(
            kind,
            Cs::PackageDef | Cs::Import | Cs::StaticImport | Cs::VariableDef
        ) && node.parent().is_some_and(|body| body.kind() == CLASS_BODY);
        if closes
            && let Some(close) = next_significant_token(&last)
            && close.kind() == R_BRACE
            && close.parent() == node.parent()
            && two_above(ctx, ctx.line_of(&close))
        {
            let at = if kind == Cs::EnumConstantDef {
                &first
            } else {
                &last
            };
            out.push(with_edits(
                Diagnostic::new(
                    &META,
                    at.text_range(),
                    format!("{} has more than one empty line after it", noun(node)),
                ),
                REMOVE,
                collapse(&close).into_iter().collect(),
            ));
        }
    }

    /// A local variable is a variable to Checkstyle too. Nothing has to
    /// separate it, but the comments above one that starts with a keyword
    /// are counted like those above a field.
    fn local(node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ctx.options.bool("allow-multiple-empty-lines") || !ctx.checks(Cs::VariableDef) {
            return;
        }
        let Some(first) = first_token(node) else {
            return;
        };
        let modified = node
            .children()
            .next()
            .is_some_and(|start| start.kind() == MODIFIERS);
        if !modified || first.kind() == AT {
            return;
        }
        for comment in comments_before(&first) {
            if two_above(ctx, ctx.line_of(&comment)) {
                out.push(with_edits(
                    Diagnostic::new(
                        &META,
                        comment.text_range(),
                        "the comment has more than one empty line before it",
                    ),
                    REMOVE,
                    collapse(&comment).into_iter().collect(),
                ));
            }
        }
    }

    /// No more than one empty line between the tokens of a method, a
    /// constructor or an initializer.
    fn inside(node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // What is in a member that is checked too is reported once.
        let nested = node.ancestors().skip(1).any(|outer| {
            declared(&outer).is_some_and(|kind| has_statements(kind) && ctx.checks(kind))
        });
        if nested {
            return;
        }
        let (Some(first), Some(last)) = (first_token(node), last_token(node)) else {
            return;
        };
        const MESSAGE: &str = "there is more than one empty line after this line";
        let mut before = first.clone();
        let mut token = first;
        loop {
            if !token.kind().is_trivia() {
                let range = token.text_range();
                let (starts, ends) = (ctx.line_of(&token), ctx.line(range.end()));
                let from = ctx.line(before.text_range().end());
                if two_together(ctx, from + 1..starts) {
                    // The line the token before ends on.
                    let shown = before.text_range();
                    let at = TextRange::new(
                        shown.start().max(ctx.line_range(from).start()),
                        shown.end(),
                    );
                    let mut edits = Vec::new();
                    let mut space = before.next_token();
                    while let Some(between) =
                        space.filter(|between| between.text_range().end() <= range.start())
                    {
                        space = between.next_token();
                        if let Some(later) = &space {
                            edits.extend(collapse(later));
                        }
                    }
                    out.push(with_edits(
                        Diagnostic::new(&META, at, MESSAGE),
                        REMOVE,
                        edits,
                    ));
                }
                // A text block has lines of its own.
                if two_together(ctx, starts + 1..ends) {
                    out.push(Diagnostic::new(
                        &META,
                        TextRange::at(range.start(), TextSize::new(1)),
                        MESSAGE,
                    ));
                }
                before = token.clone();
            }
            if token == last {
                break;
            }
            match token.next_token() {
                Some(next) => token = next,
                None => break,
            }
        }
    }
}

impl Rule for EmptyLineSeparator {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if node.kind() == LOCAL_VAR_DECL {
            EmptyLineSeparator::local(node, ctx, out);
            return;
        }
        let Some(kind) = declared(node) else {
            return;
        };
        if !ctx.checks(kind) {
            return;
        }
        EmptyLineSeparator::separation(node, kind, ctx, out);
        if !ctx.options.bool("allow-multiple-empty-lines") {
            EmptyLineSeparator::multiples(node, kind, ctx, out);
        }
        if has_statements(kind)
            && !ctx
                .options
                .bool("allow-multiple-empty-lines-inside-class-members")
        {
            EmptyLineSeparator::inside(node, ctx, out);
        }
    }
}
