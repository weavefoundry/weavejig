//! Javadoc in Markdown: comments in `///`.
//!
//! The blocks of the comment (paragraphs, lists, quotes, headings, fenced
//! code, tables and block tags) are found here, and written out by the
//! writer that `/** ... */` comments use: text is wrapped, and lists are
//! indented by nesting. A comment with a block that google-java-format does
//! not handle, such as code that is only indented or a heading underlined
//! with `===`, stays as it is.
//!
//! The rules were worked out from what google-java-format prints for small
//! inputs; `tests/fixtures/reference/markdown*.java` records those.

use super::{Gap, Last, ListLevel, Writer, is_space, tokenize, tokenize_after};

/// How deeply lists and quotes may be nested. No comment that means
/// anything gets close.
const MAX_DEPTH: usize = 50;

/// Reflows a comment of `///` lines that will be printed at `column`.
/// Returns its lines.
pub(super) fn format(comment: &str, column: usize, line_width: usize) -> Vec<String> {
    // One character is too little for google-java-format to do anything.
    if comment.chars().count() <= "///x".len() {
        return vec![comment.trim_end().to_string()];
    }
    let lines = content(comment);
    let mut blocks = Vec::new();
    // A line of more slashes than three is most likely a rule, or code
    // that is commented out.
    let formattable = !comment.lines().any(|line| line.starts_with("////"))
        && parse(&lines, &mut blocks, true, 0).is_some();
    if !formattable {
        return comment.lines().map(as_written).collect();
    }
    let mut writer = Writer::new(line_width.saturating_sub(column + 4));
    writer.markdown = true;
    for block in &blocks {
        writer.block(block);
    }
    let lines = writer.finish();
    if lines.is_empty() {
        return vec!["///".to_string()];
    }
    lines
        .iter()
        .map(|line| format!("/// {line}").trim_end().to_string())
        .collect()
}

/// A line of a comment that is not reflowed, with a space after its slashes.
fn as_written(line: &str) -> String {
    let line = line.trim_end();
    match line.strip_prefix("///") {
        Some(text) if !text.is_empty() && !text.starts_with([' ', '\t', '/']) => {
            format!("/// {text}")
        }
        _ => line.to_string(),
    }
}

/// The lines of a comment without their slashes and the indentation they
/// share. Tabs in front of a line become spaces.
pub(crate) fn content(comment: &str) -> Vec<String> {
    let lines: Vec<String> = comment
        .lines()
        .map(|line| {
            let line = line.strip_prefix("///").unwrap_or(line);
            let line = line.trim_end_matches(is_space);
            let text = line.trim_start_matches([' ', '\t']);
            let mut indent = 0;
            for c in line[..line.len() - text.len()].chars() {
                indent += if c == '\t' { 4 - indent % 4 } else { 1 };
            }
            " ".repeat(indent) + text
        })
        .collect();
    let shared = lines
        .iter()
        .filter(|line| !line.is_empty())
        .map(|line| indentation(line))
        .min()
        .unwrap_or(0);
    lines
        .iter()
        .map(|line| line.get(shared..).unwrap_or_default().to_string())
        .collect()
}

/// What a comment is made of, in order. What is in an item or a quote comes
/// between its start and its end.
#[derive(Debug, PartialEq, Eq)]
enum Block {
    /// The next block starts a line, after an empty one if so.
    Break(bool),
    /// The next block goes on after a space.
    Space,
    /// Words to wrap, with inline tags and HTML among them.
    Text(String),
    /// The same, on the line of a block tag.
    TagText(String),

    /// The `#`s of a heading, and its text.
    Heading(String, String),
    /// Fenced code: lines that stay as they are.
    Verbatim(Vec<String>),
    /// The same, but only the first line is indented with what is around it.
    Table(Vec<String>),
    /// `-` or `1.`, and whether more than one space follows it.
    ItemStart(String, bool),
    ItemEnd,
    QuoteStart,
    QuoteEnd,
    /// `@param x`, without what comes after it.
    Tag(String),
}

fn indentation(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

/// Adds the blocks that `lines` are to `out`, or returns `None` if there is
/// something among them that is left alone. Block tags are only looked for
/// at the `top`.
fn parse(lines: &[String], out: &mut Vec<Block>, top: bool, depth: usize) -> Option<()> {
    if depth > MAX_DEPTH {
        return None;
    }
    let mut i = 0;
    let mut first = true;
    let mut blank = false;
    while i < lines.len() {
        let line = lines[i].as_str();
        if line.is_empty() {
            blank = true;
            i += 1;
            continue;
        }
        let body = line.trim_start_matches(' ');
        let indent = line.len() - body.len();
        if !std::mem::take(&mut first) {
            // Text goes on in the HTML after it, but not the other way.
            let after = lines[i - 1].trim_start_matches(' ');
            let in_text = heading(after).is_none()
                && !matches!(out.last(), Some(Block::Verbatim(_) | Block::Table(_)));
            let leaves = matches!(out.last(), Some(Block::ItemEnd | Block::QuoteEnd))
                && Marker::of(body).is_none()
                && !interrupts(&lines[i..], top);
            out.push(if !blank && in_text && is_html(line) {
                Block::Space
            } else {
                Block::Break(blank || leaves)
            });
        }
        blank = false;

        // Code that is only indented; and what would be a reference's
        // definition, or a line across the page.
        if indent >= 4 || is_rule(body) || is_definition(body) {
            return None;
        }
        if let Some(fence) = Fence::opening(body) {
            let end = lines[i + 1..].iter().position(|line| fence.closes(line));
            let length = end.map_or(lines.len() - i, |end| end + 2);
            let mut code: Vec<String> = lines[i..i + length]
                .iter()
                .map(|line| line[indentation(line).min(indent)..].to_string())
                .collect();
            let marks = |line: &str| {
                fence
                    .mark
                    .to_string()
                    .repeat(fence_length(line, fence.mark))
            };
            code[0] = marks(&code[0]) + code[0].trim_start_matches(fence.mark).trim_start();
            if end.is_some() {
                let last = code.len() - 1;
                code[last] = marks(&code[last]);
            } else {
                while code.last().is_some_and(String::is_empty) {
                    code.pop();
                }
                code.push(marks(body));
            }
            out.push(Block::Verbatim(code));
            i += length;
        } else if let Some((marks, text)) = heading(body) {
            out.push(Block::Heading(marks.to_string(), text.to_string()));
            i += 1;
        } else if body.starts_with('>') {
            let (inner, length) = quoted(&lines[i..], top);
            // A block tag right after a quote is taken for part of it.
            if lines
                .get(i + length)
                .is_some_and(|next| is_tag(next.trim_start_matches(' ')))
            {
                return None;
            }

            out.push(Block::QuoteStart);
            parse(&inner, out, false, depth + 1)?;
            out.push(Block::QuoteEnd);
            i += length;
        } else if let Some(marker) = Marker::of(body) {
            let (inner, length) = item(&lines[i..], indent, &marker, top)?;
            out.push(Block::ItemStart(marker.text.to_string(), marker.spaces > 1));
            parse(&inner, out, false, depth + 1)?;
            out.push(Block::ItemEnd);
            i += length;
        } else if is_tag(body) {
            // In a list or a quote, `@return` is none.
            if !top {
                return None;
            }
            let end = tag_end(&lines[i + 1..]) + i + 1;
            let (tag, rest) = split_tag(body);
            out.push(Block::Tag(tag.to_string()));
            let mut inner = vec![rest.to_string()];
            inner.extend_from_slice(&lines[i + 1..end]);
            // The text may start on the line after the tag.
            if rest.is_empty()
                && i + 1 < end
                && !lines[i + 1].is_empty()
                && !interrupts(&lines[i + 1..], top)
            {
                inner.remove(0);
            }
            if inner[0].is_empty() {
                inner.remove(0);
                let starts_apart = inner.first().is_some_and(String::is_empty);
                if inner.iter().any(|line| !line.is_empty()) {
                    out.push(Block::Break(starts_apart));
                }
            } else {
                // Not code, or a list, whatever it looks like.
                let first = out.len();
                let length = paragraph(&inner, out, false)?;
                if let Block::Text(text) = &mut out[first] {
                    out[first] = Block::TagText(std::mem::take(text));
                }
                inner.drain(..length);
                if inner.iter().any(|line| !line.is_empty()) {
                    out.push(Block::Break(inner[0].is_empty()));
                }
            }
            // The empty lines in front of the next tag are not part of it.
            while inner.last().is_some_and(String::is_empty) {
                inner.pop();
            }
            parse(&inner, out, false, depth + 1)?;
            // A block tag right after a quote is taken for part of it.
            let is_quote = matches!(out.last(), Some(Block::QuoteEnd));
            if is_quote && end < lines.len() && !lines[end - 1].is_empty() {
                return None;
            }
            i = end;
            blank = lines[end - 1].is_empty();
        } else if starts_table(&lines[i..]) {
            let length = lines[i..]
                .iter()
                .position(|line| ends_table(line))
                .unwrap_or(lines.len() - i);
            let rows = &lines[i..i + length];
            out.push(if is_marked(out) {
                let cut = |line: &String| line[indentation(line).min(indent)..].to_string();
                Block::Verbatim(rows.iter().map(cut).collect())
            } else {
                Block::Table(rows.to_vec())
            });
            i += length;
        } else {
            i += paragraph(&lines[i..], out, top)?;
        }
    }
    Some(())
}

/// Whether what comes after `blocks` is in a list or a quote.
fn is_marked(blocks: &[Block]) -> bool {
    let count = |starts: bool| {
        let marks = blocks.iter().filter(|block| match block {
            Block::ItemStart(..) | Block::QuoteStart => starts,
            Block::ItemEnd | Block::QuoteEnd => !starts,
            _ => false,
        });
        marks.count()
    };
    count(true) > count(false)
}

/// Adds the paragraph that `lines` start with, and returns how many of them
/// it takes.
fn paragraph(lines: &[String], out: &mut Vec<Block>, top: bool) -> Option<usize> {
    let mut text = String::new();
    let mut taken = 0;
    // Within `<pre>` and the like, nothing else is looked for.
    let mut closed = true;
    // HTML goes on to the next empty line, whatever is in it.
    let mut html = is_lone_html(lines[0].trim());
    for (i, line) in lines.iter().enumerate() {
        let body = line.trim_start_matches(' ');
        html |= closed && is_html(line);
        if closed && i > 0 {
            if body.is_empty() || (top && is_tag(body)) {
                break;
            }
            if !html && interrupts(&lines[i..], top) {
                break;
            }
            // The paragraph so far is a heading, or a line across the page
            // ends it.
            if !html && indentation(line) < 4 && (is_rule(body) || is_underline(body)) {
                return None;
            }
            // In a list or a quote, a block tag ends all of that.
            if !top && is_tag(body) {
                return None;
            }
            // `\` at the end of a line breaks it.
            if text.ends_with('\\') && !text.ends_with("\\\\") {
                out.push(Block::Text(std::mem::take(&mut text)));
                out.push(Block::Break(false));
            }
        }
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(if closed { body } else { line });
        taken = i + 1;
        if !closed || line.contains(['<', '{']) {
            let may_close = closed || line.contains(['>', '}']);
            closed = may_close && tokenize(&text, true).is_some();
        }
    }
    if !closed {
        return None;
    }
    out.push(Block::Text(text));
    Some(taken)
}

/// Whether `line` starts HTML that no other block is looked for in: with an
/// element that is a block of its own.
pub(crate) fn is_html(line: &str) -> bool {
    const BLOCKS: &[&str] = &[
        "address",
        "article",
        "aside",
        "base",
        "basefont",
        "blockquote",
        "body",
        "caption",
        "center",
        "col",
        "colgroup",
        "dd",
        "details",
        "dialog",
        "dir",
        "div",
        "dl",
        "dt",
        "fieldset",
        "figcaption",
        "figure",
        "footer",
        "form",
        "frame",
        "frameset",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "head",
        "header",
        "hr",
        "html",
        "iframe",
        "legend",
        "li",
        "link",
        "main",
        "menu",
        "menuitem",
        "nav",
        "noframes",
        "ol",
        "optgroup",
        "option",
        "p",
        "param",
        "search",
        "section",
        "summary",
        "table",
        "tbody",
        "td",
        "tfoot",
        "th",
        "thead",
        "title",
        "tr",
        "track",
        "ul",
    ];
    let body = line.trim_start_matches(' ');
    let Some(tag) = body.strip_prefix('<') else {
        return false;
    };
    let tag = tag.strip_prefix('/').unwrap_or(tag);
    let after = tag.trim_start_matches(|c: char| c.is_ascii_alphanumeric());
    let name = &tag[..tag.len() - after.len()];
    line.len() - body.len() < 4
        && (after.is_empty() || after.starts_with([' ', '\t', '>']) || after.starts_with("/>"))
        && BLOCKS.iter().any(|block| block.eq_ignore_ascii_case(name))
}

/// Whether a line is one tag of HTML and nothing else.
fn is_lone_html(body: &str) -> bool {
    body.strip_prefix('<')
        .and_then(|rest| rest.strip_suffix('>'))
        .is_some_and(|tag| {
            tag.trim_start_matches('/')
                .starts_with(|c: char| c.is_ascii_alphabetic())
                && !tag.contains(['<', '>', ':'])
        })
}

/// Whether what `lines` start with ends the paragraph before it.
fn interrupts(lines: &[String], top: bool) -> bool {
    let line = lines[0].as_str();
    let body = line.trim_start_matches(' ');
    line.len() - body.len() < 4
        && (Fence::opening(body).is_some()
            || heading(body).is_some()
            || body.starts_with('>')
            || Marker::of(body).is_some_and(|marker| marker.interrupts())
            || (top && is_tag(body))
            || starts_table(lines))
}

/// The lines of the quote that `lines` start with, without their `>`, and
/// how many lines it takes.
fn quoted(lines: &[String], top: bool) -> (Vec<String>, usize) {
    let mut inner: Vec<String> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let body = line.trim_start_matches(' ');
        match body.strip_prefix('>') {
            Some(rest) => inner.push(rest.strip_prefix(' ').unwrap_or(rest).to_string()),
            None if continues(&inner, &lines[i..], top) => inner.push(body.to_string()),
            None => return (inner, i),
        }
    }
    (inner, lines.len())
}

/// The lines of the list item that `lines` start with, without its marker
/// and indentation, and how many lines it takes. `None` if it is empty, or
/// starts with indented code.
fn item(
    lines: &[String],
    indent: usize,
    marker: &Marker<'_>,
    top: bool,
) -> Option<(Vec<String>, usize)> {
    if marker.rest.is_empty() || marker.spaces > 4 {
        return None;
    }
    let column = indent + marker.text.len() + marker.spaces;
    let mut inner = vec![marker.rest.to_string()];
    for (i, line) in lines.iter().enumerate().skip(1) {
        if line.is_empty() || indentation(line) >= column {
            inner.push(line.get(column..).unwrap_or_default().to_string());
        } else if continues(&inner, &lines[i..], top) && Marker::of(line.trim()).is_none() {
            inner.push(line.trim_start_matches(' ').to_string());
        } else {
            break;
        }
    }
    while inner.last().is_some_and(String::is_empty) {
        inner.pop();
    }
    let length = inner.len();
    Some((inner, length))
}

/// Whether the text of a quote or an item goes on in `lines`, though they are
/// not marked as part of it.
fn continues(before: &[String], lines: &[String], top: bool) -> bool {
    let paragraph = before
        .rsplit(|line| line.is_empty())
        .next()
        .unwrap_or_default();
    let html = paragraph.iter().any(|line| is_html(line))
        || paragraph
            .first()
            .is_some_and(|line| is_lone_html(line.trim()));
    let previous = before.last();
    !html
        && !lines[0].is_empty()
        && !is_html(&lines[0])
        && !lines[0].trim_start_matches(' ').starts_with("<!--")
        && previous.is_some_and(|line| {
            let body = line.trim_start_matches(' ');
            !body.is_empty() && heading(body).is_none() && Fence::opening(body).is_none()
        })
        && !interrupts(lines, top)
}

/// How many lines come before the next block tag.
fn tag_end(lines: &[String]) -> usize {
    let mut open: Option<Fence> = None;
    let mut in_table = false;

    for (i, line) in lines.iter().enumerate() {
        let body = line.trim_start_matches(' ');
        match &open {
            Some(fence) if fence.closes(line) => open = None,
            Some(_) => {}
            // To a table, any line is one more row.
            None if in_table && !ends_table(line) => {}
            None if is_tag(body) && line.len() - body.len() < 4 => return i,
            None if starts_table(&lines[i..]) => in_table = true,
            None if in_table => {
                in_table = false;
                open = Fence::opening(body);
            }
            None => open = Fence::opening(body),
        }
    }
    lines.len()
}

/// The marker of a list item.
struct Marker<'a> {
    text: &'a str,
    /// How many spaces follow it.
    spaces: usize,
    rest: &'a str,
}

impl Marker<'_> {
    fn of(body: &str) -> Option<Marker<'_>> {
        let digits = body.len() - body.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let length = match body[digits..].chars().next()? {
            '-' | '+' | '*' if digits == 0 => 1,
            '.' | ')' if (1..=9).contains(&digits) => digits + 1,
            _ => return None,
        };
        let (text, after) = body.split_at(length);
        let rest = after.trim_start_matches(is_space);
        let spaces = after.len() - rest.len();
        (spaces > 0 || rest.is_empty()).then_some(Marker { text, spaces, rest })
    }

    /// Whether the item can follow a paragraph with no empty line between
    /// them. Numbers other than 1 are more likely part of the text.
    fn interrupts(&self) -> bool {
        let numbered = self.text.starts_with(|c: char| c.is_ascii_digit());
        !self.rest.is_empty()
            && (!numbered || self.text.trim_end_matches(['.', ')']).parse() == Ok(1))
    }
}

/// The ``` or ~~~ that opens fenced code.
struct Fence {
    mark: char,
    length: usize,
}

/// How many `mark`s are in a line that starts or ends fenced code.
fn fence_length(line: &str, mark: char) -> usize {
    let line = line.trim_start_matches(' ');
    line.len() - line.trim_start_matches(mark).len()
}

impl Fence {
    fn opening(body: &str) -> Option<Fence> {
        let mark = body.chars().next().filter(|c| matches!(c, '`' | '~'))?;
        let info = body.trim_start_matches(mark);
        let length = body.len() - info.len();
        (length >= 3 && !(mark == '`' && info.contains('`'))).then_some(Fence { mark, length })
    }

    fn closes(&self, line: &str) -> bool {
        let body = line.trim_start_matches(' ');
        line.len() - body.len() < 4
            && body.len() >= self.length
            && body.trim_start_matches(self.mark).is_empty()
    }
}

/// The `#`s of a heading, and its text.
fn heading(body: &str) -> Option<(&str, &str)> {
    let text = body.trim_start_matches('#');
    let (marks, text) = body.split_at(body.len() - text.len());
    ((1..=6).contains(&marks.len()) && (text.is_empty() || text.starts_with(is_space)))
        .then(|| (marks, text.trim_matches(is_space)))
}

/// `---`, `* * *` and the like.
fn is_rule(body: &str) -> bool {
    let Some(mark) = body.chars().next().filter(|c| matches!(c, '-' | '*' | '_')) else {
        return false;
    };
    let marks = body.chars().filter(|c| !is_space(*c));
    marks.clone().all(|c| c == mark) && marks.count() >= 3
}

/// The line under a heading that is marked by one.
fn is_underline(body: &str) -> bool {
    body.trim_end_matches('=').is_empty() || body.trim_end_matches('-').is_empty()
}

/// `[name]: https://example.com "Title"`.
fn is_definition(body: &str) -> bool {
    let Some((name, target)) = body
        .strip_prefix('[')
        .and_then(|rest| rest.split_once("]:"))
    else {
        return false;
    };
    let mut parts = target.trim().splitn(2, is_space);
    !name.is_empty()
        && !name.contains(['[', ']'])
        && parts.next().is_some_and(|target| !target.is_empty())
        && parts
            .next()
            .is_none_or(|title| title.trim_start().starts_with(['"', '\'', '(']))
}

fn is_tag(body: &str) -> bool {
    body.strip_prefix('@')
        .is_some_and(|name| name.starts_with(|c: char| c.is_ascii_lowercase()))
}

/// A block tag, which the name of a type parameter is part of, and the text
/// after it.
fn split_tag(body: &str) -> (&str, &str) {
    let mut length = body.find(is_space).unwrap_or(body.len());
    if &body[..length] == "@param" {
        length += super::type_parameter(&body[length..]).map_or(0, str::len);
    }
    let (tag, rest) = body.split_at(length);
    (tag, rest.trim_start_matches(is_space))
}

/// Whether the first line is the head of a table, which the line under it
/// sets off with as many `---`.
fn starts_table(lines: &[String]) -> bool {
    let [head, under, ..] = lines else {
        return false;
    };
    let cells = |line: &str| {
        let line = line.trim();
        let line = line.strip_prefix('|').unwrap_or(line);
        let line = line.strip_suffix('|').unwrap_or(line);
        line.split('|')
            .map(|cell| cell.trim().to_string())
            .collect::<Vec<_>>()
    };
    if !under.contains('|') || !head.contains('|') {
        return false;
    }
    let under = cells(under);
    under.len() == cells(head).len()
        && under.iter().all(|cell| {
            let cell = cell.strip_prefix(':').unwrap_or(cell);
            let cell = cell.strip_suffix(':').unwrap_or(cell);
            !cell.is_empty() && cell.chars().all(|c| c == '-')
        })
}

/// Whether a line after a table is no row of it: it is empty, or starts a
/// block of another kind.
fn ends_table(line: &str) -> bool {
    let body = line.trim_start_matches(' ');
    body.is_empty()
        || line.len() - body.len() < 4
            && (Fence::opening(body).is_some()
                || heading(body).is_some()
                || body.starts_with('>')
                || Marker::of(body).is_some()
                || body.starts_with("<!--")
                || is_html(line))
}

impl Writer {
    fn block(&mut self, block: &Block) {
        // Code goes on the line of the `-` in front of it.
        let opened = std::mem::take(&mut self.opened);

        match block {
            Block::Space => self.request(Gap::Space),
            Block::Break(blank) => self.request(if *blank { Gap::BlankLine } else { Gap::Newline }),
            Block::Text(text) | Block::TagText(text) => {
                let in_line = matches!(block, Block::TagText(_));
                for token in tokenize_after(text, true, in_line).iter().flatten() {
                    self.token(token);
                }
                let last_line = text.lines().last().unwrap_or_default();
                self.after_comment =
                    last_line.starts_with("<!--") && !(in_line && !text.contains('\n'));
            }
            Block::Heading(marks, text) => {
                self.request(Gap::BlankLine);
                self.write(marks, self.indent());
                self.request(Gap::Space);
                self.block(&Block::Text(text.clone()));
                self.request(Gap::BlankLine);
            }
            Block::Verbatim(lines) | Block::Table(lines) => {
                if !opened {
                    self.request(Gap::BlankLine);
                }
                let indent = self.indent();
                for (i, line) in lines.iter().enumerate() {
                    if i == 0 {
                        self.glued = true;
                        self.write(line, indent);
                    } else {
                        self.new_line(if matches!(block, Block::Table(_)) {
                            0
                        } else {
                            indent
                        });
                        self.current.push_str(line);
                    }
                }
                self.request(Gap::BlankLine);
            }
            Block::ItemStart(marker, wide) => {
                // google-java-format keeps a second space if nothing comes
                // before the item.
                let space = if *wide && !self.wrote_anything {
                    "  "
                } else {
                    " "
                };
                let indent = self.indent();
                let is_first = !self.wrote_anything;
                self.request(Gap::Newline);
                self.write(marker, indent);
                self.current.push_str(space);
                self.open(indent + marker.len() + 1, is_first);
            }
            Block::QuoteStart => {
                let indent = self.indent();
                let is_first = !self.wrote_anything;
                self.glued = true;
                self.write(">", indent);
                self.current.push(' ');
                self.quotes.push(indent);
                self.open(indent + 2, is_first);
            }
            Block::ItemEnd | Block::QuoteEnd => {
                // Lists in HTML end with what they are in.
                while self.lists.pop().is_some_and(|level| !level.markdown) {}
                if *block == Block::QuoteEnd {
                    self.quotes.pop();
                }
            }
            Block::Tag(tag) => {
                if std::mem::take(&mut self.after_comment) {
                    self.request(Gap::BlankLine);
                }

                self.token(&super::Token::BlockTag(tag));
                self.request(Gap::Space);
            }
        }
        if matches!(
            block,
            Block::Heading(..) | Block::Verbatim(_) | Block::Table(_)
        ) {
            self.last = Last::Block;
        }
    }

    /// Starts an item or a quote, the lines of which are indented by
    /// `indent`.
    fn open(&mut self, indent: usize, is_first: bool) {
        self.lists.push(ListLevel {
            base: indent,
            in_item: false,
            implicit: false,
            markdown: true,
        });
        self.glued = true;
        // Code that is the first thing in the comment is set apart even so.
        self.opened = !is_first;
    }
}

#[cfg(test)]
mod tests {
    use super::format;

    fn fmt(text: &str) -> String {
        let comment: Vec<String> = text.lines().map(|line| format!("/// {line}")).collect();
        format(&comment.join("\n"), 0, 40)
            .iter()
            .map(|line| {
                line.trim_start_matches('/')
                    .trim_start_matches(' ')
                    .to_string()
                    + "\n"
            })
            .collect()
    }

    #[test]
    fn blocks_are_told_apart() {
        assert_eq!(
            fmt("Some  text\ngoes on.\n# Head\n- one\n  two\n- three"),
            "Some text goes on.\n\n# Head\n\n- one two\n- three\n"
        );
    }

    #[test]
    fn what_is_not_understood_stays() {
        for text in [
            "a  b\n===\n",
            "a  b\n\n    code\n",
            "a  b\n\n---\n",
            "a  {@code b\n",
        ] {
            assert_eq!(fmt(text), text.replace("    code", "code"));
        }
    }

    #[test]
    fn deep_nesting_is_no_problem() {
        let text = ">".repeat(10_000) + " a";
        assert_eq!(fmt(&text), text + "\n");
    }
}
