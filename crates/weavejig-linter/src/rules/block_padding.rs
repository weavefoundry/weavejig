//! The rule about blank lines at the start and the end of blocks.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, child_token};

use crate::layout::{Cs, blank_after, blank_before, brace_owner, cs};
use crate::options::{OptionDefault, OptionSpec};
use crate::rules::type_body_padding::{is_blank, line_ending};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// One blank line follows the `{` of a block, and one is before its `}`.
///
/// `top-separator` and `bottom-separator` can ask for no blank line
/// instead, or for nothing. Only the lines next to that of the brace count,
/// so in a body that is empty but for one blank line, that is both.
pub(crate) struct EmptyLineWrappingInBlock;

static META: RuleMeta = RuleMeta::new(
    "empty-line-wrapping-in-block",
    "one blank line should be after the opening brace and before the closing one",
)
.checkstyle("EmptyLineWrappingInBlock")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "bottom-separator",
        default: OptionDefault::Str("empty_line"),
        help: "what is before the `}`: one blank line (`empty_line`), none (`no_empty_line`), or either (`empty_line_allowed`)",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "class-def",
            "interface-def",
            "annotation-def",
            "enum-def",
            "enum-constant-def",
        ]),
        help: "whose blocks to check, by Checkstyle's names in lower case",
    },
    OptionSpec {
        name: "top-separator",
        default: OptionDefault::Str("empty_line"),
        help: "what is after the `{`: one blank line (`empty_line`), none (`no_empty_line`), or either (`empty_line_allowed`)",
    },
]);

/// Whether the rule looks at a block.
fn is_checked(node: &SyntaxNode, open: &SyntaxToken, ctx: &Context<'_>) -> bool {
    let within = node.parent().map(|parent| parent.kind());
    match brace_owner(node) {
        // Of an array.
        Cs::Other => ctx.checks(cs(open)),
        // The block that a `case` consists of.
        Cs::Slist
            if node
                .parent()
                .is_some_and(|parent| parent.kind() == SWITCH_GROUP) =>
        {
            [Cs::Slist, Cs::LiteralCase, Cs::CaseGroup]
                .into_iter()
                .any(|kind| ctx.checks(kind))
        }
        // A block with a label is the label's to Checkstyle.
        Cs::Slist if within == Some(LABELED_STMT) => false,
        owner => ctx.checks(owner),
    }
}

/// How many blank lines an option asks for.
fn wanted(option: &str) -> Option<u32> {
    match option.trim().to_ascii_lowercase().as_str() {
        "empty_line" => Some(1),
        "no_empty_line" => Some(0),
        _ => None,
    }
}

/// Reports a brace that has more or fewer blank lines next to it than
/// `wanted`.
fn report(
    brace: &SyntaxToken,
    wanted: u32,
    has: u32,
    edit: Option<Edit>,
    out: &mut Vec<Diagnostic>,
) {
    if has == wanted {
        return;
    }
    let place = if brace.kind() == L_BRACE {
        "after"
    } else {
        "before"
    };
    let what = match wanted {
        0 => "no blank line should be",
        _ => "one blank line should be",
    };
    let diagnostic = Diagnostic::new(
        &META,
        brace.text_range(),
        format!("{what} {place} `{}`", brace.text()),
    );
    out.push(match edit {
        Some(edit) => diagnostic.with_fix("change the blank lines", vec![edit]),
        None => diagnostic,
    });
}

impl Rule for EmptyLineWrappingInBlock {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_BODY, BLOCK, ARRAY_INIT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let (Some(open), Some(close)) = (child_token(node, L_BRACE), child_token(node, R_BRACE))
        else {
            return;
        };
        if !is_checked(node, &open, ctx) {
            return;
        }
        let blank_lines = |count: u32| line_ending(ctx).repeat(count as usize);
        let (first, last) = (ctx.line_of(&open), ctx.line_of(&close));
        if let Some(wanted) = wanted(ctx.options.str("top-separator")) {
            let has = (first + 1..)
                .take_while(|line| is_blank(ctx, *line))
                .count() as u32;
            // With code after the brace there is no line to break after it.
            let edit = blank_after(ctx.text, open.text_range().end()).then(|| {
                let lines = TextRange::new(
                    ctx.line_range(first).end(),
                    ctx.line_range(first + has).end(),
                );
                Edit::replace(lines, blank_lines(wanted))
            });
            report(&open, wanted, has, edit, out);
        }
        if let Some(wanted) = wanted(ctx.options.str("bottom-separator")) {
            let has = (1..last)
                .rev()
                .take_while(|line| is_blank(ctx, *line))
                .count() as u32;
            // Blank lines that reach up to the `{` are changed by what is
            // reported there.
            let is_shared = first + has + 1 >= last;
            let edit =
                (blank_before(ctx.text, close.text_range().start()) && !is_shared).then(|| {
                    let lines = TextRange::new(
                        ctx.line_range(last - has).start(),
                        ctx.line_range(last).start(),
                    );
                    Edit::replace(lines, blank_lines(wanted))
                });
            report(&close, wanted, has, edit, out);
        }
    }
}
