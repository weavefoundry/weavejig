use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_token};

use crate::{Context, Diagnostic, Rule, RuleMeta};

/// Some teams find `a ? b : c` hard to read and do without it. This rule
/// reports every conditional expression.
pub(crate) struct AvoidInlineConditionals;

static META: RuleMeta = RuleMeta::new(
    "avoid-inline-conditionals",
    "conditional expressions (`a ? b : c`) should not be used",
)
.checkstyle("AvoidInlineConditionals")
.opt_in();

impl Rule for AvoidInlineConditionals {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CONDITIONAL_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if let Some(question) = child_token(node, QUESTION) {
            out.push(Diagnostic::new(
                &META,
                question.text_range(),
                "conditional expression; use an `if` statement",
            ));
        }
    }
}
