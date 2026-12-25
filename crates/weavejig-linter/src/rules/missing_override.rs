use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node, first_token};

use crate::ast;
use crate::javadoc;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// A method documented with `{@inheritDoc}` overrides something, so it
/// should say so with `@Override`, and let the compiler check it.
pub(crate) struct MissingOverride;

static META: RuleMeta = RuleMeta::new(
    "missing-override",
    "methods documented with `{@inheritDoc}` should be annotated `@Override`",
)
.checkstyle("MissingOverride")
.options(&[OptionSpec {
    name: "java-five-compatibility",
    default: OptionDefault::Bool(false),
    help: "as for Java 5, where `@Override` could not be put on a method that implements an interface's: leave alone the methods of anonymous classes and of types that extend or implement something",
}]);

impl Rule for MissingOverride {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::has_annotation(node, "Override") {
            return;
        }
        let inherits = ast::javadoc(node)
            .is_some_and(|comment| javadoc::has_inline_tag(comment.text(), "inheritDoc"));
        let Some(first) = first_token(node).filter(|_| inherits) else {
            return;
        };
        // A static or private method overrides nothing, so there the tag
        // itself is the mistake.
        let message = if ast::has_modifier(node, STATIC_KW) || ast::has_modifier(node, PRIVATE_KW) {
            "`{@inheritDoc}` is used on a method that cannot override anything"
        } else if ctx.options.bool("java-five-compatibility")
            && node
                .parent()
                .and_then(|body| body.parent())
                .is_none_or(|owner| {
                    !owner.kind().is_type_decl()
                        || child_node(&owner, EXTENDS_CLAUSE).is_some()
                        || child_node(&owner, IMPLEMENTS_CLAUSE).is_some()
                })
        {
            return;
        } else {
            "method documented with `{@inheritDoc}` should be annotated `@Override`"
        };
        out.push(Diagnostic::new(&META, first.text_range(), message));
    }
}
