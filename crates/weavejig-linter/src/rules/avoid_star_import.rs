use weavejig_syntax::{SyntaxKind::*, SyntaxNode, child_node, child_token};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// Wildcard imports hide where names come from and can change meaning when a
/// dependency adds a class.
pub(crate) struct AvoidStarImport;

static META: RuleMeta = RuleMeta::new(
    "avoid-star-import",
    "imports should name a single type or member, not `*`",
)
.checkstyle("AvoidStarImport")
.pmd("bestpractices", "OnDemandImport")
.options(&[
    OptionSpec {
        name: "allow-static-imports-from",
        default: OptionDefault::List(&[]),
        help: "packages and classes whose static members may be imported with `*`, nested ones included",
    },
    OptionSpec {
        name: "allow-type-imports-from",
        default: OptionDefault::List(&[]),
        help: "packages whose types may be imported with `*`, subpackages included",
    },
]);

impl Rule for AvoidStarImport {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if node.kind() != IMPORT_DECL || child_token(node, STAR).is_none() {
            return;
        }
        let name = child_node(node, NAME)
            .map(|name| crate::ast::compact(&name))
            .unwrap_or_default();
        let allowed = if child_token(node, STATIC_KW).is_some() {
            ctx.options.list("allow-static-imports-from")
        } else {
            ctx.options.list("allow-type-imports-from")
        };
        if allowed.iter().any(|from| {
            name.strip_prefix(from.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
        }) {
            return;
        }
        out.push(Diagnostic {
            rule: META.id,
            message: format!("wildcard import `{name}.*` should be avoided"),
            range: node.text_range(),
            fix: None,
        });
    }
}
