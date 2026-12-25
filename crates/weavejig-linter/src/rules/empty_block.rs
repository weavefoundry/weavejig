use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange, child_node, child_token, first_token,
};

use super::unused::is_meant_unused;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// A block that does nothing: the body of an `if`, `else`, loop, `try`,
/// `finally`, `synchronized` or initializer with no statement in it, or a
/// `switch` with no cases. A comment does not make a block less empty,
/// unless the `option` option is `text`: then a block with a comment that
/// says why it is empty is let be.
///
/// `tokens` chooses the blocks. Three more can be asked for: `catch`, and
/// `case` and `default`, for the block a group or rule of a `switch`
/// starts with.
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
.options(&[
    OptionSpec {
        name: "option",
        default: OptionDefault::Str("statement"),
        help: "what a block must have: `statement`, or `text` to accept a comment as well",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "while",
            "try",
            "finally",
            "do",
            "if",
            "else",
            "for",
            "instance-init",
            "static-init",
            "switch",
            "synchronized",
        ]),
        help: "the blocks to check: those of the default, `catch`, `case` or `default`",
    },
]);

impl Rule for EmptyBlock {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[SWITCH_BLOCK, BLOCK]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // What the block is called in `tokens`, and in the message.
        let (token, what) = match node.kind() {
            SWITCH_BLOCK => match node.parent().map(|parent| parent.kind()) {
                Some(SWITCH_STMT) => ("switch", "switch"),
                _ => return,
            },
            BLOCK => {
                let Some(parent) = node.parent() else {
                    return;
                };
                match parent.kind() {
                    IF_STMT if is_else_branch(node) => ("else", "else"),
                    IF_STMT => ("if", "if"),
                    WHILE_STMT => ("while", "while"),
                    DO_STMT => ("do", "do"),
                    FOR_STMT | FOREACH_STMT => ("for", "for"),
                    TRY_STMT => ("try", "try"),
                    CATCH_CLAUSE => ("catch", "catch"),
                    FINALLY_CLAUSE => ("finally", "finally"),
                    SYNCHRONIZED_STMT => ("synchronized", "synchronized"),
                    INITIALIZER_BLOCK if ast::has_modifier(&parent, STATIC_KW) => {
                        ("static-init", "initializer")
                    }
                    INITIALIZER_BLOCK => ("instance-init", "initializer"),
                    // The block a group or a rule of a `switch` starts with.
                    SWITCH_GROUP | SWITCH_RULE => {
                        let first = parent
                            .children()
                            .find(|child| child.kind() != CASE_LABEL)
                            .is_some_and(|first| first == *node);
                        let label = parent
                            .children()
                            .filter(|child| child.kind() == CASE_LABEL)
                            .last();
                        match label {
                            Some(_) if !first => return,
                            Some(label) if child_token(&label, DEFAULT_KW).is_some() => {
                                ("default", "default")
                            }
                            Some(_) => ("case", "case"),
                            None => return,
                        }
                    }
                    _ => return,
                }
            }
            _ => return,
        };
        if !ctx.options.list("tokens").iter().any(|name| name == token) {
            return;
        }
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

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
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
                    .is_some_and(|variable| is_meant_unused(&ast::name_text(&variable)));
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
                // PMD goes by the first resource: one that says by its
                // name that it is only opened and closed, or that a later
                // resource is made from, explains the empty body.
                let only_opened = resources.first().is_some_and(|first| {
                    child_token(first, IDENT).is_some_and(|name| {
                        is_meant_unused(name.text())
                            || resources.iter().skip(1).any(|later| {
                                later.descendants().any(|used| {
                                    used.kind() == NAME_EXPR
                                        && used.text().to_string().trim() == name.text()
                                })
                            })
                    })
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
