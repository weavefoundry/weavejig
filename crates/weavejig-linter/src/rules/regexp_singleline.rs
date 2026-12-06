//! House rules written as regular expressions.

use weavejig_syntax::{TextRange, TextSize};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Flags, Pattern, Rule, RuleMeta};

/// The default `format`, which no line can match.
const NEVER: &str = "$.";

const fn options(ignore_comments: bool) -> [OptionSpec; 6] {
    [
        OptionSpec {
            name: "format",
            default: OptionDefault::Regex(NEVER),
            help: "what a line must not match",
        },
        OptionSpec {
            name: "message",
            default: OptionDefault::Str(""),
            help: "what to say about a line that matches",
        },
        OptionSpec {
            name: "ignore-case",
            default: OptionDefault::Bool(false),
            help: "whether upper and lower case are the same to `format`",
        },
        OptionSpec {
            name: "maximum",
            default: OptionDefault::Int(0),
            help: "how many lines of a file may match before the rest are reported",
        },
        OptionSpec {
            name: "minimum",
            default: OptionDefault::Int(0),
            help: "how many lines of a file must match, at least",
        },
        OptionSpec {
            name: "ignore-comments",
            default: OptionDefault::Bool(ignore_comments),
            help: "whether a match inside a comment does not count",
        },
    ]
}

/// The ranges of the file's comments.
pub(super) fn comment_ranges(ctx: &Context<'_>) -> Vec<TextRange> {
    let mut ranges = Vec::new();
    let mut token = ctx.root.first_token();
    while let Some(current) = token {
        if current.kind().is_comment() {
            ranges.push(current.text_range());
        }
        token = current.next_token();
    }
    ranges
}

/// Reports the lines that match the rule's `format`. With `comments`, a
/// match that touches one of them does not count.
fn check(
    meta: &'static RuleMeta,
    ctx: &Context<'_>,
    comments: Option<&[TextRange]>,
    out: &mut Vec<Diagnostic>,
) {
    let Some(format) = ctx.options.regex("format") else {
        return;
    };
    // The default cannot match, so there is nothing to look for.
    if format.as_str() == NEVER {
        return;
    }
    let insensitive: Pattern;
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
    let message = match ctx.options.str("message") {
        "" => format!("line matches the forbidden pattern `{}`", format.as_str()),
        message => message.to_string(),
    };
    let size = |offset: usize| TextSize::try_from(offset).unwrap_or_default();
    let maximum = ctx.options.int("maximum");
    let mut matches = 0;
    for line in 1..=ctx.line_count() {
        let range = ctx.line_range(line);
        let found = format.find_all(&ctx.text[range]).into_iter().find(|found| {
            let at = TextRange::new(
                range.start() + size(found.start),
                range.start() + size(found.end),
            );
            comments.is_none_or(|comments| {
                !comments
                    .iter()
                    .any(|comment| comment.start() < at.end() && at.start() < comment.end())
            })
        });
        let Some(found) = found else {
            continue;
        };
        matches += 1;
        if matches > maximum {
            let start = range.start() + size(found.start);
            out.push(Diagnostic::new(
                meta,
                TextRange::at(start, size(found.len())),
                message.clone(),
            ));
        }
    }
    let minimum = ctx.options.int("minimum");
    if matches < minimum {
        out.push(Diagnostic::new(
            meta,
            TextRange::empty(TextSize::new(0)),
            format!(
                "the file should have at least {minimum} lines that match `{}`",
                format.as_str()
            ),
        ));
    }
}

/// A house rule written as a regular expression: every line that matches
/// `format` is reported. Use it for what has no rule of its own, such as
/// trailing spaces (`\s+$`) or a forbidden call (`System\.out\.println`).
///
/// With the default `format`, which matches nothing, the rule does nothing.
pub(crate) struct RegexpSingleline;

static OPTIONS: [OptionSpec; 6] = options(false);
static META: RuleMeta = RuleMeta::new(
    "regexp-singleline",
    "lines should not match the configured pattern",
)
.checkstyle("RegexpSingleline")
.options(&OPTIONS);

impl Rule for RegexpSingleline {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let comments = ctx
            .options
            .bool("ignore-comments")
            .then(|| comment_ranges(ctx));
        check(&META, ctx, comments.as_deref(), out);
    }
}

/// The same for Java in particular: it can tell code from comments, so
/// that with `ignore-comments` a forbidden call may still be written about.
pub(crate) struct RegexpSinglelineJava;

static JAVA_OPTIONS: [OptionSpec; 6] = options(false);
static JAVA_META: RuleMeta = RuleMeta::new(
    "regexp-singleline-java",
    "lines of code should not match the configured pattern",
)
.checkstyle("RegexpSinglelineJava")
.options(&JAVA_OPTIONS);

impl Rule for RegexpSinglelineJava {
    fn meta(&self) -> &'static RuleMeta {
        &JAVA_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let comments = ctx
            .options
            .bool("ignore-comments")
            .then(|| comment_ranges(ctx));
        check(&JAVA_META, ctx, comments.as_deref(), out);
    }
}
