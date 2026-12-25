//! Rules about the exception a `catch` throws in place of the one it
//! caught.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node, first_token};

use super::exceptions::{caught_name, caught_types};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes};

/// The `new X(...)` a `throw` statement throws.
fn thrown_new(throw: &SyntaxNode) -> Option<SyntaxNode> {
    let expr = ast::unparenthesized(&throw.children().next()?);
    (expr.kind() == NEW_EXPR).then_some(expr)
}

/// The names calls of `getMessage` in a node are made on.
fn message_owners(node: &SyntaxNode) -> impl Iterator<Item = String> {
    node.descendants().filter_map(|call| {
        let (method, _) = ast::call(&call)?;
        let receiver = ast::receiver(&call)?;
        (method.text() == "getMessage" && receiver.kind() == NAME_EXPR)
            .then(|| ast::name_text(&receiver))
    })
}

/// `catch (IOException e) { throw new IOException("..." + e.getMessage()); }`
/// throws what it caught with the same message once more, and loses where
/// it came from.
pub(crate) struct NoCauseGetMessageInExceptionConstructor;

static GET_MESSAGE_META: RuleMeta = RuleMeta::new(
    "no-cause-get-message-in-exception-constructor",
    "an exception should not repeat the message of a caught one of its type",
)
.checkstyle("NoCauseGetMessageInExceptionConstructor")
.opt_in();

impl Rule for NoCauseGetMessageInExceptionConstructor {
    fn meta(&self) -> &'static RuleMeta {
        &GET_MESSAGE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[THROW_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(new) = thrown_new(node) else {
            return;
        };
        let Some(thrown) = ast::declared_type(&new).map(|ty| classes::type_name(&ty)) else {
            return;
        };
        let thrown = classes::simple_name(&thrown);
        // The variables that hold a caught exception of the thrown type.
        let caught: Vec<String> = node
            .ancestors()
            .filter(|clause| {
                clause.kind() == CATCH_CLAUSE
                    && caught_types(clause)
                        .iter()
                        .any(|ty| classes::simple_name(&classes::type_name(ty)) == thrown)
            })
            .filter_map(|clause| caught_name(&clause))
            .collect();
        if caught.is_empty() {
            return;
        }
        let repeats = child_node(&new, ARG_LIST)
            .is_some_and(|args| message_owners(&args).any(|name| caught.contains(&name)));
        if let Some(keyword) = first_token(node).filter(|_| repeats) {
            out.push(Diagnostic::new(
                &GET_MESSAGE_META,
                keyword.text_range(),
                format!("this repeats the message of a caught `{thrown}`: rethrow it, or throw another type"),
            ));
        }
    }
}
