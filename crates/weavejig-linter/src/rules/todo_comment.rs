use weavejig_syntax::SyntaxToken;

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// A `TODO:` comment is work that was put off. This rule lists them.
pub(crate) struct TodoComment;

static META: RuleMeta = RuleMeta::new("todo-comment", "comments should not contain `TODO:`")
    .checkstyle("TodoComment")
    .opt_in()
    .options(&[OptionSpec {
        name: "format",
        default: OptionDefault::Regex("TODO:"),
        help: "what a comment must not match",
    }]);

impl Rule for TodoComment {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let mut token: Option<SyntaxToken> = ctx.root.first_token();
        while let Some(current) = token {
            token = current.next_token();
            if !current.kind().is_comment() {
                continue;
            }
            // What the comment says, without its markers, is looked at a
            // line at a time, so that `^` and `$` in the format mean a
            // line's ends. A `//` comment ends with its line break, which
            // leaves an empty line after what it says.
            let text = current.text();
            let ends_line = usize::from(current.text_range().end()) < ctx.text.len();
            let (said, has_break) = match text.strip_prefix("//") {
                Some(said) => (said, ends_line),
                None => (
                    text.strip_prefix("/*")
                        .map_or(text, |said| said.strip_suffix("*/").unwrap_or(said)),
                    false,
                ),
            };
            let matches = |line: &str| {
                ctx.options
                    .matches("format", line.strip_suffix('\r').unwrap_or(line))
            };
            if said.split('\n').any(matches) || (has_break && matches("")) {
                out.push(Diagnostic::new(
                    &META,
                    current.text_range(),
                    "comment matches the to-do format",
                ));
            }
        }
    }
}
