//! Rules that prefer the inline tags of Javadoc to the HTML that does the
//! same.

use crate::javadoc::{HtmlKind, Javadoc};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

fn is_code_element(name: &str) -> bool {
    matches!(name, "code" | "pre")
}

// --- Code -----------------------------------------------------------------------

/// In `{@code}` and `{@snippet}`, code can be written as it is; in HTML its
/// `<` and `&` have to be escaped.
///
/// Elements that the tags cannot take over are left alone: those with
/// braces that do not match, and those with a line that starts with an
/// asterisk.
pub(crate) struct PreferCodeOrSnippetJavadocInlineTag;

static CODE_META: RuleMeta = RuleMeta::new(
    "prefer-code-or-snippet-javadoc-inline-tag",
    "code in Javadoc should be in `{@code}` or `{@snippet}`, not in HTML elements",
)
.checkstyle("PreferCodeOrSnippetJavadocInlineTag")
.opt_in()
.fixable();

/// A `<code>` or `<pre>` element, as offsets into the comment.
struct Element<'a> {
    name: &'a str,
    /// Its start tag.
    open: (usize, usize),
    /// Its end tag.
    close: (usize, usize),
}

/// The `<code>` and `<pre>` elements of a comment that are in no other such
/// element.
fn code_elements<'a>(doc: &Javadoc<'a>) -> Vec<Element<'a>> {
    let mut elements: Vec<Element<'a>> = Vec::new();
    for tag in &doc.html {
        if tag.kind != HtmlKind::Open || !is_code_element(&tag.name) {
            continue;
        }
        let Some(close) = tag.partner.map(|partner| &doc.html[partner]) else {
            continue;
        };
        let is_inside = |outer: &Element<'_>| tag.at < outer.close.0;
        if !elements.last().is_some_and(is_inside) {
            elements.push(Element {
                name: &doc.text[tag.at + 1..tag.at + 1 + tag.name.len()],
                open: (tag.at, tag.end),
                close: (close.at, close.end),
            });
        }
    }
    // `doc.html` has none of what is in inline tags.
    for tag in doc.inline_tags() {
        let is_inside = |element: &Element<'_>| element.open.0 < tag.at && tag.at < element.close.0;
        if tag.is_verbatim() || elements.iter().any(is_inside) {
            continue;
        }
        let mut at = tag.content();
        while let Some(open) = doc.text[at..tag.close].find('<') {
            at += open + 1;
            let after = &doc.text[at..tag.close];
            let element = ["code", "pre"].into_iter().find_map(|name| {
                let start = after.strip_prefix(name)?.strip_prefix('>')?;
                let content = after.len() - start.len();
                let close = content + start.find(&format!("</{name}>"))?;
                Some(Element {
                    name,
                    open: (at - 1, at + content),
                    close: (at + close, at + close + name.len() + 3),
                })
            });
            if let Some(element) = element {
                at = element.close.1;
                elements.push(element);
            }
        }
    }
    elements
}

/// Whether every brace has its other half.
fn has_matching_braces(text: &str) -> bool {
    let mut depth = 0;
    for c in text.bytes() {
        match c {
            b'{' => depth += 1,
            b'}' if depth == 0 => return false,
            b'}' => depth -= 1,
            _ => {}
        }
    }
    depth == 0
}

impl Rule for PreferCodeOrSnippetJavadocInlineTag {
    fn meta(&self) -> &'static RuleMeta {
        &CODE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for (comment, _) in ctx.documenting() {
            let doc = ctx.javadoc(comment);
            if doc.malformed {
                continue;
            }
            for element in code_elements(&doc) {
                let name = element.name;
                // Checkstyle does not know `<CODE>`.
                if !is_code_element(name) {
                    continue;
                }
                let (from, to) = (element.open.1, element.close.0);
                let content = doc.text_between(from, to);
                let has_lines = content.contains('\n');
                let has_asterisk = content
                    .lines()
                    .any(|line| line.trim_start().starts_with('*'));
                if has_lines && has_asterisk || !has_matching_braces(&content) {
                    continue;
                }
                let message = if has_lines {
                    format!("use `{{@snippet}}` for this code, not `<{name}>`")
                } else {
                    format!("use `{{@code}}` or `{{@snippet}}` for this code, not `<{name}>`")
                };
                let mut diagnostic = Diagnostic::new(
                    &CODE_META,
                    doc.range(element.open.0, element.open.1),
                    message,
                );
                // What HTML makes of the content is not what `{@code}` does.
                let is_plain = !content.contains(['<', '&', '@']) && content.trim() == content;
                let is_bare = element.open.1 - element.open.0 == name.len() + 2;
                if name == "code" && is_bare && is_plain && !has_lines && !content.is_empty() {
                    diagnostic = diagnostic.with_fix(
                        "write it as `{@code}`",
                        vec![
                            Edit::replace(doc.range(element.open.0, element.open.1), "{@code "),
                            Edit::replace(doc.range(element.close.0, element.close.1), "}"),
                        ],
                    );
                }
                out.push(diagnostic);
            }
        }
    }
}

// --- Characters -----------------------------------------------------------------------

/// `{@literal <}` and `{@code List<String>}` can be read in the source,
/// where `&lt;` has to be deciphered.
pub(crate) struct PreferLiteralJavadocInlineTag;

static LITERAL_META: RuleMeta = RuleMeta::new(
    "prefer-literal-javadoc-inline-tag",
    "Javadoc should have `{@literal}` or `{@code}` rather than entities such as `&lt;`",
)
.checkstyle("PreferLiteralJavadocInlineTag")
.opt_in();

const ENTITIES: [&str; 5] = ["&lt;", "&gt;", "&amp;", "&quot;", "&apos;"];

/// Whether an element that shows code is open at the end of `text`.
fn ends_in_code(text: &str) -> bool {
    let last = |tags: [&str; 2]| tags.into_iter().filter_map(|tag| text.rfind(tag)).max();
    last(["<code", "<pre"]) > last(["</code", "</pre"])
}

impl Rule for PreferLiteralJavadocInlineTag {
    fn meta(&self) -> &'static RuleMeta {
        &LITERAL_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for (comment, _) in ctx.documenting() {
            let doc = ctx.javadoc(comment);
            let has_entity = ENTITIES.iter().any(|entity| doc.text.contains(entity));
            if doc.malformed || !has_entity {
                continue;
            }
            // What is no text of its own: attributes, what tags are about,
            // code, and the titles of books.
            let mut skipped: Vec<(usize, usize)> =
                doc.html.iter().map(|tag| (tag.at, tag.end)).collect();
            for tag in &doc.html {
                if tag.kind == HtmlKind::Open && is_code_element(&tag.name) {
                    let end = match tag.partner {
                        Some(close) => doc.html[close].at,
                        // Nothing closes it before its section ends.
                        None => doc
                            .tags
                            .iter()
                            .map(|section| section.at)
                            .find(|at| *at > tag.at)
                            .unwrap_or(doc.text.len()),
                    };
                    skipped.push((tag.at, end));
                }
            }
            let inline = doc.inline_tags();
            for tag in &inline {
                let end = match tag.name {
                    "code" | "literal" | "snippet" | "value" | "systemProperty" | "inheritDoc"
                    | "docRoot" => tag.close,
                    "link" | "linkplain" | "index" => doc.word_end(tag.content(), tag.close),
                    _ => continue,
                };
                skipped.push((tag.at, end));
            }
            for tag in &doc.tags {
                let end = doc.lines[tag.last_line].end;
                let from = tag.at + 1 + tag.name.len();
                if tag.name == "see" && doc.text[doc.skip_space(from, end)..].starts_with('"') {
                    skipped.push((tag.at, end));
                } else if matches!(tag.name, "param" | "throws" | "exception" | "see") {
                    skipped.push((tag.at, doc.word_end(from, end)));
                }
            }
            for (at, _) in doc.text.match_indices('&') {
                let Some(entity) = ENTITIES
                    .into_iter()
                    .find(|entity| doc.text[at..].starts_with(entity))
                else {
                    continue;
                };
                let in_inline_code = || {
                    inline
                        .iter()
                        .filter(|tag| tag.at < at && at < tag.close)
                        .any(|tag| ends_in_code(&doc.text[tag.at..at]))
                };
                if skipped.iter().any(|(from, to)| *from < at && at < *to) || in_inline_code() {
                    continue;
                }
                out.push(Diagnostic::new(
                    &LITERAL_META,
                    doc.range(at, at + entity.len()),
                    format!("use `{{@literal}}` or `{{@code}}` rather than `{entity}`"),
                ));
            }
        }
    }
}
