//! Comments at the end of lines of code.

use weavejig_syntax::{SyntaxKind::*, SyntaxToken};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// A comment after code on its line is hard to keep lined up and easy to
/// let go stale; one on a line of its own, above the code, is neither.
/// A comment may follow what `format` allows before it: by default,
/// closing braces and parentheses, as in `} // end of loop`.
pub(crate) struct TrailingComment;

static META: RuleMeta = RuleMeta::new(
    "trailing-comment",
    "comments should not follow code on its line",
)
.checkstyle("TrailingComment")
.opt_in()
.options(&[
    OptionSpec {
        name: "format",
        default: OptionDefault::Regex(r"^[\s});]*$"),
        help: "what may come before a comment on its line",
    },
    OptionSpec {
        name: "legal-comment",
        default: OptionDefault::Regex(""),
        help: "the text of comments that may follow code; comments of several lines are not looked at",
    },
]);

impl TrailingComment {
    fn check(token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let text = token.text();
        let start = usize::from(token.text_range().start());
        let end = usize::from(token.text_range().end());
        let line_start = ctx.text[..start].rfind(['\n', '\r']).map_or(0, |at| at + 1);
        let before = &ctx.text[line_start..start];
        let line_comment = token.kind() == LINE_COMMENT;
        let several_lines = text.contains(['\n', '\r']);
        // A comment in the middle of a line is not at its end.
        if !line_comment && !several_lines {
            let rest = &ctx.text[end..];
            let rest = &rest[..rest.find(['\n', '\r']).unwrap_or(rest.len())];
            if !rest.trim().is_empty() {
                return;
            }
        }
        if ctx.options.matches("format", before) {
            return;
        }
        let said = if line_comment {
            &text[2..]
        } else {
            text.strip_prefix("/*")
                .and_then(|inner| inner.strip_suffix("*/"))
                .unwrap_or(text)
        };
        let legal = ctx
            .options
            .regex("legal-comment")
            .filter(|pattern| !pattern.as_str().is_empty());
        if !several_lines && legal.is_some_and(|legal| legal.is_match(said)) {
            return;
        }
        out.push(Diagnostic::new(
            &META,
            token.text_range(),
            "this comment follows code on its line: put it on a line of its own",
        ));
    }
}

impl Rule for TrailingComment {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let comments = ctx
            .root
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .filter(|token| token.kind().is_comment());
        for token in comments {
            Self::check(&token, ctx, out);
        }
    }
}
