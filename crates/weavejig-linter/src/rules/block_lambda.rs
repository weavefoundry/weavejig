use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node, child_token};

use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// `x -> { return f(x); }` says no more than `x -> f(x)`.
pub(crate) struct ExpressionOverBlockLambda;

static META: RuleMeta = RuleMeta::new(
    "expression-over-block-lambda",
    "a lambda with one statement on one line should be an expression",
)
.checkstyle("ExpressionOverBlockLambda")
.opt_in()
.fixable();

/// Whether an expression can be a statement of its own. A lambda that is
/// one fits an interface whose method returns nothing as well as one whose
/// method returns something.
fn can_be_statement(expr: &SyntaxNode) -> bool {
    matches!(
        expr.kind(),
        METHOD_CALL | NEW_EXPR | ASSIGN_EXPR | PREFIX_EXPR | POSTFIX_EXPR
    )
}

impl Rule for ExpressionOverBlockLambda {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[LAMBDA_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let (Some(arrow), Some(block)) = (child_token(node, ARROW), child_node(node, BLOCK)) else {
            return;
        };
        let mut statements = block.children();
        let (Some(statement), None) = (statements.next(), statements.next()) else {
            return;
        };
        let expression = match statement.kind() {
            EXPR_STMT | RETURN_STMT => statement.children().next(),
            _ => None,
        };
        let Some(expression) = expression else {
            return;
        };
        if ctx.line_of(&arrow) != ctx.last_line(&block) {
            return;
        }
        let mut diagnostic = Diagnostic::new(
            &META,
            arrow.text_range(),
            "the block of this lambda is one statement: write it as an expression",
        );
        // As the argument of a call the lambda may choose between methods
        // of the same name, by whether it can return something or can
        // return nothing. There the fix keeps to those that can only
        // return something before and after.
        let is_argument = node
            .ancestors()
            .skip(1)
            .find(|parent| {
                !matches!(
                    parent.kind(),
                    PAREN_EXPR | CONDITIONAL_EXPR | LAMBDA_EXPR | RETURN_STMT | BLOCK
                )
            })
            .is_some_and(|parent| parent.kind() == ARG_LIST);
        let has_comment = block
            .descendants_with_tokens()
            .any(|element| element.kind().is_comment());
        if !has_comment && (!is_argument || !can_be_statement(&expression)) {
            diagnostic = diagnostic.with_fix(
                "replace the block by its expression",
                vec![Edit::replace(
                    block.text_range(),
                    expression.text().to_string(),
                )],
            );
        }
        out.push(diagnostic);
    }
}
