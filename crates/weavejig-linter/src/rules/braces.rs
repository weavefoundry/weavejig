//! Where braces stand: at the end of a line or at the start of one, and
//! what may share a line with them.
//!
//! These mirror Checkstyle's `LeftCurly`, `RightCurly` and
//! `GoogleRightCurly`. They look at the braces of bodies: of a class, a
//! method, a statement, a `case`. The braces of an array initializer are
//! not theirs, and nor is a block that stands on its own.

use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, child_token, first_token, last_token,
    next_significant_token, prev_significant_token, significant_children,
};

use crate::layout::{Cs, blank_before, brace_owner, gap, is_empty, line_break, space_before};
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// A pair of braces, and what it is the body of.
struct Body {
    node: SyntaxNode,
    open: SyntaxToken,
    close: SyntaxToken,
    /// What the braces belong to. `Slist` for a block that is a statement
    /// of its own, also in a `case`.
    kind: Cs,
    /// For a block in a `case` or after its `->`: whether the label is
    /// `case` or `default`.
    label: Option<Cs>,
    /// Whether a block in a `case` comes right after the colon.
    leads_case: bool,
}

/// `case` or `default`, for the label a block comes after.
fn label_before(block: &SyntaxNode) -> Option<Cs> {
    let label = block
        .siblings(weavejig_syntax::Direction::Prev)
        .skip(1)
        .find(|node| node.kind() == CASE_LABEL)?;
    match first_token(&label)?.kind() {
        DEFAULT_KW => Some(Cs::LiteralDefault),
        _ => Some(Cs::LiteralCase),
    }
}

fn body(node: &SyntaxNode) -> Option<Body> {
    if !matches!(node.kind(), BLOCK | CLASS_BODY | SWITCH_BLOCK) {
        return None;
    }
    let open = child_token(node, L_BRACE)?;
    let close = child_token(node, R_BRACE)?;
    let parent = node.parent()?;
    let in_case = matches!(parent.kind(), SWITCH_GROUP | SWITCH_RULE);
    let leads_case = parent.kind() == SWITCH_GROUP
        && prev_significant_token(&open).is_some_and(|prev| prev.kind() == COLON);
    Some(Body {
        kind: brace_owner(node),
        label: if in_case { label_before(node) } else { None },
        leads_case,
        node: node.clone(),
        open,
        close,
    })
}

impl Body {
    fn one_line(&self, ctx: &Context<'_>) -> bool {
        ctx.line_of(&self.open) == ctx.line_of(&self.close)
    }

    /// The statement or declaration the braces are the body of.
    fn owner(&self) -> Option<SyntaxNode> {
        self.node.parent()
    }

    /// The `else`, `catch`, `finally` or `while` that carries a statement
    /// on after this block.
    fn next_part(&self) -> Option<SyntaxToken> {
        let owner = self.owner()?;
        match self.kind {
            Cs::LiteralIf | Cs::LiteralDo => {
                let kind = if self.kind == Cs::LiteralIf {
                    ELSE_KW
                } else {
                    WHILE_KW
                };
                next_significant_token(&self.close)
                    .filter(|next| next.kind() == kind && next.parent().as_ref() == Some(&owner))
            }
            Cs::LiteralTry => owner
                .children()
                .find(|child| matches!(child.kind(), CATCH_CLAUSE | FINALLY_CLAUSE))
                .and_then(|clause| first_token(&clause)),
            Cs::LiteralCatch => owner
                .next_sibling()
                .filter(|clause| matches!(clause.kind(), CATCH_CLAUSE | FINALLY_CLAUSE))
                .and_then(|clause| first_token(&clause)),
            _ => None,
        }
    }

    /// The token after all of the statement the block is part of: after
    /// the last `else` of an `if`, the `finally` of a `try`, the `;` of a
    /// `do`.
    fn after_statement(&self) -> Option<SyntaxToken> {
        let owner = self.owner()?;
        let statement = match self.kind {
            Cs::LiteralIf | Cs::LiteralElse | Cs::LiteralTry | Cs::LiteralDo => owner,
            Cs::LiteralCatch | Cs::LiteralFinally => owner.parent()?,
            _ => self.node.clone(),
        };
        next_significant_token(&last_token(&statement)?)
    }
}

/// Whether a token is on the line of another.
fn same_line(ctx: &Context<'_>, a: &SyntaxToken, b: &SyntaxToken) -> bool {
    ctx.line(a.text_range().end()) == ctx.line_of(b)
}

/// The edit that puts a token on a line of its own, level with the line
/// `level` is on.
fn break_before(ctx: &Context<'_>, token: &SyntaxToken, level: &SyntaxToken) -> Edit {
    let at = token.text_range().start();
    Edit::replace(
        space_before(ctx.text, at),
        line_break(ctx.text, level.text_range().start()),
    )
}

/// The edit that sends what follows a token to the next line, level with
/// the line `level` is on: if there is only whitespace between them.
fn break_after(ctx: &Context<'_>, token: &SyntaxToken, level: &SyntaxToken) -> Option<Edit> {
    let next = token
        .next_token()
        .filter(|next| next.kind() == WHITESPACE || !next.kind().is_trivia())?;
    let next = if next.kind() == WHITESPACE {
        next.next_token()?
    } else {
        next
    };
    let between = gap(
        ctx.text,
        token.text_range().end(),
        next.text_range().start(),
    )?;
    Some(Edit::replace(
        between,
        line_break(ctx.text, level.text_range().start()),
    ))
}

// --- Left curly -----------------------------------------------------------------

/// A `{` ends the line of what it opens, and has nothing after it.
///
/// That is `option = "eol"`. With `"nl"` it starts a line of its own, and
/// with `"nlow"`, "new line on wrap", it does so only where what it opens
/// takes more than one line. An empty `{}` is fine in any of them, and
/// with `ignore-enums` so is an `enum` written in one line.
///
/// `tokens` says whose braces: `objblock` is the body of an anonymous
/// class, and `literal-case` and `literal-default` are the block right
/// after a label.
pub(crate) struct LeftCurly;

static LEFT_META: RuleMeta = RuleMeta::new(
    "left-curly",
    "an opening brace should be where the style puts it: at the end of its line by default",
)
.checkstyle("LeftCurly")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "ignore-enums",
        default: OptionDefault::Bool(true),
        help: "with `eol`, accept an `enum` whose constants follow the brace on its line",
    },
    OptionSpec {
        name: "option",
        default: OptionDefault::Str("eol"),
        help: "`eol` for the end of the line, `nl` for a line of its own, `nlow` for a line of its own where the header is wrapped",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "annotation-def",
            "class-def",
            "ctor-def",
            "enum-constant-def",
            "enum-def",
            "interface-def",
            "lambda",
            "literal-case",
            "literal-catch",
            "literal-default",
            "literal-do",
            "literal-else",
            "literal-finally",
            "literal-for",
            "literal-if",
            "literal-switch",
            "literal-synchronized",
            "literal-try",
            "literal-while",
            "method-def",
            "objblock",
            "static-init",
            "record-def",
            "compact-ctor-def",
            "switch-rule",
        ]),
        help: "whose braces to check, by Checkstyle's names in lower case",
    },
]);

/// Whether the declaration this body belongs to carries an annotation.
fn annotated(body: &SyntaxNode) -> bool {
    body.parent()
        .and_then(|owner| owner.children().find(|child| child.kind() == MODIFIERS))
        .is_some_and(|modifiers| modifiers.children().any(|child| child.kind() == ANNOTATION))
}

/// The first token of a declaration after its annotations.
fn after_annotations(declaration: &SyntaxNode) -> Option<SyntaxToken> {
    declaration
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .find(|token| {
            !token.kind().is_trivia()
                && !token
                    .parent_ancestors()
                    .take_while(|node| node != declaration)
                    .any(|node| node.kind() == ANNOTATION)
        })
}

impl LeftCurly {
    /// Whether the braces are among the tokens to check.
    fn listed(body: &Body, ctx: &Context<'_>) -> bool {
        match body.kind {
            Cs::LiteralNew => ctx.checks(Cs::Objblock),
            Cs::SwitchRule => {
                ctx.checks(Cs::SwitchRule) || body.label.is_some_and(|label| ctx.checks(label))
            }
            Cs::Slist => body.leads_case && body.label.is_some_and(|label| ctx.checks(label)),
            Cs::Other | Cs::InstanceInit => false,
            kind => ctx.checks(kind),
        }
    }

    /// Where what the braces open starts: the line a wrapped header is
    /// measured from.
    fn start(body: &Body) -> Option<SyntaxToken> {
        let owner = body.owner()?;
        match body.kind {
            Cs::LiteralNew => Some(body.open.clone()),
            Cs::Lambda => child_token(&owner, ARROW),
            Cs::LiteralElse => child_token(&owner, ELSE_KW),
            Cs::Slist => body
                .node
                .siblings(weavejig_syntax::Direction::Prev)
                .skip(1)
                .find(|node| node.kind() == CASE_LABEL)
                .and_then(|label| first_token(&label)),
            Cs::LiteralSwitch | Cs::SwitchRule => first_token(&owner),
            Cs::ClassDef
            | Cs::InterfaceDef
            | Cs::EnumDef
            | Cs::RecordDef
            | Cs::AnnotationDef
            | Cs::MethodDef
            | Cs::CtorDef
            | Cs::CompactCtorDef
            | Cs::EnumConstantDef => after_annotations(&owner),
            _ => first_token(&owner),
        }
    }

    fn on_previous_line(body: &Body, ctx: &Context<'_>) -> Diagnostic {
        let range = body.open.text_range();
        let diagnostic = Diagnostic::new(&LEFT_META, range, "`{` should be on the previous line");
        let between = prev_significant_token(&body.open)
            .and_then(|prev| gap(ctx.text, prev.text_range().end(), range.start()));
        match between {
            Some(between) => diagnostic.with_fix(
                "move the `{` to the end of the previous line",
                vec![Edit::replace(between, " ")],
            ),
            None => diagnostic,
        }
    }

    fn on_new_line(body: &Body, start: &SyntaxToken, ctx: &Context<'_>) -> Diagnostic {
        Diagnostic::new(
            &LEFT_META,
            body.open.text_range(),
            "`{` should be on a new line",
        )
        .with_fix(
            "move the `{` to a line of its own",
            vec![break_before(ctx, &body.open, start)],
        )
    }
}

impl Rule for LeftCurly {
    fn meta(&self) -> &'static RuleMeta {
        &LEFT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[BLOCK, CLASS_BODY, SWITCH_BLOCK]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(body) = body(node) else {
            return;
        };
        // `{}` is left alone wherever it stands.
        let touching = body.open.next_token().as_ref() == Some(&body.close);
        if touching || !LeftCurly::listed(&body, ctx) {
            return;
        }
        let Some(start) = LeftCurly::start(&body) else {
            return;
        };
        let leads = blank_before(ctx.text, body.open.text_range().start());
        match ctx.options.str("option") {
            "nl" => {
                if !leads {
                    out.push(LeftCurly::on_new_line(&body, &start, ctx));
                }
            }
            "nlow" => {
                let from = ctx.line_of(&start);
                let line = ctx.line_of(&body.open);
                if line == from {
                    return;
                }
                if line == from + 1 && leads {
                    out.push(LeftCurly::on_previous_line(&body, ctx));
                } else if !leads {
                    out.push(LeftCurly::on_new_line(&body, &start, ctx));
                }
            }
            _ => {
                if leads {
                    out.push(LeftCurly::on_previous_line(&body, ctx));
                }
                // An annotated `enum` is not let off.
                if body.kind == Cs::EnumDef
                    && ctx.options.bool("ignore-enums")
                    && !annotated(&body.node)
                {
                    return;
                }
                let Some(next) = next_significant_token(&body.open) else {
                    return;
                };
                // The braces of `new HashMap<>() {{ ... }}` may touch.
                let double = body.kind == Cs::LiteralNew
                    && next.kind() == L_BRACE
                    && next
                        .parent()
                        .and_then(|block| block.parent())
                        .is_some_and(|init| {
                            init.kind() == INITIALIZER_BLOCK
                                && init.parent().as_ref() == Some(&body.node)
                        });
                if next != body.close && !double && same_line(ctx, &body.open, &next) {
                    let mut diagnostic = Diagnostic::new(
                        &LEFT_META,
                        body.open.text_range(),
                        "`{` should have a line break after it",
                    );
                    if let Some(between) = gap(
                        ctx.text,
                        body.open.text_range().end(),
                        next.text_range().start(),
                    ) {
                        let inside = format!(
                            "{}{}",
                            line_break(ctx.text, body.open.text_range().start()),
                            ctx.indent_unit()
                        );
                        diagnostic = diagnostic.with_fix(
                            "break the line after the `{`",
                            vec![Edit::replace(between, inside)],
                        );
                    }
                    out.push(diagnostic);
                }
            }
        }
    }
}

// --- Right curly ----------------------------------------------------------------

/// A `}` is where the style puts it.
///
/// With `option = "same"`, the `}` before an `else`, a `catch`, a
/// `finally` or the `while` of a `do` shares its line, and any other `}`
/// is the last thing on its line. A `}` does not come after the last
/// statement of a block on that statement's line, but a block written in
/// one line is fine.
///
/// With `"alone"` every `}` has a line to itself, `} else {` included,
/// and with `"alone-or-singleline"` a statement written in one line is
/// fine as well.
///
/// `tokens` says whose braces. `literal-case` is the block right after a
/// `case` label, in a `switch` statement.
pub(crate) struct RightCurly;

static RIGHT_META: RuleMeta = RuleMeta::new(
    "right-curly",
    "a closing brace should be where the style puts it: on the line of an `else` or `catch` by default",
)
.checkstyle("RightCurly")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "option",
        default: OptionDefault::Str("same"),
        help: "`same` for the line of the `else`, `catch` or `finally` that follows, `alone` for a line of its own, `alone-or-singleline` to accept one-line blocks too",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "literal-try",
            "literal-catch",
            "literal-finally",
            "literal-if",
            "literal-else",
        ]),
        help: "whose braces to check, by Checkstyle's names in lower case; the bodies of declarations, loops, `switch` and `case` can be added",
    },
]);

/// Whether a block is in a `switch` statement, and not in an expression.
fn in_switch_statement(body: &Body) -> bool {
    body.node
        .ancestors()
        .find(|node| matches!(node.kind(), SWITCH_STMT | SWITCH_EXPR))
        .is_some_and(|switch| switch.kind() == SWITCH_STMT)
}

/// Whether what follows a `}` is the stray `;` after a member of a class.
fn before_stray_semicolon(body: &Body) -> bool {
    next_significant_token(&body.close).is_some_and(|next| {
        next.kind() == SEMI && next.parent().is_some_and(|of| of.kind() == EMPTY_DECL)
    })
}

/// Whether a `}` ends the initializer of `new T() {{ ... }};`: it may share
/// its line with the `}` of the class where the statement ends there.
fn closes_double_brace(body: &Body, ctx: &Context<'_>) -> bool {
    if body.kind != Cs::InstanceInit {
        return false;
    }
    let Some(semicolon) = next_significant_token(&body.close)
        .filter(|outer| outer.kind() == R_BRACE)
        .and_then(|outer| next_significant_token(&outer))
        .filter(|after| after.kind() == SEMI)
    else {
        return false;
    };
    next_significant_token(&semicolon).is_none_or(|later| !same_line(ctx, &body.close, &later))
}

impl RightCurly {
    fn listed(body: &Body, ctx: &Context<'_>) -> bool {
        match body.kind {
            Cs::LiteralSwitch => {
                ctx.checks(Cs::LiteralSwitch)
                    && body
                        .owner()
                        .is_some_and(|owner| owner.kind() == SWITCH_STMT)
            }
            Cs::Slist | Cs::SwitchRule => {
                (body.leads_case || body.kind == Cs::SwitchRule)
                    && body.label == Some(Cs::LiteralCase)
                    && ctx.checks(Cs::LiteralCase)
                    && in_switch_statement(body)
            }
            Cs::Other
            | Cs::LiteralNew
            | Cs::EnumConstantDef
            | Cs::Lambda
            | Cs::LiteralSynchronized => false,
            kind => ctx.checks(kind),
        }
    }
}

/// The diagnostic for a `}` that should have its line to itself: with the
/// line breaks it lacks.
fn alone(meta: &'static RuleMeta, body: &Body, ctx: &Context<'_>, message: &str) -> Diagnostic {
    let diagnostic = Diagnostic::new(meta, body.close.text_range(), message);
    let Some(level) = body.owner().and_then(|owner| first_token(&owner)) else {
        return diagnostic;
    };
    let mut edits = Vec::new();
    if !blank_before(ctx.text, body.close.text_range().start()) {
        edits.push(break_before(ctx, &body.close, &level));
    }
    let crowded =
        next_significant_token(&body.close).is_some_and(|next| same_line(ctx, &body.close, &next));
    if crowded {
        match break_after(ctx, &body.close, &level) {
            Some(edit) => edits.push(edit),
            None => return diagnostic,
        }
    }
    if edits.is_empty() {
        return diagnostic;
    }
    diagnostic.with_fix("give the `}` a line of its own", edits)
}

/// The diagnostic for a `}` that follows a statement on its line.
fn break_before_close(meta: &'static RuleMeta, body: &Body, ctx: &Context<'_>) -> Diagnostic {
    let diagnostic = Diagnostic::new(
        meta,
        body.close.text_range(),
        "`}` should have a line break before it",
    );
    match body.owner().and_then(|owner| first_token(&owner)) {
        Some(level) => diagnostic.with_fix(
            "move the `}` to a line of its own",
            vec![break_before(ctx, &body.close, &level)],
        ),
        None => diagnostic,
    }
}

/// The diagnostic for a `}` whose `else`, `catch` or `finally` is on a
/// later line.
fn same_as_next(
    meta: &'static RuleMeta,
    body: &Body,
    next: &SyntaxToken,
    ctx: &Context<'_>,
) -> Diagnostic {
    let diagnostic = Diagnostic::new(
        meta,
        body.close.text_range(),
        format!(
            "`}}` should be on the same line as the `{}` that follows",
            next.text()
        ),
    );
    match gap(
        ctx.text,
        body.close.text_range().end(),
        next.text_range().start(),
    ) {
        Some(between) => diagnostic.with_fix(
            format!("move the `{}` up to the `}}`", next.text()),
            vec![Edit::replace(between, " ")],
        ),
        None => diagnostic,
    }
}

impl Rule for RightCurly {
    fn meta(&self) -> &'static RuleMeta {
        &RIGHT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[BLOCK, CLASS_BODY, SWITCH_BLOCK]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(body) = body(node) else {
            return;
        };
        if !RightCurly::listed(&body, ctx) {
            return;
        }
        let leads = blank_before(ctx.text, body.close.text_range().start());
        let one_line = body.one_line(ctx);
        let followed = next_significant_token(&body.close)
            .is_some_and(|next| same_line(ctx, &body.close, &next));
        let crowded = followed && !closes_double_brace(&body, ctx);
        const ALONE: &str = "`}` should be alone on its line";
        match ctx.options.str("option") {
            "alone" => {
                if !leads || crowded {
                    out.push(alone(&RIGHT_META, &body, ctx, ALONE));
                }
            }
            "alone-or-singleline" => {
                let single = one_line
                    && (before_stray_semicolon(&body)
                        || body
                            .after_statement()
                            .is_none_or(|next| !same_line(ctx, &body.close, &next)));
                if !(single || leads && !crowded) {
                    out.push(alone(&RIGHT_META, &body, ctx, ALONE));
                }
            }
            _ => {
                if !one_line && !leads {
                    out.push(break_before_close(&RIGHT_META, &body, ctx));
                } else if let Some(next) = body.next_part() {
                    if !same_line(ctx, &body.close, &next) {
                        out.push(same_as_next(&RIGHT_META, &body, &next, ctx));
                    }
                } else if if one_line {
                    followed && !before_stray_semicolon(&body)
                } else {
                    crowded
                } {
                    out.push(alone(&RIGHT_META, &body, ctx, ALONE));
                }
            }
        }
    }
}

// --- Google right curly ---------------------------------------------------------

/// A `}` is where the Google Java Style Guide puts it.
///
/// The `}` of a block with something in it starts its line, and nothing
/// follows it there but the `else`, `catch`, `finally` or `while` that
/// carries the statement on: those do share its line. An empty block is
/// `{}`, or is spread over two lines, but is not `{ }`; in an `if` with an
/// `else` and in a `try` with a `catch` or a `finally` an empty block is
/// written like any other.
///
/// An `enum` of nothing but constants may be written like an array
/// initializer, in one line, and a `switch` expression may be followed by
/// the `;` or `,` of what it is part of. The bodies of lambdas and of
/// anonymous classes are not checked.
pub(crate) struct GoogleRightCurly;

static GOOGLE_META: RuleMeta = RuleMeta::new(
    "google-right-curly",
    "a closing brace should be where the Google Java Style Guide puts it",
)
.checkstyle("GoogleRightCurly")
.opt_in()
.fixable();

/// Whether an `if` has an `else`, or is the `else` of another `if`.
fn in_if_chain(statement: &SyntaxNode) -> bool {
    child_token(statement, ELSE_KW).is_some()
        || statement.parent().is_some_and(|outer| {
            outer.kind() == IF_STMT
                && statement
                    .siblings_with_tokens(weavejig_syntax::Direction::Prev)
                    .any(|element| element.kind() == ELSE_KW)
        })
}

impl GoogleRightCurly {
    fn checked(body: &Body) -> bool {
        match body.kind {
            Cs::Other | Cs::LiteralNew | Cs::EnumConstantDef | Cs::Lambda => false,
            Cs::Slist => body
                .owner()
                .is_some_and(|owner| owner.kind() == SWITCH_GROUP),
            _ => true,
        }
    }

    /// Whether a block is one of several that make up a statement, where
    /// an empty block is written like the others.
    fn in_multi_block(body: &Body) -> bool {
        let Some(owner) = body.owner() else {
            return false;
        };
        match body.kind {
            Cs::LiteralIf | Cs::LiteralElse => in_if_chain(&owner),
            Cs::LiteralTry => owner
                .children()
                .any(|child| matches!(child.kind(), CATCH_CLAUSE | FINALLY_CLAUSE)),
            Cs::LiteralCatch | Cs::LiteralFinally => true,
            _ => false,
        }
    }

    /// Whether an `enum` has nothing in it but constants.
    fn only_constants(body: &Body) -> bool {
        body.kind == Cs::EnumDef
            && significant_children(&body.node).any(|child| child.kind() == ENUM_CONSTANT)
            && significant_children(&body.node)
                .all(|child| matches!(child.kind(), L_BRACE | R_BRACE | ENUM_CONSTANT | COMMA))
    }

    /// Whether what follows the `}` of a `switch` expression on its line
    /// ends what the expression is part of.
    fn ends_expression(body: &Body, next: &SyntaxToken) -> bool {
        body.owner()
            .is_some_and(|owner| owner.kind() == SWITCH_EXPR)
            && match next.kind() {
                SEMI | COMMA => true,
                R_PAREN => next.parent().is_some_and(|list| list.kind() == ARG_LIST),
                _ => false,
            }
    }
}

impl Rule for GoogleRightCurly {
    fn meta(&self) -> &'static RuleMeta {
        &GOOGLE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[BLOCK, CLASS_BODY, SWITCH_BLOCK]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(body) = body(node) else {
            return;
        };
        if !GoogleRightCurly::checked(&body) {
            return;
        }
        let text = ctx.text;
        let close = body.close.text_range();
        let next = next_significant_token(&body.close);
        let crowded = next
            .as_ref()
            .filter(|next| same_line(ctx, &body.close, next));
        // A comment after the `}` cuts it off from the `else` that
        // follows: the block is then judged as the last of its statement,
        // though the `else` may still share its line.
        let later_part = body.next_part();
        let next_part = later_part
            .clone()
            .filter(|part| gap(text, close.end(), part.text_range().start()).is_some());
        let cut_off = later_part.is_some() && next_part.is_none();
        let crowded = crowded.filter(|next| Some(*next) != later_part.as_ref());
        // A comment makes a block one with something in it.
        let inside = &text[usize::from(body.open.text_range().end())..usize::from(close.start())];
        let empty = is_empty(&body.node) && inside.chars().all(crate::layout::is_whitespace);
        const ALONE: &str = "`}` should be alone on its line";
        if empty && (cut_off || !GoogleRightCurly::in_multi_block(&body)) {
            if body.kind == Cs::LiteralDo {
                if let Some(next) = next_part.filter(|next| !same_line(ctx, &body.close, next)) {
                    out.push(same_as_next(&GOOGLE_META, &body, &next, ctx));
                }
                return;
            }
            let one_line = body.one_line(ctx);
            if one_line && (body.kind == Cs::LiteralSwitch || !inside.is_empty()) {
                let diagnostic =
                    Diagnostic::new(&GOOGLE_META, close, "an empty block should be written `{}`");
                out.push(if inside.is_empty() {
                    diagnostic
                } else {
                    diagnostic.with_fix(
                        "remove the whitespace between the braces",
                        vec![Edit::delete(weavejig_syntax::TextRange::new(
                            body.open.text_range().end(),
                            close.start(),
                        ))],
                    )
                });
            } else if crowded.is_some() {
                out.push(alone(
                    &GOOGLE_META,
                    &body,
                    ctx,
                    "`}` should have a line break after it",
                ));
            }
            return;
        }
        // Right after the `}` of a block that stands on its own in the
        // body and opens on a line above, the `}` counts as starting its
        // line.
        let after_block = prev_significant_token(&body.close).is_some_and(|prev| {
            prev.kind() == R_BRACE
                && same_line(ctx, &prev, &body.close)
                && prev.parent().is_some_and(|block| {
                    block.kind() == BLOCK
                        && block.parent().is_some_and(|outer| outer.kind() == BLOCK)
                        && first_token(&block).is_some_and(|open| !same_line(ctx, &open, &prev))
                })
        });
        let leads = after_block || blank_before(text, close.start());
        if let Some(next) = next_part {
            if !same_line(ctx, &body.close, &next) {
                out.push(same_as_next(&GOOGLE_META, &body, &next, ctx));
            } else if !leads {
                out.push(break_before_close(&GOOGLE_META, &body, ctx));
            }
            return;
        }
        let may_trail = GoogleRightCurly::only_constants(&body);
        let followed = crowded.is_some_and(|next| !GoogleRightCurly::ends_expression(&body, next));
        if !leads && !may_trail || followed {
            let mut diagnostic = alone(&GOOGLE_META, &body, ctx, ALONE);
            if may_trail && !leads {
                // Only what follows is wrong: the fix must not move the
                // brace itself.
                diagnostic.fix = None;
            }
            out.push(diagnostic);
        }
    }
}
