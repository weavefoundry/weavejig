use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node, first_token};

use crate::ast;
use crate::javadoc;
use crate::layout::{indentation, line_break};
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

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

/// With `@Override`, the compiler tells when a method no longer overrides
/// what it was meant to, and a reader that it does.
pub(crate) struct MissingOverridePmd;

static PMD_META: RuleMeta = RuleMeta::new(
    "missing-override-pmd",
    "methods that override another should be annotated `@Override`",
)
.pmd("bestpractices", "MissingOverride")
.fixable()
.opt_in();

impl Rule for MissingOverridePmd {
    fn meta(&self) -> &'static RuleMeta {
        &PMD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::has_annotation(node, "Override") {
            return;
        }
        // The first version of Java where it overrides anything.
        let overridden = ctx.types().overridden(node);
        let Some(since) = overridden.iter().map(|method| method.since).min() else {
            return;
        };
        let (Some(name), Some(first)) = (ast::name(node), first_token(node)) else {
            return;
        };
        if since > 0 {
            // For an earlier version, `@Override` would be an error.
            out.push(Diagnostic::new(
                &PMD_META,
                name.text_range(),
                format!(
                    "`{}` overrides a method since Java {since} and should be annotated \
                     `@Override`, unless the code is for an earlier version",
                    name.text()
                ),
            ));
            return;
        }
        let start = first.text_range().start();
        let indentation = indentation(ctx.text, start);
        let is_first_on_line = ctx.column(start) as usize == indentation.chars().count() + 1;
        let annotation = if is_first_on_line {
            format!("@Override{}", line_break(ctx.text, start))
        } else {
            "@Override ".to_string()
        };
        out.push(
            Diagnostic::new(
                &PMD_META,
                name.text_range(),
                format!(
                    "`{}` overrides a method and should be annotated `@Override`",
                    name.text()
                ),
            )
            .with_fix("add `@Override`", vec![Edit::insert(start, annotation)]),
        );
    }
}
