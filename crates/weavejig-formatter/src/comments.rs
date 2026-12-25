//! Decides which token each comment belongs to.
//!
//! Comments are not part of the grammar, so the formatter carries them along
//! with tokens: a comment on the line of a token trails that token, and one on
//! a line of its own leads the next token. Some comments that have code on both
//! sides lead as well: after an opening bracket, one that names a parameter
//! (`/* name= */ value`), and Javadoc.

use std::collections::HashMap;

use weavejig_syntax::{SyntaxKind, SyntaxNode, SyntaxToken, TextSize, first_token};

use crate::imports::DOCUMENTED;

#[derive(Debug, Clone)]
pub(crate) struct Comment {
    pub(crate) text: String,
    /// `// ...` rather than `/* ... */`.
    pub(crate) is_line: bool,
    /// Line breaks between the previous token or comment and this comment.
    pub(crate) newlines_before: u32,
    /// Starts a line in the source, but code follows it there: `/* a */ b`.
    /// It only has to start a line if what it is part of does not fit on one.
    pub(crate) before_code: bool,
    /// Several `///` lines that document the declaration after them.
    pub(crate) is_markdown: bool,
    /// `/// text` at the end of a line that does not end a statement. It is
    /// moved to a line of its own, but documents nothing.
    after_code: bool,
}

impl Comment {
    /// Whether the comment has to start a line.
    pub(crate) fn starts_line(&self) -> bool {
        self.newlines_before > 0 && !self.before_code
    }

    pub(crate) fn is_javadoc(&self) -> bool {
        self.text.starts_with("/**") && self.text.len() > 4 && !self.is_banner()
    }

    /// Whether this starts with `/***`, which makes it a comment like any
    /// other, but for the `*` that each of its lines gets.
    pub(crate) fn is_banner(&self) -> bool {
        self.text.starts_with("/***")
    }

    /// Whether this is Javadoc of either kind, or is taken for it: any
    /// comment that starts with `///` is.
    pub(crate) fn documents(&self) -> bool {
        self.is_javadoc() || self.text.starts_with("///")
    }

    /// Whether a field that this is in front of gets blank lines around it.
    /// Anything that starts like Javadoc will do, even `/**/`.
    pub(crate) fn spaces_out(&self) -> bool {
        self.text.starts_with("/**") || self.text.starts_with("///")
    }

    /// Whether this is Javadoc, or `/// text`, which belongs to what comes
    /// after it even at the end of a line.
    fn leads(&self) -> bool {
        self.is_javadoc()
            || self
                .text
                .strip_prefix("///")
                .is_some_and(|text| text.starts_with(char::is_whitespace))
    }

    /// Whether this names the argument after it: `/* name= */ value`. Any
    /// words will do as a name.
    fn names_argument(&self) -> bool {
        self.text
            .strip_prefix("/*")
            .and_then(|text| text.strip_suffix("*/"))
            .and_then(|body| body.trim_end().strip_suffix('='))
            .is_some_and(|name| {
                !name.is_empty()
                    && name.chars().all(|c| {
                        c.is_ascii_alphanumeric()
                            || c.is_ascii_whitespace()
                            || matches!(c, '_' | '-')
                    })
            })
    }
}

#[derive(Debug, Default)]
pub(crate) struct TokenTrivia {
    /// Comments printed before the token.
    pub(crate) leading: Vec<Comment>,
    /// Comments printed after the token, on its line.
    pub(crate) trailing: Vec<Comment>,
    /// `{ /* ... */`: comments that follow an opening brace on its line, but
    /// are printed on lines of their own.
    pub(crate) after_brace: Vec<Comment>,
    /// Line breaks between the last leading comment (or, without one, the
    /// previous token) and the token.
    pub(crate) newlines_before: u32,
}

impl TokenTrivia {
    /// Puts the comments that share the line of the token on the line before.
    fn stay_on_line(&mut self) {
        for comment in &mut self.leading {
            if comment.before_code {
                comment.newlines_before = 0;
                comment.before_code = false;
            }
        }
    }

    /// Whether the source has an empty line before the token, or before the
    /// first of its leading comments.
    pub(crate) fn blank_line_before(&self) -> bool {
        self.leading
            .first()
            .map_or(self.newlines_before, |c| c.newlines_before)
            >= 2
    }
}

#[derive(Debug, Default)]
pub(crate) struct Comments {
    /// Keyed by the start offset of the token.
    tokens: HashMap<TextSize, TokenTrivia>,
    /// Comments after the last token of the file.
    pub(crate) at_end: Vec<Comment>,
}

impl Comments {
    pub(crate) fn of(&self, token_start: TextSize) -> Option<&TokenTrivia> {
        self.tokens.get(&token_start)
    }

    pub(crate) fn collect(root: &SyntaxNode) -> Comments {
        let mut comments = Comments::default();
        let mut previous: Option<(TextSize, SyntaxKind)> = None;
        let mut pending: Vec<Comment> = Vec::new();
        let mut newlines = 0u32;

        let mut token = root.first_token();
        while let Some(current) = token {
            match current.kind() {
                SyntaxKind::WHITESPACE => newlines += count_newlines(current.text()),
                kind if kind.is_comment() => {
                    pending.push(Comment {
                        text: current.text().to_string(),
                        is_line: kind == SyntaxKind::LINE_COMMENT,
                        newlines_before: newlines,
                        before_code: false,
                        is_markdown: false,
                        after_code: false,
                    });
                    newlines = 0;
                }
                _ => {
                    let start = current.text_range().start();
                    let documented =
                        pending.iter().any(Comment::documents) && is_documented(&current);
                    if documented {
                        comments.attach_markdown(previous, &mut pending);
                    }
                    comments.attach_to_previous(previous, &mut pending, &mut newlines);
                    // What `/* name= */` is in front of stays on its line, but
                    // not if there are spaces at the end of that line, or on
                    // an empty one.
                    if pending.last().is_some_and(Comment::names_argument)
                        && current.prev_token().is_some_and(|space| {
                            let breaks = ['\n', '\r'];
                            !space.text().trim_start_matches(breaks).contains(breaks)
                        })
                    {
                        newlines = 0;
                    }
                    if !pending.is_empty() || newlines > 0 {
                        let after_line_comment = previous
                            .and_then(|(start, _)| comments.tokens.get(&start))
                            .and_then(|trivia| trivia.trailing.last())
                            .is_some_and(|comment| comment.is_line);
                        let trivia = comments.tokens.entry(start).or_default();
                        trivia.leading = std::mem::take(&mut pending);
                        trivia.newlines_before = newlines;
                        note_comments_before_code(trivia, after_line_comment);

                        if never_starts_line(&current) {
                            trivia.stay_on_line();
                        }
                        if documented {
                            join_markdown(&mut trivia.leading);
                        }
                    }
                    previous = Some((start, current.kind()));
                    newlines = 0;
                }
            }
            token = current.next_token();
        }

        // End of input ends the line, so same-line comments trail the last token.
        comments.attach_to_previous(previous, &mut pending, &mut 1);
        comments.at_end = pending;
        comments
    }

    /// Moves the Javadoc or `///` lines that start on the line of a closing brace to that
    /// brace, and marks others that follow code. `pending` comes before a
    /// declaration.
    fn attach_markdown(
        &mut self,
        previous: Option<(TextSize, SyntaxKind)>,
        pending: &mut Vec<Comment>,
    ) {
        let Some((start, kind)) = previous.filter(|(_, kind)| *kind != SyntaxKind::SEMI) else {
            return;
        };
        if pending[0].newlines_before > 0 || !pending[0].leads() {
            return;
        }
        pending[0].newlines_before = 1;
        pending[0].after_code = true;
        if kind == SyntaxKind::R_BRACE {
            let length = pending
                .iter()
                .take_while(|c| c.newlines_before == 1 && c.leads())
                .count();
            let trivia = self.tokens.entry(start).or_default();
            trivia.trailing = pending.drain(..length).collect();
        }
    }

    /// Moves the comments at the front of `pending` that belong to the token
    /// before them to that token. `newlines_after` is the number of line
    /// breaks after the last pending comment.
    fn attach_to_previous(
        &mut self,
        previous: Option<(TextSize, SyntaxKind)>,
        pending: &mut Vec<Comment>,
        newlines_after: &mut u32,
    ) {
        let Some((start, kind)) = previous else {
            return;
        };
        let mut count = count_trailing(kind, pending, *newlines_after);
        // `(/* a */` at the end of a line: the comment gets a line of its own.
        if matches!(kind, SyntaxKind::L_PAREN | SyntaxKind::LT | SyntaxKind::DOT)
            && pending[..count].first().is_some_and(|c| !c.is_line)
        {
            for comment in &mut pending[..count] {
                comment.newlines_before = comment.newlines_before.max(1);
            }
            count = 0;
        }
        if let Some(next) = pending.get_mut(count).filter(|next| next.leads()) {
            next.newlines_before = next.newlines_before.max(1);
        }
        if count == 0 {
            return;
        }
        // To Java, `///` lines that follow each other are one comment.
        if pending[count - 1].text.starts_with("///") {
            let more = pending[count..]
                .iter()
                .take_while(|c| c.newlines_before == 1 && c.text.starts_with("///"))
                .count();
            for next in pending.drain(count..count + more).collect::<Vec<_>>() {
                let joined = &mut pending[count - 1].text;
                joined.push('\n');
                joined.push_str(&next.text);
            }
        }
        let trailing: Vec<Comment> = pending.drain(..count).collect();
        let trivia = self.tokens.entry(start).or_default();
        if kind == SyntaxKind::L_BRACE && !trailing[0].is_line {
            trivia.after_brace = trailing;
            // What follows starts a new line, whether or not it did before.
            let next = pending
                .first_mut()
                .map_or(newlines_after, |comment| &mut comment.newlines_before);
            *next = (*next).max(1);
        } else {
            trivia.trailing = trailing;
        }
    }
}

/// Whether a token starts a declaration that can have Javadoc.
fn is_documented(token: &SyntaxToken) -> bool {
    token
        .parent_ancestors()
        .take_while(|node| first_token(node).as_ref() == Some(token))
        .any(|node| DOCUMENTED.contains(&node.kind()))
}

/// Makes one comment of the last `///` lines that follow each other, if
/// there is no `/** ... */` after them.
fn join_markdown(comments: &mut Vec<Comment>) {
    let Some(last) = comments.iter().rposition(Comment::documents) else {
        return;
    };
    if !comments[last].is_line {
        return;
    }
    let mut start = last;
    while start > 0
        && comments[start].newlines_before == 1
        && comments[start - 1].is_line
        && comments[start - 1].documents()
    {
        start -= 1;
    }
    if comments[start].after_code {
        return;
    }
    let lines: Vec<Comment> = comments.drain(start + 1..=last).collect();
    let joined = &mut comments[start];
    joined.is_markdown = true;
    for line in lines {
        joined.text.push('\n');
        joined.text.push_str(&line.text);
    }
}

/// Whether no line can begin with a token, as it belongs with what is before
/// it: `f(`, `new A`, `for (int a`.
fn never_starts_line(token: &SyntaxToken) -> bool {
    use SyntaxKind::*;
    // The largest node that starts with the token, but not with what comes
    // before it, and the one around that.
    let mut node = token.parent();
    while let Some(parent) = node
        .as_ref()
        .filter(|node| first_token(node).as_ref() == Some(token))
        .and_then(SyntaxNode::parent)
    {
        node = Some(parent);
    }
    let Some(parent) = node.map(|node| node.kind()) else {
        return false;
    };
    let before = weavejig_syntax::prev_significant_token(token);
    if before
        .as_ref()
        .is_some_and(|before| before.kind().is_modifier_keyword())
    {
        return matches!(
            parent,
            MODIFIERS | FIELD_DECL | LOCAL_VAR_DECL | ENUM_DECL | ANNOTATION_TYPE_DECL
        );
    }
    match token.kind() {
        L_PAREN => matches!(
            parent,
            METHOD_CALL
                | NEW_EXPR
                | METHOD_DECL
                | CONSTRUCTOR_DECL
                | ANNOTATION
                | IF_STMT
                | FOR_STMT
                | FOREACH_STMT
        ),

        R_PAREN => matches!(parent, ARG_LIST | PARAM_LIST),
        L_BRACE => match parent {
            METHOD_DECL | CONSTRUCTOR_DECL | LAMBDA_EXPR => true,
            IF_STMT | TRY_STMT => before.is_some_and(|before| before.kind() == R_PAREN),
            _ => false,
        },
        R_BRACE => parent == ARRAY_INIT,
        SEMI => matches!(parent, FIELD_DECL | LOCAL_VAR_DECL),
        EQ => parent == RESOURCE,
        _ if parent == ASSERT_STMT => true,
        COLON if before.is_some_and(|before| before.kind() == DEFAULT_KW) => false,
        COLON => matches!(parent, FOREACH_STMT | SWITCH_GROUP | CASE_LABEL),
        ARROW => matches!(parent, SWITCH_RULE | CASE_LABEL),
        IDENT => matches!(
            parent,
            NEW_EXPR
                | BREAK_STMT
                | CONTINUE_STMT
                | METHOD_DECL
                | FOREACH_STMT
                | RESOURCE
                | ANNOTATION
                | FIELD_DECL
                | LOCAL_VAR_DECL
                | ENUM_DECL
        ),
        kind => parent == FOREACH_STMT && kind.is_primitive_type(),
    }
}

/// Finds the comments in front of a token that share its line. One that
/// follows a `//` comment always needs a line break before it.
fn note_comments_before_code(trivia: &mut TokenTrivia, after_line_comment: bool) {
    for comment in &mut trivia.leading {
        if comment.names_argument() {
            comment.newlines_before = comment.newlines_before.max(1);
        }
    }
    if trivia.newlines_before > 0 {
        return;
    }
    for i in (0..trivia.leading.len()).rev() {
        let after_line_comment = match i.checked_sub(1) {
            Some(previous) => trivia.leading[previous].is_line,
            None => after_line_comment,
        };
        let comment = &mut trivia.leading[i];
        if comment.is_line || comment.is_javadoc() || after_line_comment {
            break;
        }
        comment.before_code = comment.newlines_before > 0;
    }
}

/// How many of the `pending` comments trail the token of kind `previous` that
/// comes before them.
fn count_trailing(previous: SyntaxKind, pending: &[Comment], newlines_after: u32) -> usize {
    let same_line = pending
        .iter()
        .take_while(|c| c.newlines_before == 0 && !c.names_argument() && !c.leads())
        .count();
    let line_ends = match pending.get(same_line) {
        Some(next) => next.newlines_before > 0 || next.leads(),
        None => newlines_after > 0,
    };
    if line_ends {
        same_line
    } else if matches!(
        previous,
        SyntaxKind::L_PAREN | SyntaxKind::LT | SyntaxKind::DOT
    ) {
        0
    } else {
        pending
            .iter()
            .take_while(|c| !c.is_javadoc() && !c.names_argument())
            .count()
    }
}

fn count_newlines(text: &str) -> u32 {
    let bytes = text.as_bytes();
    let mut count = 0;
    for (i, byte) in bytes.iter().enumerate() {
        match byte {
            b'\n' => count += 1,
            b'\r' if bytes.get(i + 1) != Some(&b'\n') => count += 1,
            _ => {}
        }
    }
    count
}
