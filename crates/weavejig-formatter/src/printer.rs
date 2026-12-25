//! Turns a [`Doc`] into text, choosing which groups to break.

use std::collections::HashSet;

use crate::doc::{Doc, Tag, close_comment, spaced_comment};
use crate::textblock::TextBlock;
use crate::width::width;

/// Line breaks are not written when requested but held until the next text
/// arrives. That makes `HardLine` and `BlankLine` idempotent and means lines
/// never end in whitespace. The new line is indented as the most recent line
/// break asked, not as the text that follows it: the text may sit in an
/// indented document of its own that only concerns its later lines.
struct Output {
    text: String,
    column: usize,
    /// Line breaks owed before the next text: 0, 1, or 2 (a blank line).
    pending: u8,
    /// Indentation of the line the next text starts, if `pending > 0`.
    pending_indent: usize,
    /// Indentation of the line being written.
    line_indent: usize,
    /// See [`Doc::SourceBlank`].
    held_blank: HeldBlank,
}

#[derive(Default)]
struct HeldBlank {
    /// The next text comes after a place where the line could have ended.
    at_unused_break: bool,
    /// So did some text on this line.
    after_unused_break: bool,
    /// The last such place is in a list that fills lines, and takes more
    /// than one.
    after_filled_break: bool,
    /// The next line break becomes a blank line.
    held: bool,
}

impl Output {
    fn newline(&mut self, count: u8, indent: usize) {
        // Nothing has been printed yet: files do not start with blank lines.
        if !self.text.is_empty() {
            let blank = std::mem::take(&mut self.held_blank).held;
            let count = if blank { 2 } else { count };
            self.pending = self.pending.max(count);
            self.pending_indent = indent;
        }
    }

    /// A line break that was there to take or not. It is never a blank line.
    fn optional_newline(&mut self, indent: usize) {
        self.held_blank = HeldBlank::default();
        self.newline(1, indent);
    }

    /// The column of the next text.
    fn next_column(&self) -> usize {
        if self.pending > 0 {
            self.pending_indent
        } else {
            self.column
        }
    }

    /// Writes a space, unless the next text will start a line.
    fn space(&mut self) {
        if self.pending == 0 && !self.text.is_empty() && !self.text.ends_with(' ') {
            self.write(" ");
        }
    }

    fn write(&mut self, text: &str) {
        if self.pending > 0 {
            let indent = self.pending_indent;
            let trimmed = self.text.trim_end_matches([' ', '\t']).len();
            self.text.truncate(trimmed);
            for _ in 0..self.pending {
                self.text.push('\n');
            }
            for _ in 0..indent {
                self.text.push(' ');
            }
            self.column = indent;
            self.line_indent = indent;
            self.pending = 0;
        }
        self.held_blank.after_unused_break |= self.held_blank.at_unused_break;
        self.text.push_str(text);
        match text.rfind('\n') {
            Some(newline) => self.column = width(&text[newline + 1..]),
            None => self.column += width(text),
        }
    }
}

pub(crate) fn print(doc: &Doc, line_width: usize) -> String {
    let mut out = Output {
        text: String::new(),
        column: 0,
        pending: 0,
        pending_indent: 0,
        line_indent: 0,
        held_blank: HeldBlank::default(),
    };
    // (indentation, printed flat?, document), last entry printed first.
    let mut stack: Vec<(usize, bool, &Doc)> = vec![(0, false, doc)];
    // Tagged groups that were broken.
    let mut broken: HashSet<Tag> = HashSet::new();

    while let Some((indent, flat, doc)) = stack.pop() {
        let whole = doc;
        match doc {
            Doc::Text(text) => out.write(text),
            Doc::Space => out.space(),
            // A comment has already forced a line break here.
            Doc::Line | Doc::SoftLine if flat && out.pending > 0 => {}
            Doc::Line if flat => {
                out.space();
                out.held_blank.at_unused_break = true;
                out.held_blank.after_filled_break = false;
            }
            Doc::SoftLine if flat => {
                out.held_blank.at_unused_break = true;
                out.held_blank.after_filled_break = false;
            }
            Doc::SourceBlank => {
                out.held_blank.held |= out.held_blank.after_unused_break;
            }
            Doc::ForgetBlank => out.held_blank.held = false,
            // `place_comment_breaks` has turned comment breaks into hard
            // lines; one it has not is still a line break.
            Doc::Line | Doc::SoftLine => out.optional_newline(indent),
            Doc::HardLine | Doc::CommentBreak => out.newline(1, indent),
            Doc::CommentLine(columns, unless) => {
                let indents = unless.is_none_or(|tag| !broken.contains(&tag));
                let extra = if indents { *columns as usize } else { 0 };
                out.newline(1, indent + extra);
            }
            Doc::IfBroken(_) if flat => {}
            Doc::IfBroken(doc) => stack.push((indent, false, doc)),
            Doc::BlankLine => out.newline(2, indent),
            Doc::Concat(docs, _) => {
                stack.extend(docs.iter().rev().map(|doc| (indent, flat, doc)));
            }
            Doc::Indent(columns, doc, _) => stack.push((indent + *columns as usize, flat, doc)),
            Doc::Align(doc, _) => stack.push((out.next_column(), flat, doc)),
            Doc::CommentIndent(_, _, doc, _) => stack.push((indent, flat, doc)),
            Doc::IndentIf(tag, columns, doc, _) => {
                let extra = if broken.contains(tag) {
                    *columns as usize
                } else {
                    0
                };
                stack.push((indent + extra, flat, doc));
            }
            Doc::TextBlock(token) => match TextBlock::parse(token) {
                // A block at the margin stays there, delimiters and all.
                Some(block) if block.at_margin => {
                    out.newline(1, 0);
                    out.write(&block.print(0));
                }
                Some(block) => {
                    let indent = if out.pending > 0 {
                        out.pending_indent
                    } else {
                        out.line_indent
                    };
                    out.write(&block.print(indent));
                }
                None => out.write(token),
            },
            // On a line where nothing could have wrapped, its lines line up.
            Doc::BlockComment(comment, _)
                if flat
                    && (out.held_blank.at_unused_break || out.held_blank.after_unused_break) =>
            {
                out.write(comment)
            }
            Doc::BlockComment(_, doc) => stack.push((indent, false, doc)),
            Doc::Javadoc(comment) => {
                let column = out.next_column();
                for (i, line) in crate::javadoc::format(comment, column, line_width)
                    .iter()
                    .enumerate()
                {
                    if i > 0 {
                        out.newline(1, column);
                    }
                    out.write(line);
                }
            }
            // A trailing comment that runs past the line width continues on
            // `//` lines of its own, lined up under where it starts.
            Doc::LineComment(comment) | Doc::Suffix(comment) => {
                let column = out.next_column();
                // As google-java-format does, the space goes in only where
                // something before the comment on its line could have wrapped.
                let spaced = matches!(doc, Doc::Suffix(_))
                    && !out.held_blank.after_filled_break
                    && (out.held_blank.at_unused_break || out.held_blank.after_unused_break);
                let available = line_width.saturating_sub(column);
                let lines = comment.lines().enumerate().flat_map(|(i, line)| {
                    let line = if spaced && i == 0 {
                        spaced_comment(line)
                    } else {
                        close_comment(line)
                    };
                    wrap_comment(&line, available)
                });
                for (i, line) in lines.enumerate() {
                    if i > 0 {
                        out.newline(1, column);
                    }
                    out.write(&line);
                }
            }
            Doc::Lambda(columns, lambda, doc, forced) => {
                let (column, line_indent) = if out.pending > 0 {
                    (out.pending_indent, out.pending_indent)
                } else {
                    (out.column, out.line_indent)
                };
                let next = indent + *columns as usize;
                if flat || (!forced && fits(doc, &stack, line_width as isize - column as isize)) {
                    out.held_blank.at_unused_break = true;
                    stack.push((indent, true, doc));
                } else if !forced && fits(doc, &stack, line_width as isize - next as isize) {
                    out.optional_newline(next);
                    stack.push((next, true, doc));
                } else if column + lambda.head <= line_width {
                    out.held_blank.at_unused_break = true;
                    let indent = if lambda.from_line {
                        line_indent
                    } else {
                        indent
                    };
                    stack.push((indent, false, doc));
                } else {
                    out.optional_newline(next);
                    stack.push((next, false, doc));
                }
            }
            Doc::FillBreak(doc, _) => {
                let fits_here = flat
                    || (out.pending == 0
                        && fits(doc, &stack, line_width as isize - out.column as isize - 1));
                if fits_here {
                    out.space();
                    out.held_blank.at_unused_break = true;
                    out.held_blank.after_filled_break = !flat;
                } else {
                    out.optional_newline(indent);
                }
                stack.push((indent, flat, doc));
            }
            Doc::GroupIf(tag, own, doc, forced) => {
                let flat = flat
                    || (!forced && !broken.contains(tag) && {
                        let column = out.next_column();
                        fits(doc, &stack, line_width as isize - column as isize)
                    });
                if let (false, Some(own)) = (flat, own) {
                    broken.insert(*own);
                }
                stack.push((indent, flat, doc));
            }
            Doc::Group(doc, forced) | Doc::TaggedGroup(_, doc, forced) => {
                let flat = flat
                    || (!forced && {
                        let column = out.next_column();
                        fits(doc, &stack, line_width as isize - column as isize)
                    });
                if let (false, Doc::TaggedGroup(tag, ..)) = (flat, whole) {
                    broken.insert(*tag);
                }
                stack.push((indent, flat, doc));
            }
        }
    }

    let trimmed = out.text.trim_end().len();
    out.text.truncate(trimmed);
    if !out.text.is_empty() {
        out.text.push('\n');
    }
    out.text
}

/// Splits a `//` comment that is wider than `available` columns into several,
/// breaking at spaces. A comment without a usable space is left alone.
fn wrap_comment(comment: &str, available: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut rest = comment.trim_end().to_string();
    while width(&rest) > available {
        // The last space that leaves the first part within the limit, not
        // counting the one right after `//`. A space just past the limit
        // still qualifies: the part before it fits exactly.
        let mut columns = 0;
        let slashes = rest.len() - rest.trim_start_matches('/').len();
        let split = rest
            .char_indices()
            .take_while(|(_, c)| {
                let fits = columns <= available;
                columns += c.len_utf16();
                fits
            })
            .filter(|(index, c)| {
                let after_slashes = rest[..*index].trim_start_matches('/');
                *c == ' ' && *index > 2 && !(slashes > 2 && after_slashes.trim().is_empty())
            })
            .last();
        let Some((split, _)) = split else {
            break;
        };
        // Of several spaces, those past the limit stay.
        let tail = rest[split + 1..].to_string();
        rest.truncate(split);
        lines.push(rest.trim_end().to_string());
        rest = format!("// {tail}");
    }
    lines.push(rest);
    lines
}

/// Whether `doc`, printed flat, fits in `remaining` columns together with
/// whatever follows it on the same line. `rest` is the printer's stack: the
/// documents still to come, each in the mode already chosen for it.
fn fits(doc: &Doc, rest: &[(usize, bool, &Doc)], mut remaining: isize) -> bool {
    let mut rest = rest.iter().rev();
    let mut stack: Vec<(bool, &Doc)> = vec![(true, doc)];
    loop {
        let (flat, doc) = match stack.pop() {
            Some(entry) => entry,
            None => match rest.next() {
                Some((_, flat, doc)) => (*flat, *doc),
                None => return true,
            },
        };
        match doc {
            Doc::Text(text) | Doc::Javadoc(text) => match text.find('\n') {
                Some(newline) => return remaining >= width(&text[..newline]) as isize,
                None => remaining -= width(text) as isize,
            },
            Doc::BlockComment(..) => remaining -= doc.flat_width() as isize,
            // The line ends after the opening delimiter.
            Doc::TextBlock(_) => return remaining >= 3,
            // A trailing comment counts: code wraps to make room for it.
            Doc::Suffix(text) | Doc::LineComment(text) => {
                let line = text.lines().next().unwrap_or("//");
                remaining -= crate::doc::comment_width(line) as isize;
            }
            Doc::Space => remaining -= 1,
            Doc::Line if flat => remaining -= 1,
            Doc::SoftLine | Doc::IfBroken(_) if flat => {}

            Doc::SourceBlank | Doc::ForgetBlank => {}
            // A line break ends the line: everything measured so far fits.
            Doc::Line
            | Doc::SoftLine
            | Doc::HardLine
            | Doc::CommentLine(..)
            | Doc::IfBroken(_)
            | Doc::BlankLine
            | Doc::CommentBreak => {
                return true;
            }
            Doc::Concat(docs, _) => stack.extend(docs.iter().rev().map(|doc| (flat, doc))),
            Doc::Indent(_, doc, _)
            | Doc::Align(doc, _)
            | Doc::CommentIndent(_, _, doc, _)
            | Doc::IndentIf(_, _, doc, _) => stack.push((flat, doc)),
            Doc::Group(doc, forced)
            | Doc::TaggedGroup(_, doc, forced)
            | Doc::GroupIf(_, _, doc, forced) => stack.push((flat && !forced, doc)),
            Doc::FillBreak(doc, _) if flat => {
                remaining -= 1;
                stack.push((flat, doc));
            }
            // The next item of a fill starts a new line if need be.
            Doc::FillBreak(..) => return true,
            Doc::Lambda(_, _, doc, _) if flat => stack.push((flat, doc)),
            Doc::Lambda(..) => return true,
        }
        if remaining < 0 {
            return false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::*;

    fn call(args: &[&str]) -> Doc {
        let args = join_lines(args.iter().map(|arg| text(*arg)).collect(), ",");
        concat(vec![
            text("function("),
            group(indent(4, concat(vec![Doc::SoftLine, group(args)]))),
            text(");"),
        ])
    }

    #[test]
    fn group_stays_flat_when_it_fits() {
        // 27 columns wide.
        assert_eq!(
            print(&call(&["aaaa", "bbbb", "cccc"]), 27),
            "function(aaaa, bbbb, cccc);\n"
        );
    }

    #[test]
    fn outer_group_breaks_before_inner() {
        assert_eq!(
            print(&call(&["aaaa", "bbbb", "cccc"]), 26),
            "function(\n    aaaa, bbbb, cccc);\n"
        );
        assert_eq!(
            print(&call(&["aaaa", "bbbb", "cccc"]), 21),
            "function(\n    aaaa,\n    bbbb,\n    cccc);\n"
        );
    }

    #[test]
    fn text_after_a_group_counts_towards_its_width() {
        // "aaa bbb" fits in 7 columns, but not with the ";" that follows.
        let doc = concat(vec![
            group(concat(vec![text("aaa"), Doc::Line, text("bbb")])),
            text(";"),
        ]);
        assert_eq!(print(&doc, 8), "aaa bbb;\n");
        assert_eq!(print(&doc, 7), "aaa\nbbb;\n");
    }

    #[test]
    fn hard_lines_are_idempotent_and_force_breaks() {
        let doc = concat(vec![
            text("{"),
            indent(
                2,
                concat(vec![
                    Doc::HardLine,
                    Doc::HardLine,
                    text("a;"),
                    Doc::BlankLine,
                    Doc::HardLine,
                    text("b;"),
                ]),
            ),
            Doc::HardLine,
            text("}"),
        ]);
        assert_eq!(print(&doc, 80), "{\n  a;\n\n  b;\n}\n");

        let forced = group(concat(vec![
            text("a"),
            Doc::Line,
            text("b"),
            Doc::HardLine,
            text("c"),
        ]));
        assert_eq!(print(&forced, 80), "a\nb\nc\n");
    }

    #[test]
    fn trailing_comments_take_room() {
        // google-java-format wraps code to make a trailing comment fit.
        let doc = concat(vec![
            group(concat(vec![text("aaaa"), Doc::Line, text("bbbb")])),
            space(),
            Doc::Suffix("// long".to_string()),
            Doc::HardLine,
            text("c"),
        ]);
        assert_eq!(print(&doc, 17), "aaaa bbbb // long\nc\n");
        assert_eq!(print(&doc, 16), "aaaa\nbbbb // long\nc\n");
    }

    #[test]
    fn comment_breaks_leave_the_groups_they_end_flat() {
        // `(aa bb // c` then `dd)`: the comment ends the inner group, so its
        // line break belongs to the outer one, which alone breaks.
        let inner = group(concat(vec![
            text("aa"),
            Doc::Line,
            text("bb"),
            space(),
            Doc::Suffix("// c".to_string()),
            Doc::CommentBreak,
        ]));
        let doc = place_comment_breaks(group(indent(
            2,
            concat(vec![text("("), inner, Doc::Line, text("dd)")]),
        )));
        assert_eq!(print(&doc, 80), "(aa bb // c\n  dd)\n");

        // A comment break that ends the whole document still ends its line.
        let doc = place_comment_breaks(concat(vec![
            text("a;"),
            space(),
            Doc::Suffix("// c".to_string()),
            Doc::CommentBreak,
        ]));
        assert!(!doc.has_comment_break());
        assert_eq!(print(&doc, 80), "a; // c\n");
    }

    #[test]
    fn fill_breaks_only_where_needed() {
        let items = ["aa,", "bb,", "cc,", "dd"];
        let mut docs = vec![text(items[0])];
        docs.extend(items[1..].iter().map(|item| fill_break(text(*item))));
        let doc = group(concat(docs));
        assert_eq!(print(&doc, 14), "aa, bb, cc, dd\n");
        assert_eq!(print(&doc, 8), "aa, bb,\ncc, dd\n");
    }

    #[test]
    fn conditional_indent_follows_its_group() {
        let doc = |width| {
            print(
                &concat(vec![
                    tagged_group(7, concat(vec![text("aaaa"), Doc::Line, text("bbbb")])),
                    indent_if(7, 2, concat(vec![Doc::HardLine, text("c")])),
                ]),
                width,
            )
        };
        assert_eq!(doc(9), "aaaa bbbb\nc\n");
        assert_eq!(doc(8), "aaaa\nbbbb\n  c\n");
    }

    #[test]
    fn long_line_comments_are_wrapped() {
        let doc = indent(
            2,
            concat(vec![
                text("{"),
                Doc::HardLine,
                Doc::LineComment("// one two three".to_string()),
            ]),
        );
        assert_eq!(print(&doc, 12), "{\n  // one two\n  // three\n");
        assert_eq!(print(&doc, 80), "{\n  // one two three\n");
    }

    #[test]
    fn long_trailing_comments_wrap_under_their_start() {
        let doc = concat(vec![
            text("a;"),
            Doc::Space,
            Doc::Suffix("// one two three".to_string()),
            Doc::CommentBreak,
            text("b;"),
        ]);
        assert_eq!(print(&doc, 14), "a; // one two\n   // three\nb;\n");
        assert_eq!(print(&doc, 80), "a; // one two three\nb;\n");
    }

    #[test]
    fn wrapping_counts_characters_not_bytes() {
        // A multi-byte character sits exactly at the wrap limit.
        for n in 5..12 {
            let comment = format!("// {} {}", "a".repeat(n), "é".repeat(10));
            for line in wrap_comment(&comment, 12) {
                assert!(line.starts_with("//"), "{line:?}");
            }
        }
        assert_eq!(wrap_comment("// ééé ééé ééé", 10), ["// ééé ééé", "// ééé"]);
    }

    #[test]
    fn no_trailing_whitespace_or_leading_blank_lines() {
        let doc = concat(vec![
            Doc::BlankLine,
            text("a "),
            Doc::HardLine,
            text("b"),
            Doc::BlankLine,
        ]);
        assert_eq!(print(&doc, 80), "a\nb\n");
    }
}
