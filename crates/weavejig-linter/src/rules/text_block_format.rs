//! The rule about how a text block is laid out.

use weavejig_syntax::{SyntaxKind::*, SyntaxToken, TextRange, TextSize, prev_significant_token};

use crate::layout::is_whitespace;
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// A text block is laid out as the Google Java Style Guide has it: its
/// opening `"""` starts a line, its closing `"""` is on a line of its own
/// right below, and no line of its text is indented less than they are.
///
/// ```java
/// String text =
///     """
///     Hello,
///       world.
///     """;
/// ```
///
/// Columns are counted in characters, so a tab is one.
///
/// The fix moves the text and the closing `"""` together, which leaves the
/// string as it is. It is there where that is all it takes.
pub(crate) struct TextBlockGoogleStyleFormatting;

static META: RuleMeta = RuleMeta::new(
    "text-block-google-style-formatting",
    "a text block should have its quotes on lines of their own, one below the other",
)
.checkstyle("TextBlockGoogleStyleFormatting")
.opt_in()
.fixable();

const QUOTES: TextSize = TextSize::new(3);

/// How many characters of whitespace a line starts with.
fn indent(line: &str) -> usize {
    line.chars().take_while(|c| is_whitespace(*c)).count()
}

/// The edits that move the lines below the opening quotes by `by` columns:
/// if they are indented with spaces alone, and far enough to be moved.
fn shifted(token: &SyntaxToken, by: isize) -> Option<Vec<Edit>> {
    let text = token.text();
    let mut edits = Vec::new();
    let mut offset = token.text_range().start();
    for (index, line) in text.split_inclusive('\n').enumerate() {
        let start = offset;
        offset += TextSize::of(line);
        let content = line.trim_end_matches(['\n', '\r']);
        if index == 0 || content.chars().all(is_whitespace) {
            continue;
        }
        let spaces = content.len() - content.trim_start_matches(' ').len();
        if spaces != indent(content) {
            return None;
        }
        if by >= 0 {
            edits.push(Edit::insert(start, " ".repeat(by.unsigned_abs())));
        } else {
            let less = by.unsigned_abs();
            if spaces < less {
                return None;
            }
            edits.push(Edit::delete(TextRange::at(
                start,
                TextSize::new(less as u32),
            )));
        }
    }
    Some(edits)
}

impl Rule for TextBlockGoogleStyleFormatting {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if token.kind() != TEXT_BLOCK {
            return;
        }
        let text = token.text();
        let range = token.text_range();
        if !text.ends_with("\"\"\"") || text.len() < 7 {
            return;
        }
        let opening = TextRange::at(range.start(), QUOTES);
        let closing = TextRange::at(range.end() - QUOTES, QUOTES);
        // A comment before the quotes does not keep them from starting the
        // line.
        let leads = prev_significant_token(token)
            .is_none_or(|before| ctx.line(before.text_range().end()) != ctx.line_of(token));
        if !leads {
            out.push(Diagnostic::new(
                &META,
                opening,
                "the opening `\"\"\"` of a text block should start a line",
            ));
        }
        // The lines below the opening quotes: the last one is what is
        // before the closing quotes.
        let body = &text[..text.len() - 3];
        let mut lines: Vec<&str> = body
            .split('\n')
            .skip(1)
            .map(|line| line.trim_end_matches('\r'))
            .collect();
        let Some(last) = lines.pop() else {
            return;
        };
        let column = ctx.column(range.start()) as usize;
        let depth = column.saturating_sub(1);
        let shallow = lines
            .iter()
            .chain([&last])
            .any(|line| !line.chars().all(is_whitespace) && indent(line) < depth);
        if shallow {
            out.push(Diagnostic::new(
                &META,
                TextRange::at(opening.end(), TextSize::new(0)),
                "each line of a text block should be indented at least as far as its opening `\"\"\"`",
            ));
        }
        let alone = last.chars().all(is_whitespace);
        if !alone {
            out.push(Diagnostic::new(
                &META,
                closing,
                "the closing `\"\"\"` of a text block should be on a line of its own",
            ));
        }
        let closes_at = last.chars().count();
        if closes_at != depth {
            let diagnostic = Diagnostic::new(
                &META,
                closing,
                "the closing `\"\"\"` of a text block should be right below the opening one",
            );
            // Moving every line as far as the closing quotes keeps the
            // string: but it must not leave a line short of the quotes.
            let by = depth as isize - closes_at as isize;
            let deep_enough = lines.iter().all(|line| {
                line.chars().all(is_whitespace) || indent(line) as isize + by >= depth as isize
            });
            let edits = (leads && alone && deep_enough)
                .then(|| shifted(token, by))
                .flatten()
                .filter(|edits| !edits.is_empty());
            out.push(match edits {
                Some(edits) => diagnostic.with_fix("move the text and the closing `\"\"\"`", edits),
                None => diagnostic,
            });
        }
    }
}
