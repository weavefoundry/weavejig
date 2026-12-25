//! Interfaces that lambdas can implement.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode};

use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// An interface with one abstract method can be implemented by a lambda,
/// whether it was meant to be or not. `@FunctionalInterface` says that it
/// was, and keeps a second method from being added.
pub(crate) struct ImplicitFunctionalInterface;

static IMPLICIT_META: RuleMeta = RuleMeta::new(
    "implicit-functional-interface",
    "an interface with one abstract method should be annotated `@FunctionalInterface`",
)
.pmd("bestpractices", "ImplicitFunctionalInterface")
.opt_in();

impl Rule for ImplicitFunctionalInterface {
    fn meta(&self) -> &'static RuleMeta {
        &IMPLICIT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[INTERFACE_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::has_annotation(node, "FunctionalInterface") || ast::sealed_modifier(node).is_some()
        {
            return;
        }
        let types = ctx.types();
        if types.function(&types.declared_by(node)).is_none() {
            return;
        }
        if let Some(name) = ast::name(node) {
            out.push(Diagnostic::new(
                &IMPLICIT_META,
                name.text_range(),
                format!(
                    "`{}` has one abstract method; annotate it `@FunctionalInterface` if it is meant for lambdas",
                    name.text()
                ),
            ));
        }
    }
}
