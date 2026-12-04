use weavejig_syntax::{TextRange, TextSize};

use crate::{Context, Diagnostic, Rule, RuleMeta};

/// Javadoc reads a `/** */` comment only where it documents something:
/// right before a package, module, type, method, constructor, field or enum
/// constant, with nothing but other comments in between. Anywhere else,
/// after the annotations of a declaration or before a statement, say, the
/// comment is silently ignored, which is rarely what its author meant.
/// Of two Javadoc comments before one declaration, only the last counts.
pub(crate) struct InvalidJavadocPosition;

static META: RuleMeta = RuleMeta::new(
    "invalid-javadoc-position",
    "Javadoc comments should be placed where Javadoc reads them",
)
.checkstyle("InvalidJavadocPosition");

impl Rule for InvalidJavadocPosition {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for (comment, target) in ctx.javadocs() {
            if target.is_none() {
                let start = comment.text_range().start();
                out.push(Diagnostic::new(
                    &META,
                    TextRange::new(start, start + TextSize::new(3)),
                    "this Javadoc comment documents nothing here; use `/*` or move it before a declaration",
                ));
            }
        }
    }
}
