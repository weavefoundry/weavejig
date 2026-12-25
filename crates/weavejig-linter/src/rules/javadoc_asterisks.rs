//! Rules about how comments are laid out: the asterisks that start their
//! lines, and where their text begins.

use weavejig_syntax::{SyntaxKind::*, SyntaxToken, TextRange, TextSize};

use crate::javadoc;
use crate::layout::line_break;
use crate::options::{OptionDefault, OptionSpec};
use crate::rules::util::expanded_width;
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// Columns are counted with tabs eight wide, as Checkstyle counts them.
const TAB_WIDTH: usize = 8;

/// The text of the file before `comment` on its line.
fn before_on_line<'a>(ctx: &Context<'a>, comment: &SyntaxToken) -> &'a str {
    let start = usize::from(comment.text_range().start());
    let line_start = ctx.text[..start].rfind(['\n', '\r']).map_or(0, |at| at + 1);
    &ctx.text[line_start..start]
}

// --- Lines without an asterisk -----------------------------------------------------

/// Every line of a Javadoc comment after the first starts with an
/// asterisk, lined up under the first one of `/**`.
pub(crate) struct JavadocMissingLeadingAsterisk;

static MISSING_META: RuleMeta = RuleMeta::new(
    "javadoc-missing-leading-asterisk",
    "each line of a Javadoc comment should start with an asterisk",
)
.checkstyle("JavadocMissingLeadingAsterisk")
.opt_in()
.fixable();

impl Rule for JavadocMissingLeadingAsterisk {
    fn meta(&self) -> &'static RuleMeta {
        &MISSING_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for (comment, _) in ctx.documenting() {
            let doc = ctx.javadoc(comment);
            if doc.malformed {
                continue;
            }
            let before = before_on_line(ctx, comment);
            // The asterisks go one column right of where `/**` starts.
            let indent = before.trim().is_empty().then(|| format!("{before} *"));
            for (index, line) in doc.lines.iter().enumerate().skip(1) {
                let content = &doc.text[line.content..line.end];
                // The last line may be nothing but the closing `*/`.
                let closing = index + 1 == doc.lines.len() && content.trim().is_empty();
                if line.asterisk.is_some() || closing {
                    continue;
                }
                let text = content.trim_start();
                let at = line.content + (content.len() - text.len());
                let mut diagnostic = Diagnostic::new(
                    &MISSING_META,
                    doc.range(at, line.end.max(at)),
                    "this line of the Javadoc comment should start with an asterisk",
                );
                if let Some(indent) = &indent {
                    let replacement = if text.is_empty() {
                        indent.clone()
                    } else {
                        format!("{indent} ")
                    };
                    diagnostic = diagnostic.with_fix(
                        "start the line with an asterisk",
                        vec![Edit::replace(doc.range(line.start, at), replacement)],
                    );
                }
                out.push(diagnostic);
            }
        }
    }
}

// --- Asterisks out of line -----------------------------------------------------------

/// The asterisks that start the lines of a Javadoc comment are lined up
/// under the first asterisk of `/**`, and so is the one of the closing
/// `*/` when it is on a line of its own.
pub(crate) struct JavadocLeadingAsteriskAlign;

static ALIGN_META: RuleMeta = RuleMeta::new(
    "javadoc-leading-asterisk-align",
    "the asterisks that start the lines of a Javadoc comment should be lined up",
)
.checkstyle("JavadocLeadingAsteriskAlign")
.opt_in()
.options(&[OptionSpec {
    name: "indentation",
    default: OptionDefault::Int(1),
    help: "how many columns to the right of the `/` of `/**` the asterisks stand (negative: to the left)",
}]);

impl Rule for JavadocLeadingAsteriskAlign {
    fn meta(&self) -> &'static RuleMeta {
        &ALIGN_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for (comment, _) in ctx.documenting() {
            let doc = ctx.javadoc(comment);
            if doc.malformed || doc.lines.len() < 2 {
                continue;
            }
            let slash = expanded_width(before_on_line(ctx, comment), TAB_WIDTH);
            let expected = i64::try_from(slash)
                .unwrap_or(i64::MAX)
                .saturating_add(ctx.options.int("indentation"));
            // An asterisk inside an HTML comment is text of that comment,
            // not the start of a line.
            let mut commented = false;
            for (index, line) in doc.lines.iter().enumerate() {
                let inside = commented;
                let mut rest = &doc.text[line.start..line.end];
                loop {
                    let mark = if commented { "-->" } else { "<!--" };
                    let Some(at) = rest.find(mark) else { break };
                    commented = !commented;
                    rest = &rest[at + mark.len()..];
                }
                if index == 0 || inside {
                    continue;
                }
                // The asterisk of a closing `*/` that is alone on the last
                // line is not one of the line's own.
                let closing = index + 1 == doc.lines.len()
                    && line.asterisk.is_none()
                    && doc.text[line.start..line.end].trim().is_empty()
                    && doc.text[line.end..].starts_with("*/");
                let asterisk = match line.asterisk {
                    Some(asterisk) => asterisk,
                    None if closing => line.end,
                    None => continue,
                };
                let column = expanded_width(&doc.text[line.start..asterisk], TAB_WIDTH);
                if i64::try_from(column).unwrap_or(i64::MAX) != expected {
                    out.push(Diagnostic::new(
                        &ALIGN_META,
                        doc.range(asterisk, asterisk + 1),
                        if ctx.options.int("indentation") == 1 {
                            "this asterisk should be lined up under the first asterisk of `/**`"
                        } else {
                            "this asterisk is not at the column the `indentation` option asks for"
                        },
                    ));
                }
            }
        }
    }
}

// --- A space after the asterisk --------------------------------------------------------

/// The text of a Javadoc line is separated from the asterisk before it:
/// ` * text`, not ` *text`, and `/** text`, not `/**text`.
pub(crate) struct JavadocMissingWhitespaceAfterAsterisk;

static WHITESPACE_META: RuleMeta = RuleMeta::new(
    "javadoc-missing-whitespace-after-asterisk",
    "the asterisk that starts a Javadoc line should be followed by a space",
)
.checkstyle("JavadocMissingWhitespaceAfterAsterisk")
.opt_in()
.fixable();

impl Rule for JavadocMissingWhitespaceAfterAsterisk {
    fn meta(&self) -> &'static RuleMeta {
        &WHITESPACE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for (comment, _) in ctx.documenting() {
            let doc = ctx.javadoc(comment);
            if doc.malformed {
                continue;
            }
            for (index, line) in doc.lines.iter().enumerate() {
                // Just past `/**`, or past the first asterisk of the line.
                let after = match (index, line.asterisk) {
                    (0, _) => 3,
                    (_, Some(asterisk)) => asterisk + 1,
                    (_, None) => continue,
                };
                let separated = doc.text[after..]
                    .chars()
                    .next()
                    .is_none_or(|c| c.is_whitespace() || matches!(c, '*' | '/'));
                if !separated {
                    out.push(
                        Diagnostic::new(
                            &WHITESPACE_META,
                            doc.range(after - 1, after),
                            "the asterisk should be followed by a space",
                        )
                        .with_fix(
                            "add a space",
                            vec![Edit::insert(doc.range(after, after).start(), " ")],
                        ),
                    );
                }
            }
        }
    }
}

// --- Where the text starts -----------------------------------------------------------

/// The text of a Javadoc comment that takes several lines starts on the
/// second line, after `/**` on a line of its own. The `location` option
/// can ask for the first line instead.
pub(crate) struct JavadocContentLocation;

static LOCATION_META: RuleMeta = RuleMeta::new(
    "javadoc-content-location",
    "the text of a multi-line Javadoc comment should start on its second line",
)
.checkstyle("JavadocContentLocation")
.opt_in()
.options(&[OptionSpec {
    name: "location",
    default: OptionDefault::Str("second-line"),
    help: "where the text starts: `second-line` or `first-line`",
}]);

impl Rule for JavadocContentLocation {
    fn meta(&self) -> &'static RuleMeta {
        &LOCATION_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let first_line = ctx
            .options
            .str("location")
            .eq_ignore_ascii_case("first-line");
        for (comment, _) in ctx.documenting() {
            let doc = ctx.javadoc(comment);
            // This check reads the comment's text and no more, so a
            // comment Checkstyle cannot parse is checked like any other.
            if doc.lines.len() < 2 {
                continue;
            }
            // More asterisks after `/**` are not text.
            let starts = (0..doc.lines.len()).find(|index| {
                !doc.content(*index)
                    .trim_start_matches('*')
                    .trim()
                    .is_empty()
            });
            let Some(starts) = starts else {
                continue;
            };
            let message = match (first_line, starts) {
                (true, 0) | (false, 1) => continue,
                (true, _) => "the text of the Javadoc comment should start on the line of `/**`",
                (false, _) => {
                    "the text of the Javadoc comment should start on the line after `/**`"
                }
            };
            out.push(Diagnostic::new(&LOCATION_META, doc.range(0, 3), message));
        }
    }
}

// --- Ordinary block comments -----------------------------------------------------------

/// A block comment that takes several lines has an asterisk at the start
/// of each of them, as a Javadoc comment does. A closing `*/` on a line of
/// its own needs none.
pub(crate) struct MultilineCommentLeadingAsteriskPresence;

static BLOCK_META: RuleMeta = RuleMeta::new(
    "multiline-comment-leading-asterisk-presence",
    "each line of a multi-line block comment should start with an asterisk",
)
.checkstyle("MultilineCommentLeadingAsteriskPresence")
.opt_in();

impl Rule for MultilineCommentLeadingAsteriskPresence {
    fn meta(&self) -> &'static RuleMeta {
        &BLOCK_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !ctx.text.contains("/*") {
            return;
        }
        // Javadoc comments that document something have a rule of their own.
        let documenting: Vec<TextSize> = ctx
            .documenting()
            .map(|(comment, _)| comment.text_range().start())
            .collect();
        let mut token = ctx.root.first_token();
        while let Some(current) = token {
            token = current.next_token();
            let start = current.text_range().start();
            if current.kind() != BLOCK_COMMENT
                || (javadoc::is_javadoc(current.text()) && documenting.contains(&start))
            {
                continue;
            }
            let text = current.text();
            let body = text.strip_suffix("*/").unwrap_or(text);
            let count = body.lines().count();
            let bare: Vec<usize> = body
                .lines()
                .enumerate()
                .skip(1)
                .filter(|(index, line)| {
                    let closing = index + 1 == count && line.trim().is_empty();
                    !closing && !line.trim_start().starts_with('*')
                })
                .map(|(index, _)| index)
                .collect();
            // A body that ends in a line break has one line more: that of
            // `*/`, which `lines` does not give.
            if bare.is_empty() {
                continue;
            }
            let first_line = ctx.line(start);
            let lines = bare
                .iter()
                .map(|index| (first_line as usize + index).to_string())
                .collect::<Vec<_>>()
                .join(", ");
            out.push(Diagnostic::new(
                &BLOCK_META,
                TextRange::new(start, start + TextSize::new(2)),
                format!("line {lines} of this comment should start with an asterisk"),
            ));
        }
    }
}

// --- Block tags in the middle of a line ---------------------------------------

/// A block tag such as `@return` is one only at the start of a line.
/// Anywhere else Javadoc takes it for text, which is seldom what was
/// meant: put it on a line of its own, or write it as `{@code @return}`.
pub(crate) struct JavadocBlockTagLocation;

static BLOCK_TAG_META: RuleMeta = RuleMeta::new(
    "javadoc-block-tag-location",
    "the block tags of a Javadoc comment should start their lines",
)
.checkstyle("JavadocBlockTagLocation")
.opt_in()
.options(&[OptionSpec {
    name: "tags",
    default: OptionDefault::List(&[
        "author",
        "deprecated",
        "exception",
        "hidden",
        "param",
        "provides",
        "return",
        "see",
        "serial",
        "serialData",
        "serialField",
        "since",
        "throws",
        "uses",
        "version",
    ]),
    help: "the block tags that are looked for",
}]);

impl Rule for JavadocBlockTagLocation {
    fn meta(&self) -> &'static RuleMeta {
        &BLOCK_TAG_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let tags = ctx.options.list("tags");
        for (comment, _) in ctx.documenting() {
            let doc = ctx.javadoc(comment);
            if doc.malformed {
                continue;
            }
            // What is in an HTML comment is not looked at.
            let mut commented = false;
            for line in &doc.lines {
                let text = &doc.text[line.content..line.end];
                let mut hidden = Vec::new();
                let mut from = 0;
                loop {
                    let mark = if commented { "-->" } else { "<!--" };
                    let Some(found) = text[from..].find(mark) else {
                        if commented {
                            hidden.push((from, text.len()));
                        }
                        break;
                    };
                    if commented {
                        hidden.push((from, from + found));
                    }
                    commented = !commented;
                    from += found + mark.len();
                }
                for (at, _) in text.match_indices('@') {
                    if hidden
                        .iter()
                        .any(|(start, end)| (*start..*end).contains(&at))
                    {
                        continue;
                    }
                    let before = &text[..at];
                    // At the start of the line it is a block tag proper;
                    // after anything but a space it is not a tag at all.
                    if before.trim().is_empty()
                        || !before.ends_with(char::is_whitespace)
                        || doc.in_inline_tag(line.content + at)
                    {
                        continue;
                    }
                    let name = &text[at + 1..];
                    let len = name
                        .find(|c: char| !c.is_alphanumeric())
                        .unwrap_or(name.len());
                    let name = &name[..len];
                    if tags.iter().any(|tag| tag.trim() == name) {
                        let start = line.content + at;
                        out.push(Diagnostic::new(
                            &BLOCK_TAG_META,
                            doc.range(start, start + 1 + len),
                            format!("the block tag `@{name}` should start its line"),
                        ));
                    }
                }
            }
        }
    }
}

// --- Asterisks before the end ------------------------------------------------------

/// A Javadoc comment ends with one asterisk and a slash.
pub(crate) struct JavadocEndCommentDelimiter;

static END_META: RuleMeta = RuleMeta::new(
    "javadoc-end-comment-delimiter",
    "a Javadoc comment should end with a single asterisk",
)
.checkstyle("JavadocEndCommentDelimiter")
.opt_in()
.fixable();

impl Rule for JavadocEndCommentDelimiter {
    fn meta(&self) -> &'static RuleMeta {
        &END_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for (comment, _) in ctx.documenting() {
            let text = comment.text();
            let Some(inside) = text.strip_suffix("*/") else {
                continue;
            };
            let start = inside.trim_end_matches('*').len();
            if start == inside.len() {
                continue;
            }
            let doc = ctx.javadoc(comment);
            let mut diagnostic = Diagnostic::new(
                &END_META,
                doc.range(inside.len() - 1, text.len()),
                "the Javadoc comment should end with a single asterisk",
            );
            // In `/***/` they also start the comment.
            if start > 0 && !text[..start].ends_with('/') {
                diagnostic = diagnostic.with_fix(
                    "remove the other asterisks",
                    vec![Edit::delete(doc.range(start, inside.len()))],
                );
            }
            out.push(diagnostic);
        }
    }
}

/// The `*/` of a Javadoc comment has a line of its own.
///
/// A comment that is all on one line can end there, unless `strategy` is
/// `alone`.
pub(crate) struct BlockCommentEndPosition;

static END_POSITION_META: RuleMeta = RuleMeta::new(
    "block-comment-end-position",
    "the `*/` of a Javadoc comment should be on a line of its own",
)
.checkstyle("BlockCommentEndPosition")
.opt_in()
.fixable()
.options(&[OptionSpec {
    name: "strategy",
    default: OptionDefault::Str("alone_or_singleline"),
    help: "`alone_or_singleline`, or `alone` to have even `/** Text. */` on two lines",
}]);

/// The edit that puts the `*/` at the end of `text`, a comment, on a line
/// of its own. More asterisks before it go: `**/` ends a comment as `*/`
/// does.
fn give_end_a_line(ctx: &Context<'_>, comment: &SyntaxToken) -> Option<Edit> {
    let text = comment.text();
    let inside = text.strip_suffix("*/")?;
    let without_asterisks = inside.trim_end_matches('*');
    // `**bold**` ends in asterisks that are part of the text.
    let kept = if without_asterisks.ends_with(char::is_whitespace) {
        without_asterisks
    } else {
        inside
    }
    .trim_end();
    // Nothing may be left of `/** */`, or of a line with one asterisk.
    let line = kept.rfind(['\n', '\r']).map_or(0, |at| at + 1);
    if kept.len() <= "/**".len() || kept[line..].trim() == "*" {
        return None;
    }
    let start = comment.text_range().start();
    Some(Edit::replace(
        ctx.javadoc(comment).range(kept.len(), inside.len()),
        format!("{} ", line_break(ctx.text, start)),
    ))
}

impl Rule for BlockCommentEndPosition {
    fn meta(&self) -> &'static RuleMeta {
        &END_POSITION_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let needs_two_lines = ctx.options.str("strategy").eq_ignore_ascii_case("alone");
        for (comment, _) in ctx.documenting() {
            let text = comment.text();
            let Some(inside) = text.strip_suffix("*/") else {
                continue;
            };
            let line = inside.rfind(['\n', '\r']).map_or(0, |at| at + 1);
            if inside[line..].trim().is_empty() || line == 0 && !needs_two_lines {
                continue;
            }
            let diagnostic = Diagnostic::new(
                &END_POSITION_META,
                ctx.javadoc(comment).range(inside.len(), text.len()),
                "the `*/` should be on a line of its own",
            );
            out.push(match give_end_a_line(ctx, comment) {
                Some(edit) => diagnostic.with_fix("put it on a line of its own", vec![edit]),
                None => diagnostic,
            });
        }
    }
}
