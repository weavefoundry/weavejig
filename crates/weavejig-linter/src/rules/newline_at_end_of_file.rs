use weavejig_syntax::{TextRange, TextSize};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// A file should end with a line terminator: tools that read lines, and
/// `diff`, treat a last line without one as incomplete.
pub(crate) struct NewlineAtEndOfFile;

static META: RuleMeta = RuleMeta::new(
    "newline-at-end-of-file",
    "files should end with a line terminator",
)
.checkstyle("NewlineAtEndOfFile")
.fixable()
.options(&[OptionSpec {
    name: "line-separator",
    default: OptionDefault::Str("lf-cr-crlf"),
    help: "the terminator the file must end with: `lf`, `cr`, `crlf`, `lf-cr-crlf` (any of them) or `system`",
}]);

impl Rule for NewlineAtEndOfFile {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let text = ctx.text;
        let wanted = ctx.options.str("line-separator");
        let ends_well = match wanted {
            "lf" => text.ends_with('\n') && !text.ends_with("\r\n"),
            "cr" => text.ends_with('\r'),
            "crlf" => text.ends_with("\r\n"),
            // The system's, which is taken to be the line feed.
            "system" => text.ends_with('\n'),
            _ => text.ends_with(['\n', '\r']),
        };
        if text.is_empty() || ends_well {
            return;
        }
        // The terminator asked for; or the file's own, if it has used one.
        let terminator = match wanted {
            "lf" | "system" => "\n",
            "cr" => "\r",
            "crlf" => "\r\n",
            _ if text.contains("\r\n") => "\r\n",
            _ => "\n",
        };
        if text.ends_with(['\n', '\r']) {
            // It ends with another terminator than the one asked for.
            out.push(Diagnostic::new(
                &META,
                TextRange::empty(TextSize::new(0)),
                format!("file does not end with the line terminator `{wanted}`"),
            ));
            return;
        }
        let end = TextSize::try_from(ctx.text.len()).unwrap_or_default();
        // Reported on the first line, as a property of the file.
        out.push(
            Diagnostic::new(
                &META,
                TextRange::empty(TextSize::new(0)),
                "file does not end with a line terminator",
            )
            .with_fix("add a line terminator", vec![Edit::insert(end, terminator)]),
        );
    }
}
