use crate::javadoc::{HtmlKind, HtmlTag, Javadoc};
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// The paragraphs of a Javadoc description are separated by an empty line,
/// and every paragraph but the first starts with `<p>`, written right
/// before its first word:
///
/// ```java
/// /**
///  * First paragraph.
///  *
///  * <p>Second paragraph.
///  */
/// ```
///
/// So an empty line is followed by `<p>`, a `<p>` comes after an empty
/// line, the first paragraph has none, and nothing separates `<p>` from the
/// text. A list, a table or another block of HTML is a paragraph by itself
/// and takes no `<p>`.
///
/// Only the description is checked, not the text of block tags, and not
/// what is inside an HTML element that is closed, such as `<pre>`.
pub(crate) struct JavadocParagraph;

static META: RuleMeta = RuleMeta::new(
    "javadoc-paragraph",
    "Javadoc paragraphs should be separated by an empty line and start with `<p>`",
)
.checkstyle("JavadocParagraph")
.opt_in()
.fixable()
.options(&[OptionSpec {
    name: "allow-newline-paragraph",
    default: OptionDefault::Bool(true),
    help: "whether `<p>` may be on a line of its own, before the paragraph's text",
}]);

/// HTML elements that are a block by themselves, and so need no `<p>`.
fn is_block_element(name: &str) -> bool {
    matches!(
        name,
        "address"
            | "blockquote"
            | "div"
            | "dl"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "ol"
            | "pre"
            | "table"
            | "ul"
    )
}

/// The name of the HTML tag, opening or closing, that `text` starts with,
/// in lower case.
fn tag_at_start(text: &str) -> Option<String> {
    let name = text.strip_prefix('<')?;
    let name = name.strip_prefix('/').unwrap_or(name);
    let len = name
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(name.len());
    (len > 0).then(|| name[..len].to_ascii_lowercase())
}

impl JavadocParagraph {
    /// An empty line in the description should be followed by `<p>`, if
    /// what follows is text.
    fn empty_lines(doc: &Javadoc<'_>, description: usize, out: &mut Vec<Diagnostic>) {
        for index in 0..description {
            // More asterisks after `/**` make the first line an empty one,
            // if the comment goes on with asterisks.
            let empty = match index {
                0 => {
                    let first = doc.content(0).trim();
                    first.starts_with('*')
                        && first.trim_matches('*').is_empty()
                        && doc.lines.get(1).is_some_and(|next| next.asterisk.is_some())
                }
                _ => doc.is_empty_line(index),
            };
            // The line after next may be the first tag's, or past the end.
            if !empty || index + 1 >= description {
                continue;
            }
            let next = doc.lines[index + 1];
            let content = &doc.text[next.content..next.end];
            let text = content.trim_start();
            let at = next.content + (content.len() - text.len());
            // Another empty line, or the end of the comment.
            if text.is_empty() {
                continue;
            }
            // Tags, inline tags and HTML comments are not text that begins
            // a paragraph.
            if text.starts_with("{@") || text.starts_with("<!--") || tag_at_start(text).is_some() {
                continue;
            }
            if doc.in_inline_tag(at) || doc.in_closed_element(at) || in_html_comment(doc, at) {
                continue;
            }
            let line = doc.lines[index];
            let asterisk = line.asterisk.unwrap_or(line.content);
            let mut diagnostic = Diagnostic::new(
                &META,
                doc.range(asterisk, asterisk + 1),
                "an empty line in a Javadoc description should be followed by `<p>`",
            );
            // Not for the first paragraph, which takes no `<p>`: there the
            // empty line is what is wrong.
            if !(0..=index).all(|before| is_blank_line(doc, before)) {
                diagnostic = diagnostic.with_fix(
                    "start the paragraph with `<p>`",
                    vec![Edit::insert(doc.range(at, at).start(), "<p>")],
                );
            }
            out.push(diagnostic);
        }
    }

    fn paragraph_tag(
        doc: &Javadoc<'_>,
        tag: &HtmlTag,
        allow_newline: bool,
        description: usize,
        out: &mut Vec<Diagnostic>,
    ) {
        let index = doc
            .lines
            .iter()
            .rposition(|line| line.start <= tag.at)
            .unwrap_or(0);
        let line = doc.lines[index];
        let after = &doc.text[tag.end..line.end];
        let range = doc.range(tag.at, tag.end);

        // What `<p>` is followed by: text, right away, is what it should be.
        // A block of HTML is not: a list, say, or a paragraph that is
        // closed with `</p>`.
        let block_at = |offset: usize| {
            doc.html
                .iter()
                .find(|next| next.at == offset && next.kind == HtmlKind::Open)
                .filter(|next| {
                    is_block_element(&next.name) || (next.name == "p" && next.partner.is_some())
                })
                .map(|next| next.name.clone())
        };
        let spaces = after.len() - after.trim_start().len();
        if let Some(name) = block_at(tag.end) {
            out.push(Diagnostic::new(
                &META,
                range,
                format!("`<p>` before `<{name}>`, which is a block by itself; remove the `<p>`"),
            ));
        } else if after.trim().is_empty() {
            // `<p>` ends its line: what comes next, after any empty lines.
            let next = (index + 1..description)
                .map(|line| {
                    let content = doc.content(line);
                    doc.lines[line].content + (content.len() - content.trim_start().len())
                })
                .find(|start| *start < doc.lines[doc.line_of(*start)].end);
            if !allow_newline {
                out.push(Diagnostic::new(
                    &META,
                    range,
                    "`<p>` should be right before the first word of its paragraph",
                ));
            } else if let Some(name) = next.and_then(block_at) {
                out.push(Diagnostic::new(
                    &META,
                    range,
                    format!(
                        "`<p>` before `<{name}>`, which is a block by itself; remove the `<p>`"
                    ),
                ));
            }
        } else if spaces > 0 {
            out.push(
                Diagnostic::new(
                    &META,
                    range,
                    "`<p>` should be right before the first word of its paragraph",
                )
                .with_fix(
                    "remove the space after `<p>`",
                    vec![Edit::delete(doc.range(tag.end, tag.end + spaces))],
                ),
            );
            return;
        }

        // Where `<p>` is: after an empty line, and not at the very start.
        let first_line = doc.lines[0];
        let before = &doc.text[first_line.content..tag.at];
        let first = before
            .lines()
            .all(|line| line.trim().trim_start_matches('*').trim().is_empty());
        if first {
            if after.trim().is_empty() && !allow_newline {
                return;
            }
            // With the tag goes the one that closes it, and the line of
            // each if it has nothing else.
            let mut edits = vec![removal(doc, tag)];
            if let Some(close) = tag.partner {
                edits.push(removal(doc, &doc.html[close]));
            }
            out.push(
                Diagnostic::new(
                    &META,
                    range,
                    "the first paragraph of a Javadoc comment needs no `<p>`",
                )
                .with_fix("remove `<p>`", edits),
            );
        } else if index == 0 || !doc.is_empty_line(index - 1) {
            let mut diagnostic =
                Diagnostic::new(&META, range, "`<p>` should be preceded by an empty line");
            // When `<p>` starts its line, the empty line can go before it.
            let starts_line = doc.text[line.content..tag.at].trim().is_empty();
            if let Some(asterisk) = line.asterisk.filter(|_| starts_line && index > 0) {
                let newline = if doc.text.contains("\r\n") {
                    "\r\n"
                } else {
                    "\n"
                };
                let prefix = &doc.text[line.start..=asterisk];
                diagnostic = diagnostic.with_fix(
                    "add an empty line",
                    vec![Edit::insert(
                        doc.range(line.start, line.start).start(),
                        format!("{prefix}{newline}"),
                    )],
                );
            }
            out.push(diagnostic);
        }
    }
}

/// Whether a line has no text: only its asterisks, or `/**`.
fn is_blank_line(doc: &Javadoc<'_>, line: usize) -> bool {
    doc.content(line).trim().trim_matches('*').is_empty()
}

/// The edit that removes an HTML tag: the tag, or its whole line if there
/// is nothing else on it. The first and the last line of a comment stay,
/// since `/**` and `*/` may be on them.
fn removal(doc: &Javadoc<'_>, tag: &HtmlTag) -> Edit {
    let index = doc
        .lines
        .iter()
        .rposition(|line| line.start <= tag.at)
        .unwrap_or(0);
    let line = doc.lines[index];
    let alone = doc.text[line.content..tag.at].trim().is_empty()
        && doc.text[tag.end.min(line.end)..line.end].trim().is_empty();
    match doc.lines.get(index + 1) {
        Some(next) if alone && index > 0 => Edit::delete(doc.range(line.start, next.start)),
        _ => Edit::delete(doc.range(tag.at, tag.end)),
    }
}

/// Whether `offset` is inside an HTML comment.
fn in_html_comment(doc: &Javadoc<'_>, offset: usize) -> bool {
    let before = &doc.text[..offset];
    match (before.rfind("<!--"), before.rfind("-->")) {
        (Some(open), Some(close)) => open > close,
        (Some(_), None) => true,
        _ => false,
    }
}

impl Rule for JavadocParagraph {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let allow_newline = ctx.options.bool("allow-newline-paragraph");
        for (comment, _) in ctx.documenting() {
            let doc = Javadoc::of(comment);
            if doc.malformed {
                continue;
            }
            let description = doc.description_lines();
            let end = doc.tags.first().map_or(doc.text.len(), |tag| tag.at);
            Self::empty_lines(&doc, description, out);
            for tag in &doc.html {
                if tag.name == "p"
                    && tag.kind == HtmlKind::Open
                    && tag.at < end
                    && !doc.in_element(tag.at)
                {
                    Self::paragraph_tag(&doc, tag, allow_newline, description, out);
                }
            }
        }
    }
}
