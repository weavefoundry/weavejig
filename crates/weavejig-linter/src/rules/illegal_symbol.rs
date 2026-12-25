use std::ops::RangeInclusive;

use weavejig_syntax::{TextRange, TextSize};

use super::illegal_token_text::classify;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// Characters that should not be in the code: arrows, emoji and the like in
/// comments, if nothing else is set. A token is reported once, for the first
/// it has. A character written as an escape, `\u2192`, is let be.
pub(crate) struct IllegalSymbol;

static META: RuleMeta = RuleMeta::new(
    "illegal-symbol",
    "comments should not have arrows, emoji and other symbols",
)
.checkstyle("IllegalSymbol")
.opt_in()
.options(&[
    OptionSpec {
        name: "symbol-codes",
        default: OptionDefault::List(&[
            "0x2190-0x27BF",
            "0x1F600-0x1F64F",
            "0x1F680-0x1F6FF",
            "0x1F700-0x10FFFF",
        ]),
        help: "the characters to report, as Unicode code points and ranges of them",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&["comment"]),
        help: "where to look: `comment`, `identifier`, `string-literal`, `char-literal` or `text-block`",
    },
]);

/// A code point in hexadecimal: `0x2192`, `U+2192`, `\u2192` or `2192`.
fn code_point(written: &str) -> Option<u32> {
    let written = written.trim();
    let digits = ["0x", "0X", "U+", "u+", "\\u"]
        .iter()
        .find_map(|prefix| written.strip_prefix(prefix))
        .unwrap_or(written);
    u32::from_str_radix(digits, 16).ok()
}

fn code_points(written: &str) -> Option<RangeInclusive<u32>> {
    let (first, last) = written.split_once('-').unwrap_or((written, written));
    Some(code_point(first)?..=code_point(last)?)
}

impl Rule for IllegalSymbol {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let illegal: Vec<_> = ctx
            .options
            .list("symbol-codes")
            .iter()
            .filter_map(|written| code_points(written))
            .collect();
        let is_illegal = |c: char| illegal.iter().any(|range| range.contains(&u32::from(c)));
        // Most files have none anywhere.
        if !ctx.text.chars().any(is_illegal) {
            return;
        }
        let kinds = ctx.options.list("tokens");
        let mut next = ctx.root.first_token();
        while let Some(token) = next {
            next = token.next_token();
            let Some((kind, _)) = classify(&token) else {
                continue;
            };
            if !kinds.iter().any(|wanted| wanted == kind) {
                continue;
            }
            let Some((at, symbol)) = token.text().char_indices().find(|(_, c)| is_illegal(*c))
            else {
                continue;
            };
            let end = TextSize::try_from(at + symbol.len_utf8()).unwrap_or_default();
            // From the start of the token, as it is that Checkstyle reports.
            let range = TextRange::at(token.text_range().start(), end);
            out.push(Diagnostic::new(
                &META,
                range,
                format!("the symbol `{symbol}` should not be used"),
            ));
        }
    }
}
