use weavejig_syntax::{SyntaxKind::*, SyntaxToken};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// A Unicode escape in a string or character literal hides what the
/// character is: write the character itself where the file's encoding
/// allows. The options make room for the cases where an escape is the
/// better choice, such as characters that cannot be seen.
pub(crate) struct AvoidEscapedUnicodeCharacters;

static META: RuleMeta = RuleMeta::new(
    "avoid-escaped-unicode-characters",
    "string and character literals should not use Unicode escapes",
)
.checkstyle("AvoidEscapedUnicodeCharacters")
.opt_in()
.options(&[
    OptionSpec {
        name: "allow-escapes-for-control-characters",
        default: OptionDefault::Bool(false),
        help: "whether a literal may escape control characters",
    },
    OptionSpec {
        name: "allow-by-tail-comment",
        default: OptionDefault::Bool(false),
        help: "whether a literal may use escapes when a comment ends its line, to say what they are",
    },
    OptionSpec {
        name: "allow-if-all-characters-escaped",
        default: OptionDefault::Bool(false),
        help: "whether a literal may use escapes when it is made of nothing else",
    },
    OptionSpec {
        name: "allow-non-printable-escapes",
        default: OptionDefault::Bool(false),
        help: "whether a literal may escape characters that do not print, such as spaces of other widths",
    },
]);

/// The code points Checkstyle takes for control characters, as observed:
/// inclusive ranges.
const CONTROL: [(u32, u32); 12] = [
    (0x0000, 0x001f),
    (0x0080, 0x009f),
    (0x00ad, 0x00ad),
    (0x034f, 0x034f),
    (0x070f, 0x070f),
    (0x180e, 0x180e),
    (0x200b, 0x200f),
    (0x202a, 0x202e),
    (0x2060, 0x2064),
    (0x206a, 0x206f),
    (0xfeff, 0xfeff),
    (0xfff9, 0xfffb),
];

/// The code points Checkstyle takes for characters that do not print, as
/// observed. The list is its own, and is not what Unicode says.
const NON_PRINTABLE: [(u32, u32); 50] = [
    (0x0000, 0x0000),
    (0x0009, 0x0009),
    (0x000b, 0x000c),
    (0x0020, 0x0020),
    (0x007f, 0x007f),
    (0x0085, 0x0085),
    (0x009f, 0x00a0),
    (0x00ad, 0x00ad),
    (0x04f9, 0x04f9),
    (0x05be, 0x05be),
    (0x05d0, 0x05d0),
    (0x05ea, 0x05ea),
    (0x05f3, 0x05f4),
    (0x0600, 0x0600),
    (0x0604, 0x0604),
    (0x061c, 0x061c),
    (0x06dd, 0x06dd),
    (0x06ff, 0x06ff),
    (0x070f, 0x070f),
    (0x0750, 0x0750),
    (0x077f, 0x077f),
    (0x0e00, 0x0e00),
    (0x0e7f, 0x0e7f),
    (0x1680, 0x1680),
    (0x180e, 0x180e),
    (0x1e00, 0x1e00),
    (0x2000, 0x200a),
    (0x200f, 0x200f),
    (0x2025, 0x2025),
    (0x2028, 0x2029),
    (0x202f, 0x202f),
    (0x205f, 0x205f),
    (0x2064, 0x2064),
    (0x2066, 0x206a),
    (0x206f, 0x206f),
    (0x20af, 0x20af),
    (0x2100, 0x2100),
    (0x213a, 0x213a),
    (0x3000, 0x3000),
    (0xd800, 0xd800),
    (0xf8ff, 0xf8ff),
    (0xfb50, 0xfb50),
    (0xfdff, 0xfdff),
    (0xfe70, 0xfe70),
    (0xfeff, 0xfeff),
    (0xff0e, 0xff0e),
    (0xff61, 0xff61),
    (0xffdc, 0xffdc),
    (0xfff9, 0xfffb),
    (0xffff, 0xffff),
];

fn within(ranges: &[(u32, u32)], code: u32) -> bool {
    ranges
        .iter()
        .any(|(from, to)| (*from..=*to).contains(&code))
}

/// What a literal's content is made of.
#[derive(Debug, Default, PartialEq, Eq)]
struct Content {
    /// The code points of its Unicode escapes.
    escapes: Vec<u32>,
    /// Whether it has anything that is not an escape sequence of some kind.
    plain: bool,
}

/// Reads the content of a literal, between its quotes. A backslash that
/// is itself escaped starts nothing.
fn content(text: &str) -> Content {
    let mut found = Content::default();
    let chars: Vec<char> = text.chars().collect();
    let mut at = 0;
    while at < chars.len() {
        if chars[at] != '\\' {
            found.plain = true;
            at += 1;
            continue;
        }
        let mut next = at + 1;
        if chars.get(next) != Some(&'u') {
            // An ordinary escape sequence: the backslash and what follows.
            at += 2;
            continue;
        }
        while chars.get(next) == Some(&'u') {
            next += 1;
        }
        let digits: String = chars[next..].iter().take(4).collect();
        match u32::from_str_radix(&digits, 16) {
            Ok(code) if digits.len() == 4 => {
                found.escapes.push(code);
                at = next + 4;
            }
            _ => {
                found.plain = true;
                at += 1;
            }
        }
    }
    found
}

/// Whether a comment is the last thing on the line `token` ends on.
fn has_tail_comment(token: &SyntaxToken) -> bool {
    let mut comment = false;
    let mut next = token.next_token();
    while let Some(current) = next {
        match current.kind() {
            WHITESPACE if current.text().contains(['\n', '\r']) => break,
            WHITESPACE => {}
            LINE_COMMENT => return true,
            BLOCK_COMMENT => {
                comment = true;
                if current.text().contains(['\n', '\r']) {
                    break;
                }
            }
            _ => comment = false,
        }
        next = current.next_token();
    }
    comment
}

impl Rule for AvoidEscapedUnicodeCharacters {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let text = token.text();
        let inner = match token.kind() {
            STRING_LITERAL | CHAR_LITERAL if text.len() >= 2 => &text[1..text.len() - 1],
            TEXT_BLOCK if text.len() >= 6 => &text[3..text.len() - 3],
            _ => return,
        };
        // Nearly no literal has an escape; do not take those apart.
        if !inner.contains("\\u") {
            return;
        }
        let content = content(inner);
        if content.escapes.is_empty() {
            return;
        }
        let all = |ranges: &[(u32, u32)]| content.escapes.iter().all(|code| within(ranges, *code));
        let allowed = (ctx.options.bool("allow-escapes-for-control-characters") && all(&CONTROL))
            || (ctx.options.bool("allow-non-printable-escapes") && all(&NON_PRINTABLE))
            || (ctx.options.bool("allow-if-all-characters-escaped") && !content.plain)
            || (ctx.options.bool("allow-by-tail-comment") && has_tail_comment(token));
        if !allowed {
            out.push(Diagnostic::new(
                &META,
                token.text_range(),
                "Unicode escape in a literal; write the character itself",
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn escaped(code: &str) -> String {
        format!("{}u{code}", '\\')
    }

    #[test]
    fn reads_escapes() {
        let acute = escaped("00e9");
        assert_eq!(
            content(&acute),
            Content {
                escapes: vec![0xe9],
                plain: false
            }
        );
        // Several `u`s are one escape; text makes the content plain.
        let several = format!("a{}uu0041", '\\');
        assert_eq!(
            content(&several),
            Content {
                escapes: vec![0x41],
                plain: true
            }
        );
        // An escaped backslash before `u` is not a Unicode escape.
        let not = format!("{0}{0}u00e9", '\\');
        assert_eq!(content(&not).escapes, Vec::<u32>::new());
        let newline = format!("{acute}{}n", '\\');
        assert!(!content(&newline).plain);
    }
}
