//! A Java formatter whose target is output identical to google-java-format.
//!
//! Formatting runs in three steps: parse the source into a lossless syntax
//! tree, turn the tree into a layout document that says where lines may
//! break ([`format`](mod@format) and [`spacing`]), and print the document
//! within the line width ([`printer`]).
//!
//! Before that, the source text itself is fixed up as google-java-format
//! does: modifier keywords are put in order ([`modifiers`]), unused imports
//! are removed and the rest sorted ([`imports`]), and tokens that do
//! nothing, such as the `;` of an empty statement, are dropped
//! ([`redundant`]).
//!
//! Finally, string literals that run past the line width are split into
//! concatenations of shorter ones ([`strings`]).
//!
//! The result is then checked against the input: formatting may only change
//! whitespace, the order of imports and of modifier keywords, which imports
//! there are (only unused ones may go), how string literals joined by `+`
//! are split, the indentation of text blocks ([`textblock`]), which is not
//! part of their value, and whether the tokens that do nothing are there. If
//! any other token or comment would be added, dropped or changed, [`format`]
//! returns an error instead of the text, so a formatter bug cannot silently
//! damage code.

mod comments;
mod doc;
mod format;
mod imports;
mod javadoc;
mod modifiers;
mod printer;
mod redundant;
mod references;
mod spacing;
mod strings;
mod textblock;
mod verify;
mod width;

use std::borrow::Cow;

use weavejig_syntax::{BYTE_ORDER_MARK, Parse, SyntaxError, TextRange, TextSize, parse};

/// The two styles google-java-format offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Style {
    /// Google Java Style: 2-space blocks, 4-space continuations.
    #[default]
    Google,
    /// Android Open Source Project style: 4-space blocks, 8-space continuations.
    Aosp,
}

impl Style {
    pub(crate) fn block_indent(self) -> u16 {
        match self {
            Style::Google => 2,
            Style::Aosp => 4,
        }
    }

    pub(crate) fn continuation_indent(self) -> u16 {
        self.block_indent() * 2
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FormatOptions {
    pub style: Style,
}

impl FormatOptions {
    /// Both styles wrap at 100 columns.
    pub const LINE_WIDTH: usize = 100;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatError {
    /// The source is not valid Java, so it is left alone.
    Syntax(Vec<SyntaxError>),
    /// The formatter would have changed more than whitespace. This is a bug
    /// in WeaveJig; the message says what differed.
    Internal(String),
}

impl std::fmt::Display for FormatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FormatError::Syntax(errors) => {
                let first = errors
                    .first()
                    .map_or("syntax error", |e| e.message.as_str());
                write!(f, "cannot format invalid Java: {first}")
            }
            FormatError::Internal(what) => {
                write!(
                    f,
                    "internal formatter error ({what}); the file was left unchanged"
                )
            }
        }
    }
}

impl std::error::Error for FormatError {}

/// Formats a Java compilation unit.
pub fn format(text: &str, options: &FormatOptions) -> Result<String, FormatError> {
    let parse = parse(text);
    if !parse.is_ok() {
        return Err(FormatError::Syntax(parse.errors().to_vec()));
    }
    let original = parse.syntax();
    let parse = fix(text, parse);
    if !parse.is_ok() {
        return Err(FormatError::Internal(
            "fixing modifiers, imports or redundant tokens broke the syntax".to_string(),
        ));
    }
    let root = parse.syntax();
    let doc = doc::place_comment_breaks(format::Formatter::new(&root, options).node(&root));
    let formatted = printer::print(&doc, FormatOptions::LINE_WIDTH);
    let formatted = strings::reflow(&formatted, FormatOptions::LINE_WIDTH).unwrap_or(formatted);
    let mut formatted = with_line_separator(&formatted, line_separator(text));
    if text.starts_with(BYTE_ORDER_MARK) {
        formatted.insert(0, BYTE_ORDER_MARK);
    }
    verify::check(text, &original, &formatted).map_err(FormatError::Internal)?;
    Ok(formatted)
}

/// A replacement of part of the source text.
pub(crate) struct Edit {
    pub(crate) range: TextRange,
    pub(crate) text: String,
}

/// Puts modifiers in order, removes unused imports and tokens that do
/// nothing, and then sorts the imports that are left.
fn fix(text: &str, parse: Parse) -> Parse {
    let root = parse.syntax();
    let mut edits = modifiers::reorder(&root);
    edits.extend(imports::remove_unused(text, &root));
    edits.extend(removals(text, redundant::tokens(&root)));
    let (text, parse) = if edits.is_empty() {
        (Cow::Borrowed(text), parse)
    } else {
        let fixed = apply(text, edits);
        let parse = weavejig_syntax::parse(&fixed);
        (Cow::Owned(fixed), parse)
    };
    if !parse.is_ok() {
        return parse;
    }
    match imports::sort(&text, &parse.syntax()) {
        Some(sorted) => weavejig_syntax::parse(&apply(&text, vec![sorted])),
        None => parse,
    }
}

/// The text with edits made, no two of which overlap.
fn apply(text: &str, mut edits: Vec<Edit>) -> String {
    edits.sort_by_key(|edit| edit.range.start());
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for edit in edits {
        let start = usize::from(edit.range.start());
        out.push_str(&text[at..start]);
        out.push_str(&edit.text);
        at = usize::from(edit.range.end());
    }
    out.push_str(&text[at..]);
    out
}

/// The edits that remove the tokens at `ranges`, which are in source order.
fn removals(text: &str, ranges: Vec<TextRange>) -> Vec<Edit> {
    // Tokens with nothing but blanks between them go as one, blanks
    // included: a line that holds only `;;` is then a line that holds
    // nothing else, and `@A()class` loses one piece of text, not two.
    let mut runs: Vec<TextRange> = Vec::new();
    for range in ranges {
        match runs.last_mut() {
            Some(run) if is_blank(&text[usize::from(run.end())..usize::from(range.start())]) => {
                *run = TextRange::new(run.start(), range.end());
            }
            _ => runs.push(range),
        }
    }
    runs.into_iter()
        .map(|run| {
            let range = whole_line(text, run);
            // What stood on either side of the tokens must not become one
            // word: `@Override()public`, `return(x) -> x`.
            let space = range == run && joins_words(text, run);
            Edit {
                range,
                text: if space { " " } else { "" }.to_string(),
            }
        })
        .collect()
}

/// Whether removing `range` would put two characters next to each other
/// that can be part of one name, keyword or number.
fn joins_words(text: &str, range: TextRange) -> bool {
    // Anything that is not ASCII punctuation counts: a space too many is
    // formatted away, a space too few changes the code.
    let word = |c: char| c == '_' || c == '$' || !(c.is_ascii_punctuation() || c.is_whitespace());
    let before = text[..usize::from(range.start())].chars().next_back();
    let after = text[usize::from(range.end())..].chars().next();
    before.is_some_and(word) && after.is_some_and(word)
}

/// Whether `part` is nothing but spaces and tabs.
fn is_blank(part: &str) -> bool {
    part.chars().all(|c| c == ' ' || c == '\t')
}

/// `range`, widened to its whole line with the line break if nothing else is
/// on the line: removing a token must not leave an empty line behind.
fn whole_line(text: &str, range: TextRange) -> TextRange {
    let (start, end) = (usize::from(range.start()), usize::from(range.end()));
    let blank = is_blank;
    let line_start = text[..start].rfind('\n').map_or(0, |newline| newline + 1);
    let Some(line_end) = text[end..].find('\n').map(|newline| end + newline + 1) else {
        return range;
    };
    let rest = text[end..line_end].trim_end_matches(['\n', '\r']);
    if !blank(&text[line_start..start]) || !blank(rest) {
        return range;
    }
    match (TextSize::try_from(line_start), TextSize::try_from(line_end)) {
        (Ok(from), Ok(to)) => TextRange::new(from, to),
        _ => range,
    }
}

/// The line separator to write, which is the first one in `text`, as
/// google-java-format chooses it.
fn line_separator(text: &str) -> &'static str {
    match text.find(['\r', '\n']) {
        Some(i) if text[i..].starts_with("\r\n") => "\r\n",
        Some(i) if text.as_bytes()[i] == b'\r' => "\r",
        _ => "\n",
    }
}

/// `text` with every line terminator replaced by `separator`. This covers
/// the printer's own line breaks and those inside text blocks and comments,
/// so a file never ends up with mixed line endings.
fn with_line_separator(text: &str, separator: &str) -> String {
    if separator == "\n" && !text.contains('\r') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() + text.len() / 32);
    let mut rest = text;
    while let Some(i) = rest.find(['\r', '\n']) {
        out.push_str(&rest[..i]);
        out.push_str(separator);
        let len = if rest[i..].starts_with("\r\n") { 2 } else { 1 };
        rest = &rest[i + len..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removed_tokens_do_not_join_their_neighbours() {
        let options = FormatOptions::default();
        assert_eq!(
            format("@A()class B {}\n", &options).unwrap(),
            "@A\nclass B {}\n"
        );
        assert_eq!(
            format(
                "class A{@Override()public String toString(){return \"\";}}\n",
                &options
            )
            .unwrap(),
            "class A {\n  @Override\n  public String toString() {\n    return \"\";\n  }\n}\n"
        );
        assert_eq!(
            format("class A{F f(){return(x)->x;}int @B( )[]c;}\n", &options).unwrap(),
            "class A {\n  F f() {\n    return x -> x;\n  }\n\n  int @B [] c;\n}\n"
        );
    }

    /// google-java-format moves this block to the margin, which adds six
    /// spaces to both lines of the string. Here it stays as it is.
    #[test]
    fn text_block_with_escaped_indentation_keeps_its_value() {
        let block = "\"\"\"\n      a\n\\u0020\\u0020\\u0020\\u0020\\u0020\\u0020b\n      \"\"\"";
        let formatted = format(
            &format!("class A {{\n  String s = {block};\n}}\n"),
            &FormatOptions::default(),
        )
        .unwrap();
        assert_eq!(
            formatted,
            format!("class A {{\n  String s =\n      {block};\n}}\n")
        );
    }

    #[test]
    fn a_line_of_removed_tokens_leaves_no_blank_line() {
        let options = FormatOptions::default();
        assert_eq!(
            format("class A {\n  int x;\n  ;;\n  ; ;\n  int y;\n}\n", &options).unwrap(),
            "class A {\n  int x;\n  int y;\n}\n"
        );
    }

    #[test]
    fn a_byte_order_mark_stays() {
        assert_eq!(
            format("\u{feff}class A{}", &FormatOptions::default()).unwrap(),
            "\u{feff}class A {}\n"
        );
    }

    #[test]
    fn line_endings_follow_the_input() {
        let options = FormatOptions::default();
        assert_eq!(
            format("class A{int x;}\r\n", &options).unwrap(),
            "class A {\r\n  int x;\r\n}\r\n"
        );
        assert_eq!(
            format("class A{int x;}\r", &options).unwrap(),
            "class A {\r  int x;\r}\r"
        );
        assert_eq!(
            format("class A{int x;}\n", &options).unwrap(),
            "class A {\n  int x;\n}\n"
        );
        // Text blocks and block comments follow the file, too: a CRLF file
        // formats exactly as its LF twin does, with CRLF everywhere, even
        // when a text block inside it used LF.
        let lf = "class A {\n  /* a\n     b */\n  String s = \"\"\"\n      x\n      \"\"\";\n}\n";
        let expected = format(lf, &options).unwrap().replace('\n', "\r\n");
        assert_eq!(
            format(&lf.replace('\n', "\r\n"), &options).unwrap(),
            expected
        );
        let mixed = lf
            .replace('\n', "\r\n")
            .replace("\"\"\"\r\n      x\r\n", "\"\"\"\n      x\n");
        assert_eq!(format(&mixed, &options).unwrap(), expected);
    }
}
