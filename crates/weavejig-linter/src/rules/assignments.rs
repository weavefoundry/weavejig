//! Assignments in places where they are easy to miss.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// An assignment, `++` or `--` buried in a larger expression changes a
/// variable where the reader is looking at something else: a condition, an
/// index, an argument. On a line of its own it cannot be missed.
///
/// `inner-assignment` is Checkstyle's narrower version, which is about `=`
/// alone and allows the idioms of loops.
pub(crate) struct AssignmentInOperand;

static META: RuleMeta = RuleMeta::new(
    "assignment-in-operand",
    "assignments and increments should not be part of a larger expression",
)
.pmd("errorprone", "AssignmentInOperand")
.opt_in()
.options(&[
    OptionSpec {
        name: "allow-if",
        default: OptionDefault::Bool(false),
        help: "allow them in the condition of an `if`",
    },
    OptionSpec {
        name: "allow-for",
        default: OptionDefault::Bool(false),
        help: "allow them in the condition of a `for`",
    },
    OptionSpec {
        name: "allow-while",
        default: OptionDefault::Bool(false),
        help: "allow them in the condition of a `while`",
    },
    OptionSpec {
        name: "allow-do-while",
        default: OptionDefault::Bool(false),
        help: "allow them in the condition of a `do`…`while`",
    },
    OptionSpec {
        name: "allow-switch",
        default: OptionDefault::Bool(false),
        help: "allow them in what a `switch` switches on",
    },
    OptionSpec {
        name: "allow-increment-decrement",
        default: OptionDefault::Bool(false),
        help: "allow `++` and `--` anywhere",
    },
]);

/// The variable an assignment or increment changes, as written.
fn target(expr: &SyntaxNode) -> String {
    expr.children()
        .next()
        .map(|operand| ast::compact(&ast::unparenthesized(&operand)))
        .unwrap_or_default()
}

impl Rule for AssignmentInOperand {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[ASSIGN_EXPR, PREFIX_EXPR, POSTFIX_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let is_step = match node.kind() {
            ASSIGN_EXPR => false,
            PREFIX_EXPR | POSTFIX_EXPR if matches!(ast::operator(node).as_str(), "++" | "--") => {
                true
            }
            _ => return,
        };
        if is_step && ctx.options.bool("allow-increment-decrement") {
            return;
        }
        // Parentheses around it are part of it, as PMD has it, and where
        // it is reported.
        let mut whole = node.clone();
        while let Some(paren) = whole.parent().filter(|parent| parent.kind() == PAREN_EXPR) {
            whole = paren;
        }
        let Some(parent) = whole.parent() else {
            return;
        };
        // On its own: a statement, a step of a `for`, the body of a lambda.
        match parent.kind() {
            EXPR_STMT | LAMBDA_EXPR => return,
            FOR_STMT if !is_for_condition(&parent, &whole) => return,
            _ => {}
        }
        // What it is part of: the nearest statement around it.
        let around = node.ancestors().skip(1).find(|ancestor| {
            matches!(
                ancestor.kind(),
                BLOCK
                    | LOCAL_VAR_DECL
                    | EXPR_STMT
                    | IF_STMT
                    | FOR_STMT
                    | FOREACH_STMT
                    | WHILE_STMT
                    | DO_STMT
                    | TRY_STMT
                    | SWITCH_STMT
                    | SWITCH_EXPR
                    | SWITCH_BLOCK
                    | SYNCHRONIZED_STMT
                    | RETURN_STMT
                    | THROW_STMT
                    | YIELD_STMT
                    | ASSERT_STMT
                    | LAMBDA_EXPR
                    | CLASS_BODY
                    | FIELD_DECL
            )
        });
        let allowed = match around.map(|statement| statement.kind()) {
            Some(IF_STMT) => ctx.options.bool("allow-if"),
            Some(FOR_STMT) => ctx.options.bool("allow-for"),
            Some(WHILE_STMT) => ctx.options.bool("allow-while"),
            Some(DO_STMT) => ctx.options.bool("allow-do-while"),
            Some(SWITCH_STMT | SWITCH_EXPR) => ctx.options.bool("allow-switch"),
            _ => false,
        };
        if allowed {
            return;
        }
        out.push(Diagnostic::new(
            &META,
            whole.text_range(),
            format!("`{}` is changed inside a larger expression", target(node)),
        ));
    }
}

/// Whether `expr`, a direct child of a `for`, is its condition: what
/// stands between the two semicolons.
fn is_for_condition(for_stmt: &SyntaxNode, expr: &SyntaxNode) -> bool {
    let semicolons = for_stmt
        .children_with_tokens()
        .filter(|element| element.kind() == SEMI)
        .filter(|element| element.text_range().start() < expr.text_range().start())
        .count();
    semicolons == 1
}
