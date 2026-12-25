//! Javadoc reflow.
//!
//! A `/** ... */` comment is split into words and the few HTML tags that
//! shape a Javadoc comment, and written out again: text wrapped at the line
//! width, paragraphs set off by `<p>`, block tags (`@param`) one per line
//! with a hanging indent, lists indented by nesting, and preformatted text
//! left as it is.
//!
//! The rules were worked out from what google-java-format prints for small
//! inputs; `tests/fixtures/reference/javadoc*.java` records those.

pub(crate) mod markdown;

use std::borrow::Cow;

use crate::width::width;

/// Whether a character separates words. A no-break space does not: it is
/// part of the word it is in, as in google-java-format.
fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\x0B' | '\x0C' | '\r')
}

/// A line of output without the whitespace at its end, which here includes
/// no-break spaces.
fn trim_line(line: &str) -> &str {
    line.trim_end_matches(|c: char| c.is_whitespace() || ('\x1C'..='\x1F').contains(&c))
}

/// Reflows a Javadoc comment that will be printed starting at `column`.
/// Returns its lines; every line after the first belongs at `column` too
/// (each already starts with the space that lines up the stars).
pub(crate) fn format(comment: &str, column: usize, line_width: usize) -> Vec<String> {
    if comment.starts_with("//") {
        return markdown::format(comment, column, line_width);
    }
    let Some(body) = comment
        .strip_prefix("/**")
        .and_then(|rest| rest.strip_suffix("*/"))
    else {
        return comment.lines().map(str::to_string).collect();
    };
    // Stars right before the `*/` close the comment too: `/** ... **/`.
    let input = strip_stars(body.trim_end_matches('*'));
    let Some(tokens) = tokenize(&input, false) else {
        return as_written(comment);
    };

    let mut writer = Writer::new(line_width.saturating_sub(column + 3));
    for token in &tokens {
        writer.token(token);
    }
    let lines = writer.finish();

    if lines.is_empty() {
        return vec!["/** */".to_string()];
    }
    if let [only] = lines.as_slice()
        && !only.starts_with('@')
        && column + 4 + width(only) + 3 <= line_width
    {
        return vec![format!("/** {only} */")];
    }
    let mut out = vec!["/**".to_string()];
    for line in &lines {
        out.push(if line.is_empty() {
            " *".to_string()
        } else {
            format!(" * {line}")
        });
    }
    out.push(" */".to_string());
    out
}

/// A comment that cannot be reflowed, with only its `*`s lined up.
fn as_written(comment: &str) -> Vec<String> {
    comment
        .lines()
        .enumerate()
        .map(|(i, line)| {
            let line = line.trim_matches(is_space);
            match line {
                line if i == 0 => line.to_string(),
                "" => " *".to_string(),
                line if line.starts_with('*') => format!(" {line}"),
                line => format!(" * {line}"),
            }
        })
        .collect()
}

/// How many characters `line` is indented by.
fn indentation(line: &str) -> usize {
    line.chars().take_while(|c| is_space(*c)).count()
}

/// `line` without its first `count` characters.
fn skip_chars(line: &str, count: usize) -> &str {
    line.char_indices()
        .nth(count)
        .map_or("", |(index, _)| &line[index..])
}

/// The text of the comment without the `*` that starts each line and one
/// space after it, and without any indentation all lines have in common.
/// Among lines with a `*`, one without keeps its place relative to them.
fn strip_stars(body: &str) -> String {
    let is_blank = |line: &str| line.trim_matches(is_space).is_empty();
    let after_star = |line: &'_ str| {
        let text = line.trim_start_matches(is_space).strip_prefix('*')?;
        Some(line.len() - text.len())
    };
    let has_stars = body.lines().skip(1).any(|line| after_star(line).is_some());
    let margin = body
        .lines()
        .skip(1)
        .filter(|line| has_stars && !is_blank(line))
        .map(|line| match after_star(line) {
            Some(at) => {
                let columns = line[..at].chars().count();
                columns + usize::from(line[at..].starts_with(is_space))
            }
            None => indentation(line),
        })
        .min()
        .unwrap_or(0);
    let lines: Vec<&str> = body
        .lines()
        .enumerate()
        .map(|(i, line)| {
            let line = match after_star(line) {
                _ if i == 0 => line,
                Some(at) => line[at..].strip_prefix(is_space).unwrap_or(&line[at..]),
                None => skip_chars(line, margin),
            };
            line.trim_end_matches(is_space)
        })
        .collect();
    let shared = lines
        .iter()
        .filter(|line| !line.is_empty())
        .map(|line| indentation(line))
        .min()
        .unwrap_or(0);
    let lines: Vec<&str> = lines
        .into_iter()
        .map(|line| skip_chars(line, shared))
        .collect();
    lines.join("\n")
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token<'a> {
    /// Text without whitespace in it, or several such joined by single
    /// spaces where no line may break: before a word that starts with `@`,
    /// which at the start of a line would read as a block tag.
    Word(Cow<'a, str>),
    /// A space that is dropped unless the line breaks there: the one after
    /// `<a href="...">`.
    OptionalBreak,
    /// `<code>`, what it holds exactly as written, and `</code>`. A line
    /// may break after the opening tag and before the closing one.
    Code {
        open: &'a str,
        content: &'a str,
        close: &'a str,
    },
    /// Whitespace within a paragraph.
    Space,
    /// Whitespace with an empty line in it.
    ParagraphBreak,
    /// `@param` and the like, at the start of a line. The name of a type
    /// parameter is part of the tag: `@param <T>`.
    BlockTag(&'a str),
    /// `<p>`, with the tag as written if it has attributes.
    ParagraphOpen(Option<&'a str>),
    ParagraphClose,
    /// `<pre>`, `<table>` or `{@snippet`, what it holds exactly as written,
    /// and what closes it. A line may break after the opening tag and before
    /// the closing one.
    Pre {
        open: &'a str,
        content: &'a str,
        close: &'a str,
    },
    /// `</pre>` or `</table>` that closes nothing.
    PreClose(&'a str),
    /// `</code>` that closes nothing.
    CodeClose(&'a str),

    /// `<pre>{@code` on one line, the code, then `}</pre>`. If something
    /// comes between the `}` and `</pre>`, both are part of the code.
    PreCode {
        open: &'a str,
        code: &'a str,
        close: &'a str,
        ends_with_code: bool,
    },
    ListOpen(&'a str),
    ListClose(&'a str),
    ItemOpen(&'a str),
    ItemClose,
    HeadingOpen(&'a str),
    HeadingClose(&'a str),
    QuoteOpen(&'a str),
    QuoteClose(&'a str),
    /// `<br>`, or the tag as written if it has attributes.
    LineBreak(&'a str),

    HtmlComment(&'a str),
}

/// The end of the inline tag that `text` starts with. There is none if a
/// block tag comes first.
fn inline_tag_end(text: &str, markdown: bool) -> Option<usize> {
    let end = matching_brace(text)?;
    (markdown || !has_block_tag(&text[..end])).then_some(end)
}

/// Whether there is a block tag on a line after the first of `text`.
fn has_block_tag(text: &str) -> bool {
    text.lines()
        .skip(1)
        .any(|line| starts_block_tag(line.trim_start_matches(is_space)))
}

/// Whether `text`, at the start of a line, starts with a block tag.
fn starts_block_tag(text: &str) -> bool {
    text.strip_prefix('@')
        .is_some_and(|name| name.starts_with(|c: char| c.is_ascii_lowercase()))
}

/// The index just past the `}` matching the `{` that `text` starts with.
fn matching_brace(text: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (i, byte) in text.bytes().enumerate() {
        match byte {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i + 1);
                }
            }
            _ => {}
        }
    }
    None
}

/// Whether the name of an HTML tag ends where `text`, which comes after it,
/// starts.
fn ends_name(text: &str) -> bool {
    !text.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
}

/// Finds what closes the element that `text` starts with: the range of the
/// `</name>`, not counting those of elements of the same name inside it.
fn closing_tag(text: &str, name: &str) -> Option<std::ops::Range<usize>> {
    let mut depth = 0usize;
    let mut at = 0;
    loop {
        at += text[at..].find(['<', '{'])?;
        // What an inline tag holds is text.
        if text[at..].starts_with('{') {
            at += if text[at..].starts_with("{@") {
                matching_brace(&text[at..])?
            } else {
                1
            };
            continue;
        }
        let rest = &text[at + 1..];
        let (closing, rest) = match rest.strip_prefix('/') {
            Some(rest) => (true, rest),
            None => (false, rest),
        };
        let named = rest
            .get(..name.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(name));
        let after = rest.get(name.len()..).unwrap_or_default();
        if named
            && ends_name(after)
            && let Some(tag_end) = after.find('>')
        {
            let end = text.len() - after.len() + tag_end + 1;
            if closing {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(at..end);
                }
            } else {
                depth += 1;
            }
            at = end;
            continue;
        }
        at += 1;
    }
}

/// `<pre>` then `{@code` and a line break, the code, `}` and `</pre>`, given
/// what `<pre>` holds.
fn pre_code<'a>(open: &'a str, content: &'a str, close: &'a str) -> Option<Token<'a>> {
    let after_tag = content
        .trim_start_matches(is_space)
        .strip_prefix("{@code")?;
    let (rest_of_line, code) = after_tag.split_once('\n')?;
    if !rest_of_line.trim_matches(is_space).is_empty() {
        return None;
    }
    // Once the `{@code` is closed, only the last `}` matters: with nothing
    // but line breaks after it, it is taken to be what closes the code.
    let last = code
        .trim_end_matches('\n')
        .strip_suffix('}')
        .map(str::len)
        .unwrap_or(code.len());
    let mut depth = 1usize;
    for byte in code[..last].bytes() {
        match byte {
            _ if depth == 0 => break,
            b'{' => depth += 1,
            b'}' => depth -= 1,
            _ => {}
        }
    }
    let ends_with_code = last < code.len() && depth <= 1;
    (ends_with_code || depth == 0).then_some(Token::PreCode {
        open,
        code: if ends_with_code { &code[..last] } else { code },
        close,
        ends_with_code,
    })
}

/// An element or inline tag that is never closed.
struct Unclosed;

/// The tag or other special construct that starts at the beginning of
/// `text`, and its length.
fn special(text: &str) -> Result<Option<(Token<'_>, usize)>, Unclosed> {
    if text.starts_with("{@snippet") {
        let end = inline_tag_end(text, false).ok_or(Unclosed)?;

        let content = "{@snippet".len()..end - 1;
        let token = Token::Pre {
            open: &text[..content.start],
            content: &text[content.clone()],
            close: &text[content.end..end],
        };
        return Ok(Some((token, end)));
    }
    let Some((name, tag_len)) = opening_tag(text) else {
        return Ok(tag(text));
    };
    let close = closing_tag(text, name).ok_or(Unclosed)?;
    if has_block_tag(&text[..close.start]) {
        return Err(Unclosed);
    }

    let (open, content) = (&text[..tag_len], &text[tag_len..close.start]);
    let end = close.end;
    let close = &text[close];
    let token = if name.eq_ignore_ascii_case("code") {
        Token::Code {
            open,
            content,
            close,
        }
    } else {
        pre_code(open, content, close)
            .filter(|_| name.eq_ignore_ascii_case("pre"))
            .unwrap_or(Token::Pre {
                open,
                content,
                close,
            })
    };
    Ok(Some((token, end)))
}

/// The name in the tag that `text` starts with, and the length of the tag, if
/// it opens an element whose contents are kept as written.
fn opening_tag(text: &str) -> Option<(&str, usize)> {
    let rest = text.strip_prefix('<')?;
    let name = ["code", "pre", "table"].iter().find_map(|name| {
        rest.get(..name.len())
            .filter(|start| start.eq_ignore_ascii_case(name))
    })?;
    let after_name = &rest[name.len()..];
    if !ends_name(after_name) {
        return None;
    }
    Some((
        name,
        text.len() - after_name.len() + after_name.find('>')? + 1,
    ))
}

/// Any other tag, or HTML comment, that `text` starts with, and its length.
fn tag(text: &str) -> Option<(Token<'_>, usize)> {
    if let Some(comment) = text.strip_prefix("<!--") {
        // `<!-->` is not one.
        let end = "<!--".len() + comment.find("-->")? + "-->".len();
        return Some((Token::HtmlComment(&text[..end]), end));
    }
    let rest = text.strip_prefix('<')?;
    let (closing, rest) = match rest.strip_prefix('/') {
        Some(rest) => (true, rest),
        None => (false, rest),
    };
    let name_len = rest
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(rest.len());
    if name_len == 0 {
        return None;
    }
    let name = rest[..name_len].to_ascii_lowercase();
    let after_name = &rest[name_len..];
    if !ends_name(after_name) {
        return None;
    }
    let tag_len = text.len() - after_name.len() + after_name.find('>')? + 1;
    let tag = &text[..tag_len];
    // Whether the tag has no attributes.
    let attributes = after_name.trim_start_matches(is_space);
    let is_plain = attributes
        .strip_prefix('/')
        .unwrap_or(attributes)
        .trim_start_matches(is_space)
        .starts_with('>');
    let token = match (name.as_str(), closing) {
        ("p", false) => Token::ParagraphOpen((!is_plain).then_some(tag)),
        ("p", true) => Token::ParagraphClose,
        ("pre" | "table", true) => Token::PreClose(tag),
        ("code", true) => Token::CodeClose(tag),
        ("ul" | "ol" | "dl", false) => Token::ListOpen(tag),
        ("ul" | "ol" | "dl", true) => Token::ListClose(tag),
        ("li" | "dt" | "dd", false) => Token::ItemOpen(tag),
        ("li" | "dt" | "dd", true) => Token::ItemClose,
        ("h1" | "h2" | "h3" | "h4" | "h5" | "h6", false) => Token::HeadingOpen(tag),
        ("h1" | "h2" | "h3" | "h4" | "h5" | "h6", true) => Token::HeadingClose(tag),
        ("blockquote", false) => Token::QuoteOpen(tag),
        ("blockquote", true) => Token::QuoteClose(tag),
        ("br", false) => Token::LineBreak(if is_plain { "<br>" } else { tag }),
        _ => return None,
    };
    Some((token, tag_len))
}

/// The type parameter in `@param <T>`, with the space in front of it, that
/// `text`, which comes after the tag, starts with.
fn type_parameter(text: &str) -> Option<&str> {
    let name = text.trim_start_matches(is_space);
    if name.len() == text.len() {
        return None;
    }
    let (name, _) = name.strip_prefix('<')?.split_once('>')?;
    let is_name = !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_');
    is_name.then(|| &text[..text.find('>').map_or(0, |end| end + 1)])
}

/// Whether a word that a line ends with and the text of the next line are one
/// word, broken at a hyphen.
fn is_hyphenated(word: &str, next_line: &str) -> bool {
    let is_letter = |c: char| c.is_alphanumeric() || c == '_';
    // `left- or right-hand`: there is a space after that hyphen.
    if matches!(next_line.split(is_space).next(), Some("and" | "or")) {
        return false;
    }
    word.strip_suffix('-')
        .is_some_and(|start| start.ends_with(is_letter))
        && next_line.starts_with(is_letter)
}

/// The end of the code between backquotes that `text` starts with.
pub(crate) fn code_span(text: &str) -> Option<usize> {
    let rest = text.trim_start_matches('`');
    let marks = text.len() - rest.len();
    let mut at = marks;
    while let Some(start) = text[at..].find('`') {
        let run = &text[at + start..];
        let length = run.len() - run.trim_start_matches('`').len();
        at += start + length;
        if length == marks {
            return Some(at);
        }
    }
    None
}

/// The tokens of a comment, or `None` if something in it is not closed. In
/// `markdown`, code between backquotes is text like that of inline tags, and
/// block tags have been dealt with.
fn tokenize(input: &str, markdown: bool) -> Option<Vec<Token<'_>>> {
    tokenize_after(input, markdown, false)
}

/// [`tokenize`] for text that may be `in_line`, behind something else.
fn tokenize_after(input: &str, markdown: bool, in_line: bool) -> Option<Vec<Token<'_>>> {
    let mut tokens = Vec::new();
    let mut at = 0;
    // Whether only whitespace separates `at` from the start of its line.
    let mut line_start = !in_line;
    // Whether the block that `at` is in ends with the line.
    let mut ends_block = false;

    // The end of the inline tag (`{@code ...}`) that `at` is inside. What
    // an inline tag holds is text: no HTML and no block tags. An empty
    // line still starts a paragraph there.
    let mut inline_end = 0;
    // `once-per-`, to go in front of the word on the next line.
    let mut hyphenated = String::new();
    while at < input.len() {
        let rest = &input[at..];
        let inline = at < inline_end;
        let blank = rest.len() - rest.trim_start_matches(is_space).len();
        if blank > 0 {
            let newlines = rest[..blank].matches('\n').count();
            tokens.push(if newlines >= 2 || (newlines == 1 && ends_block) {
                Token::ParagraphBreak
            } else {
                Token::Space
            });
            line_start |= newlines > 0;
            ends_block &= newlines == 0;
            at += blank;
            continue;
        }
        if line_start && !inline && !markdown && starts_block_tag(rest) {
            let mut len = rest
                .find(|c| matches!(c, '<' | '{') || is_space(c))
                .unwrap_or(rest.len());
            if &rest[..len] == "@param" {
                len += type_parameter(&rest[len..]).map_or(0, str::len);
            }
            tokens.push(Token::BlockTag(&rest[..len]));
            at += len;
            line_start = false;
            continue;
        }
        let starts_line = std::mem::take(&mut line_start);
        if !inline && let Some((token, len)) = special(rest).ok()? {
            // In Markdown, a comment at the start of a line is a block, which
            // ends with the line that the comment does.
            ends_block |= markdown && starts_line && matches!(token, Token::HtmlComment(_));
            tokens.push(token);
            at += len;
            continue;
        }
        // A word runs to the next whitespace or special construct.
        let mut len = 0;
        while len < rest.len() {
            let tail = &rest[len..];
            if markdown && at + len >= inline_end && tail.starts_with('`') {
                let escaped = rest[..len].ends_with('\\');
                match code_span(tail).filter(|_| !escaped) {
                    Some(end) => inline_end = at + len + end,
                    None => {
                        len += tail.len() - tail.trim_start_matches('`').len();
                        continue;
                    }
                }
            }
            if at + len >= inline_end && tail.starts_with("{@") && !tail.starts_with("{@snippet") {
                inline_end = at + len + inline_tag_end(tail, markdown)?;
            }
            if tail.starts_with(is_space) {
                break;
            }
            if len > 0
                && at + len >= inline_end
                && (tail.starts_with('<') || tail.starts_with("{@snippet"))
                && special(tail).ok()?.is_some()
            {
                break;
            }
            len += tail.chars().next().map_or(1, char::len_utf8);
        }
        let word = &rest[..len];
        at += len;
        let blank = input[at..].len() - input[at..].trim_start_matches(is_space).len();
        if input[at..at + blank].matches('\n').count() == 1
            && is_hyphenated(word, &input[at + blank..])
        {
            hyphenated.push_str(word);
            at += blank;
            continue;
        }
        let word = if hyphenated.is_empty() {
            Cow::Borrowed(word)
        } else {
            Cow::Owned(std::mem::take(&mut hyphenated) + word)
        };
        // `see @Test`: no line breaks before a word that starts with `@`, nor
        // does it start a paragraph.
        if word.starts_with('@')
            && let [
                ..,
                Token::Word(previous),
                Token::Space | Token::ParagraphBreak,
            ] = tokens.as_mut_slice()
        {
            let joined = format!("{previous} {word}");
            tokens.pop();
            tokens.pop();
            tokens.push(Token::Word(Cow::Owned(joined)));
            continue;
        }
        tokens.push(Token::Word(word));
    }
    // `<a href="...">` and the link's text have no space between them,
    // unless the line breaks there.
    for i in 1..tokens.len() {
        if tokens[i] == Token::Space
            && let Token::Word(word) = &tokens[i - 1]
            && ends_link_tag(word)
        {
            tokens[i] = Token::OptionalBreak;
        }
    }
    Some(tokens)
}

/// Whether a word is the `href="...">` that ends an `<a>` tag.
fn ends_link_tag(word: &str) -> bool {
    word.find('>') == Some(word.len() - 1) && word.starts_with("href=")
}

/// Whitespace owed before the next thing written. Requests accumulate and
/// the largest wins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Gap {
    /// Nothing, or a line break if what comes next does not fit.
    Soft,
    Space,
    Newline,
    BlankLine,
}

/// What was written last, as far as starting a paragraph is concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Last {
    Nothing,
    Text,
    Block,
}

struct ListLevel {
    /// Indentation of the list's own tags.
    base: usize,
    in_item: bool,
    /// Made up for an `<li>` outside any list, which starts a list that goes
    /// on to the next block tag.
    implicit: bool,
    /// An item or a quote in Markdown, not HTML: `base` is where its text is.
    markdown: bool,
}

impl ListLevel {
    fn item_indent(&self) -> usize {
        if self.implicit {
            self.base
        } else {
            self.base + ITEM_INDENT
        }
    }

    /// Indentation of text in the list.
    fn indent(&self) -> usize {
        if self.markdown {
            self.base
        } else if self.in_item {
            self.item_indent() + HANGING_INDENT
        } else {
            self.item_indent()
        }
    }
}

struct Writer {
    lines: Vec<String>,
    current: String,
    available: usize,
    gap: Gap,
    wrote_anything: bool,
    lists: Vec<ListLevel>,
    /// Inside the text of a block tag, which hangs under it.
    in_block_tag: bool,
    has_block_tag: bool,
    last: Last,
    /// The source had an empty line since the last thing written.
    paragraph_break: bool,
    /// Whitespace is being skipped, after a tag that text attaches to.
    attach: bool,
    /// What is written next stays on the line, whether or not it fits.
    glued: bool,
    /// Only whitespace has come since a `</p>`: an empty line next to one
    /// starts no paragraph.
    after_paragraph_close: bool,
    /// Whether this is Markdown, in `///` lines.
    markdown: bool,
    /// Where the `>` of each quote that is open goes.
    quotes: Vec<usize>,
    /// The last thing written is a `-` or `>`.
    opened: bool,
    /// The last line of the text so far is a comment, in Markdown.
    after_comment: bool,
    /// How much longer the current line counts as than it is.
    uncounted: usize,
}

const ITEM_INDENT: usize = 2;
const HANGING_INDENT: usize = 4;
const MARKDOWN_HANGING_INDENT: usize = 2;

impl Writer {
    fn new(available: usize) -> Writer {
        Writer {
            lines: Vec::new(),
            current: String::new(),
            available,
            gap: Gap::Soft,
            wrote_anything: false,
            lists: Vec::new(),
            in_block_tag: false,
            has_block_tag: false,
            last: Last::Nothing,
            paragraph_break: false,
            attach: false,
            glued: false,
            after_paragraph_close: false,
            markdown: false,
            quotes: Vec::new(),
            opened: false,
            after_comment: false,

            uncounted: 0,
        }
    }

    /// Indentation of text that continues on a new line.
    fn indent(&self) -> usize {
        match self.lists.last() {
            Some(level) => level.indent(),
            None if self.in_block_tag && self.markdown => MARKDOWN_HANGING_INDENT,
            None if self.in_block_tag => HANGING_INDENT,
            None => 0,
        }
    }

    fn request(&mut self, gap: Gap) {
        self.gap = self.gap.max(gap);
    }

    fn new_line(&mut self, indent: usize) {
        let line = std::mem::take(&mut self.current);
        self.lines.push(trim_line(&line).to_string());
        self.uncounted = 0;
        self.current = self.margin(indent);
    }

    /// How much of the current line is taken.
    fn used(&self) -> usize {
        width(&self.current) + self.uncounted
    }

    /// What a line that is indented by `indent` starts with.
    fn margin(&self, indent: usize) -> String {
        let columns = indent.max(self.quotes.last().map_or(0, |last| last + 1));
        (0..columns)
            .map(|column| {
                if self.quotes.contains(&column) {
                    '>'
                } else {
                    ' '
                }
            })
            .collect()
    }

    /// The indentation of what is kept as written, line by line.
    fn as_is_indent(&self) -> usize {
        let markdown = self.lists.iter().rev().find(|level| level.markdown);
        markdown.map_or(0, |level| level.base)
    }

    /// Writes `text` after the whitespace owed, starting a line at `indent`
    /// if a line is started.
    fn write(&mut self, text: &str, indent: usize) {
        self.write_measured(text, indent, width(text));
    }

    /// [`Writer::write`], with `text` taking `columns` when it is decided
    /// whether it fits on the line.
    fn write_measured(&mut self, text: &str, indent: usize, columns: usize) {
        let mut gap = self.gap;
        let glued = std::mem::take(&mut self.glued) || !self.wrote_anything;
        if !self.wrote_anything {
            gap = Gap::Soft;
            self.current = self.margin(indent);
        }
        // Nested text is kept compact: no blank lines inside a list item
        // or a block tag.
        let nested = self.in_block_tag || self.lists.iter().any(|level| !level.implicit);
        if gap == Gap::BlankLine && nested && !self.markdown {
            gap = Gap::Newline;
        }
        match gap {
            Gap::BlankLine => {
                self.new_line(0);
                self.new_line(indent);
            }
            Gap::Newline => self.new_line(indent),
            Gap::Space => {
                if self.used() + 1 + columns > self.available {
                    self.new_line(indent);
                } else {
                    self.current.push(' ');
                }
            }
            Gap::Soft => {
                if !glued && self.used() + columns > self.available {
                    self.new_line(indent);
                }
            }
        }
        // A tag may go over several lines: `<pre\n  class="x">`.
        let mut lines = text.split('\n');
        self.current.push_str(lines.next().unwrap_or_default());
        for line in lines {
            // Its lines count as one.
            let used = self.used() + 1;
            self.new_line(self.as_is_indent());
            self.current.push_str(line.trim_start_matches(is_space));
            self.uncounted = used;
        }
        self.wrote_anything = true;
        self.gap = Gap::Soft;
    }

    /// Writes an element whose content is kept as written.
    fn write_as_is(&mut self, open: &str, content: &str, close: &str, indent: usize) {
        self.write(open, indent);
        let mut lines = content.split('\n');
        if let Some(first) = lines.next().filter(|first| !first.is_empty()) {
            self.write(first, indent);
        }
        for line in lines {
            self.new_line(self.as_is_indent());
            self.current.push_str(line);
        }
        self.write(close, indent);
    }

    fn token(&mut self, token: &Token<'_>) {
        if self.attach && matches!(token, Token::Space | Token::ParagraphBreak) {
            return;
        }
        if self.attach && matches!(token, Token::ParagraphClose) {
            return;
        }
        self.glued |= std::mem::take(&mut self.attach) && self.wrote_anything;
        let starts_paragraph = std::mem::take(&mut self.paragraph_break);
        let after_paragraph_close = std::mem::take(&mut self.after_paragraph_close);
        let indent = self.indent();
        match token {
            Token::Space => {
                self.paragraph_break = starts_paragraph;
                self.after_paragraph_close = after_paragraph_close;
                self.request(Gap::Space);
            }
            Token::OptionalBreak => {
                self.paragraph_break = starts_paragraph;
                self.request(Gap::Soft);
            }
            Token::ParagraphBreak if self.markdown => self.request(Gap::BlankLine),
            Token::ParagraphBreak => {
                self.paragraph_break = !after_paragraph_close;
                self.after_paragraph_close = after_paragraph_close;
                self.request(Gap::Space);
            }
            Token::Code {
                open,
                content,
                close,
            } => {
                self.write_as_is(open, content, close, indent);
                self.last = Last::Block;
            }
            Token::Word(word) => {
                // An empty line between two runs of text starts a paragraph.
                if starts_paragraph && self.last == Last::Text {
                    self.request(Gap::BlankLine);
                    // In a `{@code ...}` tags are only text, and the mark may
                    // be there from the last time. google-java-format would
                    // add another each time.
                    if !word.starts_with("<p>") {
                        self.write("<p>", indent);
                        self.glued = true;
                    }
                }
                self.write(word, indent);
                self.last = Last::Text;
            }
            Token::BlockTag(tag) => {
                self.lists.clear();
                // The first block tag is set off from the description; a
                // list or heading before any block tag is too.
                let gap = if !self.wrote_anything {
                    Gap::Soft
                } else if !self.has_block_tag {
                    Gap::BlankLine
                } else {
                    self.gap.max(Gap::Newline)
                };
                self.in_block_tag = false;
                self.gap = gap;
                self.write(tag, 0);
                self.in_block_tag = true;
                self.has_block_tag = true;
                self.last = Last::Block;
            }
            // A comment does not start with a paragraph mark.
            Token::ParagraphOpen(_) if !self.wrote_anything => self.attach = true,
            Token::ParagraphOpen(tag) => {
                self.request(Gap::BlankLine);
                self.write(tag.unwrap_or("<p>"), indent);
                self.attach = true;
                self.last = Last::Block;
            }
            Token::ParagraphClose => self.after_paragraph_close = true,
            Token::ItemClose => self.last = Last::Block,
            Token::Pre {
                open,
                content,
                close,
            } => {
                self.request(Gap::BlankLine);
                self.write_as_is(open, content, close, indent);
                self.request(Gap::BlankLine);
                self.last = Last::Block;
            }
            Token::CodeClose(tag) => {
                self.write(tag, indent);
                self.last = Last::Block;
            }
            Token::PreClose(tag) => {
                self.write(tag, indent);
                self.request(Gap::BlankLine);
                self.last = Last::Block;
            }
            Token::PreCode {
                open,
                code,
                close,
                ends_with_code,
            } => {
                self.request(Gap::BlankLine);
                self.write(&format!("{open}{{@code"), indent);
                let mut lines: Vec<&str> = code.split('\n').collect();
                if lines.last() == Some(&"") {
                    lines.pop();
                }
                let is_blank = |line: &str| line.trim_matches(is_space).is_empty();
                let shared = lines
                    .iter()
                    .filter(|line| !is_blank(line))
                    .map(|line| indentation(line))
                    .min()
                    .unwrap_or(0);
                for line in lines.into_iter().skip_while(|line| is_blank(line)) {
                    self.new_line(self.as_is_indent());
                    self.current
                        .push_str(skip_chars(line, shared).trim_end_matches(is_space));
                }
                self.new_line(self.as_is_indent());
                if *ends_with_code {
                    self.current.push('}');
                }
                self.current.push_str(close);
                self.request(Gap::BlankLine);
                self.last = Last::Block;
            }
            Token::ListOpen(tag) => {
                if !self.markdown {
                    self.request(Gap::BlankLine);
                }
                self.write(tag, indent);
                self.lists.push(ListLevel {
                    base: indent,
                    in_item: false,
                    implicit: false,
                    markdown: false,
                });
                if !self.markdown {
                    self.request(Gap::Newline);
                }
                self.last = Last::Block;
            }
            Token::ListClose(tag) => {
                let level = self
                    .lists
                    .pop_if(|level| !level.implicit && !level.markdown);
                // The closing tag follows what the list holds directly.
                if level.is_some() && !self.markdown {
                    self.gap = Gap::Newline;
                }
                self.request(if self.markdown {
                    Gap::Soft
                } else {
                    Gap::Newline
                });
                self.write(tag, level.map_or(indent, |level| level.base));
                if !self.markdown {
                    self.request(Gap::BlankLine);
                }
                self.last = Last::Block;
            }
            Token::ItemOpen(tag) => {
                let item_indent = match self.lists.last_mut() {
                    Some(level) if !level.markdown => {
                        level.in_item = true;
                        level.item_indent()
                    }
                    _ => {
                        self.lists.push(ListLevel {
                            base: indent,
                            in_item: true,
                            implicit: true,
                            markdown: false,
                        });
                        indent
                    }
                };
                self.request(Gap::Newline);
                self.write(tag, item_indent);
                self.attach = true;
                self.last = Last::Block;
            }
            Token::HeadingOpen(tag) => {
                // The space after it stays at the very start of Markdown.
                self.attach = !self.markdown || self.wrote_anything;
                self.request(Gap::BlankLine);
                self.write(tag, indent);
                self.last = Last::Block;
            }
            Token::HeadingClose(tag) => {
                self.write(tag, indent);
                self.request(Gap::BlankLine);
                self.last = Last::Block;
            }
            Token::QuoteOpen(tag) => {
                self.request(Gap::BlankLine);
                self.write(tag, indent);
                self.request(Gap::Newline);
                self.last = Last::Block;
            }
            Token::QuoteClose(tag) => {
                self.request(Gap::Newline);
                self.write(tag, indent);
                self.request(Gap::BlankLine);
                self.last = Last::Block;
            }
            Token::LineBreak(tag) => {
                self.write(tag, indent);
                self.request(Gap::Newline);
                self.last = Last::Block;
            }
            Token::HtmlComment(comment) => {
                self.request(Gap::Newline);
                let (first, rest) = comment.split_once('\n').unwrap_or((comment, ""));
                self.write(first, indent);
                for line in rest.lines() {
                    self.new_line(self.as_is_indent());
                    self.current.push_str(line);
                }

                self.request(Gap::Newline);
                self.last = Last::Block;
            }
        }
    }

    fn finish(&mut self) -> Vec<String> {
        if self.wrote_anything {
            let line = std::mem::take(&mut self.current);
            self.lines.push(trim_line(&line).to_string());
        }
        while self.lines.last().is_some_and(|line| line.is_empty()) {
            self.lines.pop();
        }
        std::mem::take(&mut self.lines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fmt(comment: &str) -> String {
        format(comment, 2, 100).join("\n")
    }

    #[test]
    fn short_comments_take_one_line() {
        assert_eq!(fmt("/**\n   * Short.\n   */"), "/** Short. */");
        assert_eq!(fmt("/** */"), "/** */");
        assert_eq!(fmt("/**\n   */"), "/** */");
        // A block tag always gets the long form.
        assert_eq!(
            fmt("/** @return the thing */"),
            "/**\n * @return the thing\n */"
        );
    }

    #[test]
    fn text_is_wrapped_and_paragraphs_are_marked() {
        assert_eq!(
            format("/** one two three\n *\n * four */", 0, 14).join("\n"),
            "/**\n * one two\n * three\n *\n * <p>four\n */"
        );
        assert_eq!(
            fmt("/**\n * A.\n * <p>\n * B.\n * </p>\n * @param x  the x\n * @return y\n */"),
            "/**\n * A.\n *\n * <p>B.\n *\n * @param x the x\n * @return y\n */"
        );
    }

    #[test]
    fn lists_are_indented_by_nesting() {
        assert_eq!(
            fmt("/**\n * L:\n * <ul><li>a</li><li>b<ol><li>c</ol></li></ul>\n * End.\n */"),
            "/**\n * L:\n *\n * <ul>\n *   <li>a\n *   <li>b\n *       <ol>\n *         <li>c\n *       </ol>\n * </ul>\n *\n * End.\n */"
        );
    }

    #[test]
    fn preformatted_text_is_kept() {
        assert_eq!(
            fmt("/**\n * A.\n * <pre>\n *   x   y\n * </pre>\n * B.\n */"),
            "/**\n * A.\n *\n * <pre>\n *   x   y\n * </pre>\n *\n * B.\n */"
        );
        assert_eq!(
            fmt("/**\n * <pre>{@code\n *     a();\n *   b();\n * }</pre>\n */"),
            "/**\n * <pre>{@code\n *   a();\n * b();\n * }</pre>\n */"
        );
    }
}
