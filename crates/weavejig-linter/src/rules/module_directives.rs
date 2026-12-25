//! The rule about the order of the directives in a module declaration.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange, first_token};

use crate::layout::gap;
use crate::options::{OptionDefault, OptionSpec};
use crate::rules::type_body_padding::{is_blank, line_ending};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// The directives of a module are in blocks, one for each kind, in a given
/// order. With `validate-block-separation` there is one blank line between
/// two blocks, and none within a block.
///
/// Kinds that `order` does not have can be anywhere.
pub(crate) struct ModuleDirectiveOrder;

static META: RuleMeta = RuleMeta::new(
    "module-directive-order",
    "the directives of a module should be in blocks by kind, in the usual order",
)
.checkstyle("ModuleDirectiveOrder")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "order",
        default: OptionDefault::List(&["requires", "exports", "opens", "uses", "provides"]),
        help: "the kinds of directives, in the order of their blocks",
    },
    OptionSpec {
        name: "validate-block-separation",
        default: OptionDefault::Bool(true),
        help: "whether one blank line has to be between blocks, and none within them",
    },
]);

/// The edit that leaves `blanks` empty lines between two directives, if
/// there is only whitespace between them.
fn respace(
    ctx: &Context<'_>,
    before: &SyntaxNode,
    after: &SyntaxNode,
    blanks: usize,
) -> Option<Edit> {
    let from = before.text_range().end();
    let to = ctx.line_range(ctx.first_line(after)).start();
    let between: TextRange = gap(ctx.text, from, to)?;
    Some(Edit::replace(between, line_ending(ctx).repeat(blanks + 1)))
}

impl Rule for ModuleDirectiveOrder {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[MODULE_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let order = ctx.options.list("order");
        let is_spaced = ctx.options.bool("validate-block-separation");
        let mut seen = vec![false; order.len()];
        let mut previous: Option<(SyntaxNode, usize)> = None;
        for directive in node
            .children()
            .filter(|child| child.kind() == MODULE_DIRECTIVE)
        {
            let Some(word) = first_token(&directive) else {
                continue;
            };
            let kind = word.text();
            let Some(rank) = order.iter().position(|known| known.trim() == kind) else {
                continue;
            };
            let was_seen = std::mem::replace(&mut seen[rank], true);
            if let Some((before, last)) = &previous {
                let blanks = (ctx.last_line(before) + 1..ctx.first_line(&directive))
                    .filter(|line| is_blank(ctx, *line))
                    .count();
                let mut fix = None;
                let message = if *last == rank {
                    if is_spaced && blanks > 0 {
                        fix = respace(ctx, before, &directive, 0);
                        format!("blank line between two `{kind}` directives")
                    } else {
                        String::new()
                    }
                } else if was_seen {
                    format!("the `{kind}` directives should be together")
                } else if rank < *last {
                    format!("`{kind}` should be before `{}`", order[*last].trim())
                } else if is_spaced && blanks != 1 {
                    fix = respace(ctx, before, &directive, 1);
                    format!("one blank line should be before the `{kind}` directives")
                } else {
                    String::new()
                };
                if !message.is_empty() {
                    let diagnostic = Diagnostic::new(&META, directive.text_range(), message);
                    out.push(match fix {
                        Some(edit) => {
                            diagnostic.with_fix("change the blank lines before it", vec![edit])
                        }
                        None => diagnostic,
                    });
                }
            }
            previous = Some((directive, rank));
        }
    }
}
