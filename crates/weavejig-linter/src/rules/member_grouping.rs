//! Rules about keeping members that belong together next to each other.

use std::collections::HashMap;

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, first_token};

use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

// --- Overloads -----------------------------------------------------------------

/// Methods with the same name are variations of one thing, and are easier
/// to find and compare when nothing else is between them.
pub(crate) struct OverloadMethodsDeclarationOrder;

static OVERLOAD_META: RuleMeta = RuleMeta::new(
    "overload-methods-declaration-order",
    "overloaded methods should be declared next to each other",
)
.checkstyle("OverloadMethodsDeclarationOrder")
.opt_in();

impl Rule for OverloadMethodsDeclarationOrder {
    fn meta(&self) -> &'static RuleMeta {
        &OVERLOAD_META
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if node.kind() != CLASS_BODY {
            return;
        }
        // By name: where among the members the method was last declared,
        // and on which line. Any member in between separates two overloads,
        // a field as much as another method.
        let mut last: HashMap<String, (usize, u32)> = HashMap::new();
        for (index, method) in node.children().enumerate() {
            if method.kind() != METHOD_DECL {
                continue;
            }
            let name = ast::name_text(&method);
            let Some(first) = first_token(&method) else {
                continue;
            };
            if let Some((previous, line)) = last.get(&name)
                && index - previous > 1
            {
                out.push(Diagnostic::new(
                    &OVERLOAD_META,
                    first.text_range(),
                    format!(
                        "`{name}` is overloaded; declare it next to the `{name}` on line {line}"
                    ),
                ));
            }
            last.insert(name, (index, ctx.line_of(&first)));
        }
    }
}

// --- Constructors ---------------------------------------------------------------

/// The constructors of a class are declared together, with no other
/// members between them.
pub(crate) struct ConstructorsDeclarationGrouping;

static CONSTRUCTORS_META: RuleMeta = RuleMeta::new(
    "constructors-declaration-grouping",
    "constructors should be declared next to each other",
)
.checkstyle("ConstructorsDeclarationGrouping")
.opt_in();

impl Rule for ConstructorsDeclarationGrouping {
    fn meta(&self) -> &'static RuleMeta {
        &CONSTRUCTORS_META
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if node.kind() != CLASS_BODY {
            return;
        }
        // The line of the last constructor of the first group, and whether
        // another member has come after it.
        let mut group: Option<(u32, bool)> = None;
        for member in node.children() {
            let Some(first) = first_token(&member) else {
                continue;
            };
            if member.kind() != CONSTRUCTOR_DECL {
                if let Some((_, ended)) = &mut group {
                    *ended = true;
                }
                continue;
            }
            match group {
                Some((line, true)) => out.push(Diagnostic::new(
                    &CONSTRUCTORS_META,
                    first.text_range(),
                    format!(
                        "constructors should be grouped together; move this one up to the constructor on line {line}"
                    ),
                )),
                _ => group = Some((ctx.line_of(&first), false)),
            }
        }
    }
}
