//! The names that a Javadoc comment refers to.
//!
//! An import that only Javadoc uses is kept if one of the comment's
//! references starts with its name: `{@link Name}`, `@see Name#member`, the
//! type after `@throws`, the parameter types of a referenced method, and so
//! on. What matters is what google-java-format takes for a reference, which
//! was observed one kind of tag at a time: not what is inside `{@code ...}`
//! or an HTML comment, nor a reference that is not written right.

use std::collections::HashSet;

use crate::javadoc::{code_span, markdown};

/// Names that no type or member can have.
const KEYWORDS: [&str; 54] = [
    "_",
    "abstract",
    "assert",
    "boolean",
    "break",
    "byte",
    "case",
    "catch",
    "char",
    "class",
    "const",
    "continue",
    "default",
    "do",
    "double",
    "else",
    "enum",
    "extends",
    "false",
    "final",
    "finally",
    "float",
    "for",
    "goto",
    "if",
    "implements",
    "import",
    "instanceof",
    "int",
    "interface",
    "long",
    "native",
    "new",
    "null",
    "package",
    "private",
    "protected",
    "public",
    "return",
    "short",
    "static",
    "strictfp",
    "super",
    "switch",
    "synchronized",
    "this",
    "throw",
    "throws",
    "transient",
    "true",
    "try",
    "void",
    "volatile",
    "while",
];

/// Adds the names that the references in a `/** ... */` comment start with.
pub(crate) fn collect(comment: &str, names: &mut HashSet<String>) {
    let body = comment
        .strip_prefix("/**")
        .and_then(|body| body.strip_suffix("*/"))
        .unwrap_or(comment);
    let lines: Vec<&str> = body
        .lines()
        .map(|line| {
            let line = line.trim_start();
            line.strip_prefix('*').unwrap_or(line).trim_start()
        })
        .collect();
    names.extend(Reader::new(&lines.join("\n")).read());
}

/// Adds the names that the references in a comment of `///` lines start
/// with. Links such as `[Foo#bar(Baz)]`, `[text][Foo]` and `[Foo][]` are
/// references too.
pub(crate) fn collect_markdown(comment: &str, names: &mut HashSet<String>) {
    let text = markdown::content(comment).join("\n");
    let mut reader = Reader::new(&text);
    reader.is_markdown = true;
    reader.labels = text.lines().filter_map(defined_label).collect();
    names.extend(reader.read());
}

/// Whether this is what goes between the parentheses of a Markdown link: an
/// address, and perhaps a title.
fn is_link_target(text: &str) -> bool {
    let text = text.trim();
    text.starts_with('<')
        || text
            .split_once(char::is_whitespace)
            .is_none_or(|(_, title)| title.trim_start().starts_with(['"', '\'', '(']))
}

/// The label that a line like `[label]: address` gives an address.
fn defined_label(line: &str) -> Option<&str> {
    let (label, address) = line.trim_start().strip_prefix('[')?.split_once("]:")?;
    (!address.trim().is_empty()).then_some(label.trim())
}

/// A place in a comment that is being read.
struct Reader<'a> {
    text: &'a str,
    at: usize,
    /// Whether an `@` here would start a block tag.
    starts_line: bool,
    names: Vec<String>,
    is_markdown: bool,
    /// The labels that the comment gives an address to.
    labels: Vec<&'a str>,
    /// Where each `[` that is open is; `None` for the one of an image.
    brackets: Vec<Option<usize>>,
    /// The end of the HTML that this is in, where Markdown has no links.
    html_end: usize,
    /// How far the text of the list item that this is in is indented.
    list_indent: usize,
}

impl<'a> Reader<'a> {
    fn new(text: &'a str) -> Self {
        Reader {
            text,
            at: 0,
            starts_line: true,
            names: Vec::new(),
            is_markdown: false,
            labels: Vec::new(),
            brackets: Vec::new(),
            html_end: 0,
            list_indent: 0,
        }
    }

    fn read(mut self) -> Vec<String> {
        if self.is_markdown {
            self.skip_code_lines();
        }
        while !self.rest().is_empty() {
            self.description();
            self.block_tag();
        }
        self.names
    }

    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn eat(&mut self, expected: &str) -> bool {
        let found = self.rest().starts_with(expected);
        if found {
            self.at += expected.len();
        }
        found
    }

    /// Skips the characters that `matches` accepts and returns them.
    fn take_while(&mut self, matches: impl Fn(char) -> bool) -> &'a str {
        let rest = self.rest();
        let taken = &rest[..rest.find(|c| !matches(c)).unwrap_or(rest.len())];
        self.at += taken.len();
        taken
    }

    fn space(&mut self) {
        self.take_while(char::is_whitespace);
    }

    /// Whether a block tag starts here. Only whitespace may be in front of
    /// it on its line.
    fn at_block_tag(&self) -> bool {
        let line = &self.text[..self.at];
        let before = &line[line.rfind('\n').map_or(0, |at| at + 1)..];
        self.peek() == Some('@') && before.trim().is_empty()
    }

    /// Goes past `end`, or stays here if it does not follow.
    fn skip_past(&mut self, end: &str) -> bool {
        let found = self.rest().find(end);
        if let Some(found) = found {
            self.at += found + end.len();
        }
        found.is_some()
    }

    /// The name of a tag, after its `@`.
    fn tag_name(&mut self) -> Option<&'a str> {
        if !self.peek()?.is_alphabetic() {
            return None;
        }
        Some(self.take_while(|c| c.is_alphanumeric() || matches!(c, '_' | '$' | '.' | '-' | ':')))
    }

    /// Text up to the next block tag.
    fn description(&mut self) {
        while let Some(c) = self.peek() {
            if c == '@' && self.starts_line && !self.rest().starts_with("@@") {
                return;
            }
            self.text_item(c);
        }
    }

    /// Text up to the `}` that ends the inline tag it is in. `false` if
    /// there is none.
    fn content(&mut self) -> bool {
        let mut depth = 0;
        while let Some(c) = self.peek() {
            match c {
                '}' if depth == 0 => {
                    self.at += 1;
                    return true;
                }
                '}' => depth -= 1,
                '{' if !self.rest().starts_with("{@") => depth += 1,
                _ => {}
            }
            self.text_item(c);
        }
        false
    }

    /// Reads past an inline tag, an HTML tag or comment, or the character
    /// `c`, whichever is next.
    fn text_item(&mut self, c: char) {
        if self.is_markdown && self.markdown_item(c) {
            return;
        }
        let start = self.at;
        let names = self.names.len();
        let is_item = match c {
            '{' if self.eat("{@") => self.inline_tag(),
            '<' if self.eat("<!--") => self.skip_past("-->"),
            '<' if self.eat("<![CDATA[") => {
                if !self.skip_past("]]>") {
                    self.at = self.text.len();
                }
                true
            }
            '<' if self
                .rest()
                .get(..9)
                .is_some_and(|start| start.eq_ignore_ascii_case("<!doctype")) =>
            {
                self.skip_past(">")
            }
            '<' => self.html_tag(),
            _ => false,
        };
        if is_item {
            // As in the reference, a line break inside `{@code ...}`, a value
            // or a comment counts as one in front of what follows.
            let item = &self.text[start..self.at];
            self.starts_line = item.contains('\n')
                && !item.starts_with("{@link")
                && !item.starts_with("{@summary")
                && !item.starts_with("{@return")
                && !item.starts_with("{@index");
            return;
        }
        // After an inline tag that is not written right, reading goes on where
        // that shows.
        if self.at == start || c == '<' {
            self.at = start + c.len_utf8();
            self.names.truncate(names);
        }
        self.starts_line =
            self.text[..self.at].ends_with('\n') || self.starts_line && c.is_whitespace();
    }

    /// [`Reader::text_item`] for what only means something in Markdown.
    fn markdown_item(&mut self, c: char) -> bool {
        let start = self.at;
        match c {
            '\n' => {
                self.at += 1;
                self.starts_line = true;
                self.skip_code_lines();
                return true;
            }
            '\\' => {
                self.at += 1;
                self.at += self
                    .peek()
                    .filter(char::is_ascii_punctuation)
                    .map_or(0, char::len_utf8);
            }
            '`' => match code_span(self.rest()) {
                Some(end) => self.at += end,
                None => {
                    self.take_while(|c| c == '`');
                }
            },
            '<' => {
                self.html_end = self.html_end.max(start + self.html_length());
                self.at += 1;
            }
            '[' if start >= self.html_end => {
                let is_image = self.text[..start].ends_with('!');
                self.at += 1;
                self.brackets.push((!is_image).then_some(self.at));
            }
            ']' if start >= self.html_end => {
                self.at += 1;
                if let Some(Some(open)) = self.brackets.pop() {
                    self.link(&self.text[open..start]);
                }
            }
            _ => return false,
        }
        self.starts_line = self.text[start..self.at].contains('\n');
        true
    }

    /// A link in Markdown, after the `]` that ends its `text`.
    fn link(&mut self, text: &str) {
        if let Some(after) = self.rest().strip_prefix('(')
            && let Some((target, _)) = after.split_once(')')
            && is_link_target(target)
        {
            self.at += target.len() + 2;
            return;
        }
        // Of `[text][reference]`, the brackets that follow count.
        let rest = self.rest();
        if rest.starts_with(':') || rest.starts_with('[') && !rest.starts_with("[]") {
            return;
        }
        let target = text.trim();
        let is_name =
            !target.contains(|c: char| c.is_whitespace() || c == '`') || target.contains('(');
        if !is_name || target.replace("\\[", "").contains('[') || self.labels.contains(&target) {
            return;
        }
        if let Some(reference) = Reference::parse(&target.replace('\\', "")) {
            self.names.extend(reference.names);
        }
    }

    /// Goes past the lines of code that start here, at the start of a line:
    /// those between fences, and those that are indented far enough after a
    /// blank line.
    fn skip_code_lines(&mut self) {
        let mut after_blank = self.at == 0 || self.text[..self.at].ends_with("\n\n");
        while !self.rest().is_empty() {
            let line = self.rest().split_inclusive('\n').next().unwrap_or_default();
            let content = line.trim();
            let indent = line.len() - line.trim_start().len();
            let mark = if content.starts_with('~') { '~' } else { '`' };
            let fence = content.len() - content.trim_start_matches(mark).len();
            if content.is_empty() {
                if !after_blank {
                    return;
                }
                self.at += line.len();
            } else if after_blank && indent >= self.list_indent + 4 {
                self.at += line.len();
            } else if fence >= 3 && !content[fence..].contains('`') {
                self.at += line.len();
                for line in self.rest().split_inclusive('\n') {
                    self.at += line.len();
                    let content = line.trim();
                    if content.len() >= fence && content.trim_start_matches(mark).is_empty() {
                        break;
                    }
                }
                after_blank = false;
            } else {
                let digits = content.trim_start_matches(|c: char| c.is_ascii_digit());
                let marker = if content.starts_with(['-', '*', '+']) {
                    1
                } else if digits.len() < content.len() && digits.starts_with(['.', ')']) {
                    content.len() - digits.len() + 1
                } else {
                    0
                };
                if marker > 0 && content[marker..].starts_with(' ') {
                    self.list_indent = indent + marker + 1;
                } else if after_blank && indent < self.list_indent {
                    self.list_indent = 0;
                }
                return;
            }
        }
    }

    /// How long the HTML that starts here is, in which Markdown has no links.
    fn html_length(&self) -> usize {
        let rest = self.rest();
        let through = |end: &str| rest.find(end).map_or(rest.len(), |at| at + end.len());
        if rest.starts_with("<!--") {
            return through("-->");
        }
        if self.starts_line {
            for name in ["pre", "script", "style", "textarea"] {
                if rest[1..].starts_with(name) {
                    return through(&format!("</{name}>"));
                }
            }
            if markdown::is_html(rest.lines().next().unwrap_or_default()) {
                return through("\n\n");
            }
        }
        let mut tag = Reader::new(rest);
        if tag.html_tag() { tag.at } else { 0 }
    }

    /// `<name a="b" c>`. The values may have inline tags in them.
    fn html_tag(&mut self) -> bool {
        self.at += 1;
        if !self.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
            return false;
        }
        self.take_while(|c| c.is_ascii_alphanumeric());
        loop {
            self.space();
            if self.eat(">") || self.eat("/>") {
                return true;
            }
            if !self.peek().is_some_and(char::is_alphabetic) {
                return false;
            }
            self.take_while(|c| c.is_alphanumeric() || c == '-' || c == '_');
            self.space();
            if self.eat("=") {
                self.space();
                match self.peek() {
                    Some(quote @ ('"' | '\'')) => {
                        self.at += 1;
                        if !self.quoted(quote) {
                            return false;
                        }
                    }
                    _ => {
                        self.take_while(|c| {
                            !c.is_whitespace() && !matches!(c, '"' | '\'' | '`' | '=' | '<' | '>')
                        });
                    }
                }
            }
        }
    }

    /// The rest of an attribute's value, up to `quote`.
    fn quoted(&mut self, quote: char) -> bool {
        while let Some(c) = self.peek() {
            if c == quote {
                self.at += 1;
                return true;
            }
            if self.eat("{@") {
                self.inline_tag();
            } else {
                self.at += c.len_utf8();
            }
        }
        false
    }

    /// Text up to the `}` that ends an inline tag, in which nothing but
    /// braces means anything. Without that `}` it is the rest of the
    /// comment.
    fn raw(&mut self) {
        let mut depth = 0;
        for (at, c) in self.rest().char_indices() {
            match c {
                '{' => depth += 1,
                '}' if depth == 0 => {
                    self.at += at + 1;
                    return;
                }
                '}' => depth -= 1,
                _ => {}
            }
        }
        self.at = self.text.len();
    }

    /// An inline tag after its `{@`; `false` if it is not written right.
    fn inline_tag(&mut self) -> bool {
        self.starts_line = false;
        let Some(name) = self.tag_name() else {
            return false;
        };
        let before = self.names.len();
        match name {
            "link" | "linkplain" => {
                let Some(reference) = self.reference() else {
                    return false;
                };
                self.names.extend(reference.names);
                let names = self.names.len();
                if !self.content() {
                    self.names.truncate(names);
                }
            }
            "value" | "inheritDoc" => {
                self.space();
                if name == "value" && self.rest().starts_with(['%', '"']) {
                    if self.eat("\"") {
                        self.skip_past("\"");
                    } else {
                        self.take_while(|c| !c.is_whitespace() && c != '}');
                    }
                    self.space();
                }
                if self.eat("}") {
                    return true;
                }
                let is_value = name == "value";
                let Some(reference) = self.reference() else {
                    return false;
                };
                if !is_value && reference.has_member {
                    return false;
                }
                self.space();
                if self.eat("}") {
                    if reference.has_member == is_value {
                        self.names.extend(reference.names);
                    }
                } else {
                    self.raw();
                }
            }
            "return" | "summary" | "index" => {
                if name == "index" {
                    self.space();
                    if self.eat("\"") {
                        self.until_block_tag(|c| c == '"');
                        if !self.eat("\"") {
                            return false;
                        }
                    } else {
                        self.take_while(|c| !c.is_whitespace() && c != '}');
                    }
                }
                if !self.content() {
                    self.names.truncate(before);
                }
            }
            "snippet" => {
                if !self.snippet() {
                    return false;
                }
            }
            _ => self.raw(),
        }
        true
    }

    /// The attributes and the body of `{@snippet ...}`.
    fn snippet(&mut self) -> bool {
        loop {
            self.space();
            match self.peek() {
                Some('}') => {
                    self.at += 1;
                    return true;
                }
                Some(':') => {
                    self.at += 1;
                    self.take_while(|c| c.is_whitespace() && c != '\n');
                    if self.peek() != Some('\n') {
                        return false;
                    }
                    self.raw();
                    return true;
                }
                Some(c) if c.is_alphabetic() => {}
                _ => return false,
            }
            self.take_while(|c| c.is_alphanumeric() || matches!(c, '-' | '_'));
            self.space();
            if self.eat("=") {
                self.space();
                match self.peek() {
                    Some(quote @ ('"' | '\'')) => {
                        self.at += 1;
                        self.take_while(|c| c != quote);
                        self.at += self.peek().map_or(0, char::len_utf8);
                    }
                    _ => {
                        self.take_while(|c| !c.is_whitespace() && !matches!(c, ':' | '}'));
                    }
                }
            }
        }
    }

    /// Goes to the first character that `ends` accepts, or to the block tag
    /// that comes before it.
    fn until_block_tag(&mut self, mut ends: impl FnMut(char) -> bool) {
        while let Some(c) = self.peek() {
            if self.at_block_tag() || ends(c) {
                break;
            }
            self.at += c.len_utf8();
        }
    }

    /// A reference: everything up to whitespace that is not between
    /// parentheses or angle brackets, or up to a `}`.
    fn reference(&mut self) -> Option<Reference<'a>> {
        self.space();
        let start = self.at;
        let mut depth = 0i32;
        self.until_block_tag(|c| {
            match c {
                '(' | '<' => depth += 1,
                ')' | '>' => depth -= 1,
                _ => {}
            }
            c == '}' || c.is_whitespace() && depth == 0
        });
        Reference::parse(&self.text[start..self.at])
    }

    /// A block tag, up to the text after what it is about. If it is not
    /// written right, all of it is skipped.
    fn block_tag(&mut self) {
        self.starts_line = false;
        if self.eat("@") && self.block_tag_start().is_none() {
            self.until_block_tag(|_| false);
            self.starts_line = true;
        }
    }

    fn block_tag_start(&mut self) -> Option<()> {
        let Some(name) = self.tag_name() else {
            let names = self.names.len();
            self.description();
            self.names.truncate(names);
            return Some(());
        };
        match name {
            "code" | "docRoot" | "index" | "inheritDoc" | "link" | "linkplain" | "literal"
            | "snippet" | "summary" | "systemProperty" | "value" => {
                // Nothing after an inline tag without braces is read.
                self.at = self.text.len();
            }
            "see" => {
                self.space();
                if self.eat("\"") {
                    self.until_block_tag(|c| c == '"');
                    self.eat("\"").then_some(())?;
                    self.space();
                    self.at_block_tag().then_some(())?;
                    self.starts_line = true;
                } else if self.peek() != Some('<') {
                    let reference = self.reference()?;
                    self.names.extend(reference.names);
                }
            }
            "throws" | "exception" | "uses" | "provides" => self.type_name()?,
            "param" => {
                self.space();
                let is_type = self.eat("<");
                self.identifier()?;
                if is_type {
                    self.eat(">").then_some(())?;
                }
            }
            "serialField" => {
                self.space();
                self.identifier()?;
                self.rest().starts_with(char::is_whitespace).then_some(())?;
                self.type_name()?;
            }
            "spec" => {
                self.space();
                self.starts_line = self.at_block_tag();
                if !self.starts_line {
                    self.take_while(|c| !c.is_whitespace());
                }
            }
            _ => {}
        }
        Some(())
    }

    fn identifier(&mut self) -> Option<()> {
        let starts = |c: char| c.is_alphabetic() || c == '_' || c == '$';
        self.rest().starts_with(starts).then(|| {
            self.take_while(|c| c.is_alphanumeric() || c == '_' || c == '$');
        })
    }

    /// A reference to a type, not to a member of one.
    fn type_name(&mut self) -> Option<()> {
        let reference = self.reference().filter(|found| !found.has_member)?;
        self.names.extend(reference.names);
        Some(())
    }
}

/// Reads a reference. Each method returns `None` if what is next is not what
/// it reads.
struct Reference<'a> {
    rest: &'a str,
    /// The names it starts with, and those that the types in it do.
    names: Vec<String>,
    has_member: bool,
}

impl<'a> Reference<'a> {
    fn parse(text: &'a str) -> Option<Self> {
        let mut reference = Reference {
            rest: text,
            names: Vec::new(),
            has_member: false,
        };
        reference.member()?;
        reference.rest.is_empty().then_some(reference)
    }

    fn eat(&mut self, expected: char) -> Option<()> {
        self.rest = self.rest.strip_prefix(expected)?;
        Some(())
    }

    fn word(&mut self) -> Option<&'a str> {
        let rest = self
            .rest
            .trim_start_matches(|c: char| c.is_alphanumeric() || c == '_' || c == '$');
        let name = &self.rest[..self.rest.len() - rest.len()];
        self.rest = rest;
        (!name.is_empty() && !name.starts_with(|c: char| c.is_ascii_digit())).then_some(name)
    }

    fn name(&mut self) -> Option<&'a str> {
        self.word().filter(|name| !KEYWORDS.contains(name))
    }

    fn space(&mut self) {
        self.rest = self.rest.trim_start();
    }

    /// `module/Type#name(Type, Type)`, `Type`, `#name`, `name(Type)` or
    /// `Type##anchor`.
    fn member(&mut self) -> Option<()> {
        if let Some((module, rest)) = self.rest.split_once('/')
            && module
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '$'))
        {
            self.rest = rest;
            if rest.is_empty() {
                return Some(());
            }
        }
        // A method of the class itself needs no `#`.
        let after_word = self
            .rest
            .trim_start_matches(|c: char| c.is_alphanumeric() || c == '_' || c == '$');
        if after_word.starts_with('(') {
            self.has_member = true;
        } else {
            if !self.rest.starts_with('#') {
                self.ty()?;
            }
            if self.eat('#').is_none() {
                return Some(());
            }
            self.has_member = true;
            if self.eat('#').is_some() {
                self.rest = "";
                return Some(());
            }
        }
        self.name()?;
        if self.eat('(').is_none() {
            return Some(());
        }
        self.space();
        if self.eat(')').is_some() {
            return Some(());
        }
        loop {
            self.space();
            self.ty()?;
            self.space();
            if let Some(rest) = self.rest.strip_prefix("...") {
                self.rest = rest;
            }
            self.space();
            // Parameters may have names.
            if !self.rest.starts_with([',', ')']) {
                self.name()?;
                self.space();
            }
            if self.eat(')').is_some() {
                return Some(());
            }
            self.eat(',')?;
        }
    }

    /// `a.b.C<D, ? extends E>[]`
    fn ty(&mut self) -> Option<()> {
        // The first name may also be that of a primitive type.
        let first = self.word()?;
        self.names.push(first.to_string());
        loop {
            if let Some(rest) = self.rest.trim_start().strip_prefix('<') {
                self.rest = rest;
                self.type_arguments()?;
            }
            if self.rest.starts_with("..") || self.eat('.').is_none() {
                break;
            }
            self.name()?;
        }
        while self.rest.trim_start().starts_with('[') {
            self.space();
            self.eat('[')?;
            self.space();
            self.eat(']')?;
        }
        Some(())
    }

    /// `D, ? extends E>`
    fn type_arguments(&mut self) -> Option<()> {
        loop {
            self.space();
            if self.eat('?').is_some() {
                self.space();
                let bound = ["extends ", "super "]
                    .iter()
                    .find_map(|word| self.rest.strip_prefix(word));
                if let Some(rest) = bound {
                    self.rest = rest.trim_start();
                    self.ty()?;
                }
            } else {
                self.ty()?;
            }
            self.space();
            if self.eat('>').is_some() {
                return Some(());
            }
            self.eat(',')?;
        }
    }
}
