use crate::javadoc::{HtmlKind, Javadoc, is_void_element};
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Pattern, Rule, RuleMeta};

/// A Javadoc comment starts with a summary: one sentence, ending in a
/// period, that says what is documented. Javadoc shows it in overviews, on
/// its own.
///
/// The summary is the text of the description. Text inside inline tags and
/// inside HTML elements does not count towards it, except for an element
/// the comment starts with: `<p>Like this.` has a summary, and so does
/// `<b>This</b> one.`, but `Not <i>this.</i>`. It must have a period, and
/// a sentence must end: a period followed by a space, a tag, or nothing.
///
/// A comment that starts with `{@inheritDoc}` or `{@return ...}` needs
/// none, and one that starts with `{@summary ...}` has it there.
pub(crate) struct SummaryJavadoc;

static META: RuleMeta = RuleMeta::new(
    "summary-javadoc",
    "Javadoc comments should start with a summary sentence that ends in a period",
)
.checkstyle("SummaryJavadoc")
.opt_in()
.options(&[
    OptionSpec {
        name: "forbidden-summary-fragments",
        default: OptionDefault::Regex("^$"),
        help: "what a summary must not match",
    },
    OptionSpec {
        name: "period",
        default: OptionDefault::Str("."),
        help: "what a summary ends with",
    },
]);

/// A part of a description, at its top level or inside an element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Piece {
    /// Text, from one offset of the comment to another.
    Text(usize, usize),
    /// An inline tag, `{@name ...}`.
    Inline(usize, usize),
    /// An HTML element: its opening tag, its content, and where it ends.
    Element {
        at: usize,
        content: (usize, usize),
        end: usize,
    },
    /// Something that is not text and has none: an HTML comment, or a tag
    /// such as `<br>`.
    Break(usize, usize),
}

impl Piece {
    fn start(self) -> usize {
        match self {
            Piece::Text(at, _) | Piece::Inline(at, _) | Piece::Break(at, _) => at,
            Piece::Element { at, .. } => at,
        }
    }
}

/// The pieces of the comment's text between `from` and `to`. An element
/// is one piece, whatever is inside it. An opening tag that nothing closes
/// has the text after it as its content, up to the next tag: in
/// `<p>One <b>two</b> three`, only `One` belongs to the paragraph.
fn pieces(doc: &Javadoc<'_>, from: usize, to: usize) -> Vec<Piece> {
    let mut found = Vec::new();
    let mut text_start = from;
    let mut at = from;
    let flush = |found: &mut Vec<Piece>, start: usize, end: usize| {
        if start < end {
            found.push(Piece::Text(start, end));
        }
    };
    while at < to {
        if let Some((open, close)) = doc.inline.iter().find(|(open, _)| *open == at) {
            flush(&mut found, text_start, at);
            found.push(Piece::Inline(*open, (*close + 1).min(to)));
            at = (close + 1).min(to);
            text_start = at;
            continue;
        }
        // `at` may be inside a character here; look at bytes.
        if doc.text.as_bytes()[at..to].starts_with(b"<!--") {
            let end = doc.text[at..to]
                .find("-->")
                .map_or(to, |close| at + close + 3);
            flush(&mut found, text_start, at);
            found.push(Piece::Break(at, end));
            at = end;
            text_start = at;
            continue;
        }
        let Some((index, tag)) = doc.html.iter().enumerate().find(|(_, tag)| tag.at == at) else {
            at += 1;
            continue;
        };
        flush(&mut found, text_start, at);
        let end = match (tag.kind, tag.partner) {
            (HtmlKind::Open, Some(close)) => {
                let close = &doc.html[close];
                found.push(Piece::Element {
                    at,
                    content: (tag.end, close.at.min(to)),
                    end: close.end.min(to),
                });
                close.end.min(to)
            }
            (HtmlKind::Open, None) if !is_void_element(&tag.name) => {
                // A tag that nothing closes has the text after it as its
                // content, up to the next tag of any kind.
                let end = doc.html.get(index + 1).map_or(to, |next| next.at.min(to));
                found.push(Piece::Element {
                    at,
                    content: (tag.end.min(end), end),
                    end,
                });
                end
            }
            _ => {
                found.push(Piece::Break(at, tag.end.min(to)));
                tag.end.min(to)
            }
        };
        at = end.max(at + 1);
        text_start = at;
    }
    flush(&mut found, text_start, to);
    found
}

/// The texts inside an element, at any depth, without those of inline
/// tags.
fn texts_within(doc: &Javadoc<'_>, from: usize, to: usize, out: &mut Vec<(usize, usize)>) {
    for piece in pieces(doc, from, to) {
        match piece {
            Piece::Text(start, end) => out.push((start, end)),
            Piece::Element { content, .. } => texts_within(doc, content.0, content.1, out),
            Piece::Inline(..) | Piece::Break(..) => {}
        }
    }
}

fn is_blank(doc: &Javadoc<'_>, from: usize, to: usize) -> bool {
    doc.text_between(from, to).trim().is_empty()
}

/// Where the first sentence of `text` ends: the offset of the first
/// `period` that is followed by white space, by a tag, or by nothing.
fn sentence_end(text: &str, period: &str) -> Option<usize> {
    if period.is_empty() {
        return None;
    }
    let mut from = 0;
    while let Some(found) = text[from..].find(period) {
        let at = from + found;
        let after = &text[at + period.len()..];
        if after.is_empty() || after.starts_with(|c: char| c.is_whitespace() || c == '<') {
            return Some(at);
        }
        from = at + period.len();
    }
    None
}

/// The name of an inline tag that starts at `at`.
fn inline_name<'a>(doc: &Javadoc<'a>, at: usize) -> &'a str {
    let name = &doc.text[at + 2..];
    let len = name
        .find(|c: char| !c.is_alphanumeric())
        .unwrap_or(name.len());
    &name[..len]
}

impl SummaryJavadoc {
    /// What the `{@return ...}` tags of a comment say, when it has any:
    /// each is a summary of its own, wherever it is, and the rest of the
    /// comment is then not looked at. It reads as `Returns ...`.
    fn inline_returns(doc: &Javadoc<'_>, forbidden: Option<&Pattern>) -> Option<Vec<Diagnostic>> {
        let mut found = Vec::new();
        let mut any = false;
        for (open, close) in &doc.inline {
            if inline_name(doc, *open) != "return" {
                continue;
            }
            any = true;
            let name_end = open + "{@return".len();
            let inside = doc.text_between(name_end, *close);
            let said = inside.split_whitespace().collect::<Vec<_>>().join(" ");
            let here = doc.range(*open, name_end);
            if said.is_empty() {
                found.push(Diagnostic::new(
                    &META,
                    here,
                    "the `{@return}` tag of the Javadoc comment says nothing",
                ));
            } else if forbidden
                .is_some_and(|forbidden| forbidden.is_match(&format!("Returns {said}")))
            {
                found.push(Diagnostic::new(
                    &META,
                    here,
                    "the summary of the Javadoc comment is written in a way the `forbidden-summary-fragments` option rules out",
                ));
            }
        }
        any.then_some(found)
    }

    /// `summary_tag_only`: the comment has a `{@return ...}`, which leaves
    /// only a `{@summary ...}` it starts with to look at.
    fn check(
        doc: &Javadoc<'_>,
        forbidden: Option<&Pattern>,
        period: &str,
        summary_tag_only: bool,
    ) -> Option<Diagnostic> {
        let start = doc.lines.first().map_or(0, |line| line.content);
        let end = doc.description_end();
        let top = pieces(doc, start, end);
        // What the comment starts with, after anything that is empty.
        let first = top.iter().position(|piece| match piece {
            Piece::Text(from, to) => !is_blank(doc, *from, *to),
            Piece::Element { content, .. } => !is_blank(doc, content.0, content.1),
            Piece::Inline(..) => true,
            Piece::Break(..) => false,
        });
        let here = doc.range(0, 3);
        let Some(first) = first else {
            if summary_tag_only {
                return None;
            }
            return Some(Diagnostic::new(
                &META,
                here,
                "the Javadoc comment has no summary",
            ));
        };

        if let Piece::Inline(open, close) = top[first] {
            match inline_name(doc, open) {
                "inheritDoc" | "return" => return None,
                "summary" => return Self::summary_tag(doc, open, close, forbidden, period),
                _ => {}
            }
        }
        if summary_tag_only {
            return None;
        }

        // The texts that count: all of an element the comment starts with,
        // then what is at the top level.
        let mut texts = Vec::new();
        for (index, piece) in top.iter().enumerate().skip(first) {
            match piece {
                Piece::Text(from, to) => texts.push((*from, *to)),
                Piece::Element { content, .. } if index == first => {
                    texts_within(doc, content.0, content.1, &mut texts);
                }
                _ => {}
            }
        }
        if texts.iter().all(|(from, to)| is_blank(doc, *from, *to)) {
            return Some(Diagnostic::new(
                &META,
                here,
                "the Javadoc comment has no summary",
            ));
        }
        // The summary is a sentence if its text has a period at all, and a
        // sentence ends somewhere: in the summary or, as Checkstyle has it,
        // anywhere after it in the comment, the block tags included.
        let has_period = !period.is_empty()
            && texts
                .iter()
                .any(|(from, to)| doc.text[*from..*to].contains(period));
        let comment_end = doc.lines.last().map_or(doc.text.len(), |line| line.end);
        let rest = doc.text_between(top[first].start(), comment_end);
        let rest = rest.trim_end();
        let period_at = sentence_end(rest, period);
        let summary = &rest[..period_at.unwrap_or(rest.len())];
        let summary = summary.split_whitespace().collect::<Vec<_>>().join(" ");
        if forbidden.is_some_and(|forbidden| forbidden.is_match(&summary)) {
            return Some(Diagnostic::new(
                &META,
                here,
                "the summary of the Javadoc comment is written in a way the `forbidden-summary-fragments` option rules out",
            ));
        }
        if !has_period || period_at.is_none() {
            return Some(Diagnostic::new(
                &META,
                here,
                format!("the first sentence of the Javadoc comment should end with `{period}`"),
            ));
        }
        None
    }

    /// A comment that starts with `{@summary ...}` has its summary there.
    fn summary_tag(
        doc: &Javadoc<'_>,
        open: usize,
        close: usize,
        forbidden: Option<&Pattern>,
        period: &str,
    ) -> Option<Diagnostic> {
        let inside = doc.text_between(open + "{@summary".len(), close.saturating_sub(1));
        let summary = inside.split_whitespace().collect::<Vec<_>>().join(" ");
        let here = doc.range(open, open + "{@summary".len());
        if summary.is_empty() {
            return Some(Diagnostic::new(
                &META,
                here,
                "the Javadoc comment has no summary",
            ));
        }
        let stripped = summary.strip_suffix(period);
        if forbidden.is_some_and(|forbidden| forbidden.is_match(stripped.unwrap_or(&summary))) {
            return Some(Diagnostic::new(
                &META,
                here,
                "the summary of the Javadoc comment is written in a way the `forbidden-summary-fragments` option rules out",
            ));
        }
        if stripped.is_none() || period.is_empty() {
            return Some(Diagnostic::new(
                &META,
                here,
                format!("the summary of the Javadoc comment should end with `{period}`"),
            ));
        }
        None
    }
}

impl Rule for SummaryJavadoc {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let forbidden = ctx.options.regex("forbidden-summary-fragments");
        let period = ctx.options.str("period");
        for (comment, _) in ctx.documenting() {
            let doc = Javadoc::of(comment);
            if doc.malformed {
                continue;
            }
            let returns = Self::inline_returns(&doc, forbidden);
            let has_returns = returns.is_some();
            out.extend(returns.into_iter().flatten());
            out.extend(Self::check(&doc, forbidden, period, has_returns));
        }
    }
}
