//! House rules about a file as text: the header it must start with, and
//! what must or must not be found in it or in its name.

use std::path::Path;

use weavejig_syntax::{TextRange, TextSize};

use super::regexp_singleline::comment_ranges;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Flags, Pattern, Rule, RuleMeta};

/// A `format` no text can match.
const NEVER: &str = "$.";

fn size(offset: usize) -> TextSize {
    TextSize::try_from(offset).unwrap_or_default()
}

/// The lines of a file, each with the offset it starts at. A line break at
/// the end of the file does not start another line.
fn lines(text: &str) -> Vec<(usize, &str)> {
    let mut found = Vec::new();
    let mut start = 0;
    for piece in text.split_inclusive('\n') {
        let line = piece.strip_suffix('\n').unwrap_or(piece);
        found.push((start, line.strip_suffix('\r').unwrap_or(line)));
        start += piece.len();
    }
    found
}

/// The range of line `index` (0-based) of `lines`; the start of the file
/// if there is no such line.
fn line_range(lines: &[(usize, &str)], index: usize) -> TextRange {
    match lines.get(index) {
        Some((start, line)) => TextRange::at(size(*start), size(line.len())),
        None => TextRange::empty(TextSize::new(0)),
    }
}

/// The lines a header option lists, as 1-based numbers.
fn line_numbers(ctx: &Context<'_>, option: &str) -> Vec<usize> {
    ctx.options
        .list(option)
        .iter()
        .filter_map(|number| number.trim().parse().ok())
        .collect()
}

/// The lines of a header given as an option. One line break at its end is
/// the end of the last line, not a line of its own.
fn header_lines(header: &str) -> Vec<&str> {
    let header = header.strip_suffix('\n').unwrap_or(header);
    if header.is_empty() {
        return Vec::new();
    }
    header
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect()
}

/// A file starts with the lines of `header`, exactly as they are written
/// there: a licence notice, most often. The first line that differs is
/// reported, or the file if it is shorter than its header.
///
/// Lines that may differ from file to file, such as one with a year, are
/// listed in `ignore-lines`; `regexp-header` allows more.
///
/// Without a `header`, the rule does nothing.
pub(crate) struct Header;

static HEADER_META: RuleMeta = RuleMeta::new("header", "files should start with the header")
    .checkstyle("Header")
    .options(&[
        OptionSpec {
            name: "header",
            default: OptionDefault::Str(""),
            help: "the lines every file starts with",
        },
        OptionSpec {
            name: "ignore-lines",
            default: OptionDefault::List(&[]),
            help: "the numbers of the header's lines that a file may have differently",
        },
    ]);

impl Rule for Header {
    fn meta(&self) -> &'static RuleMeta {
        &HEADER_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let header = header_lines(ctx.options.str("header"));
        if header.is_empty() {
            return;
        }
        let lines = lines(ctx.text);
        if lines.len() < header.len() {
            out.push(Diagnostic::new(
                &HEADER_META,
                line_range(&lines, 0),
                "the file is shorter than the header it should start with",
            ));
            return;
        }
        let ignored = line_numbers(ctx, "ignore-lines");
        let differs =
            header
                .iter()
                .zip(&lines)
                .enumerate()
                .find(|(index, (expected, (_, line)))| {
                    !ignored.contains(&(index + 1)) && expected != &line
                });
        if let Some((index, (expected, _))) = differs {
            out.push(Diagnostic::new(
                &HEADER_META,
                line_range(&lines, index),
                format!(
                    "line should be line {} of the header: `{expected}`",
                    index + 1
                ),
            ));
        }
    }
}

/// A file starts with lines that match the lines of `header`, each of which
/// is a regular expression that is looked for in its line of the file. An
/// empty line of the header stands for an empty line.
///
/// A line whose number is in `multi-lines` may be there any number of
/// times, or not at all: for a notice that is not equally long everywhere.
///
/// Without a `header`, the rule does nothing.
pub(crate) struct RegexpHeader;

static REGEXP_HEADER_META: RuleMeta = RuleMeta::new(
    "regexp-header",
    "files should start with lines that match the header",
)
.checkstyle("RegexpHeader")
.options(&[
    OptionSpec {
        name: "header",
        default: OptionDefault::Str(""),
        help: "a regular expression for each line every file starts with",
    },
    OptionSpec {
        name: "multi-lines",
        default: OptionDefault::List(&[]),
        help: "the numbers of the header's lines that may repeat, or be missing",
    },
]);

impl Rule for RegexpHeader {
    fn meta(&self) -> &'static RuleMeta {
        &REGEXP_HEADER_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let header = header_lines(ctx.options.str("header"));
        if header.is_empty() {
            return;
        }
        let shown = |line: &str| if line.is_empty() { "^$" } else { line }.to_string();
        // A line that is not a regular expression matches nothing.
        let patterns: Vec<Option<Pattern>> = header
            .iter()
            .map(|line| Pattern::new(&shown(line)).ok())
            .collect();
        let multi = line_numbers(ctx, "multi-lines");
        let lines = lines(ctx.text);
        let missing = |out: &mut Vec<Diagnostic>| {
            out.push(Diagnostic::new(
                &REGEXP_HEADER_META,
                line_range(&lines, 0),
                "the file is shorter than the header it should start with",
            ));
        };
        let once = (1..=header.len())
            .filter(|number| !multi.contains(number))
            .count();
        if lines.len() < once {
            missing(out);
            return;
        }
        let matches = |pattern: &Option<Pattern>, at: usize| {
            lines.get(at).is_some_and(|(_, line)| {
                pattern
                    .as_ref()
                    .is_some_and(|pattern| pattern.is_match(line))
            })
        };
        let mut at = 0;
        for (index, pattern) in patterns.iter().enumerate() {
            if multi.contains(&(index + 1)) {
                while matches(pattern, at) {
                    at += 1;
                }
            } else if matches(pattern, at) {
                at += 1;
            } else if at >= lines.len() {
                missing(out);
                return;
            } else {
                out.push(Diagnostic::new(
                    &REGEXP_HEADER_META,
                    line_range(&lines, at),
                    format!(
                        "line should match line {} of the header: `{}`",
                        index + 1,
                        shown(header[index])
                    ),
                ));
                return;
            }
        }
    }
}

/// A file starts with lines that match one of `headers`, for code that
/// comes from more than one place. Each is the lines of a header, as in
/// `regexp-header`: regular expressions that are looked for in their lines,
/// an empty one standing for an empty line.
///
/// What is reported about a file that matches none of them is how it
/// differs from the first, so the usual header goes first.
///
/// Without `headers`, the rule does nothing.
pub(crate) struct MultiFileRegexpHeader;

static MULTI_FILE_REGEXP_HEADER_META: RuleMeta = RuleMeta::new(
    "multi-file-regexp-header",
    "files should start with lines that match one of the headers",
)
.checkstyle("MultiFileRegexpHeader")
.options(&[OptionSpec {
    name: "headers",
    default: OptionDefault::List(&[]),
    help: "the headers, each a regular expression for each of its lines",
}]);

impl Rule for MultiFileRegexpHeader {
    fn meta(&self) -> &'static RuleMeta {
        &MULTI_FILE_REGEXP_HEADER_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let lines = lines(ctx.text);
        // Where the file first differs from each header, and what should be
        // there; nothing if it is shorter than the header.
        let mut first = None;
        for header in ctx.options.list("headers") {
            let header = header_lines(header);
            if header.is_empty() {
                continue;
            }
            let differs = if lines.len() < header.len() {
                Some(None)
            } else {
                header
                    .iter()
                    .map(|line| if line.is_empty() { "^$" } else { line })
                    .enumerate()
                    .find(|(index, pattern)| {
                        // A line that is not a regular expression matches
                        // nothing.
                        !Pattern::new(pattern)
                            .is_ok_and(|pattern| pattern.is_match(lines[*index].1))
                    })
                    .map(|(index, pattern)| Some((index, pattern.to_string())))
            };
            let Some(differs) = differs else {
                return;
            };
            first.get_or_insert(differs);
        }
        let Some(first) = first else {
            return;
        };
        out.push(match first {
            None => Diagnostic::new(
                &MULTI_FILE_REGEXP_HEADER_META,
                line_range(&lines, 0),
                "the file is shorter than the header it should start with",
            ),
            Some((index, pattern)) => Diagnostic::new(
                &MULTI_FILE_REGEXP_HEADER_META,
                line_range(&lines, index),
                format!(
                    "line should match line {} of the header: `{pattern}`",
                    index + 1
                ),
            ),
        });
    }
}

/// The option's pattern, read so that `^` and `$` are the ends of lines.
fn in_lines(ctx: &Context<'_>, flags: Flags) -> Option<Pattern> {
    let format = ctx.options.regex("format")?;
    Pattern::with_flags(
        format.as_str(),
        Flags {
            multi_line: true,
            ..flags
        },
    )
    .ok()
}

/// Every match of `pattern` in `text`, as Java finds them. There, `^` is
/// after a line break only if more text follows, so an empty match at the
/// very end of a file that ends with a line break is one only if the
/// pattern would match there without being at the start of a line.
fn found_in(pattern: &Pattern, text: &str) -> Vec<std::ops::Range<usize>> {
    let mut found = pattern.find_all(text);
    if text.ends_with('\n')
        && found
            .last()
            .is_some_and(|last| last.is_empty() && last.start == text.len())
        && pattern.find_at("x", 1).is_none()
    {
        found.pop();
    }
    found
}

/// A pattern the text of a file must have, or must not have. Unlike
/// `regexp-singleline`, the pattern is looked for in the file as a whole,
/// so it can run over line breaks; `^` and `$` are the ends of lines.
///
/// As it is, the file must have a match for `format`. With a
/// `duplicate-limit` of 0 or more, it may have that many matches besides
/// the first, and the further ones are reported. With `illegal-pattern`,
/// every line a match starts on is reported instead.
///
/// With `ignore-comments`, a match that starts or ends in a comment does
/// not count.
pub(crate) struct Regexp;

static REGEXP_META: RuleMeta = RuleMeta::new(
    "regexp",
    "files should have, or not have, the configured pattern",
)
.checkstyle("Regexp")
.opt_in()
.options(&[
    OptionSpec {
        name: "format",
        default: OptionDefault::Regex("^$"),
        help: "what to look for",
    },
    OptionSpec {
        name: "message",
        default: OptionDefault::Str(""),
        help: "what to call the pattern in what is reported",
    },
    OptionSpec {
        name: "illegal-pattern",
        default: OptionDefault::Bool(false),
        help: "whether the pattern is forbidden, not required",
    },
    OptionSpec {
        name: "duplicate-limit",
        default: OptionDefault::Int(-1),
        help: "how many more matches of a required pattern a file may have: 0 for none, a negative number for any number",
    },
    OptionSpec {
        name: "error-limit",
        default: OptionDefault::Int(100),
        help: "how many matches of a forbidden pattern are reported in a file",
    },
    OptionSpec {
        name: "ignore-comments",
        default: OptionDefault::Bool(false),
        help: "whether a match in a comment does not count",
    },
]);

impl Rule for Regexp {
    fn meta(&self) -> &'static RuleMeta {
        &REGEXP_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(format) = in_lines(ctx, Flags::default()) else {
            return;
        };
        let comments = ctx
            .options
            .bool("ignore-comments")
            .then(|| comment_ranges(ctx));
        let in_comment = |offset: usize| {
            comments.as_ref().is_some_and(|comments| {
                let at = size(offset);
                comments
                    .iter()
                    .any(|comment| comment.start() <= at && at < comment.end())
            })
        };
        let found: Vec<std::ops::Range<usize>> = found_in(&format, ctx.text)
            .into_iter()
            .filter(|found| {
                !in_comment(found.start) && !in_comment(found.end.max(found.start + 1) - 1)
            })
            .collect();
        let name = match ctx.options.str("message") {
            "" => format.as_str().to_string(),
            message => message.to_string(),
        };
        // One diagnostic for a line, however many matches start on it.
        let mut last_line = 0;
        let mut report = |start: usize, message: String, out: &mut Vec<Diagnostic>| {
            let line = ctx.line(size(start));
            if line != last_line {
                last_line = line;
                out.push(Diagnostic::new(
                    &REGEXP_META,
                    TextRange::empty(size(start)),
                    message,
                ));
            }
        };
        if ctx.options.bool("illegal-pattern") {
            let limit = usize::try_from(ctx.options.int("error-limit")).unwrap_or(0);
            for (index, found) in found.iter().enumerate() {
                if index + 1 >= limit {
                    // Said about the line the last match is on, which may
                    // have been reported for an earlier one already.
                    out.push(Diagnostic::new(
                        &REGEXP_META,
                        TextRange::empty(size(found.start)),
                        format!(
                            "matches the forbidden pattern `{name}`; there may be more matches, which are not reported"
                        ),
                    ));
                    break;
                }
                report(
                    found.start,
                    format!("matches the forbidden pattern `{name}`"),
                    out,
                );
            }
            return;
        }
        if found.is_empty() {
            out.push(Diagnostic::new(
                &REGEXP_META,
                TextRange::empty(TextSize::new(0)),
                format!("the file should have a match for the pattern `{name}`"),
            ));
            return;
        }
        // As Checkstyle has it: a negative limit asks nothing, and 0 allows
        // the one match and no more.
        let Ok(limit) = usize::try_from(ctx.options.int("duplicate-limit")) else {
            return;
        };
        for found in found.iter().skip(limit + 1) {
            report(
                found.start,
                format!("one match too many for the pattern `{name}`"),
                out,
            );
        }
    }
}

/// A pattern the text of a file must not have, which can run over line
/// breaks: three empty lines in a row (`\n\n\n\n`), say. `^` and `$` are
/// the ends of lines; with `match-across-lines`, `.` matches a line break
/// too. Every line a match starts on is reported.
///
/// With the default `format`, which matches nothing, the rule does nothing.
pub(crate) struct RegexpMultiline;

static REGEXP_MULTILINE_META: RuleMeta = RuleMeta::new(
    "regexp-multiline",
    "files should not match the configured pattern",
)
.checkstyle("RegexpMultiline")
.options(&[
    OptionSpec {
        name: "format",
        default: OptionDefault::Regex(NEVER),
        help: "what a file must not match",
    },
    OptionSpec {
        name: "message",
        default: OptionDefault::Str(""),
        help: "what to say about a match",
    },
    OptionSpec {
        name: "ignore-case",
        default: OptionDefault::Bool(false),
        help: "whether upper and lower case are the same to `format`",
    },
    OptionSpec {
        name: "minimum",
        default: OptionDefault::Int(0),
        help: "how many matches a file must have, at least",
    },
    OptionSpec {
        name: "maximum",
        default: OptionDefault::Int(0),
        help: "how many matches a file may have before the rest are reported",
    },
    OptionSpec {
        name: "match-across-lines",
        default: OptionDefault::Bool(false),
        help: "whether `.` matches a line break as well",
    },
]);

impl Rule for RegexpMultiline {
    fn meta(&self) -> &'static RuleMeta {
        &REGEXP_MULTILINE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ctx
            .options
            .regex("format")
            .is_none_or(|format| format.as_str() == NEVER)
        {
            return;
        }
        let flags = Flags {
            ignore_case: ctx.options.bool("ignore-case"),
            dot_all: ctx.options.bool("match-across-lines"),
            ..Flags::default()
        };
        let Some(format) = in_lines(ctx, flags) else {
            return;
        };
        let found = found_in(&format, ctx.text);
        let maximum = usize::try_from(ctx.options.int("maximum")).unwrap_or(0);
        let message = match ctx.options.str("message") {
            "" => format!("matches the forbidden pattern `{}`", format.as_str()),
            message => message.to_string(),
        };
        let mut last_line = 0;
        for found in found.iter().skip(maximum) {
            let line = ctx.line(size(found.start));
            if line != last_line {
                last_line = line;
                out.push(Diagnostic::new(
                    &REGEXP_MULTILINE_META,
                    TextRange::empty(size(found.start)),
                    message.clone(),
                ));
            }
        }
        let minimum = usize::try_from(ctx.options.int("minimum")).unwrap_or(0);
        if found.len() < minimum {
            out.push(Diagnostic::new(
                &REGEXP_MULTILINE_META,
                TextRange::empty(TextSize::new(0)),
                format!(
                    "the file should have at least {minimum} matches for the pattern `{}`",
                    format.as_str()
                ),
            ));
        }
    }
}

/// A rule about what files are called and where they are. A file is
/// reported if `file-name-pattern` is found in its name, or
/// `folder-pattern` in the path of its directory; if both are given, if
/// both are found.
///
/// With `match` off it is the other way round: the name, or the directory,
/// must match. With both patterns, the files of the directories that match
/// must have names that match.
///
/// With neither pattern, names with white space in them are reported.
/// Source that does not come from a file is not checked.
pub(crate) struct RegexpOnFilename;

static REGEXP_ON_FILENAME_META: RuleMeta = RuleMeta::new(
    "regexp-on-filename",
    "file names and directories should follow the configured patterns",
)
.checkstyle("RegexpOnFilename")
.opt_in()
.options(&[
    OptionSpec {
        name: "folder-pattern",
        default: OptionDefault::Regex(""),
        help: "what is looked for in the path of a file's directory",
    },
    OptionSpec {
        name: "file-name-pattern",
        default: OptionDefault::Regex(""),
        help: "what is looked for in a file's name",
    },
    OptionSpec {
        name: "match",
        default: OptionDefault::Bool(true),
        help: "whether what matches is reported, or what does not",
    },
    OptionSpec {
        name: "ignore-file-name-extensions",
        default: OptionDefault::Bool(false),
        help: "whether a file's name is taken without its extension",
    },
]);

impl Rule for RegexpOnFilename {
    fn meta(&self) -> &'static RuleMeta {
        &REGEXP_ON_FILENAME_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(path) = ctx.path else {
            return;
        };
        // With links followed, as the directory's own path has it.
        let path = std::fs::canonicalize(path)
            .or_else(|_| std::path::absolute(path))
            .unwrap_or_else(|_| path.to_path_buf());
        let given = |option: &str| ctx.options.regex(option).filter(|p| !p.as_str().is_empty());
        let folder = given("folder-pattern");
        let spaces;
        let name = match (given("file-name-pattern"), folder) {
            (None, None) => {
                spaces = Pattern::new(r"\s").expect("valid pattern");
                Some(&spaces)
            }
            (name, _) => name,
        };
        let file_name = if ctx.options.bool("ignore-file-name-extensions") {
            path.file_stem()
        } else {
            path.file_name()
        };
        let file_name = file_name.unwrap_or_default().to_string_lossy();
        let directory = path.parent().unwrap_or(Path::new("")).to_string_lossy();
        let wanted = ctx.options.bool("match");
        let name_matches = name.map(|name| name.is_match(&file_name));
        let folder_matches = folder.map(|folder| folder.is_match(&directory));
        let reported = match (folder_matches, name_matches) {
            (Some(folder), Some(name)) => folder && name == wanted,
            (Some(matches), None) | (None, Some(matches)) => matches == wanted,
            (None, None) => false,
        };
        if !reported {
            return;
        }
        let what = match (folder, name) {
            (Some(folder), Some(name)) => format!(
                "the directory matches `{}` and the file's name {} `{}`",
                folder.as_str(),
                if wanted { "matches" } else { "does not match" },
                name.as_str()
            ),
            (Some(folder), None) => format!(
                "the directory {} `{}`",
                if wanted { "matches" } else { "does not match" },
                folder.as_str()
            ),
            (None, Some(name)) => format!(
                "the file's name {} `{}`",
                if wanted { "matches" } else { "does not match" },
                name.as_str()
            ),
            (None, None) => return,
        };
        out.push(Diagnostic::new(
            &REGEXP_ON_FILENAME_META,
            TextRange::empty(TextSize::new(0)),
            what,
        ));
    }
}
