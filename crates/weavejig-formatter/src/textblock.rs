//! Text blocks, re-indented as google-java-format does.
//!
//! The compiler strips from a text block the indentation its lines share
//! (JLS §3.10.6), so the block can move left or right without its value
//! changing. google-java-format lines the content and the closing
//! delimiter up with the line the opening delimiter is on, and gives the
//! closing delimiter a line of its own. A block whose lines share no
//! indentation at all is left at the margin, opening delimiter included.

/// A text block's lines, without the indentation they share.
pub(crate) struct TextBlock {
    /// The content lines. An empty line is empty.
    lines: Vec<String>,
    /// Whether the content ends without a line break: the closing delimiter
    /// was written on the last line of the content.
    open_ended: bool,
    /// Whether the lines share no indentation.
    pub(crate) at_margin: bool,
}

/// Whether Java counts `c` as white space when it strips indentation. That
/// is `Character.isWhitespace`, which is far more than a space or a tab:
/// the control characters U+0009 to U+000D and U+001C to U+001F, and every
/// Unicode space or line separator but the three no-break spaces (U+00A0,
/// U+2007 and U+202F).
fn is_white(c: char) -> bool {
    matches!(
        c,
        '\t'..='\r'
            | '\x1C'..=' '
            | '\u{1680}'
            | '\u{2000}'..='\u{2006}'
            | '\u{2008}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{205F}'
            | '\u{3000}'
    )
}

/// Whether `c` may stand between the opening delimiter and the end of its
/// line (JLS §3.10.6), which is a shorter list than [`is_white`].
fn is_delimiter_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\x0C')
}

/// Whether the token writes white space or a line terminator as a Unicode
/// escape, such as ` `. The compiler translates those before it looks
/// at the lines (JLS §3.3), so the indentation it sees is not the one
/// written here.
fn escapes_white(token: &str) -> bool {
    let mut backslashes = 0;
    for (at, c) in token.char_indices() {
        if c != '\\' {
            backslashes = 0;
            continue;
        }
        backslashes += 1;
        // Only a `\` after an even number of others starts an escape.
        if backslashes % 2 == 0 {
            continue;
        }
        let after = &token[at + 1..];
        let digits = after.trim_start_matches('u');
        let escaped = digits
            .get(..4)
            .filter(|hex| digits.len() < after.len() && hex.bytes().all(|b| b.is_ascii_hexdigit()))
            .and_then(|hex| u32::from_str_radix(hex, 16).ok())
            .and_then(char::from_u32);
        if escaped.is_some_and(is_white) {
            return true;
        }
    }
    false
}

impl TextBlock {
    /// Reads a text block token. `None` if it is not laid out as one, or if
    /// its indentation cannot be told from the text, which leaves it as it
    /// is.
    pub(crate) fn parse(token: &str) -> Option<TextBlock> {
        if escapes_white(token) {
            return None;
        }
        let body = token.strip_prefix("\"\"\"")?.strip_suffix("\"\"\"")?;
        let body = body.replace("\r\n", "\n").replace('\r', "\n");
        let (first, content) = body.split_once('\n')?;
        if !first.chars().all(is_delimiter_space) {
            return None;
        }
        let mut lines: Vec<&str> = content.split('\n').collect();
        let last = lines.pop()?;
        let open_ended = !last.chars().all(is_white);
        let blank = |line: &str| line.chars().all(is_white);
        let indent = |line: &str| line.chars().take_while(|c| is_white(*c)).count();
        // The line of the closing delimiter counts even if it is blank.
        let shared = lines
            .iter()
            .filter(|line| !blank(line))
            .map(|line| indent(line))
            .chain(std::iter::once(indent(last)))
            .min()
            .unwrap_or(0);
        let strip = |line: &str| -> String {
            if blank(line) {
                return String::new();
            }
            let start = line
                .char_indices()
                .nth(shared)
                .map_or(line.len(), |(index, _)| index);
            line[start..].trim_end_matches(is_white).to_string()
        };
        let mut stripped: Vec<String> = lines.iter().map(|line| strip(line)).collect();
        if open_ended {
            stripped.push(strip(last));
        }
        Some(TextBlock {
            lines: stripped,
            open_ended,
            at_margin: shared == 0,
        })
    }

    /// The block as it is printed with its lines indented by `indent`
    /// columns. The opening delimiter is not indented: it goes wherever
    /// the caller is on the line.
    pub(crate) fn print(&self, indent: usize) -> String {
        let pad = " ".repeat(indent);
        let mut out = String::from("\"\"\"\n");
        for (i, line) in self.lines.iter().enumerate() {
            if !line.is_empty() {
                out.push_str(&pad);
                out.push_str(line);
            }
            // The closing delimiter moves to a line of its own; a `\` keeps
            // that line break out of the string.
            if self.open_ended && i + 1 == self.lines.len() {
                out.push('\\');
            }
            out.push('\n');
        }
        out.push_str(&pad);
        out.push_str("\"\"\"");
        out
    }

    /// The block's content as the compiler reads it, short of interpreting
    /// escape sequences: what formatting must not change.
    fn value(&self) -> String {
        let mut value = self.lines.join("\n");
        if !self.open_ended {
            value.push('\n');
        }
        // A `\` that ends a line joins it to the next, unless the `\` is
        // itself escaped.
        let mut out = String::with_capacity(value.len());
        let mut backslashes = 0;
        for c in value.chars() {
            if c == '\n' && backslashes % 2 == 1 {
                out.pop();
            } else {
                out.push(c);
            }
            backslashes = if c == '\\' { backslashes + 1 } else { 0 };
        }
        out
    }
}

/// What a text block token says, whatever its indentation: equal for two
/// tokens exactly when the compiler reads the same string from both.
pub(crate) fn fingerprint(token: &str) -> String {
    match TextBlock::parse(token) {
        Some(block) => format!("\"\"\"{}\"\"\"", block.value()),
        None => token.replace("\r\n", "\n").replace('\r', "\n"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reprint(token: &str, indent: usize) -> String {
        TextBlock::parse(token).unwrap().print(indent)
    }

    #[test]
    fn content_moves_with_the_delimiter() {
        let block = "\"\"\"\n          deep\n      shallow\n   \"\"\"";
        assert_eq!(
            reprint(block, 2),
            "\"\"\"\n         deep\n     shallow\n  \"\"\""
        );
        assert!(!TextBlock::parse(block).unwrap().at_margin);
        // Tabs count as one character each, as they do to the compiler.
        assert_eq!(
            reprint("\"\"\"\n\t\ta\n\t\t\tb\n\t\t\"\"\"", 1),
            "\"\"\"\n a\n \tb\n \"\"\""
        );
    }

    #[test]
    fn closing_delimiter_gets_its_own_line() {
        let block = "\"\"\"\n    a\n    b\"\"\"";
        assert_eq!(reprint(block, 0), "\"\"\"\na\nb\\\n\"\"\"");
        assert_eq!(fingerprint(block), fingerprint(&reprint(block, 6)));
    }

    #[test]
    fn blank_lines_and_trailing_spaces() {
        let block = "\"\"\" \n    a  \n\n    b\n    \"\"\"";
        assert_eq!(reprint(block, 2), "\"\"\"\n  a\n\n  b\n  \"\"\"");
        assert_eq!(fingerprint(block), fingerprint(&reprint(block, 2)));
    }

    #[test]
    fn blocks_at_the_margin() {
        assert!(TextBlock::parse("\"\"\"\na\n  \"\"\"").unwrap().at_margin);
        assert!(TextBlock::parse("\"\"\"\n  a\n\"\"\"").unwrap().at_margin);
        assert!(!TextBlock::parse("\"\"\"\n  a\n  \"\"\"").unwrap().at_margin);
    }

    /// The expected strings here are written out by hand, from what the
    /// compiler reads on JDK 21, not derived from this module.
    #[test]
    fn indentation_is_any_java_white_space() {
        // Four em spaces are indentation just as four spaces are.
        let em = "\"\"\"\n        a\n\u{2003}\u{2003}\u{2003}\u{2003}b\n    \"\"\"";
        assert_eq!(reprint(em, 2), "\"\"\"\n      a\n  b\n  \"\"\"");
        assert_eq!(fingerprint(em), "\"\"\"    a\nb\n\"\"\"");
        // So are vertical tabs, and an em space that ends a line goes.
        let tabs = "\"\"\"\n\x0B\x0Ba\u{2003}\n\x0B\x0B\x1Fb\n\x0B\x0B\"\"\"";
        assert_eq!(reprint(tabs, 1), "\"\"\"\n a\n \x1Fb\n \"\"\"");
        assert!(!TextBlock::parse(tabs).unwrap().at_margin);
        // A no-break space is content.
        let hard = "\"\"\"\n  \u{A0}a\n  \u{2007}\n  \"\"\"";
        assert_eq!(reprint(hard, 0), "\"\"\"\n\u{A0}a\n\u{2007}\n\"\"\"");
    }

    #[test]
    fn escaped_white_space_leaves_the_block_alone() {
        // To the compiler the second line is indented by six spaces.
        let block = "\"\"\"\n      a\n\\u0020\\u0020\\u0020\\u0020\\u0020\\u0020b\n      \"\"\"";
        assert!(TextBlock::parse(block).is_none());
        assert!(TextBlock::parse("\"\"\"\n  a\\uu000ab\n  \"\"\"").is_none());
        // Other escapes do not matter, nor does an escaped backslash
        // before a `u`.
        assert!(TextBlock::parse("\"\"\"\n  \\u00e9\\t\\s\n  \"\"\"").is_some());
        assert!(TextBlock::parse("\"\"\"\n  \\\\u0020\n  \"\"\"").is_some());
        assert!(TextBlock::parse("\"\"\"\n  \\\\\\u0020\n  \"\"\"").is_none());
    }

    #[test]
    fn fingerprints_tell_values_apart() {
        let a = "\"\"\"\n  a\n  \"\"\"";
        assert_ne!(fingerprint(a), fingerprint("\"\"\"\n  a\n \"\"\""));
        assert_ne!(fingerprint(a), fingerprint("\"\"\"\n  a\"\"\""));
        assert_ne!(fingerprint(a), fingerprint("\"\"\"\n   a\n  \"\"\""));
        // An escaped backslash before the line break is no continuation.
        assert_ne!(
            fingerprint("\"\"\"\n  a\\\\\n  b\"\"\""),
            fingerprint("\"\"\"\n  a\\\\b\"\"\"")
        );
        assert_eq!(
            fingerprint("\"\"\"\n  a\\\n  b\"\"\""),
            fingerprint("\"\"\"\n  ab\"\"\"")
        );
    }
}
