use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, child_node, child_token, last_token,
};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Fix, Rule, RuleMeta};

/// The bodies of `if`, `else`, `for`, `while` and `do` must be blocks.
///
/// `tokens` chooses the constructs. Three more can be asked for: `case`
/// and `default`, for the statements of a `switch` group or the body of a
/// `switch` rule, and `lambda`, for the body of a lambda. A group of a
/// `switch` is fine if it is empty or starts with a block.
///
/// With `allow-single-line-statement`, a statement without braces is
/// accepted if it is all on one line and stands in a block of its own
/// right: not as the body of another statement, or behind `else` or a
/// label. With `allow-empty-loop-body`, a loop may have a lone `;` for a
/// body.
pub(crate) struct NeedBraces;

static META: RuleMeta = RuleMeta::new(
    "need-braces",
    "`if`, `else`, `for`, `while` and `do` bodies should use braces",
)
.checkstyle("NeedBraces")
.pmd("codestyle", "ControlStatementBraces")
.fixable()
.options(&[
    OptionSpec {
        name: "allow-single-line-statement",
        default: OptionDefault::Bool(false),
        help: "accept a statement without braces that is all on one line",
    },
    OptionSpec {
        name: "allow-empty-loop-body",
        default: OptionDefault::Bool(false),
        help: "accept a loop whose body is a lone `;`",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&["do", "else", "for", "if", "while"]),
        help: "the constructs to check: `do`, `else`, `for`, `if`, `while`, `case`, `default` or `lambda`",
    },
]);

impl Rule for NeedBraces {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let children: Vec<SyntaxNode> = node.children().collect();
        match node.kind() {
            IF_STMT => {
                // Children: condition, then-branch, optional else-branch.
                check_body(node, IF_KW, children.get(1), ctx, out);
                // `else if` chains are fine without braces around the `if`.
                if let Some(otherwise) = children.get(2).filter(|n| n.kind() != IF_STMT) {
                    check_body(node, ELSE_KW, Some(otherwise), ctx, out);
                }
            }
            WHILE_STMT => check_body(node, WHILE_KW, children.get(1), ctx, out),
            DO_STMT => check_body(node, DO_KW, children.first(), ctx, out),
            FOR_STMT | FOREACH_STMT => check_body(node, FOR_KW, children.last(), ctx, out),
            SWITCH_GROUP | SWITCH_RULE => check_case(node, ctx, out),
            LAMBDA_EXPR => check_lambda(node, ctx, out),
            _ => {}
        }
    }
}

fn checked(ctx: &Context<'_>, what: &str) -> bool {
    ctx.options.list("tokens").iter().any(|token| token == what)
}

/// Whether everything from `start` to the end of `end` is on one line.
fn on_one_line(ctx: &Context<'_>, start: &SyntaxToken, end: &SyntaxNode) -> bool {
    ctx.line_of(start) == ctx.last_line(end)
}

/// Whether a statement stands in a list of statements: in a block or in a
/// group of a `switch`, rather than as the body of another statement.
fn in_statement_list(stmt: &SyntaxNode) -> bool {
    stmt.parent()
        .is_some_and(|parent| matches!(parent.kind(), BLOCK | SWITCH_GROUP))
}

fn check_body(
    stmt: &SyntaxNode,
    keyword: SyntaxKind,
    body: Option<&SyntaxNode>,
    ctx: &Context<'_>,
    out: &mut Vec<Diagnostic>,
) {
    let (Some(body), Some(keyword)) = (body, child_token(stmt, keyword)) else {
        return;
    };
    if body.kind() == BLOCK || !checked(ctx, keyword.text()) {
        return;
    }
    let is_loop = matches!(stmt.kind(), WHILE_STMT | FOR_STMT | FOREACH_STMT);
    if is_loop && body.kind() == EMPTY_STMT && ctx.options.bool("allow-empty-loop-body") {
        return;
    }
    if ctx.options.bool("allow-single-line-statement") {
        let single = match keyword.kind() {
            // What follows `else` is its own, wherever the `if` is.
            ELSE_KW => on_one_line(ctx, &keyword, body),
            // A `do` loop is single-line up to its body: the `while` may
            // be further down.
            _ => in_statement_list(stmt) && on_one_line(ctx, &keyword, body),
        };
        if single {
            return;
        }
    }
    out.push(Diagnostic {
        rule: META.id,
        severity: crate::Severity::Warning,
        entry: 0,
        message: format!("`{}` body should use braces", keyword.text()),
        // From the keyword, where Checkstyle reports it, to the end of the
        // statement that needs the braces, where PMD does.
        range: keyword.text_range().cover(body.text_range()),
        fix: Some(fix(&keyword, body)),
    });
}

/// A group of a `switch` (`case 1: a(); break;`) or a rule of one
/// (`case 1 -> a();`).
fn check_case(node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
    // Of several labels, the last is the one the statements are under.
    let Some(label) = node
        .children()
        .filter(|child| child.kind() == CASE_LABEL)
        .last()
    else {
        return;
    };
    let Some(keyword) = child_token(&label, CASE_KW).or_else(|| child_token(&label, DEFAULT_KW))
    else {
        return;
    };
    if !checked(ctx, keyword.text()) {
        return;
    }
    let mut body = node.children().filter(|child| child.kind() != CASE_LABEL);
    let Some(first) = body.next() else {
        return;
    };
    if first.kind() == BLOCK {
        return;
    }
    if ctx.options.bool("allow-single-line-statement")
        && last_token(node).is_some_and(|last| ctx.line_of(&keyword) == ctx.line_of(&last))
    {
        return;
    }
    out.push(Diagnostic::new(
        &META,
        keyword.text_range(),
        format!("`{}` body should use braces", keyword.text()),
    ));
}

fn check_lambda(lambda: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
    if !checked(ctx, "lambda") || child_node(lambda, BLOCK).is_some() {
        return;
    }
    let Some(arrow) = child_token(lambda, ARROW) else {
        return;
    };
    if ctx.options.bool("allow-single-line-statement") && on_one_line(ctx, &arrow, lambda) {
        return;
    }
    out.push(Diagnostic::new(
        &META,
        arrow.text_range(),
        "lambda body should use braces",
    ));
}

fn fix(keyword: &SyntaxToken, body: &SyntaxNode) -> Fix {
    let range = body.text_range();
    let edits = if body.kind() == EMPTY_STMT {
        // `while (x);` has no space to reuse before the new block.
        let spaced = body
            .first_token()
            .and_then(|t| t.prev_token())
            .is_some_and(|t| t.kind().is_trivia());
        vec![Edit::replace(range, if spaced { "{}" } else { " {}" })]
    } else {
        vec![
            Edit::insert(range.start(), "{ "),
            Edit::insert(range.end(), " }"),
        ]
    };
    Fix {
        description: format!("add braces to the `{}` body", keyword.text()),
        edits,
    }
}
