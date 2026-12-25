//! The rules about `import module`.

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, child_node};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// What an import names.
fn imported(node: &SyntaxNode) -> String {
    child_node(node, NAME)
        .map(|name| ast::compact(&name))
        .unwrap_or_default()
}

/// `import module java.base;` takes in every type of the packages a module
/// exports, which hides where a type comes from.
///
/// `max-allowed-module-imports` lets a file have some, from the top.
pub(crate) struct AvoidModuleImport;

static AVOID_META: RuleMeta = RuleMeta::new(
    "avoid-module-import",
    "imports should name types or packages, not a module",
)
.checkstyle("AvoidModuleImport")
.opt_in()
.options(&[
    OptionSpec {
        name: "excludes",
        default: OptionDefault::List(&[]),
        help: "modules that may be imported",
    },
    OptionSpec {
        name: "max-allowed-module-imports",
        default: OptionDefault::Int(0),
        help: "how many module imports a file may have before they are reported",
    },
]);

impl Rule for AvoidModuleImport {
    fn meta(&self) -> &'static RuleMeta {
        &AVOID_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let max =
            usize::try_from(ctx.options.int("max-allowed-module-imports")).unwrap_or_default();
        let excludes = ctx.options.list("excludes");
        let modules = ctx
            .root
            .children()
            .filter(|node| node.kind() == MODULE_IMPORT_DECL);
        // The modules that may be imported count too.
        for node in modules.skip(max) {
            let name = imported(&node);
            if excludes.contains(&name) {
                continue;
            }
            out.push(Diagnostic::new(
                &AVOID_META,
                node.text_range(),
                match max {
                    0 => format!("the module `{name}` should not be imported as a whole"),
                    _ => format!("module import `{name}`: a file may have {max} of them"),
                },
            ));
        }
    }
}

/// The module imports of a file stand together, before the other imports
/// or after them, and in the order of their names.
///
/// With `separated`, a blank line or a comment is between the two. That is
/// not asked for as long as an import is on the wrong side.
pub(crate) struct ModuleImportOrder;

static ORDER_META: RuleMeta = RuleMeta::new(
    "module-import-order",
    "module imports should be sorted, and before or after all other imports",
)
.checkstyle("ModuleImportOrder")
.opt_in()
.options(&[
    OptionSpec {
        name: "option",
        default: OptionDefault::Str("top"),
        help: "whether module imports come first (`top`) or last (`bottom`)",
    },
    OptionSpec {
        name: "separated",
        default: OptionDefault::Bool(false),
        help: "whether a blank line or a comment is needed between them and the other imports",
    },
]);

impl Rule for ModuleImportOrder {
    fn meta(&self) -> &'static RuleMeta {
        &ORDER_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let imports: Vec<SyntaxNode> = ctx
            .root
            .children()
            .filter(|node| matches!(node.kind(), IMPORT_DECL | MODULE_IMPORT_DECL))
            .collect();
        let is_module = |node: &SyntaxNode| node.kind() == MODULE_IMPORT_DECL;
        let is_last = ctx.options.str("option").eq_ignore_ascii_case("bottom");
        // Where the other imports start, or end if they come first.
        let boundary = if is_last {
            imports.iter().rposition(|node| !is_module(node))
        } else {
            imports.iter().position(|node| !is_module(node))
        };
        let mut previous: Option<String> = None;
        let mut is_misplaced = false;
        for (index, node) in imports.iter().enumerate() {
            if !is_module(node) {
                continue;
            }
            let name = imported(node);
            if boundary.is_some_and(|other| (index < other) == is_last) {
                is_misplaced = true;
                let place = if is_last { "after" } else { "before" };
                out.push(Diagnostic::new(
                    &ORDER_META,
                    node.text_range(),
                    format!(
                        "the import of the module `{name}` should be {place} the other imports"
                    ),
                ));
            }
            if let Some(previous) = previous.filter(|previous| name < *previous) {
                out.push(Diagnostic::new(
                    &ORDER_META,
                    node.text_range(),
                    format!(
                        "the import of the module `{name}` should be before that of `{previous}`"
                    ),
                ));
            }
            previous = Some(name);
        }
        if is_misplaced || !ctx.options.bool("separated") {
            return;
        }
        for pair in imports.windows(2) {
            let (before, after) = (&pair[0], &pair[1]);
            if is_module(before) != is_module(after)
                && ctx.first_line(after) <= ctx.last_line(before) + 1
            {
                out.push(Diagnostic::new(
                    &ORDER_META,
                    after.text_range(),
                    "a blank line should separate module imports from the others",
                ));
            }
        }
    }
}
