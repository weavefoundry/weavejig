//! The layout document: an intermediate form between the syntax tree and
//! the printed text.
//!
//! Formatting rules describe *where* lines may break; the printer decides
//! which breaks to take so that lines fit the width. The model is the usual
//! one of groups that are printed flat if they fit and broken otherwise.

use crate::width::width;

#[derive(Debug, Clone)]
pub(crate) enum Doc {
    Text(String),
    /// A trailing line comment. It counts when measuring whether a group
    /// fits: code is wrapped to make room for the comment after it. One
    /// that still runs past the line width is wrapped onto `//` lines that
    /// start in its column. This is the comment as written: see
    /// [`spaced_comment`] and [`close_comment`].
    Suffix(String),
    /// A space, unless it would start a line.
    Space,
    /// A space when flat, a line break when broken.
    Line,
    /// Nothing when flat, a line break when broken.
    SoftLine,
    /// Always a line break. Several in a row still produce only one.
    HardLine,
    /// The line break before or after a comment inside an expression, which
    /// [`Doc::CommentIndent`] applies to.
    CommentLine(u16, Option<Tag>),
    /// A line break in front of a comment, taken only where the document
    /// around it is broken.
    IfBroken(Box<Doc>),
    /// The line break that ends a trailing `//` comment. It forces nothing
    /// to break where it is written: [`place_comment_breaks`] moves it out
    /// of every document that it ends, and only what still encloses it
    /// then is broken.
    CommentBreak,
    /// Always a line break, preceded by exactly one empty line.
    BlankLine,
    /// Where the source has a blank line. Prints nothing, but if a `Line` or
    /// `SoftLine` before this on the same line was not needed, the next line
    /// break becomes a blank line: google-java-format holds on to the blank
    /// line until then.
    SourceBlank,
    /// Lets go of a [`Doc::SourceBlank`] held on to.
    ForgetBlank,
    /// The `bool` on the next three caches [`Doc::forces_break`].
    Concat(Vec<Doc>, bool),
    /// Indents line breaks inside the document by a number of columns.
    Indent(u16, Box<Doc>, bool),
    /// Indents line breaks inside the document to the column it starts in.
    Align(Box<Doc>, bool),
    /// Indents, by a number of columns, the lines that comments start inside
    /// the document, but no others. The
    /// largest of several counts, and an `Indent` inside it takes over. With
    /// a tag, they are not indented if the group with that tag was broken.
    CommentIndent(u16, Option<Tag>, Box<Doc>, bool),
    /// Printed flat if it fits on the line, otherwise broken: every direct
    /// `Line` and `SoftLine` becomes a line break.
    Group(Box<Doc>, bool),
    /// A group whose outcome [`Doc::IndentIf`] can refer to.
    TaggedGroup(Tag, Box<Doc>, bool),
    /// Indents like [`Doc::Indent`], but only if the group with this tag,
    /// which must be printed earlier, was broken. This is how the arguments
    /// of `a.b(...)` move further right once the chain after it wraps.
    IndentIf(Tag, u16, Box<Doc>, bool),
    /// A group that is also broken whenever the group with this tag, which
    /// must be printed earlier, was broken. It can have a tag of its own.
    GroupIf(Tag, Option<Tag>, Box<Doc>, bool),
    /// A line break followed by a document. When flat, a space. Otherwise
    /// the break is taken only if the document, printed flat, does not fit
    /// on the current line. A run of these fills lines with as many items
    /// as fit, as in a list of numbers. It is also taken if the group with
    /// the tag, if any, was broken.
    FillBreak(Option<Tag>, Box<Doc>, bool),
    /// A lambda that is the only argument of a call, which may start on the
    /// next line, indented by a number of columns. It stays where it is if it
    /// fits there flat; failing that it moves to the next line if it fits
    /// there flat; failing that it stays and is broken, as long as its head,
    /// whose width comes in [`Lambda`], fits.
    Lambda(u16, Lambda, Box<Doc>, bool),
    /// A `//` comment on a line of its own, which is wrapped at the line
    /// width.
    LineComment(String),
    /// A `/** ... */` comment, which is reflowed for the column it lands on.
    Javadoc(String),
    /// A `/* ... */` comment of several lines. Where all around it is flat it
    /// stays as it is in the source, and only its first line counts as wide.
    /// Otherwise its lines are lined up by the document.
    BlockComment(String, Box<Doc>),
    /// A text block, whose lines are indented like the line that its
    /// opening delimiter lands on.
    TextBlock(String),
}

/// What a [`Doc::Lambda`] looks like when it is broken but starts on the line
/// of the call.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Lambda {
    /// The width of its parameters and arrow, and the `{` of a block.
    pub(crate) head: usize,
    /// Its lines are indented from the line it starts on, however deep the
    /// documents around it are.
    pub(crate) from_line: bool,
}

/// Names a [`Doc::TaggedGroup`].
pub(crate) type Tag = u32;

impl Doc {
    /// Whether the code in this is on more than one line for sure, whatever
    /// the comments in front of it and behind it do.
    pub(crate) fn has_lines(&self) -> bool {
        ends_line_before_code(self, &mut Lines::default())
    }

    /// Whether the document contains a mandatory line break, which forces
    /// every enclosing group to break.
    pub(crate) fn forces_break(&self) -> bool {
        match self {
            Doc::Text(text) => text.contains('\n'),
            Doc::Suffix(_)
            | Doc::Space
            | Doc::Line
            | Doc::SoftLine
            | Doc::CommentBreak
            | Doc::IfBroken(_)
            | Doc::SourceBlank
            | Doc::ForgetBlank => false,
            Doc::HardLine | Doc::CommentLine(..) | Doc::BlankLine => true,
            Doc::Concat(_, forced)
            | Doc::Indent(_, _, forced)
            | Doc::CommentIndent(_, _, _, forced)
            | Doc::Group(_, forced)
            | Doc::TaggedGroup(_, _, forced)
            | Doc::IndentIf(_, _, _, forced)
            | Doc::GroupIf(_, _, _, forced)
            | Doc::FillBreak(_, _, forced)
            | Doc::Align(_, forced)
            | Doc::Lambda(_, _, _, forced) => *forced,
            Doc::LineComment(_) | Doc::BlockComment(..) => false,
            Doc::Javadoc(text) => text.contains('\n'),
            Doc::TextBlock(_) => true,
        }
    }
}

impl Doc {
    /// The width of the document printed on one line, ignoring any
    /// mandatory line breaks in it.
    pub(crate) fn flat_width(&self) -> usize {
        match self {
            Doc::Text(text) | Doc::Javadoc(text) => width(text),
            Doc::Suffix(text) | Doc::LineComment(text) => {
                comment_width(text.lines().next().unwrap_or("//"))
            }
            Doc::BlockComment(text, _) => width(text.lines().next().unwrap_or_default()) + 1,
            // Only the opening delimiter is on the line.
            Doc::TextBlock(_) => 3,
            Doc::Space | Doc::Line => 1,
            Doc::SoftLine
            | Doc::HardLine
            | Doc::CommentLine(..)
            | Doc::BlankLine
            | Doc::CommentBreak
            | Doc::IfBroken(_)
            | Doc::SourceBlank
            | Doc::ForgetBlank => 0,
            Doc::Concat(docs, _) => docs.iter().map(Doc::flat_width).sum(),
            Doc::Indent(_, doc, _)
            | Doc::CommentIndent(_, _, doc, _)
            | Doc::Group(doc, _)
            | Doc::TaggedGroup(_, doc, _)
            | Doc::IndentIf(_, _, doc, _)
            | Doc::GroupIf(_, _, doc, _)
            | Doc::Align(doc, _)
            | Doc::Lambda(_, _, doc, _) => doc.flat_width(),
            Doc::FillBreak(_, doc, _) => 1 + doc.flat_width(),
        }
    }
}

/// The columns a `//` comment takes when it is decided what fits on a
/// line. An empty one counts as `// `, one more than it prints as, and any
/// other as if a space came after its first two slashes: google-java-format
/// measures them so.
pub(crate) fn comment_width(comment: &str) -> usize {
    width(&spaced_comment(comment))
}

/// A no-break space, say, does not set a comment off from its slashes.
fn is_ascii_space(c: char) -> bool {
    matches!(c, ' ' | '\t'..='\r')
}

/// `//comment` with a space after the first two slashes.
pub(crate) fn spaced_comment(comment: &str) -> String {
    let body = &comment[2..];
    if body.starts_with(is_ascii_space) {
        comment.to_string()
    } else {
        format!("// {body}")
    }
}

/// `//comment` with a space after all its slashes, except in the two forms
/// tools read: `//noinspection` and `//$NON-NLS-1$`.
pub(crate) fn close_comment(comment: &str) -> String {
    let body = comment.trim_start_matches('/');
    let marker = body
        .strip_prefix("$NON-NLS-")
        .is_some_and(|number| number.starts_with(|c: char| c.is_ascii_digit()));
    if body.is_empty()
        || body.starts_with(is_ascii_space)
        || body.starts_with("noinspection")
        || marker
    {
        comment.to_string()
    } else {
        let slashes = &comment[..comment.len() - body.len()];
        format!("{slashes} {body}")
    }
}

pub(crate) fn text(text: impl Into<String>) -> Doc {
    Doc::Text(text.into())
}

pub(crate) fn space() -> Doc {
    Doc::Space
}

pub(crate) fn concat(docs: Vec<Doc>) -> Doc {
    let forced = docs.iter().any(Doc::forces_break);
    Doc::Concat(docs, forced)
}

pub(crate) fn indent(columns: u16, doc: Doc) -> Doc {
    let forced = doc.forces_break();
    Doc::Indent(columns, Box::new(doc), forced)
}

pub(crate) fn align(doc: Doc) -> Doc {
    let forced = doc.forces_break();
    Doc::Align(Box::new(doc), forced)
}

pub(crate) fn comment_line() -> Doc {
    Doc::CommentLine(0, None)
}

pub(crate) fn comment_indent(columns: u16, doc: Doc) -> Doc {
    let forced = doc.forces_break();
    Doc::CommentIndent(columns, None, Box::new(doc), forced)
}

/// [`comment_indent`], unless the group with this tag was broken.
pub(crate) fn comment_indent_unless(tag: Tag, columns: u16, doc: Doc) -> Doc {
    let forced = doc.forces_break();
    Doc::CommentIndent(columns, Some(tag), Box::new(doc), forced)
}

pub(crate) fn group(doc: Doc) -> Doc {
    let forced = doc.forces_break();
    Doc::Group(Box::new(doc), forced)
}

pub(crate) fn tagged_group(tag: Tag, doc: Doc) -> Doc {
    let forced = doc.forces_break();
    Doc::TaggedGroup(tag, Box::new(doc), forced)
}

pub(crate) fn indent_if(tag: Tag, columns: u16, doc: Doc) -> Doc {
    let forced = doc.forces_break();
    Doc::IndentIf(tag, columns, Box::new(doc), forced)
}

pub(crate) fn group_if(tag: Tag, doc: Doc) -> Doc {
    let forced = doc.forces_break();
    Doc::GroupIf(tag, None, Box::new(doc), forced)
}

/// A group with the tag `own` that is also broken whenever the group with
/// the tag `tag` was.
pub(crate) fn tagged_group_if(tag: Tag, own: Tag, doc: Doc) -> Doc {
    let forced = doc.forces_break();
    Doc::GroupIf(tag, Some(own), Box::new(doc), forced)
}

pub(crate) fn lambda(columns: u16, lambda: Lambda, doc: Doc) -> Doc {
    let forced = doc.forces_break();
    Doc::Lambda(columns, lambda, Box::new(doc), forced)
}

pub(crate) fn fill_break(doc: Doc) -> Doc {
    let forced = doc.forces_break();
    Doc::FillBreak(None, Box::new(doc), forced)
}

/// [`fill_break`] after the group with this tag, which is taken if that group
/// was broken.
pub(crate) fn fill_break_after(tag: Tag, doc: Doc) -> Doc {
    let forced = doc.forces_break();
    Doc::FillBreak(Some(tag), Box::new(doc), forced)
}

/// Turns every [`Doc::CommentBreak`] into a [`Doc::HardLine`], placed after
/// the documents it ends: a comment that trails the last token of a group
/// breaks the line after the group, so the group itself may stay flat.
///
/// google-java-format does the same: `a.b().c(x) // why` followed by
/// `&& d` breaks before the `&&`, but not the chain, whose last token the
/// comment trails. The `HardLine` lands where the document that follows the
/// comment starts, and forces what encloses it there to break.
pub(crate) fn place_comment_breaks(mut doc: Doc) -> Doc {
    if hoist_comment_break(&mut doc, (0, None)) {
        doc = concat(vec![doc, Doc::HardLine]);
    }
    doc
}

/// Places the comment breaks inside `doc`, except one that ends it: that one
/// is removed and reported, for the caller to place after `doc`. Updates
/// the cached [`Doc::forces_break`] of everything it changes. `columns` is
/// what a [`Doc::CommentIndent`] around it asks for.
fn hoist_comment_break(doc: &mut Doc, columns: (u16, Option<Tag>)) -> bool {
    match doc {
        Doc::CommentBreak => {
            *doc = Doc::Concat(Vec::new(), false);
            true
        }
        Doc::Concat(docs, forced) => {
            let mut pending = false;
            let mut i = 0;
            while i < docs.len() {
                let ends = hoist_comment_break(&mut docs[i], columns);
                if pending && !is_empty(&docs[i]) {
                    docs.insert(i, Doc::CommentLine(columns.0, columns.1));
                    i += 1;
                    pending = false;
                }
                pending |= ends;
                i += 1;
            }
            *forced = docs.iter().any(Doc::forces_break);
            pending
        }
        Doc::CommentLine(extra, unless) => {
            (*extra, *unless) = columns;
            false
        }
        Doc::IfBroken(inner) => hoist_comment_break(inner, columns),
        Doc::CommentIndent(more, unless, inner, forced) => {
            let columns = match unless {
                None if columns.0 > *more => columns,
                _ => (*more, *unless),
            };
            let ends = hoist_comment_break(inner, columns);
            *forced = inner.forces_break();
            ends
        }
        Doc::Indent(_, inner, forced) => {
            let ends = hoist_comment_break(inner, (0, None));
            *forced = inner.forces_break();
            ends
        }
        Doc::Group(inner, forced)
        | Doc::TaggedGroup(_, inner, forced)
        | Doc::IndentIf(_, _, inner, forced)
        | Doc::GroupIf(_, _, inner, forced)
        | Doc::FillBreak(_, inner, forced)
        | Doc::Align(inner, forced)
        | Doc::Lambda(_, _, inner, forced) => {
            let ends = hoist_comment_break(inner, columns);
            *forced = inner.forces_break();
            ends
        }
        Doc::Text(_)
        | Doc::Suffix(_)
        | Doc::Space
        | Doc::Line
        | Doc::SoftLine
        | Doc::HardLine
        | Doc::BlankLine
        | Doc::SourceBlank
        | Doc::ForgetBlank
        | Doc::LineComment(_)
        | Doc::Javadoc(_)
        | Doc::BlockComment(..)
        | Doc::TextBlock(_) => false,
    }
}

/// What [`Doc::has_lines`] has come across.
#[derive(Default)]
struct Lines {
    code: bool,
    /// A line ended after the code.
    ended: bool,
    in_comment: bool,
}

fn ends_line_before_code(doc: &Doc, lines: &mut Lines) -> bool {
    match doc {
        Doc::Text(text) if text.is_empty() => false,
        // Each line of a block comment is a text.
        Doc::Text(text) if lines.in_comment || text.starts_with("/*") => {
            lines.in_comment = !text.ends_with("*/");
            false
        }
        Doc::Text(text) if text.starts_with("//") => false,
        Doc::Text(_) => {
            lines.code = true;
            lines.ended
        }
        Doc::TextBlock(_) => true,
        Doc::HardLine | Doc::CommentLine(..) | Doc::BlankLine | Doc::CommentBreak => {
            lines.ended |= lines.code;
            false
        }
        Doc::Concat(docs, _) => docs.iter().any(|doc| ends_line_before_code(doc, lines)),
        Doc::Indent(_, inner, _)
        | Doc::CommentIndent(_, _, inner, _)
        | Doc::Group(inner, _)
        | Doc::TaggedGroup(_, inner, _)
        | Doc::IndentIf(_, _, inner, _)
        | Doc::GroupIf(_, _, inner, _)
        | Doc::FillBreak(_, inner, _)
        | Doc::Align(inner, _)
        | Doc::Lambda(_, _, inner, _)
        | Doc::IfBroken(inner) => ends_line_before_code(inner, lines),
        Doc::Suffix(_)
        | Doc::Space
        | Doc::Line
        | Doc::SoftLine
        | Doc::SourceBlank
        | Doc::ForgetBlank
        | Doc::LineComment(_)
        | Doc::Javadoc(_)
        | Doc::BlockComment(..) => false,
    }
}

/// Whether `doc` prints nothing at all, not even a space.
fn is_empty(doc: &Doc) -> bool {
    match doc {
        Doc::Text(text) => text.is_empty(),
        Doc::SourceBlank | Doc::ForgetBlank => true,
        Doc::Concat(docs, _) => docs.iter().all(is_empty),
        Doc::Indent(_, inner, _)
        | Doc::CommentIndent(_, _, inner, _)
        | Doc::Group(inner, _)
        | Doc::TaggedGroup(_, inner, _)
        | Doc::IndentIf(_, _, inner, _)
        | Doc::GroupIf(_, _, inner, _) => is_empty(inner),
        _ => false,
    }
}

impl Doc {
    /// Whether the document contains the line break after a trailing `//`
    /// comment that [`place_comment_breaks`] has not placed yet.
    pub(crate) fn has_comment_break(&self) -> bool {
        match self {
            Doc::CommentBreak => true,
            Doc::Concat(docs, _) => docs.iter().any(Doc::has_comment_break),
            Doc::Indent(_, inner, _)
            | Doc::CommentIndent(_, _, inner, _)
            | Doc::Group(inner, _)
            | Doc::TaggedGroup(_, inner, _)
            | Doc::IndentIf(_, _, inner, _)
            | Doc::GroupIf(_, _, inner, _)
            | Doc::FillBreak(_, inner, _)
            | Doc::Align(inner, _)
            | Doc::Lambda(_, _, inner, _) => inner.has_comment_break(),
            _ => false,
        }
    }
}

/// `items` separated by `separator` followed by a `Line`.
#[cfg(test)]
pub(crate) fn join_lines(items: Vec<Doc>, separator: &str) -> Doc {
    let mut docs = Vec::with_capacity(items.len() * 3);
    for (i, item) in items.into_iter().enumerate() {
        if i > 0 {
            docs.push(text(separator));
            docs.push(Doc::Line);
        }
        docs.push(item);
    }
    concat(docs)
}
