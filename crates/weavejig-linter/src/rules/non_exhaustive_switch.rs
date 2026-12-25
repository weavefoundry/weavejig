use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node};

use crate::{Context, Diagnostic, Rule, RuleMeta, ast, scope};

/// A `switch` statement without `default` does nothing for the values it
/// does not name, and says nothing about whether that was meant. One that
/// names every constant of an enum is complete as it is.
///
/// `missing-switch-default` is Checkstyle's version, which asks every
/// `switch` statement for a `default`. This one follows PMD and lets an
/// enum that is fully covered pass. Whether it is fully covered shows only
/// when the enum is declared in the same file; a `switch` over the
/// constants of an enum declared elsewhere is taken to cover it.
pub(crate) struct NonExhaustiveSwitch;

static META: RuleMeta = RuleMeta::new(
    "non-exhaustive-switch",
    "`switch` statements should cover every value or have a `default`",
)
.pmd("bestpractices", "NonExhaustiveSwitch")
.opt_in();

/// The enum declared in this file that `name` (simple or qualified) means.
fn enum_named(root: &SyntaxNode, name: &str) -> Option<SyntaxNode> {
    let simple = name.rsplit('.').next().unwrap_or(name);
    ast::names(root)
        .types(simple)
        .iter()
        .find(|node| node.kind() == ENUM_DECL)
        .cloned()
}

impl Rule for NonExhaustiveSwitch {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[SWITCH_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(block) = child_node(node, SWITCH_BLOCK) else {
            return;
        };
        let labels: Vec<SyntaxNode> = block
            .children()
            .flat_map(|group| {
                group
                    .children()
                    .filter(|child| child.kind() == CASE_LABEL)
                    .collect::<Vec<_>>()
            })
            .collect();
        // An empty `switch` has nothing to add to.
        if labels.is_empty()
            || labels
                .iter()
                .any(|label| ast::tokens(label).any(|token| token.kind() == DEFAULT_KW))
        {
            return;
        }
        let constants: Vec<SyntaxNode> = labels.iter().flat_map(|label| label.children()).collect();
        // The compiler sees to it that a `switch` over patterns is complete.
        if constants
            .iter()
            .any(|constant| matches!(constant.kind(), TYPE_PATTERN | RECORD_PATTERN))
        {
            return;
        }
        if !constants.is_empty() && constants.iter().all(|c| c.kind() == NAME_EXPR) {
            // Constants of an enum, by the look of them.
            let declared = node
                .children()
                .next()
                .and_then(|selector| scope::evident_type(&selector))
                .and_then(|ty| enum_named(ctx.root, &ty));
            let Some(declared) = declared else {
                return;
            };
            let covered = ast::members(&declared)
                .iter()
                .filter(|member| member.kind() == ENUM_CONSTANT)
                .all(|constant| {
                    let name = ast::name_text(constant);
                    constants.iter().any(|c| ast::name_text(c) == name)
                });
            if covered {
                return;
            }
        }
        let Some(keyword) = ast::tokens(node).find(|token| token.kind() == SWITCH_KW) else {
            return;
        };
        out.push(Diagnostic::new(
            &META,
            keyword.text_range(),
            "`switch` does not cover every value and has no `default`",
        ));
    }
}
