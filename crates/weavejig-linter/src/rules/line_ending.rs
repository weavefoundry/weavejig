use weavejig_syntax::{TextRange, TextSize};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// Lines that end in another way than the project's do, which editors hide
/// and `diff` shows.
pub(crate) struct LineEnding;

static META: RuleMeta = RuleMeta::new("line-ending", "lines should all end the same way")
    .checkstyle("LineEnding")
    .opt_in()
    .fixable()
    .options(&[OptionSpec {
        name: "line-ending",
        default: OptionDefault::Str("lf"),
        help: "what lines should end with: `lf`, `crlf` or `cr`",
    }]);

impl Rule for LineEnding {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let wanted = match ctx.options.str("line-ending") {
            "crlf" => "\r\n",
            "cr" => "\r",
            _ => "\n",
        };
        let name = |ending: &str| match ending {
            "\r\n" => "CRLF",
            "\r" => "CR",
            _ => "LF",
        };
        for (at, _) in ctx.text.match_indices(['\n', '\r']) {
            let rest = &ctx.text[at..];
            let ending = if rest.starts_with("\r\n") {
                "\r\n"
            } else if rest.starts_with('\n') && ctx.text[..at].ends_with('\r') {
                // The second half of a `\r\n`.
                continue;
            } else {
                &rest[..1]
            };
            if ending == wanted {
                continue;
            }
            let start = TextSize::try_from(at).unwrap_or_default();
            let range = TextRange::at(start, TextSize::of(ending));
            out.push(
                Diagnostic::new(
                    &META,
                    range,
                    format!(
                        "the line ends with {} and not with {}",
                        name(ending),
                        name(wanted)
                    ),
                )
                .with_fix(
                    format!("end the line with {}", name(wanted)),
                    vec![Edit::replace(range, wanted)],
                ),
            );
        }
    }
}
