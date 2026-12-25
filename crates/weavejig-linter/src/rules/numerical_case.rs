use weavejig_syntax::{SyntaxKind::*, SyntaxToken, TextRange, TextSize};

use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// The letters in a number that are not digits are easier to tell from
/// those that are when they are lower case: `0xFF`, `1e10`, `2.5f`. The `L`
/// of a `long` is the exception, since `l` looks like a `1`.
pub(crate) struct NumericalPrefixesInfixesSuffixesCharacterCase;

static META: RuleMeta = RuleMeta::new(
    "numerical-prefixes-infixes-suffixes-character-case",
    "the `0x`, `e` and `f` of numbers should be lower case",
)
.checkstyle("NumericalPrefixesInfixesSuffixesCharacterCase")
.opt_in()
.fixable();

impl Rule for NumericalPrefixesInfixesSuffixesCharacterCase {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !matches!(token.kind(), INT_LITERAL | FLOAT_LITERAL) {
            return;
        }
        let text = token.text();
        let is_hex = text.starts_with("0x") || text.starts_with("0X");
        // The letters that mark the parts of a number. In hexadecimal, `E`
        // is a digit, and so are `D` and `F` before the exponent.
        let mut in_exponent = false;
        let mut capitals = Vec::new();
        for (at, c) in text.char_indices() {
            let (what, marks) = match c {
                'X' | 'B' if at == 1 => ("prefix", true),
                'E' if !is_hex => ("exponent", true),
                'P' => ("exponent", true),
                'F' | 'D' => ("suffix", !is_hex || in_exponent),
                _ => ("", false),
            };
            in_exponent |= matches!(c, 'p' | 'P');
            if marks {
                capitals.push((at, c, what));
            }
        }
        let Some((_, _, what)) = capitals.first() else {
            return;
        };
        let start = token.text_range().start();
        let edits = capitals
            .iter()
            .map(|(at, c, _)| {
                let from = start + TextSize::new(*at as u32);
                Edit::replace(
                    TextRange::at(from, TextSize::new(1)),
                    c.to_ascii_lowercase().to_string(),
                )
            })
            .collect();
        out.push(
            Diagnostic::new(
                &META,
                token.text_range(),
                format!("the {what} of a number should be lower case"),
            )
            .with_fix("use lower case", edits),
        );
    }
}
