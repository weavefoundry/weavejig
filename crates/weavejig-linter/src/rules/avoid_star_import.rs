use weavejig_syntax::{SyntaxKind::*, child_node, child_token};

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
        name: "allow-class-imports",
        default: OptionDefault::Bool(false),
        help: "whether types may be imported with `*`",
    },
    OptionSpec {
        name: "allow-static-member-imports",
        default: OptionDefault::Bool(false),
        help: "whether static members may be imported with `*`",
    },
    OptionSpec {
        name: "excludes",
        default: OptionDefault::List(&[]),
        help: "packages whose types, and classes whose static members, may be imported with `*`: these and no others, not their subpackages or nested classes",
    },
    OptionSpec {
        name: "max-allowed-star-imports",
        default: OptionDefault::Int(0),
        help: "how many imports with `*` a file may have before they are reported",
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

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let options = ctx.options;
        let max = usize::try_from(options.int("max-allowed-star-imports")).unwrap_or(0);
        let stars = ctx
            .root
            .children()
            .filter(|node| node.kind() == IMPORT_DECL && child_token(node, STAR).is_some());
        // Every import with `*` counts toward the number a file may have,
        // the allowed ones too.
        for (count, node) in stars.enumerate() {
            let name = child_node(&node, NAME)
                .map(|name| crate::ast::compact(&name))
                .unwrap_or_default();
            let is_static = child_token(&node, STATIC_KW).is_some();
            let (allowed, from) = if is_static {
                (
                    options.bool("allow-static-member-imports"),
                    options.list("allow-static-imports-from"),
                )
            } else {
                (
                    options.bool("allow-class-imports"),
                    options.list("allow-type-imports-from"),
                )
            };
            if allowed
                || count < max
                // An entry may be written as the import is, with `.*`.
                || options
                    .list("excludes")
                    .iter()
                    .any(|entry| entry.strip_suffix(".*").unwrap_or(entry) == name)
                || from.iter().any(|from| {
                    name.strip_prefix(from.as_str())
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
                })
            {
                continue;
            }
            let message = if max == 0 {
                format!("wildcard import `{name}.*` should be avoided")
            } else {
                format!("wildcard import `{name}.*`: a file may have {max} of them")
            };
            out.push(Diagnostic::new(&META, node.text_range(), message));
        }
    }
}
