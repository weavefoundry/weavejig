//! Reading Javadoc comments: their lines, their block tags, and the
//! declarations they belong to.
//!
//! A Javadoc comment is a block comment that starts with `/**`. Inside it,
//! each line may start with whitespace and asterisks, which are not part of
//! its text. The text before the first block tag is the description; a
//! block tag is an `@name` at the start of a line's text, and runs to the
//! next block tag or the end of the comment. Inline tags are written
//! `{@name ...}` and may span lines.

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, TextSize, first_token};

/// One line of a Javadoc comment. Offsets are into the comment's text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Line {
    /// Where the physical line starts.
    pub(crate) start: usize,
    /// The first leading asterisk, on lines that have one. The first line
    /// starts with `/**` instead.
    pub(crate) asterisk: Option<usize>,
    /// Where the line's text starts: after `/**` or the leading asterisks.
    pub(crate) content: usize,
    /// Where the line's text ends: before the line terminator, and before
    /// `*/` on the last line.
    pub(crate) end: usize,
}

/// A block tag, such as `@param name description`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BlockTag<'a> {
    /// The name without its `@`.
    pub(crate) name: &'a str,
    /// The offset of the `@` in the comment.
    pub(crate) at: usize,
    /// The index of the line the tag starts on.
    pub(crate) line: usize,
    /// The index of the last line that belongs to the tag.
    pub(crate) last_line: usize,
}

/// A Javadoc comment, taken apart.
#[derive(Debug, Clone)]
pub(crate) struct Javadoc<'a> {
    /// The whole comment, from `/**` to `*/`.
    pub(crate) text: &'a str,
    /// Where the comment starts in the file.
    pub(crate) start: TextSize,
    pub(crate) lines: Vec<Line>,
    pub(crate) tags: Vec<BlockTag<'a>>,
    /// The HTML tags of the comment, outside inline tags, in order.
    pub(crate) html: Vec<HtmlTag>,
    /// The inline tags: from each `{@` to its closing brace.
    pub(crate) inline: Vec<(usize, usize)>,
    /// Whether the comment is too broken to say what its parts are: an
    /// inline tag that is never closed, or HTML that does not add up. See
    /// [`scan_html`].
    pub(crate) malformed: bool,
}

/// An inline tag, such as `{@link Name label}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct InlineTag<'a> {
    /// The name without its `@`.
    pub(crate) name: &'a str,
    /// The offset of its `{` in the comment.
    pub(crate) at: usize,
    /// The offset of its `}`.
    pub(crate) close: usize,
}

impl InlineTag<'_> {
    /// Where what follows the name starts.
    pub(crate) fn content(&self) -> usize {
        self.at + 2 + self.name.len()
    }

    /// Whether what is in the tag is shown as it is, and not read as HTML
    /// or tags.
    pub(crate) fn is_verbatim(&self) -> bool {
        matches!(self.name, "code" | "literal" | "snippet")
    }
}

/// An HTML tag in a Javadoc comment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HtmlTag {
    /// The offset of its `<` in the comment.
    pub(crate) at: usize,
    /// The offset just past its `>`.
    pub(crate) end: usize,
    /// The element's name, in lower case.
    pub(crate) name: String,
    pub(crate) kind: HtmlKind,
    /// For an opening tag, the index of the tag that closes it, and for a
    /// closing tag the index of the one it closes.
    pub(crate) partner: Option<usize>,
}

/// Whether an HTML element never has content, so that its tag opens
/// nothing.
pub(crate) fn is_void_element(name: &str) -> bool {
    matches!(
        name,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HtmlKind {
    Open,
    Close,
    /// `<br/>`.
    SelfClosing,
}

fn size(offset: usize) -> TextSize {
    TextSize::try_from(offset).unwrap_or_default()
}

impl<'a> Javadoc<'a> {
    /// Reads `comment`, which must be a Javadoc comment token.
    pub(crate) fn of(comment: &'a SyntaxToken) -> Javadoc<'a> {
        Javadoc::parse(comment.text(), comment.text_range().start())
    }

    pub(crate) fn parse(text: &'a str, start: TextSize) -> Javadoc<'a> {
        let body_end = if text.len() >= 5 && text.ends_with("*/") {
            text.len() - 2
        } else {
            text.len()
        };
        let mut lines = Vec::new();
        let mut at = 0;
        let mut first = true;
        while at <= body_end {
            let rest = &text[at..body_end];
            let len = rest.find(['\n', '\r']).unwrap_or(rest.len());
            let end = at + len;
            let (asterisk, content) = if first {
                (None, (at + 3).min(end))
            } else {
                let line = &text[at..end];
                let indent = line.len() - line.trim_start().len();
                let stars = line[indent..].len() - line[indent..].trim_start_matches('*').len();
                if stars > 0 {
                    (Some(at + indent), at + indent + stars)
                } else {
                    (None, at)
                }
            };
            lines.push(Line {
                start: at,
                asterisk,
                content,
                end,
            });
            first = false;
            if end >= body_end {
                break;
            }
            // `\r\n` is one terminator.
            at = end
                + if text[end..].starts_with("\r\n") {
                    2
                } else {
                    1
                };
        }

        let (inline, unclosed) = inline_tag_ranges(text);
        let inside_inline = |offset: usize| {
            inline
                .iter()
                .any(|(from, to)| *from < offset && offset < *to)
        };
        let mut tags: Vec<BlockTag<'a>> = Vec::new();
        for (index, line) in lines.iter().enumerate() {
            let content = &text[line.content..line.end];
            let at = line.content + (content.len() - content.trim_start().len());
            let rest = &text[at..line.end];
            let Some(name) = rest.strip_prefix('@') else {
                continue;
            };
            let len = name
                .find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':')))
                .unwrap_or(name.len());
            if len == 0 || !name.starts_with(|c: char| c.is_alphanumeric()) || inside_inline(at) {
                continue;
            }
            if let Some(previous) = tags.last_mut() {
                previous.last_line = index - 1;
            }
            tags.push(BlockTag {
                name: &name[..len],
                at,
                line: index,
                last_line: lines.len() - 1,
            });
        }
        let (html, broken) = scan_html(text, &lines, &tags, &inline);
        Javadoc {
            text,
            start,
            lines,
            tags,
            html,
            inline,
            malformed: unclosed || broken,
        }
    }

    /// Whether `offset` is inside an HTML element: after an opening tag
    /// and before the tag that closes it.
    pub(crate) fn in_element(&self, offset: usize) -> bool {
        self.element_around(offset, |_| true)
    }

    /// Whether `offset` is inside an HTML element whose name `wanted`
    /// accepts.
    pub(crate) fn element_around(&self, offset: usize, wanted: impl Fn(&str) -> bool) -> bool {
        self.html.iter().any(|tag| {
            tag.kind == HtmlKind::Open
                && tag.end <= offset
                && tag
                    .partner
                    .is_some_and(|close| offset <= self.html[close].at)
                && wanted(&tag.name)
        })
    }

    /// Whether what is at `offset` belongs to an HTML element that has a
    /// closing tag: the nearest tag before it that is still open there is
    /// one that gets closed. After `<ul><li>`, text belongs to the `<li>`,
    /// which nothing closes, whether or not `</ul>` follows.
    pub(crate) fn in_closed_element(&self, offset: usize) -> bool {
        let closes_between = |from: usize, to: usize| {
            // An element that was open before `from` and closed before `to`
            // takes the unclosed tags inside it along.
            self.html.iter().any(|outer| {
                outer.kind == HtmlKind::Open
                    && outer.at < from
                    && outer.partner.is_some_and(|close| {
                        let close = self.html[close].at;
                        from < close && close < to
                    })
            })
        };
        for tag in self.html.iter().rev() {
            if tag.kind != HtmlKind::Open || tag.end > offset {
                continue;
            }
            match tag.partner {
                Some(close) if self.html[close].at >= offset => return true,
                Some(_) => {}
                None if is_void_element(&tag.name) || closes_between(tag.at, offset) => {}
                None => return false,
            }
        }
        false
    }

    /// The comment's text from `from` to `to`, without the asterisks that
    /// start its lines: the lines' texts, joined by newlines.
    pub(crate) fn text_between(&self, from: usize, to: usize) -> String {
        let mut text = String::new();
        let mut first = true;
        for line in &self.lines {
            if line.end < from || line.start >= to {
                continue;
            }
            if !first {
                text.push('\n');
            }
            first = false;
            let (start, end) = (line.content.max(from), line.end.min(to));
            if start < end {
                text.push_str(&self.text[start..end]);
            }
        }
        text
    }

    /// Where the description ends: at the first block tag, or at the end
    /// of the comment's text.
    pub(crate) fn description_end(&self) -> usize {
        match self.tags.first() {
            Some(tag) => tag.at,
            None => self.lines.last().map_or(self.text.len(), |line| line.end),
        }
    }

    /// The index of the line `offset` is on.
    pub(crate) fn line_of(&self, offset: usize) -> usize {
        self.lines
            .partition_point(|line| line.start <= offset)
            .saturating_sub(1)
    }

    /// Whether `offset` is inside an inline tag.
    pub(crate) fn in_inline_tag(&self, offset: usize) -> bool {
        self.inline
            .iter()
            .any(|(open, close)| *open < offset && offset <= *close)
    }

    /// The inline tags of the comment in order, with those inside others
    /// but not those in code.
    pub(crate) fn inline_tags(&self) -> Vec<InlineTag<'a>> {
        let mut tags = Vec::new();
        // The last one is next.
        let mut ranges: Vec<(usize, usize)> = self.inline.iter().rev().copied().collect();
        while let Some((at, close)) = ranges.pop() {
            let name = &self.text[at + 2..close];
            let len = name
                .find(|c: char| !c.is_alphanumeric())
                .unwrap_or(name.len());
            let tag = InlineTag {
                name: &name[..len],
                at,
                close,
            };
            if !tag.is_verbatim() {
                let from = tag.content();
                let (inner, _) = inline_tag_ranges(&self.text[from..close]);
                ranges.extend(inner.iter().rev().map(|(a, b)| (from + a, from + b)));
            }
            tags.push(tag);
        }
        tags
    }

    /// The HTML comments, from `<!--` to past `-->`. Inside an inline tag
    /// it is text.
    pub(crate) fn html_comments(&self) -> Vec<(usize, usize)> {
        let mut comments = Vec::new();
        let mut at = 0;
        while let Some(open) = self.text[at..].find("<!--") {
            let open = at + open;
            let inside = self
                .inline
                .iter()
                .find(|(from, to)| (*from..*to).contains(&open));
            at = match inside {
                Some((_, close)) => close + 1,
                None => {
                    let end = self.text[open..]
                        .find("-->")
                        .map_or(self.text.len(), |close| open + close + 3);
                    comments.push((open, end));
                    end
                }
            };
        }
        comments
    }

    /// Where the first text from `at` on is, over line breaks and the
    /// asterisks after them; at most `end`.
    pub(crate) fn skip_space(&self, at: usize, end: usize) -> usize {
        skip_space(self.text, &self.lines, at, end)
    }

    /// Where the first word of the text between two offsets ends. The
    /// parameters of a method belong to a reference, spaces and all, and a
    /// title in quotes is one word.
    pub(crate) fn word_end(&self, from: usize, to: usize) -> usize {
        let start = self.skip_space(from, to);
        let word = &self.text[start..to];
        // What ends the parentheses or quotes the word is in.
        let mut closing = None;
        for (at, c) in word.char_indices() {
            match closing {
                Some(end) if c == end => closing = None,
                Some(_) => {}
                None if c.is_whitespace() || c == '<' && at > 0 => return start + at,
                None if c == '(' => closing = Some(')'),
                None if c == '"' && at == 0 => closing = Some('"'),
                None => {}
            }
        }
        to
    }

    /// Whether a line has nothing on it but its leading asterisk. A line
    /// without one is not an empty line of the comment, whatever is on it.
    pub(crate) fn is_empty_line(&self, line: usize) -> bool {
        let line = self.lines[line];
        line.asterisk.is_some() && self.text[line.content..line.end].trim().is_empty()
    }

    /// The text of a line, without the leading asterisks.
    pub(crate) fn content(&self, line: usize) -> &'a str {
        let line = self.lines[line];
        &self.text[line.content..line.end]
    }

    /// The range in the file of the comment's text from `from` to `to`.
    pub(crate) fn range(&self, from: usize, to: usize) -> TextRange {
        TextRange::new(self.start + size(from), self.start + size(to))
    }

    /// The range in the file of a tag's `@name`.
    pub(crate) fn tag_range(&self, tag: &BlockTag<'_>) -> TextRange {
        self.range(tag.at, tag.at + 1 + tag.name.len())
    }

    /// How many lines the description takes: those before the first tag.
    pub(crate) fn description_lines(&self) -> usize {
        self.tags.first().map_or(self.lines.len(), |tag| tag.line)
    }

    /// What follows a tag's name: the rest of its line and the lines after
    /// it that belong to it, joined by newlines.
    pub(crate) fn tag_body(&self, tag: &BlockTag<'_>) -> String {
        let mut body = String::new();
        for index in tag.line..=tag.last_line {
            let line = self.lines[index];
            let from = if index == tag.line {
                tag.at + 1 + tag.name.len()
            } else {
                line.content
            };
            if index > tag.line {
                body.push('\n');
            }
            body.push_str(&self.text[from.min(line.end)..line.end]);
        }
        body
    }

    /// The first word after a tag's name, as in `@param name` or
    /// `@throws Type`, and whether anything follows it.
    pub(crate) fn tag_argument(&self, tag: &BlockTag<'_>) -> (String, bool) {
        let body = self.tag_body(tag);
        let mut words = body.split_whitespace();
        let argument = words.next().unwrap_or_default().to_string();
        (argument, words.next().is_some())
    }

    /// Whether the comment has the inline tag `{@name ...}` anywhere.
    pub(crate) fn has_inline_tag(&self, name: &str) -> bool {
        has_inline_tag(self.text, name)
    }

    /// The tags named `name`.
    pub(crate) fn tags_named<'s>(
        &'s self,
        name: &'s str,
    ) -> impl Iterator<Item = &'s BlockTag<'a>> {
        self.tags.iter().filter(move |tag| tag.name == name)
    }
}

/// The inline tags of a comment: from each `{@` to its closing brace, and
/// whether one of them is never closed. Braces inside an inline tag nest.
/// An inline tag that is never closed is left out of the ranges, so that it
/// cannot swallow the rest of the comment.
pub(crate) fn inline_tag_ranges(text: &str) -> (Vec<(usize, usize)>, bool) {
    let bytes = text.as_bytes();
    let mut ranges = Vec::new();
    let mut unclosed = false;
    let mut at = 0;
    while let Some(found) = text[at..].find("{@") {
        let open = at + found;
        let mut depth = 0;
        let mut close = None;
        for (offset, byte) in bytes[open..].iter().enumerate() {
            match byte {
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        close = Some(open + offset);
                        break;
                    }
                }
                _ => {}
            }
        }
        match close {
            Some(close) => {
                ranges.push((open, close));
                at = close + 1;
            }
            None => {
                unclosed |= bytes
                    .get(open + 2)
                    .is_some_and(|byte| byte.is_ascii_alphabetic());
                at = open + 2;
            }
        }
    }
    (ranges, unclosed)
}

/// The HTML tags of a comment, and whether its HTML and tags do not add
/// up, so that a tool that reads Javadoc as a tree cannot say what its
/// parts are. Checkstyle gives up on such a comment, and the rules that
/// mirror its checks leave it alone too. What counts, outside inline tags
/// and HTML comments:
///
/// - a `<` followed by a letter that does not turn out to be a tag: there
///   is another `<`, or the end of the comment, before its `>`;
/// - a closing tag with no tag of that name open. The description and each
///   block tag are on their own here: `</p>` in a `@return` tag does not
///   close a `<p>` of the description;
/// - an HTML comment that is never closed, and `<!` that starts none;
/// - a `@see` tag with nothing after it, and an `@` alone at the start of
///   a line.
fn scan_html(
    text: &str,
    lines: &[Line],
    tags: &[BlockTag<'_>],
    inline: &[(usize, usize)],
) -> (Vec<HtmlTag>, bool) {
    let bytes = text.as_bytes();
    let end = lines.last().map_or(text.len(), |line| line.end);
    // A lone `@` where a block tag would start.
    let lone_at = lines.iter().any(|line| {
        let content = text[line.content..line.end].trim_start();
        content == "@" || content.starts_with("@ ") || content.starts_with("@\t")
    });
    let empty_see = tags.iter().any(|tag| {
        tag.name == "see"
            && (tag.line..=tag.last_line).all(|index| {
                let line = lines[index];
                let from = if index == tag.line {
                    tag.at + 1 + tag.name.len()
                } else {
                    line.content
                };
                text[from.min(line.end)..line.end].trim().is_empty()
            })
    });
    let mut broken = lone_at || empty_see;

    let name_len = |name: &str| {
        name.find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | ':' | '_' | '.')))
            .unwrap_or(name.len())
    };
    let mut found: Vec<HtmlTag> = Vec::new();
    // Indexes into `found` of the opening tags of the current section that
    // nothing has closed yet.
    let mut open: Vec<usize> = Vec::new();
    let mut sections = tags.iter().map(|tag| tag.at).peekable();
    let mut at = lines.first().map_or(0, |line| line.content);
    while at < end {
        if sections.peek().is_some_and(|start| *start <= at) {
            sections.next();
            open.clear();
        }
        if let Some((_, close)) = inline.iter().find(|(from, _)| *from == at) {
            at = close + 1;
            continue;
        }
        if bytes[at] != b'<' {
            at += 1;
            continue;
        }
        let rest = &text[at + 1..end];
        if rest.starts_with("!--") {
            match rest.find("-->") {
                Some(close) => at += 1 + close + 3,
                None => {
                    broken = true;
                    break;
                }
            }
        } else if rest.starts_with('!') {
            broken = true;
            at += 1;
        } else if let Some(name) = rest.strip_prefix('/') {
            let len = name_len(name);
            // Whitespace may come before the `>`: `</b >`.
            let close = skip_space(text, lines, at + 2 + len, end);
            if len == 0 || bytes.get(close).filter(|_| close < end) != Some(&b'>') {
                broken = true;
                at += 1;
                continue;
            }
            let name = name[..len].to_ascii_lowercase();
            let index = found.len();
            let partner = open
                .iter()
                .rposition(|opened| found[*opened].name == name)
                .map(|position| open.remove(position));
            match partner {
                Some(opened) => found[opened].partner = Some(index),
                None => broken = true,
            }
            found.push(HtmlTag {
                at,
                end: close + 1,
                name,
                kind: HtmlKind::Close,
                partner,
            });
            at = close + 1;
        } else if rest.starts_with(|c: char| c.is_ascii_alphabetic()) {
            let len = name_len(rest);
            let Some((close, self_closing)) = tag_end(text, lines, at + 1 + len, end) else {
                broken = true;
                at += 1;
                continue;
            };
            if !self_closing {
                open.push(found.len());
            }
            found.push(HtmlTag {
                at,
                end: close,
                name: rest[..len].to_ascii_lowercase(),
                kind: if self_closing {
                    HtmlKind::SelfClosing
                } else {
                    HtmlKind::Open
                },
                partner: None,
            });
            at = close;
        } else {
            at += 1;
        }
    }
    (found, broken)
}

/// Skips whitespace in a comment from `at`, up to `end`. Whitespace includes
/// line breaks, with the asterisks that start the next line.
fn skip_space(text: &str, lines: &[Line], mut at: usize, end: usize) -> usize {
    let bytes = text.as_bytes();
    while at < end {
        match bytes[at] {
            b' ' | b'\t' => at += 1,
            b'\n' | b'\r' => {
                let next = lines.partition_point(|line| line.start <= at);
                match lines.get(next) {
                    Some(line) => at = line.content,
                    None => return end,
                }
            }
            _ => break,
        }
    }
    at
}

/// Reads the rest of an opening HTML tag, from just after its name: the
/// offset past its `>`, and whether it ends in `/>`. `None` if what is
/// there is not attributes: each is a name, alone or with `=` and a value,
/// which is quoted or runs to the next space.
fn tag_end(text: &str, lines: &[Line], from: usize, end: usize) -> Option<(usize, bool)> {
    let bytes = text.as_bytes();
    let skip_space = |at: usize| skip_space(text, lines, at, end);
    let name_char =
        |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b':' | b'.');
    let mut at = from;
    loop {
        at = skip_space(at);
        match *bytes.get(at).filter(|_| at < end)? {
            b'>' => return Some((at + 1, false)),
            b'/' if bytes.get(at + 1) == Some(&b'>') => return Some((at + 2, true)),
            byte if byte.is_ascii_alphabetic() || byte == b'_' => {
                while at < end && name_char(bytes[at]) {
                    at += 1;
                }
                let after = skip_space(at);
                if bytes.get(after).filter(|_| after < end) != Some(&b'=') {
                    continue;
                }
                at = skip_space(after + 1);
                let quote = *bytes.get(at).filter(|_| at < end)?;
                let quoted = matches!(quote, b'"' | b'\'')
                    .then(|| text[at + 1..end].find(quote as char))
                    .flatten();
                match quoted {
                    Some(close) => at += 1 + close + 1,
                    None => {
                        let start = at;
                        while at < end && !matches!(bytes[at], b' ' | b'\t' | b'\n' | b'\r' | b'>')
                        {
                            at += 1;
                        }
                        if at == start {
                            return None;
                        }
                    }
                }
            }
            _ => return None,
        }
    }
}

/// The names of the inline tags of a comment, in order.
pub(crate) fn inline_tags(text: &str) -> Vec<&str> {
    inline_tag_ranges(text)
        .0
        .into_iter()
        .map(|(open, _)| {
            let name = &text[open + 2..];
            let len = name
                .find(|c: char| !c.is_alphanumeric())
                .unwrap_or(name.len());
            &name[..len]
        })
        .collect()
}

/// The declarations a Javadoc comment can document.
pub(crate) fn is_documentable(node: &SyntaxNode) -> bool {
    node.kind().is_type_decl()
        || matches!(
            node.kind(),
            METHOD_DECL
                | CONSTRUCTOR_DECL
                | FIELD_DECL
                | ENUM_CONSTANT
                | PACKAGE_DECL
                | MODULE_DECL
        )
}

/// The Javadoc comments of a file with the declaration each documents, in
/// source order. A comment documents a declaration when only whitespace and
/// other comments are between it and the declaration's first token, and no
/// later Javadoc comment is; anywhere else it documents nothing.
pub(crate) fn comments(root: &SyntaxNode) -> Vec<(SyntaxToken, Option<SyntaxNode>)> {
    let mut found = Vec::new();
    let mut token = root.first_token();
    while let Some(current) = token {
        token = current.next_token();
        if current.kind() == BLOCK_COMMENT && is_javadoc(current.text()) {
            let target = documented(&current);
            found.push((current, target));
        }
    }
    found
}

/// The declaration `comment` documents, if it is where a Javadoc comment
/// belongs.
pub(crate) fn documented(comment: &SyntaxToken) -> Option<SyntaxNode> {
    let mut next = comment.next_sibling_or_token();
    loop {
        match next? {
            weavejig_syntax::NodeOrToken::Token(token) => match token.kind() {
                WHITESPACE | LINE_COMMENT => next = token.next_sibling_or_token(),
                BLOCK_COMMENT if !is_javadoc(token.text()) => next = token.next_sibling_or_token(),
                _ => return None,
            },
            weavejig_syntax::NodeOrToken::Node(node) => {
                // The comment is before the declaration, not inside it.
                let begins = first_token(&node)
                    .is_some_and(|first| first.text_range().start() >= comment.text_range().end());
                return (is_documentable(&node) && begins).then_some(node);
            }
        }
    }
}

/// Whether a block comment is a Javadoc comment. `/**/` is an empty
/// ordinary comment.
pub(crate) fn is_javadoc(comment: &str) -> bool {
    comment.starts_with("/**") && comment.len() > 4
}

/// Whether this is a line of a Javadoc comment in Markdown: `/// text`.
pub(crate) fn is_markdown(token: &SyntaxToken) -> bool {
    token.kind() == LINE_COMMENT && token.text().starts_with("///")
}

/// Whether this is the first of the `///` lines of a comment.
pub(crate) fn starts_markdown(token: &SyntaxToken) -> bool {
    let previous = token
        .prev_token()
        .filter(|before| before.kind() == WHITESPACE && before.text().matches('\n').count() < 2)
        .and_then(|before| before.prev_token());
    is_markdown(token) && !previous.is_some_and(|previous| is_markdown(&previous))
}

/// The text of the `///` lines from `first` on, without the slashes.
pub(crate) fn markdown_text(first: &SyntaxToken) -> String {
    let mut text = String::new();
    let mut next = Some(first.clone());
    while let Some(token) = next {
        if is_markdown(&token) {
            text.push_str(token.text().trim_start_matches('/'));
        } else if token.kind() == WHITESPACE && token.text().matches('\n').count() < 2 {
            text.push('\n');
        } else {
            break;
        }
        next = token.next_token();
    }
    text
}

/// The lines of a Javadoc comment without the comment markers and the
/// leading asterisks.
pub(crate) fn lines(comment: &str) -> Vec<&str> {
    let body = comment
        .strip_prefix("/**")
        .unwrap_or(comment)
        .strip_suffix("*/")
        .unwrap_or(comment);
    body.lines()
        .map(|line| {
            let line = line.trim();
            line.strip_prefix('*').map_or(line, str::trim_start)
        })
        .collect()
}

/// Whether the comment has the block tag `tag` (written with its `@`), at
/// the start of a line.
pub(crate) fn has_block_tag(comment: &str, tag: &str) -> bool {
    lines(comment).iter().any(|line| {
        line.strip_prefix(tag)
            .is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric()))
    })
}

/// Whether the comment has the inline tag `{@name ...}` anywhere. There
/// may be space after the brace.
pub(crate) fn has_inline_tag(comment: &str, name: &str) -> bool {
    let mut rest = comment;
    while let Some(at) = rest.find('{') {
        rest = &rest[at + 1..];
        if let Some(after) = rest
            .trim_start()
            .strip_prefix('@')
            .and_then(|tag| tag.strip_prefix(name))
            && !after.starts_with(|c: char| c.is_alphanumeric())
        {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags() {
        let doc =
            "/**\n * Text {@inheritDoc} more.\n *\n * @deprecated use that\n * @param x y\n */";
        assert!(is_javadoc(doc));
        assert!(!is_javadoc("/**/"));
        assert!(has_block_tag(doc, "@deprecated"));
        assert!(has_block_tag(doc, "@param"));
        assert!(!has_block_tag(doc, "@dep"));
        assert!(!has_block_tag(doc, "@return"));
        assert!(has_inline_tag(doc, "inheritDoc"));
        assert!(!has_inline_tag(doc, "inherit"));
        assert!(!has_inline_tag("/** inheritDoc */", "inheritDoc"));
    }
}
