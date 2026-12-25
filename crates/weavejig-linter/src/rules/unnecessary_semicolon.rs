use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode};

use crate::{Context, Diagnostic, Rule, RuleMeta};

/// A `;` that ends nothing: after the closing brace of a class or method,
/// between the members of a class, or on its own among the statements of a
/// block. It is a leftover, and reads as if something were missing.
///
/// `empty-statement` is Checkstyle's version, which looks at statements
/// only, the empty body of a loop included. This one follows PMD: stray
/// semicolons among members count, and a `;` that is the whole body of a
/// loop or an `if` does not.
pub(crate) struct UnnecessarySemicolon;

static META: RuleMeta = RuleMeta::new(
    "unnecessary-semicolon",
    "semicolons that end nothing should be removed",
)
.pmd("codestyle", "UnnecessarySemicolon")
.opt_in();

impl Rule for UnnecessarySemicolon {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[EMPTY_DECL, EMPTY_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let stray = match node.kind() {
            EMPTY_DECL => true,
            EMPTY_STMT => node.parent().is_some_and(|parent| parent.kind() == BLOCK),
            _ => false,
        };
        if stray {
            out.push(Diagnostic::new(
                &META,
                node.text_range(),
                "this semicolon ends nothing",
            ));
        }
    }
}
