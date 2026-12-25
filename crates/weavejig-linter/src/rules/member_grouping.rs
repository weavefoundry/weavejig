//! Rules about keeping members that belong together next to each other.

use std::collections::HashMap;

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, first_token};

use crate::options::{OptionDefault, OptionSpec};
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
.opt_in()
.options(&[OptionSpec {
    name: "order-by-increasing-parameter-count",
    default: OptionDefault::Bool(false),
    help: "whether each should also have at least as many parameters as the one before it",
}]);

impl Rule for OverloadMethodsDeclarationOrder {
    fn meta(&self) -> &'static RuleMeta {
        &OVERLOAD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_BODY]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // By name: where among the members the method was last declared,
        // and on which line. Any member in between separates two overloads,
        // a field as much as another method.
        let mut last: HashMap<String, (usize, u32)> = HashMap::new();
        // By name, for the order by parameter count: how many parameters
        // the last one had, and whether the order was broken already. Once
        // it is, Checkstyle reports every overload that follows.
        let by_count = ctx.options.bool("order-by-increasing-parameter-count");
        let mut counts: HashMap<String, (usize, bool)> = HashMap::new();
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
            if by_count {
                let count = ast::params(&method).len();
                let broken = counts
                    .get(&name)
                    .is_some_and(|(previous, broken)| *broken || count < *previous);
                if broken {
                    out.push(Diagnostic::new(
                        &OVERLOAD_META,
                        first.text_range(),
                        format!("the overloads of `{name}` should be ordered by increasing parameter count"),
                    ));
                }
                counts.insert(name.clone(), (count, broken));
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
.opt_in()
.options(&[OptionSpec {
    name: "order-by-increasing-parameter-count",
    default: OptionDefault::Bool(false),
    help: "whether each should also have at least as many parameters as the one before it",
}]);

impl Rule for ConstructorsDeclarationGrouping {
    fn meta(&self) -> &'static RuleMeta {
        &CONSTRUCTORS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_BODY]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // The line of the last constructor of the first group, and whether
        // another member has come after it.
        let mut group: Option<(u32, bool)> = None;
        // For the order by parameter count: how many the last constructor
        // had, and whether the order was broken already.
        let by_count = ctx.options.bool("order-by-increasing-parameter-count");
        let mut counts: Option<(usize, bool)> = None;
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
            if by_count {
                let count = ast::params(&member).len();
                let broken = counts.is_some_and(|(previous, broken)| broken || count < previous);
                if broken {
                    out.push(Diagnostic::new(
                        &CONSTRUCTORS_META,
                        first.text_range(),
                        "constructors should be ordered by increasing parameter count",
                    ));
                }
                counts = Some((count, broken));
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
