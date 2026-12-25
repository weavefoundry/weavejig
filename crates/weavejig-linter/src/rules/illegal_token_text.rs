use weavejig_syntax::{SyntaxKind::*, SyntaxToken};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Flags, Pattern, Rule, RuleMeta};

/// Reports tokens of chosen kinds whose text matches a pattern: string
/// literals with an octal escape, say, or numbers written a certain way.
/// It does nothing until `tokens` and `format` are set.
///
/// A string or character literal is matched with its quotes; a text block
/// and a comment by what is inside them.
pub(crate) struct IllegalTokenText;

static META: RuleMeta = RuleMeta::new(
    "illegal-token-text",
    "tokens of chosen kinds should not match a pattern",
)
.checkstyle("IllegalTokenText")
.opt_in()
.options(&[
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[]),
        help: "the kinds of token to check: `string-literal`, `char-literal`, `text-block`, `int-literal`, `long-literal`, `float-literal`, `double-literal`, `identifier` or `comment`",
    },
    OptionSpec {
        name: "format",
        default: OptionDefault::Regex("^$"),
        help: "what the text of a token must not match",
    },
    OptionSpec {
        name: "ignore-case",
        default: OptionDefault::Bool(false),
        help: "whether upper and lower case are the same to `format`",
    },
    OptionSpec {
        name: "message",
        default: OptionDefault::Str(""),
        help: "what to report, instead of the pattern",
    },
]);

/// What the `tokens` option calls a token, and the text it is matched by.
pub(super) fn classify(token: &SyntaxToken) -> Option<(&'static str, &str)> {
    let text = token.text();
    let ends_with = |suffixes: [char; 2]| text.ends_with(suffixes);
    Some(match token.kind() {
        STRING_LITERAL => ("string-literal", text),
        CHAR_LITERAL => ("char-literal", text),
        TEXT_BLOCK => (
            "text-block",
            text.get(3..text.len().saturating_sub(3)).unwrap_or(text),
        ),
        INT_LITERAL if ends_with(['l', 'L']) => ("long-literal", text),
        INT_LITERAL => ("int-literal", text),
        // A hexadecimal number may end in `f` and be a `double`.
        FLOAT_LITERAL
            if ends_with(['f', 'F']) && !text.starts_with("0x") && !text.starts_with("0X") =>
        {
            ("float-literal", text)
        }
        FLOAT_LITERAL => ("double-literal", text),
        IDENT => ("identifier", text),
        LINE_COMMENT => ("comment", text.get(2..).unwrap_or(text)),
        BLOCK_COMMENT => (
            "comment",
            text.get(2..text.len().saturating_sub(2)).unwrap_or(text),
        ),
        _ => return None,
    })
}

impl Rule for IllegalTokenText {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let kinds = ctx.options.list("tokens");
        let Some(format) = ctx.options.regex("format").filter(|_| !kinds.is_empty()) else {
            return;
        };
        let insensitive;
        let format = if ctx.options.bool("ignore-case") {
            match Pattern::with_flags(
                format.as_str(),
                Flags {
                    ignore_case: true,
                    ..Flags::default()
                },
            ) {
                Ok(regex) => {
                    insensitive = regex;
                    &insensitive
                }
                Err(_) => format,
            }
        } else {
            format
        };
        let message = ctx.options.str("message");
        let mut token = ctx.root.first_token();
        while let Some(current) = token {
            token = current.next_token();
            let Some((kind, text)) = classify(&current) else {
                continue;
            };
            if kinds.iter().any(|wanted| wanted.trim() == kind) && format.is_match(text) {
                let message = if message.is_empty() {
                    format!(
                        "token text matches the illegal pattern `{}`",
                        format.as_str()
                    )
                } else {
                    message.to_string()
                };
                out.push(Diagnostic::new(&META, current.text_range(), message));
            }
        }
    }
}
