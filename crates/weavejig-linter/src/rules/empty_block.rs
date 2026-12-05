use weavejig_syntax::{SyntaxKind::*, SyntaxNode, TextRange, child_node, child_token, first_token};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// A block that does nothing: the body of an `if`, `else`, loop, `try`,
/// `finally`, `synchronized` or initializer with no statement in it, or a
/// `switch` with no cases. A comment does not make a block less empty,
/// unless the `option` option is `text`: then a block with a comment that
/// says why it is empty is let be.
///
/// `catch` blocks have a rule of their own, `empty-catch-block`, and an
/// empty method body is often right.
///
/// `empty-control-statement` is PMD's version, which also reports bodies
/// that are a lone `;` and blocks that stand as statements of their own.
pub(crate) struct EmptyBlock;

static META: RuleMeta = RuleMeta::new(
    "empty-block",
    "blocks of control statements and initializers should not be empty",
)
.checkstyle("EmptyBlock")
.options(&[OptionSpec {
    name: "option",
    default: OptionDefault::Str("statement"),
    help: "what a block must have: `statement`, or `text` to accept a comment as well",
}]);

impl Rule for EmptyBlock {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let what = match node.kind() {
            SWITCH_BLOCK => match node.parent().map(|parent| parent.kind()) {
                Some(SWITCH_STMT) => "switch",
                _ => return,
            },
            BLOCK => match node.parent().map(|parent| parent.kind()) {
                Some(IF_STMT) => "if",
                Some(WHILE_STMT) => "while",
                Some(DO_STMT) => "do",
                Some(FOR_STMT | FOREACH_STMT) => "for",
                Some(TRY_STMT) => "try",
                Some(FINALLY_CLAUSE) => "finally",
                Some(SYNCHRONIZED_STMT) => "synchronized",
                Some(INITIALIZER_BLOCK) => "initializer",
                _ => return,
            },
            _ => return,
        };
        if node.children().next().is_some() {
            return;
        }
        let commented = node
            .children_with_tokens()
            .any(|element| element.kind().is_comment());
        if commented && ctx.options.str("option").eq_ignore_ascii_case("text") {
            return;
        }
        let Some(open) = child_token(node, L_BRACE) else {
            return;
        };
        let what = match (what, open.prev_sibling_or_token()) {
            // The block after `else` is a child of the `if` statement too.
            ("if", _) if is_else_branch(node) => "else",
            (what, _) => what,
        };
        out.push(Diagnostic::new(
            &META,
            open.text_range(),
            format!("`{what}` block has no statements"),
        ));
    }
}

fn is_else_branch(block: &SyntaxNode) -> bool {
    let mut previous = block.prev_sibling_or_token();
    while let Some(element) = previous {
        if element.kind() == ELSE_KW {
            return true;
        }
        if !element.kind().is_trivia() {
            return false;
        }
        previous = element.prev_sibling_or_token();
    }
    false
}

/// `empty-block` as PMD draws the line: a control statement or initializer
/// whose body does nothing, where a lone `;` is a body that does nothing
/// too, and a block that stands as a statement of its own with nothing in
/// it. A comment does not make a body less empty unless
/// `allow-commented-blocks` is set.
///
/// A `for` loop over a variable called `unused`, `ignored` or `_` only
/// runs through what it iterates, on purpose, and a `try` whose resources
/// are all called so only opens and closes them; both are let be.
pub(crate) struct EmptyControlStatement;

static PMD_META: RuleMeta = RuleMeta::new(
    "empty-control-statement",
    "control statements, initializers and blocks should not be empty",
)
.pmd("codestyle", "EmptyControlStatement")
.opt_in()
.options(&[OptionSpec {
    name: "allow-commented-blocks",
    default: OptionDefault::Bool(false),
    help: "accept a body that has a comment in it",
}]);

/// Names that say a variable is there only because the syntax wants one.
const UNUSED_NAMES: [&str; 3] = ["unused", "ignored", "_"];

/// Whether a body does nothing: a block with no statements in it, which
/// with `allow_comments` has no comment either, or a lone `;`.
fn does_nothing(body: &SyntaxNode, allow_comments: bool) -> bool {
    match body.kind() {
        EMPTY_STMT => true,
        BLOCK | SWITCH_BLOCK => {
            body.children().next().is_none()
                && !(allow_comments
                    && body
                        .children_with_tokens()
                        .any(|element| element.kind().is_comment()))
        }
        _ => false,
    }
}

/// The statement a loop, `if` or `synchronized` repeats or guards: its
/// last child node.
fn body_of(statement: &SyntaxNode) -> Option<SyntaxNode> {
    statement.children().last()
}

impl Rule for EmptyControlStatement {
    fn meta(&self) -> &'static RuleMeta {
        &PMD_META
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let allow_comments = ctx.options.bool("allow-commented-blocks");
        let empty = |body: &SyntaxNode| does_nothing(body, allow_comments);
        let mut report = |range: TextRange, what: &str| {
            out.push(Diagnostic::new(
                &PMD_META,
                range,
                format!("this `{what}` does nothing"),
            ));
        };
        // From the start of the statement to the end of its empty body.
        let span = |body: &SyntaxNode| node.text_range().cover(body.text_range());
        match node.kind() {
            IF_STMT => {
                // The condition, then the branches.
                let branches: Vec<SyntaxNode> = node.children().skip(1).collect();
                if let Some(then) = branches.first()
                    && empty(then)
                {
                    report(span(then), "if");
                }
                if let Some(otherwise) = branches.get(1)
                    && empty(otherwise)
                {
                    let start = child_token(node, ELSE_KW)
                        .map_or(otherwise.text_range(), |kw| kw.text_range());
                    report(start.cover(otherwise.text_range()), "else");
                }
            }
            WHILE_STMT | FOR_STMT | DO_STMT | SYNCHRONIZED_STMT => {
                let body = if node.kind() == DO_STMT {
                    node.children().next()
                } else {
                    body_of(node)
                };
                if let Some(body) = body
                    && empty(&body)
                {
                    let what = match node.kind() {
                        WHILE_STMT => "while",
                        FOR_STMT => "for",
                        DO_STMT => "do",
                        _ => "synchronized",
                    };
                    report(span(&body), what);
                }
            }
            FOREACH_STMT => {
                let unused = child_node(node, LOCAL_VAR_DECL)
                    .and_then(|declaration| child_node(&declaration, VARIABLE_DECLARATOR))
                    .is_some_and(|variable| {
                        UNUSED_NAMES.contains(&ast::name_text(&variable).as_str())
                    });
                if !unused
                    && let Some(body) = body_of(node)
                    && empty(&body)
                {
                    report(span(&body), "for");
                }
            }
            SWITCH_STMT => {
                if let Some(block) = child_node(node, SWITCH_BLOCK)
                    && empty(&block)
                {
                    report(node.text_range(), "switch");
                }
            }
            TRY_STMT => {
                let resources: Vec<SyntaxNode> = child_node(node, RESOURCE_LIST)
                    .map(|list| {
                        list.children()
                            .filter(|child| child.kind() == RESOURCE)
                            .collect()
                    })
                    .unwrap_or_default();
                let only_opened = !resources.is_empty()
                    && resources.iter().all(|resource| {
                        child_token(resource, IDENT)
                            .is_some_and(|name| UNUSED_NAMES.contains(&name.text()))
                    });
                if !only_opened
                    && let Some(block) = child_node(node, BLOCK)
                    && empty(&block)
                {
                    report(span(&block), "try");
                }
            }
            FINALLY_CLAUSE => {
                if let Some(block) = child_node(node, BLOCK)
                    && empty(&block)
                {
                    report(node.text_range(), "finally");
                }
            }
            INITIALIZER_BLOCK => {
                if let Some(block) = child_node(node, BLOCK)
                    && empty(&block)
                {
                    report(node.text_range(), "initializer");
                }
            }
            // A block as a statement of its own, in another block or a
            // `switch` group; not one with a label, which `break` may use.
            BLOCK => {
                let standalone = node
                    .parent()
                    .is_some_and(|parent| matches!(parent.kind(), BLOCK | SWITCH_GROUP));
                if standalone && empty(node) {
                    let start =
                        first_token(node).map_or(node.text_range(), |token| token.text_range());
                    report(start.cover(node.text_range()), "block");
                }
            }
            _ => {}
        }
    }
}
