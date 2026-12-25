use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode};

use crate::{Context, Diagnostic, Edit, Fix, Rule, RuleMeta};

/// A lone `;` is an empty statement. It is usually a typo, and as the body of
/// an `if` or loop it is often a bug. A lone `;` among declarations, as in
/// `class A {};`, does nothing either.
pub(crate) struct EmptyStatement;

static META: RuleMeta = RuleMeta::new(
    "empty-statement",
    "empty statements (a lone `;`) should be removed",
)
.checkstyle("EmptyStatement")
.fixable();

impl Rule for EmptyStatement {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[EMPTY_STMT, EMPTY_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // A lone `;` among declarations too: after the imports, between
        // types, or in a type's body. The `;` that ends an enum's constants
        // is not one.
        if !matches!(node.kind(), EMPTY_STMT | EMPTY_DECL) {
            return;
        }
        // Only an empty statement in a statement list can simply be deleted.
        // As the body of an `if` or loop, removing it would change which
        // statement the construct controls.
        let in_list = node.parent().is_some_and(|p| {
            matches!(
                p.kind(),
                BLOCK | SWITCH_GROUP | CLASS_BODY | COMPILATION_UNIT
            )
        });
        out.push(Diagnostic {
            rule: META.id,
            severity: crate::Severity::Warning,
            entry: 0,
            message: "empty statement".to_string(),
            range: node.text_range(),
            fix: in_list.then(|| Fix {
                description: "remove the empty statement".to_string(),
                edits: vec![Edit::delete(node.text_range())],
            }),
        });
    }
}
