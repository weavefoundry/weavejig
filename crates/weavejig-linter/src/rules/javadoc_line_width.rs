use weavejig_syntax::SyntaxToken;

use crate::javadoc::{HtmlKind, Javadoc};
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// Javadoc text that fills its lines: none is longer than the limit, and
/// none stops early where the next one would fit behind it.
///
/// What starts with a tag keeps its line, and code is left as it is. Links
/// cannot be broken, so a line may be as long as they need.
pub(crate) struct JavadocUtilizingTrailingSpace;

static META: RuleMeta = RuleMeta::new(
    "javadoc-utilizing-trailing-space",
    "Javadoc text should fill its lines up to a limit",
)
.checkstyle("JavadocUtilizingTrailingSpace")
.opt_in()
.options(&[
    OptionSpec {
        name: "line-limit",
        default: OptionDefault::Int(80),
        help: "how long a line may be",
    },
    OptionSpec {
        name: "ignore-pattern",
        default: OptionDefault::Regex(r#"href\s*=\s*"[^"]*"|http://|https://|ftp://"#),
        help: "lines that match this may be longer",
    },
    OptionSpec {
        name: "ignore-too-short-pattern",
        default: OptionDefault::Regex("[.:,]$"),
        help: "lines that match this may stop early",
    },
    OptionSpec {
        name: "validate-only-joinable-lines",
        default: OptionDefault::Bool(true),
        help: "allow a line to stop early unless all of the next one would fit",
    },
]);

/// What a line of a comment starts with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Start {
    /// A block tag that has a text on the same line.
    BlockTag,
    InlineTag,
    HtmlTag,
    Text,
}

/// Parts of a comment, as sorted offsets into it.
struct Ranges {
    ranges: Vec<(usize, usize)>,
    /// The first one that ends after the offset asked about last.
    next: usize,
}

impl Ranges {
    fn new(mut ranges: Vec<(usize, usize)>) -> Ranges {
        ranges.sort_unstable();
        ranges.dedup_by(|next, last| {
            let overlaps = next.0 < last.1;
            if overlaps {
                last.1 = last.1.max(next.1);
            }
            overlaps
        });
        Ranges { ranges, next: 0 }
    }

    /// The part `at` is in. Offsets have to be asked about in order.
    fn at(&mut self, at: usize) -> Option<(usize, usize)> {
        while self
            .ranges
            .get(self.next)
            .is_some_and(|range| range.1 <= at)
        {
            self.next += 1;
        }
        let range = *self.ranges.get(self.next)?;
        (range.0 <= at).then_some(range)
    }
}

/// Code and HTML comments, which are not text.
fn code(doc: &Javadoc<'_>) -> Vec<(usize, usize)> {
    let elements = doc.html.iter().filter_map(|tag| {
        let is_code = tag.kind == HtmlKind::Open && matches!(tag.name.as_str(), "code" | "pre");
        let close = tag.partner.filter(|_| is_code)?;
        Some((tag.at, doc.html[close].end))
    });
    let mut code: Vec<(usize, usize)> = elements.collect();
    let mut at = 0;
    while let Some(open) = doc.text[at..].find("<!--") {
        let open = at + open;
        at = doc.text[open..]
            .find("-->")
            .map_or(doc.text.len(), |close| open + close + 3);
        code.push((open, at));
    }
    code
}

/// A line of a comment that has text of its own.
#[derive(Debug, Clone, Copy)]
struct Text {
    start: Start,
    /// Where its text starts.
    at: usize,
    /// Where it ends. A tag that goes on on the next line belongs to that.
    end: usize,
}

/// The lines of a comment; `None` for one without text of its own.
fn text_lines(doc: &Javadoc<'_>, code: &[(usize, usize)]) -> Vec<Option<Text>> {
    let mut skipped = code.to_vec();
    skipped.extend(doc.inline.iter().map(|(open, close)| (*open, close + 1)));
    skipped.extend(doc.html.iter().map(|tag| (tag.at, tag.end)));
    let mut skipped = Ranges::new(skipped);
    let mut code = Ranges::new(code.to_vec());
    let mut tags = doc.tags.iter().peekable();
    let bytes = doc.text.as_bytes();
    let mut lines = Vec::new();
    for (index, line) in doc.lines.iter().enumerate() {
        let tag = tags.next_if(|tag| tag.line == index);
        let mut at = tag.map_or(line.content, |tag| {
            let name_end = tag.at + 1 + tag.name.len();
            let is_about_something = match tag.name {
                "param" => true,
                "throws" | "exception" | "see" | "uses" | "provides" => {
                    !doc.text[name_end..line.end].trim_start().starts_with('<')
                }
                _ => false,
            };
            if is_about_something {
                doc.word_end(name_end, doc.lines[tag.last_line].end)
            } else {
                name_end
            }
        });
        // The first thing that is not left over from the line before.
        while at < line.end {
            if bytes[at].is_ascii_whitespace() {
                at += 1;
            } else if let Some((from, to)) = skipped.at(at)
                && (from < line.start || code.at(at).is_some())
            {
                at = to;
            } else {
                break;
            }
        }
        if at >= line.end {
            lines.push(None);
            continue;
        }
        let start = match (tag, skipped.at(at)) {
            (Some(_), _) => Start::BlockTag,
            (None, Some(_)) if bytes[at] == b'{' => Start::InlineTag,
            (None, Some(_)) => Start::HtmlTag,
            (None, None) => Start::Text,
        };
        let last = line.end - 1;
        let end = match skipped.at(last) {
            Some((from, to)) if to > line.end && from >= line.start => from,
            _ => line.end,
        };
        lines.push(Some(Text {
            start,
            at: tag.map_or(at, |tag| tag.at),
            end,
        }));
    }
    lines
}

/// The length of a line as Java counts it.
fn length(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

/// Checks the lines of one comment.
fn check(ctx: &Context<'_>, comment: &SyntaxToken, out: &mut Vec<Diagnostic>) {
    let doc = ctx.javadoc(comment);
    if doc.malformed {
        return;
    }
    let limit = usize::try_from(ctx.options.int("line-limit")).unwrap_or(0);
    let whole_lines = ctx.options.bool("validate-only-joinable-lines");
    let code = code(&doc);
    let lines = text_lines(&doc, &code);
    let mut code = Ranges::new(code);
    let in_front = ctx.column(comment.text_range().start()) as usize - 1;
    // Of several lines in a row that could be one, the first is reported.
    let mut follows_short = false;
    for (index, line) in doc.lines.iter().enumerate() {
        let was_short = std::mem::take(&mut follows_short);
        let Some(text) = lines[index] else {
            continue;
        };
        let written = &doc.text[line.start..text.end];
        let len = length(written) + if index == 0 { in_front } else { 0 };
        let range = doc.range(text.at, line.end);
        if len > limit {
            let is_one_tag = text.start == Start::InlineTag
                && doc
                    .inline
                    .iter()
                    .find(|(open, _)| *open == text.at)
                    .is_some_and(|(_, close)| {
                        let rest = doc.text.get(*close..line.end).unwrap_or_default();
                        !rest.trim_end().contains(char::is_whitespace)
                    });
            if !is_one_tag && !ctx.options.matches("ignore-pattern", written) {
                out.push(Diagnostic::new(
                    &META,
                    range,
                    format!("line is {len} characters long, more than {limit}"),
                ));
            }
            continue;
        }
        let Some(Some(next)) = lines.get(index + 1) else {
            continue;
        };
        let next_line = &doc.text[doc.lines[index + 1].content..next.end];
        let next_text = next_line.trim_start();
        let next_at = next.end - next_text.len();
        let is_url = ["http://", "https://", "ftp://"]
            .iter()
            .any(|scheme| next_text.starts_with(scheme));
        let in_code = code.at(next_at).is_some_and(|(from, _)| from < next_at);
        if next.start != Start::Text || is_url || in_code {
            continue;
        }
        let more = if whole_lines {
            next_text
        } else {
            let words = &doc.text[next.at..next.end];
            words
                .split(|c: char| c.is_whitespace() || c == '<')
                .next()
                .unwrap_or_default()
        };
        let may_be_short = ctx
            .options
            .matches("ignore-too-short-pattern", doc.content(index).trim_end());
        if len + 1 + length(more) > limit || may_be_short {
            continue;
        }
        follows_short = true;
        if !was_short && text.start != Start::HtmlTag {
            out.push(Diagnostic::new(
                &META,
                range,
                format!("line stops at {len} of {limit} characters where more would fit"),
            ));
        }
    }
}

impl Rule for JavadocUtilizingTrailingSpace {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for (comment, _) in ctx.documenting() {
            check(ctx, comment, out);
        }
    }
}
