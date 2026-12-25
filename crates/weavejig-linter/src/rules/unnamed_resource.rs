use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, child_node, child_token,
    prev_significant_token,
};

use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// A resource that a `try` only opens and closes, such as a lock, can say
/// so by being named `_` (Java 22).
pub(crate) struct UnusedTryResourceShouldBeUnnamed;

static META: RuleMeta = RuleMeta::new(
    "unused-try-resource-should-be-unnamed",
    "a `try` resource that is not used should be named `_`",
)
.checkstyle("UnusedTryResourceShouldBeUnnamed")
.opt_in();

/// Whether an identifier can be the name of a variable where it stands: it
/// is not a member of something, a method that is called, or a class that
/// is instantiated. Checkstyle takes any other for a use, even the name of
/// another variable.
fn may_name_variable(token: &SyntaxToken) -> bool {
    if prev_significant_token(token)
        .is_some_and(|before| matches!(before.kind(), DOT | COLON_COLON))
    {
        return false;
    }
    let Some(parent) = token.parent() else {
        return false;
    };
    match parent.kind() {
        METHOD_CALL => false,
        NAMED_TYPE => {
            child_token(&parent, DOT).is_some()
                || parent.parent().is_none_or(|of| of.kind() != NEW_EXPR)
        }
        _ => true,
    }
}

fn mentions(node: &SyntaxNode, name: &str) -> bool {
    node.descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .any(|token| token.kind() == IDENT && token.text() == name && may_name_variable(&token))
}

impl Rule for UnusedTryResourceShouldBeUnnamed {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[TRY_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let (Some(list), Some(body)) = (child_node(node, RESOURCE_LIST), child_node(node, BLOCK))
        else {
            return;
        };
        let resources: Vec<SyntaxNode> = list.children().collect();
        for (index, resource) in resources.iter().enumerate() {
            // A resource without a value is a variable from outside.
            if child_token(resource, EQ).is_none() {
                continue;
            }
            let Some(name) = ast::name(resource).filter(|name| name.text() != "_") else {
                continue;
            };
            let used = mentions(&body, name.text())
                || resources[index + 1..]
                    .iter()
                    .any(|later| mentions(later, name.text()));
            if !used {
                out.push(Diagnostic::new(
                    &META,
                    name.text_range(),
                    format!("the resource `{}` is not used: name it `_`", name.text()),
                ));
            }
        }
    }
}
