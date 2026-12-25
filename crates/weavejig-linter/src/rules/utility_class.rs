//! Utility classes, as PMD draws the line: classes that hold only static
//! members, nested ones included.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode};

use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes};

/// A class whose members are all static is a holder of functions and
/// constants; making an instance of it means nothing. A private constructor
/// says so, and stops the compiler from adding a public one.
///
/// `hide-utility-class-constructor` is Checkstyle's version of this, which
/// leaves nested classes alone and does not mind a superclass's interfaces.
pub(crate) struct InstantiableUtilityClass;

static META: RuleMeta = RuleMeta::new(
    "instantiable-utility-class",
    "classes with only static members should have a private constructor and no other",
)
.pmd("design", "InstantiableUtilityClass")
.opt_in();

impl Rule for InstantiableUtilityClass {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // A private class is out of reach already.
        if ast::has_modifier(node, PRIVATE_KW) || !classes::is_utility_class(node) {
            return;
        }
        let members = ast::members(node);
        let mut constructors = members
            .iter()
            .filter(|member| member.kind() == CONSTRUCTOR_DECL)
            .peekable();
        let hidden = constructors.peek().is_some()
            && constructors.all(|constructor| ast::has_modifier(constructor, PRIVATE_KW));
        if hidden {
            return;
        }
        let Some(name) = ast::name(node) else {
            return;
        };
        out.push(Diagnostic::new(
            &META,
            name.text_range(),
            format!(
                "utility class `{}` can be instantiated: give it a private constructor",
                name.text()
            ),
        ));
    }
}
