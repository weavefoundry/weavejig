//! The rule about how far comments are indented.
//!
//! A comment on a line of its own belongs to the code around it and is
//! indented like it: like the line after it as a rule, and like the
//! statement before it where it is the last thing in a block.

use weavejig_syntax::{
    SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, TextSize, first_token, last_token,
    next_significant_token, prev_significant_token,
};

use crate::layout::{Cs, blank_after, blank_before, indentation, line_start};
use crate::options::{OptionDefault, OptionSpec};
use crate::rules::util::expanded_width;
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// A comment on a line of its own is indented like the code it is with.
pub(crate) struct CommentsIndentation;

static META: RuleMeta = RuleMeta::new(
    "comments-indentation",
    "a comment on its own line should be indented like the code around it",
)
.checkstyle("CommentsIndentation")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&["single-line-comment", "block-comment-begin"]),
        help: "the comments to check: `single-line-comment` and `block-comment-begin`",
    },
    OptionSpec {
        name: "tab-width",
        default: OptionDefault::Int(8),
        help: "how many columns a tab reaches to, when indentation is measured",
    },
]);

/// What a comment may be level with.
struct Expected {
    /// The lines it may be level with, by a token on each.
    lines: Vec<SyntaxToken>,
    /// Whether any indentation from that of the first line on will do:
    /// there is no statement to be level with.
    at_least: bool,
}

struct Measure<'a, 'c> {
    ctx: &'c Context<'a>,
    tab_width: usize,
}

impl<'a> Measure<'a, '_> {
    /// How far the line of a token is indented, in columns.
    fn level(&self, token: &SyntaxToken) -> usize {
        expanded_width(
            indentation(self.ctx.text, token.text_range().start()),
            self.tab_width,
        )
    }

    /// The column a token is at, counted from 0.
    fn column(&self, token: &SyntaxToken) -> usize {
        let start = token.text_range().start();
        let before = TextRange::new(line_start(self.ctx.text, start), start);
        expanded_width(&self.ctx.text[before], self.tab_width)
    }

    /// A comment with nothing before it on its line. One that is over
    /// with its line has nothing after it either.
    fn alone(&self, token: &SyntaxToken) -> bool {
        let range = token.text_range();
        token.kind().is_comment()
            && blank_before(self.ctx.text, range.start())
            && (token.text().contains('\n') || blank_after(self.ctx.text, range.end()))
    }
}

/// The statements of a group of a `switch`: what follows its label.
fn statements(group: &SyntaxNode) -> Vec<SyntaxNode> {
    group
        .children()
        .filter(|child| child.kind() != CASE_LABEL)
        .collect()
}

/// What the comment before a `}` may be level with.
fn before_close(
    comment: &SyntaxToken,
    close: &SyntaxToken,
    measure: &Measure<'_, '_>,
) -> Option<Expected> {
    let braced = close.parent()?;
    // What goes on after the `}`: the comment may belong to that too.
    let goes_on = next_significant_token(close).filter(|next| {
        measure.ctx.line_of(next) == measure.ctx.line_of(close)
            && match next.kind() {
                ELSE_KW | CATCH_KW | FINALLY_KW => true,
                WHILE_KW => braced.parent().is_some_and(|owner| owner.kind() == DO_STMT),
                _ => false,
            }
    });
    let before = prev_significant_token(comment)?;
    let empty = Expected {
        lines: vec![close.clone()],
        at_least: true,
    };
    if before.kind() == L_BRACE && before.parent().as_ref() == Some(&braced) {
        return Some(empty);
    }
    let last = braced
        .children()
        .filter(|child| child.text_range().end() <= comment.text_range().start())
        .last();
    let statement = match last {
        Some(group) if group.kind() == SWITCH_GROUP => match statements(&group).pop() {
            Some(statement) => statement,
            None => return Some(empty),
        },
        Some(last) => last,
        None => return Some(empty),
    };
    let first = first_token(&statement)?;
    let mut lines = vec![first.clone()];
    if let Some(end) = last_token(&statement)
        && measure.ctx.line_of(&end) != measure.ctx.line_of(&first)
    {
        // A field over several lines is gone by where it ends, and so
        // is a chain of calls whose last line has a comment after it.
        let chain = previous_comment(comment).is_some_and(|before| {
            !measure.alone(&before) && measure.ctx.line_of(&before) == measure.ctx.line_of(&end)
        }) && leading(&end, measure).is_some_and(|lead| lead.kind() == DOT);
        if statement.kind() == FIELD_DECL || chain {
            lines = vec![end];
        }
    }
    if goes_on.is_some() {
        lines.push(close.clone());
    }
    Some(Expected {
        lines,
        at_least: false,
    })
}

/// The first token on the line of a token.
fn leading(token: &SyntaxToken, measure: &Measure<'_, '_>) -> Option<SyntaxToken> {
    let mut at = token.clone();
    while !blank_before(measure.ctx.text, at.text_range().start()) {
        at = prev_significant_token(&at)?;
    }
    Some(at)
}

/// What the comment before the `)` of a call may be level with: the
/// `)`, or the argument before it where no argument takes several lines.
fn before_paren(
    comment: &SyntaxToken,
    close: &SyntaxToken,
    measure: &Measure<'_, '_>,
) -> Option<Expected> {
    let list = close.parent().filter(|list| list.kind() == ARG_LIST)?;
    let single =
        list.children().all(
            |argument| match (first_token(&argument), last_token(&argument)) {
                (Some(first), Some(last)) => {
                    measure.ctx.line_of(&first) == measure.ctx.line_of(&last)
                }
                _ => true,
            },
        );
    if !single {
        return None;
    }
    let before = prev_significant_token(comment)?;
    Some(Expected {
        lines: vec![close.clone(), before],
        at_least: false,
    })
}

/// What the comment before the label of a `switch` may be level with:
/// the label, or the statement it follows where the comment is about
/// that, as `// fall through` is.
fn before_label(label: &SyntaxToken) -> Option<Expected> {
    let group = label
        .parent()
        .filter(|parent| parent.kind() == CASE_LABEL)?
        .parent()?;
    if !matches!(group.kind(), SWITCH_GROUP | SWITCH_RULE) {
        return None;
    }
    // A label after another one of its group: nothing is between them
    // to be level with.
    if first_token(&group).as_ref() != Some(label) {
        return Some(Expected {
            lines: vec![label.clone()],
            at_least: true,
        });
    }
    let only = Expected {
        lines: vec![label.clone()],
        at_least: false,
    };
    let Some(before) = group
        .prev_sibling()
        .filter(|before| before.kind() == SWITCH_GROUP)
    else {
        return Some(only);
    };
    Some(match statements(&before).pop() {
        Some(last) if last.kind() != BLOCK => Expected {
            lines: vec![first_token(&last)?, label.clone()],
            at_least: false,
        },
        // Nothing to be level with: the comment is anywhere from the
        // label on.
        _ => Expected {
            lines: vec![label.clone()],
            at_least: true,
        },
    })
}

fn expected(comment: &SyntaxToken, measure: &Measure<'_, '_>) -> Option<Expected> {
    let next = next_significant_token(comment)?;
    // Before the `}` of an array, a comment in `/* */` is left where it
    // is, and so is one after an array among the elements.
    if next.kind() == R_BRACE
        && next
            .parent()
            .is_some_and(|braced| braced.kind() == ARRAY_INIT)
        && (comment.kind() != LINE_COMMENT
            || prev_significant_token(comment).is_some_and(|before| before.kind() == R_BRACE))
    {
        return None;
    }
    match next.kind() {
        R_BRACE => before_close(comment, &next, measure),
        CASE_KW | DEFAULT_KW => before_label(&next),
        R_PAREN => before_paren(comment, &next, measure),
        _ => None,
    }
    .or(Some(Expected {
        lines: vec![next],
        at_least: false,
    }))
}

/// The comments above `comment` that are level with it: they are not
/// looked at for themselves, and move with it.
fn run_above(comment: &SyntaxToken, measure: &Measure<'_, '_>) -> Vec<SyntaxToken> {
    let mut run = Vec::new();
    let mut at = comment.clone();
    while let Some(above) = previous_comment(&at) {
        if !measure.alone(&above) || measure.level(&above) != measure.level(comment) {
            break;
        }
        run.push(above.clone());
        at = above;
    }
    run
}

fn previous_comment(token: &SyntaxToken) -> Option<SyntaxToken> {
    let mut at = token.prev_token()?;
    while at.kind() == WHITESPACE {
        at = at.prev_token()?;
    }
    at.kind().is_comment().then_some(at)
}

fn next_comment(token: &SyntaxToken) -> Option<SyntaxToken> {
    let mut at = token.next_token()?;
    while at.kind() == WHITESPACE {
        at = at.next_token()?;
    }
    at.kind().is_comment().then_some(at)
}

/// The edits that give a comment the indentation `to`: its first line,
/// and the lines after it that are indented at least like the first.
fn reindent(comment: &SyntaxToken, to: &str, text: &str, edits: &mut Vec<Edit>) {
    let from = indentation(text, comment.text_range().start()).to_string();
    if from == to {
        return;
    }
    let mut start = line_start(text, comment.text_range().start());
    let end = comment.text_range().end();
    loop {
        let line = &text[TextRange::new(start, end)];
        if line.starts_with(from.as_str()) {
            edits.push(Edit::replace(
                TextRange::at(start, TextSize::of(from.as_str())),
                to,
            ));
        }
        match line.find('\n') {
            Some(next) => start += TextSize::new(next as u32 + 1),
            None => break,
        }
    }
}

impl Rule for CommentsIndentation {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let measure = Measure {
            ctx,
            tab_width: usize::try_from(ctx.options.int("tab-width")).unwrap_or(0),
        };
        let comments = ctx
            .root
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .filter(|token| token.kind().is_comment());
        for comment in comments {
            let kind = if comment.kind() == LINE_COMMENT {
                Cs::SingleLineComment
            } else {
                Cs::BlockCommentBegin
            };
            if !ctx.checks(kind) || !measure.alone(&comment) {
                continue;
            }
            let level = measure.level(&comment);
            // The last of the comments that are level with each other
            // stands for all of them, whatever is between them.
            let mut later = next_comment(&comment).filter(|next| measure.alone(next));
            let mut stood_for = false;
            while let Some(next) = later {
                if measure.level(&next) == level {
                    stood_for = true;
                    break;
                }
                later = next_comment(&next).filter(|next| measure.alone(next));
            }
            if stood_for {
                continue;
            }
            let Some(expected) = expected(&comment, &measure) else {
                continue;
            };
            // What a line is level with is where it starts. Code that
            // follows the comment on its last line counts by where it is.
            let after = comment.text_range().end();
            let last_line = ctx.line(after);
            let levels: Vec<usize> = expected
                .lines
                .iter()
                .map(|token| {
                    if token.text_range().start() >= after && ctx.line_of(token) == last_line {
                        measure.column(token)
                    } else {
                        measure.level(token)
                    }
                })
                .collect();
            let fits = if expected.at_least {
                level >= levels[0]
            } else {
                levels.contains(&level)
            };
            if fits {
                continue;
            }
            let lines: Vec<String> = expected
                .lines
                .iter()
                .map(|token| ctx.line_of(token).to_string())
                .collect();
            let message = format!(
                "this comment is indented by {level}; it should be indented by {}, like line {}",
                levels
                    .iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(" or "),
                lines.join(" or ")
            );
            let to = indentation(ctx.text, expected.lines[0].text_range().start());
            let mut edits = Vec::new();
            // Code after the comment on its last line is in the way.
            if !blank_after(ctx.text, after) {
                out.push(Diagnostic::new(&META, comment.text_range(), message));
                continue;
            }
            let mut moved = run_above(&comment, &measure);
            moved.reverse();
            moved.push(comment.clone());
            for token in &moved {
                reindent(token, to, ctx.text, &mut edits);
            }
            let diagnostic = Diagnostic::new(&META, comment.text_range(), message);
            out.push(if edits.is_empty() {
                diagnostic
            } else {
                diagnostic.with_fix("indent the comment like the code", edits)
            });
        }
    }
}
