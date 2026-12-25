use weavejig_syntax::TextRange;

use crate::javadoc::{BlockTag, InlineTag, Javadoc};
use crate::options::{OptionDefault, OptionSpec};
use crate::rules::util::format_pattern;
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// Text that no Javadoc comment should have. The pattern is matched against
/// everything between `/**` and `*/`, line breaks and asterisks included, or
/// with `ignore-markup` against what a reader of the pages gets to see.
pub(crate) struct JavadocRegexp;

static META: RuleMeta = RuleMeta::new(
    "javadoc-regexp",
    "Javadoc comments should not match a pattern of the project's choice",
)
.checkstyle("JavadocRegexp")
.opt_in()
.options(&[
    OptionSpec {
        name: "format",
        default: OptionDefault::Regex("^$"),
        help: "the pattern no comment should match",
    },
    OptionSpec {
        name: "ignore-case",
        default: OptionDefault::Bool(false),
        help: "match letters of either case",
    },
    OptionSpec {
        name: "ignore-markup",
        default: OptionDefault::Bool(false),
        help: "match only the text a reader sees, without tags",
    },
]);

/// Parts of a comment that a reader does not see, as offsets into it.
struct Hidden(Vec<(usize, usize)>);

impl Hidden {
    fn add(&mut self, from: usize, to: usize) {
        self.0.push((from, to));
    }

    /// Adds what is between two offsets but for the whitespace outside
    /// quotes: that between parameters and between attributes is left.
    fn add_words(&mut self, text: &str, from: usize, to: usize) {
        let mut in_quotes = false;
        for (at, c) in text[from..to].char_indices() {
            in_quotes ^= c == '"';
            if in_quotes || !c.is_whitespace() {
                self.add(from + at, from + at + c.len_utf8());
            }
        }
    }

    /// Adds the first word of the text between two offsets, and returns
    /// where it ends.
    fn add_word(&mut self, doc: &Javadoc<'_>, from: usize, to: usize) -> usize {
        let end = doc.word_end(from, to);
        self.add_words(doc.text, doc.skip_space(from, to), end);
        end
    }

    /// The name of a block tag, and what it is about.
    fn add_block_tag(&mut self, doc: &Javadoc<'_>, tag: &BlockTag<'_>) {
        let name_end = tag.at + 1 + tag.name.len();
        let end = doc.lines[tag.last_line].end;
        self.add(tag.at, name_end);
        let starts_with_link =
            tag.name == "see" && doc.text[doc.skip_space(name_end, end)..].starts_with('<');
        match tag.name {
            _ if starts_with_link => {}
            "param" | "throws" | "exception" | "see" | "uses" | "provides" => {
                self.add_word(doc, name_end, end);
            }
            "serialField" => {
                let next = self.add_word(doc, name_end, end);
                self.add_word(doc, next, end);
            }
            _ => {}
        }
    }

    /// The braces of an inline tag, its name, and what it is about.
    fn add_inline_tag(&mut self, doc: &Javadoc<'_>, tag: &InlineTag<'_>) {
        let content = tag.content();
        self.add(tag.at, content);
        self.add(tag.close, tag.close + 1);
        match tag.name {
            "link" | "linkplain" | "index" => {
                self.add_word(doc, content, tag.close);
            }
            "value" | "systemProperty" | "inheritDoc" | "docRoot" => {
                let next = self.add_word(doc, content, tag.close);
                self.add_word(doc, next, tag.close);
            }
            "snippet" => {
                // The attributes and the colon, with the space before it.
                let attributes = doc.text[content..tag.close]
                    .find(':')
                    .map_or(tag.close, |colon| content + colon + 1);
                let first = doc.skip_space(content, attributes);
                let has_none = doc.text[first..attributes] == *":";
                self.add(if has_none { content } else { first }, attributes);
            }
            _ => {}
        }
        if !tag.is_verbatim() {
            self.add_html_between(doc.text, content, tag.close);
        }
    }

    /// HTML tags inside an inline tag, which `doc.html` leaves out.
    fn add_html_between(&mut self, text: &str, from: usize, to: usize) {
        let mut at = from;
        while let Some(open) = text[at..to].find('<') {
            let open = at + open;
            let after = &text[open + 1..to];
            at = open + 1;
            if after.starts_with(|c: char| c.is_ascii_alphabetic() || c == '/')
                && let Some(close) = after.find('>')
            {
                at += close + 1;
                self.add_words(text, open, at);
            }
        }
    }

    fn add_html_comments(&mut self, text: &str) {
        let mut at = 0;
        while let Some(open) = text[at..].find("<!--") {
            let open = at + open;
            let Some(close) = text[open..].find("-->") else {
                return;
            };
            at = open + close + 3;
            self.add(open, at);
        }
    }
}

/// The text of a comment without its tags, those of HTML and the asterisks
/// that start its lines. Each line break is a space, and several in a row
/// are one.
fn visible_text(doc: &Javadoc<'_>) -> String {
    let mut hidden = Hidden(Vec::new());
    for tag in &doc.tags {
        hidden.add_block_tag(doc, tag);
    }
    for tag in doc.inline_tags() {
        hidden.add_inline_tag(doc, &tag);
    }
    for tag in &doc.html {
        hidden.add_words(doc.text, tag.at, tag.end);
    }
    hidden.add_html_comments(doc.text);
    let mut hidden = hidden.0;
    hidden.sort_unstable();
    let mut hidden = hidden.into_iter().peekable();
    // Everything before this is hidden.
    let mut hidden_to = 0;
    let mut text = String::new();
    let mut after_break = false;
    for (index, line) in doc.lines.iter().enumerate() {
        if index > 0 && !after_break && hidden_to < line.start {
            text.push(' ');
            after_break = true;
        }
        for (at, c) in doc.text[line.content..line.end].char_indices() {
            let at = line.content + at;
            while let Some((_, to)) = hidden.next_if(|(from, _)| *from <= at) {
                hidden_to = hidden_to.max(to);
            }
            if at >= hidden_to {
                text.push(c);
            }
            after_break = false;
        }
    }
    text
}

impl Rule for JavadocRegexp {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(format) = format_pattern(ctx) else {
            return;
        };
        for (comment, _) in ctx.documenting() {
            let doc = ctx.javadoc(comment);
            if doc.malformed {
                continue;
            }
            let matches = if ctx.options.bool("ignore-markup") {
                format.is_match(&visible_text(&doc))
            } else {
                let from = doc.lines.first().map_or(0, |line| line.content);
                let to = doc.lines.last().map_or(from, |line| line.end);
                format.is_match(&doc.text[from..to])
            };
            if matches {
                let start = comment.text_range().start();
                out.push(Diagnostic::new(
                    &META,
                    TextRange::at(start, 3.into()),
                    format!(
                        "the Javadoc comment matches the forbidden pattern `{}`",
                        format.as_str()
                    ),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visible_text_of_comments() {
        for (comment, expected) in [
            ("a b\n * c d\n *\n * e", " a b  c d  e "),
            ("a\n *  \n * b", " a     b "),
            ("a \n * b", " a   b "),
            ("a\n b", " a  b "),
            ("a\n **b", " a b "),
            ("a <b>b</b>c {@code d e} f\n *   g", " a bc  d e f    g "),
            ("<pre>\n *  a\n *   b\n * </pre>", "    a    b   "),
            ("a <br> b <br/> c", " a  b  c "),
            ("a <!-- b --> c", " a  c "),
            ("<b\n *  c=\"d\">e</b> f", "    e f "),
            ("a &lt; b", " a &lt; b "),
            ("a\n * @return b\n * c", " a   b  c "),
            ("a\n * @param <T> b", " a    b "),
            ("a\n * @param b\n *   c", " a       c "),
            ("a\n * @throws b c d", " a    c d "),
            ("a\n * @see #b(c, d) e", " a     e "),
            ("a\n * @see \"b c\"", " a    "),
            ("a\n * @see <a href=\"x\">b</a>", " a    b "),
            ("a\n * @serialField b c d", " a     d "),
            ("a\n * @author b c", " a   b c "),
            ("a {@link b c d} e", " a   c d e "),
            ("{@link b\n *  c} d", "     c d "),
            ("{@link b#c(d, e) f} g", "    f g "),
            ("{@link b <b>c</b>} d", "   c d "),
            ("{@index \"b c\" d} e", "   d e "),
            ("{@value %d #b} c", "    c "),
            ("a {@inheritDoc} b", " a  b "),
            ("{@code} b", "  b "),
            ("{@code {b}} c", "  {b} c "),
            ("{@code b <b>c</b>} d", "  b <b>c</b> d "),
            ("{@return b {@code c} d} e", "  b  c d e "),
            ("a {@snippet : b} c", " a  b c "),
            ("{@snippet class=\"b\" :\n *   b\n * } d", "      b   d "),
            ("{@snippet file=\"b\"} d", "   d "),
        ] {
            let comment = format!("/** {comment} */");
            let doc = Javadoc::parse(&comment, 0.into());
            assert_eq!(visible_text(&doc), expected, "{comment}");
        }
    }
}
