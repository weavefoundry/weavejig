use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_token};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// `default` is easiest to find, and reads as "everything else", when it is
/// the last branch of a `switch`.
pub(crate) struct DefaultComesLast;

static META: RuleMeta = RuleMeta::new(
    "default-comes-last",
    "`default` should be the last branch of a `switch`",
)
.checkstyle("DefaultComesLast")
.pmd("bestpractices", "DefaultLabelNotLastInSwitch")
.options(&[OptionSpec {
    name: "skip-if-last-and-shared-with-case",
    default: OptionDefault::Bool(false),
    help: "whether a `default` that is the last label of a group it shares with `case` labels may be anywhere in the `switch`",
}]);

impl Rule for DefaultComesLast {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[SWITCH_BLOCK]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // `default` may share the last group with `case` labels, in any
        // order: what matters is that no other branch comes after its own.
        let entries: Vec<SyntaxNode> = node.children().collect();
        let Some((last, _)) = entries.split_last() else {
            return;
        };
        let sharing = ctx.options.bool("skip-if-last-and-shared-with-case");
        for entry in &entries {
            let labels: Vec<SyntaxNode> = entry
                .children()
                .filter(|child| child.kind() == CASE_LABEL)
                .collect();
            for (index, label) in labels.iter().enumerate() {
                let Some(default) = child_token(label, DEFAULT_KW) else {
                    continue;
                };
                let last_of_group = index + 1 == labels.len();
                // With the option, a `default` that shares its group with
                // `case` labels has to be the last of them, and may then be
                // anywhere in the `switch`.
                let message = if sharing && labels.len() > 1 {
                    if last_of_group {
                        continue;
                    }
                    "`default` should be the last label of its group"
                } else if entry != last {
                    "`default` should be the last branch of the `switch`"
                } else {
                    continue;
                };
                out.push(Diagnostic::new(&META, default.text_range(), message));
            }
        }
    }
}
