//! Lists between brackets: arguments, parameters and array initializers.

use weavejig_syntax::{
    NodeOrToken, SyntaxElement, SyntaxKind::*, SyntaxNode, SyntaxToken, child_node, first_token,
    last_token, significant_children,
};

use super::{Formatter, LambdaPlace, first_of, is_block_lambda, last_of};
use crate::comments::Comment;
use crate::doc::{
    Doc, Lambda, Tag, concat, fill_break, fill_break_after, group, group_if, indent, lambda,
    tagged_group,
};
use crate::width::width;

impl Formatter<'_> {
    /// A parenthesised, comma-separated list. If it does not fit after the
    /// `(`, it moves to the next line; if it still does not fit, every item
    /// gets its own line. `one_per_line`, if given, tags that last step.
    /// The parameters take the next line if the group `after` has wrapped.
    ///
    /// Arguments have three more layouts:
    ///
    /// - a lambda that is the only argument starts on the line of the call;
    /// - arguments written two to a line, as the keys and values of
    ///   `ImmutableMap.of`, stay that way (see [`Formatter::table_width`]);
    /// - short arguments fill lines instead of taking one each;
    /// - the arguments after a format string wrap apart from it: all on
    ///   the line after it, or one per line.
    pub(super) fn list(
        &self,
        node: &SyntaxNode,
        one_per_line: Option<Tag>,
        after: Option<Tag>,
    ) -> Option<Doc> {
        let doc = self.list_layout(node, one_per_line, after)?;

        Some(match node.kind() {
            LAMBDA_PARAMS => doc,
            _ => self.continued(doc),
        })
    }

    fn list_layout(
        &self,
        node: &SyntaxNode,
        one_per_line: Option<Tag>,
        after: Option<Tag>,
    ) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let (open, rest) = elements.split_first()?;
        let (close, items) = rest.split_last()?;
        if items.is_empty() {
            return Some(indent(
                self.continuation_indent(),
                concat(vec![self.element(open), self.element(close)]),
            ));
        }
        let continuation = self.continuation_indent();
        // The first parameter of a lambda never leaves the `(`.
        if node.kind() == LAMBDA_PARAMS {
            return Some(concat(vec![
                self.element(open),
                group(indent(
                    continuation,
                    concat(vec![self.comma_separated(items), self.element(close)]),
                )),
            ]));
        }
        let wrapped = |build: &dyn Fn() -> Doc| {
            let (mut before, inner) = self.with_first_comments_apart(items, build);
            let inner = match one_per_line {
                Some(tag) => tagged_group(tag, inner),
                None => group(inner),
            };
            before.insert(0, Doc::SoftLine);
            before.push(inner);
            // Not so for parameters, where the `)` is outside the group.
            if node.kind() == PARAM_LIST {
                let inner = indent(continuation, concat(before));
                return concat(vec![
                    self.element(open),
                    match after {
                        Some(after) => group_if(after, inner),
                        None => group(inner),
                    },
                    self.element(close),
                ]);
            }
            // The `)` is inside the indentation, as in google-java-format:
            // after `f(a, b // why`, it starts a line indented like `a`. And
            // since the group encloses it, that line break breaks the group.
            before.push(self.element(close));
            concat(vec![
                self.element(open),
                group(indent(continuation, concat(before))),
            ])
        };
        // `@A(x = {1, 2}, y = 3)`: several named values, one of them an
        // array, take a line each.
        let pairs: Vec<&SyntaxElement> = items
            .iter()
            .filter(|item| item.kind() == ANNOTATION_PAIR)
            .collect();
        let has_array = |pair: &&SyntaxElement| {
            pair.as_node()
                .is_some_and(|pair| pair.children().any(|child| child.kind() == ARRAY_INIT))
        };
        if node.kind() == ANNOTATION_ARGS && pairs.len() > 1 && pairs.iter().any(has_array) {
            let mut inner = Vec::new();
            for value in items.split_inclusive(|el| el.kind() == COMMA) {
                inner.push(Doc::HardLine);
                inner.push(self.spaced(value));
            }
            return Some(concat(vec![
                self.element(open),
                indent(continuation, concat(inner)),
                self.element(close),
            ]));
        }
        // `@SuppressWarnings({"a", "b"})`: the array's braces stay with the
        // parentheses.
        if let [NodeOrToken::Node(only)] = items
            && node.kind() == ANNOTATION_ARGS
            && only.kind() == ARRAY_INIT
        {
            return Some(concat(vec![
                self.element(open),
                self.node(only),
                self.element(close),
            ]));
        }
        // `@A(x = 1, y = 2)`: several named values that do not fit after
        // the `(` take a line each.
        if node.kind() == ANNOTATION_ARGS && pairs.len() > 1 {
            let (mut inner, values) =
                self.with_first_comments_apart(items, || self.comma_separated(items));
            inner.insert(0, Doc::SoftLine);
            inner.push(values);
            inner.push(self.element(close));
            return Some(concat(vec![
                self.element(open),
                group(indent(continuation, concat(inner))),
            ]));
        }
        if node.kind() != ARG_LIST {
            return Some(wrapped(&|| self.comma_separated(items)));
        }

        // A comment after the `(` puts every argument on a line of its own.
        let open_commented = open
            .as_token()
            .and_then(|open| self.trivia(open))
            .is_some_and(|trivia| trivia.trailing.iter().any(|comment| comment.is_line));
        if let [NodeOrToken::Node(only)] = items
            && only.kind() == LAMBDA_EXPR
            && !open_commented
            && !self.lambda_head_commented(only)
            && !child_node(only, LAMBDA_PARAMS).is_some_and(|params| {
                params
                    .children()
                    .filter_map(|param| child_node(&param, MODIFIERS))
                    .any(|modifiers| self.annotations_have_lines(&modifiers))
            })
        {
            let block = is_block_lambda(only);
            // The body of an anonymous class goes on after its arguments, too.
            let place = self
                .lambda_places
                .borrow()
                .get(&node.text_range().start())
                .copied()
                .or_else(|| {
                    let parent = node.parent()?;
                    child_node(&parent, CLASS_BODY).map(|_| LambdaPlace::InChain)
                });
            if !block {
                // A comment after the lambda puts the `)` on a line of its
                // own, and then the lambda is an ordinary argument.
                let commented = last_token(only)
                    .and_then(|last| {
                        self.trivia(&last)
                            .map(|t| t.trailing.iter().any(|c| c.is_line))
                    })
                    .unwrap_or(false);
                if commented {
                    return Some(wrapped(&|| self.comma_separated(items)));
                }
            }
            // `f(() -> value)`, or the lambda on the next line if it fits
            // there, or `f(() ->` with the value below.
            if place.is_none_or(|place| place == LambdaPlace::InChain && !block) {
                let parts: Vec<SyntaxElement> = significant_children(only).collect();
                let head = self.spaced(&parts[..parts.len() - 1]).flat_width();
                // The `{` of a block belongs to the head.
                let head = if block { head + " {".len() } else { head };
                // `f(/* name= */ x -> ..`: the comment stays with the `(`,
                // even if it is on the next line in the source.
                let (comments, value) =
                    self.with_first_comments_apart(items, || self.element(&items[0]));
                let value = concat(vec![group(concat(comments)), value]);
                let from_line = place.is_none();
                return Some(concat(vec![
                    self.element(open),
                    lambda(continuation, Lambda { head, from_line }, value),
                    self.element(close),
                ]));
            }
        }
        let arguments: Vec<&[SyntaxElement]> =
            items.split_inclusive(|el| el.kind() == COMMA).collect();
        // Arguments keep their rows only as pairs, with none left over.
        if arguments.len().is_multiple_of(2) && self.table_width(&arguments) == Some(2) {
            let mut inner = Vec::new();
            for pair in arguments.chunks(2) {
                inner.push(Doc::HardLine);
                let (comments, key) = self.item_with_comments_apart(pair[0]);
                inner.extend(comments);
                let mut row = vec![key];
                if let Some(value) = pair.get(1) {
                    row.push(Doc::Line);
                    row.push(self.spaced(value));
                }
                inner.push(group(indent(continuation, concat(row))));
            }
            // As in `wrapped`, the `)` is indented like the arguments if a
            // trailing comment puts it on a line of its own.
            inner.push(self.element(close));
            return Some(concat(vec![
                self.element(open),
                indent(continuation, concat(inner)),
            ]));
        }
        if let Some((first, others)) = arguments.split_first()
            && others.len() > 1
            && is_format_string(first)
        {
            let rest: Vec<SyntaxElement> = others
                .iter()
                .flat_map(|item| item.iter().cloned())
                .collect();
            return Some(wrapped(&|| {
                concat(vec![
                    self.spaced(first),
                    Doc::Line,
                    group(if self.fills(others) {
                        self.filled(others)
                    } else {
                        self.comma_separated(&rest)
                    }),
                ])
            }));
        }
        if self.fills(&arguments) {
            return Some(wrapped(&|| self.filled(&arguments)));
        }
        Some(wrapped(&|| self.comma_separated(items)))
    }

    /// Whether a comment has a line to itself in front of a lambda, or a `//`
    /// comment ends a line of it before its body or comes right after it. Then the lambda, as the only argument
    /// of a call, does not start on the line of the call.
    fn lambda_head_commented(&self, lambda: &SyntaxNode) -> bool {
        let elements: Vec<SyntaxElement> = significant_children(lambda).collect();
        let head = elements.len().saturating_sub(1);
        let own_line = first_token(lambda)
            .and_then(|first| self.trivia(&first))
            .is_some_and(|trivia| trivia.leading.iter().any(Comment::starts_line));
        own_line
            || self.is_commented(&elements[..head])
            || self.ends_in_line_comment(&NodeOrToken::Node(lambda.clone()))
    }

    /// Items, each with its comma, that fill lines: a line break goes only
    /// where the next item no longer fits.
    pub(super) fn filled(&self, items: &[&[SyntaxElement]]) -> Doc {
        let Some((first, rest)) = items.split_first() else {
            return concat(Vec::new());
        };
        let (first, rest) = self.filled_from(first, rest);
        concat(vec![first, rest])
    }

    /// `first`, and the items that fill the lines after it. An item that has
    /// several lines does not share them with another, unless that is for a
    /// comment in front of it or behind it.
    fn filled_from(&self, first: &[SyntaxElement], items: &[&[SyntaxElement]]) -> (Doc, Doc) {
        let has_comments = |token: Option<SyntaxToken>| {
            token
                .and_then(|token| self.trivia(&token))
                .is_some_and(|trivia| !trivia.leading.is_empty() || !trivia.trailing.is_empty())
        };
        // The item, its tag if what follows depends on it, and the break it
        // needs in front if it cannot fill the line.
        let laid_out = |item: &[SyntaxElement]| {
            let first = first_of(&item[0]);
            let last = last_of(&item[0]);
            let on_own_line = first
                .as_ref()
                .and_then(|first| self.trivia(first))
                .and_then(|trivia| trivia.leading.first())
                .is_some_and(|comment| comment.newlines_before > 0);
            let commented = has_comments(first)
                || has_comments(last.clone())
                || item[1..].iter().any(|comma| has_comments(first_of(comma)));
            let value = self.element(&item[0]);
            let has_lines = value.has_lines();
            let tag = self.tag();
            let doc = tagged_group(
                tag,
                concat(vec![value, self.spaced_after(last, &item[1..])]),
            );
            let tag = (has_lines || !commented).then_some(tag);
            let before = if has_lines {
                Some(Doc::HardLine)
            } else {
                on_own_line.then_some(Doc::Line)
            };
            (doc, tag, before)
        };
        let (first, mut previous, _) = laid_out(first);
        let mut rest = Vec::new();
        for item in items {
            let (item, tag, before) = laid_out(item);
            if let Some(before) = before {
                rest.push(before);
                rest.push(item);
            } else {
                rest.push(match previous {
                    Some(previous) => fill_break_after(previous, item),
                    None => fill_break(item),
                });
            }
            previous = tag;
        }
        (first, concat(rest))
    }

    /// Whether an item of a list is short enough for the list to be filled:
    /// under ten characters in the source, whatever they are, and counting
    /// comments after it.
    pub(super) fn is_short(&self, item: &[SyntaxElement]) -> bool {
        let Some(value) = item.first() else {
            return false;
        };
        let length: usize = match value {
            NodeOrToken::Node(node) => node
                .descendants_with_tokens()
                .filter_map(|element| element.into_token())
                .map(|token| width(token.text()))
                .sum(),
            NodeOrToken::Token(token) => width(token.text()),
        };
        let comments = last_of(value).map_or(0, |last| self.width_of_trailing_comments(&last));
        length + comments < 10
    }

    /// The length in the source of the comments in front of an item of a list,
    /// with the space after them. Those behind a comma belong to the comma.
    fn length_of_comments_before(&self, item: &[SyntaxElement], is_first: bool) -> usize {
        let Some(first) = item.first().and_then(first_of) else {
            return 0;
        };
        let comments = self
            .trivia(&first)
            .map_or(&[][..], |trivia| &trivia.leading);
        let own = comments
            .iter()
            .position(|comment| is_first || comment.newlines_before > 0)
            .map_or(0, |i| comments.len() - i);
        let mut length = 0;
        std::iter::successors(first.prev_token(), SyntaxToken::prev_token)
            .filter_map(|token| {
                length += width(token.text());
                token.kind().is_comment().then_some(length)
            })
            .take(own)
            .last()
            .unwrap_or(0)
    }

    /// The columns that the comments after a token add to it, each with the
    /// space in front of it, if there is one in the source.
    fn width_of_trailing_comments(&self, token: &SyntaxToken) -> usize {
        let comments = self.trivia(token).map_or(0, |trivia| trivia.trailing.len());
        let after = std::iter::successors(token.next_token(), SyntaxToken::next_token);
        let mut spaces = 0;
        after
            .filter_map(|token| {
                if token.kind().is_comment() {
                    Some(std::mem::take(&mut spaces) + width(token.text()))
                } else {
                    spaces = 1;
                    None
                }
            })
            .take(comments)
            .sum()
    }

    /// Whether the items of a list fill lines rather than take one each: when
    /// all are short, with the comments in front of them.
    fn fills(&self, items: &[&[SyntaxElement]]) -> bool {
        items.iter().enumerate().all(|(i, item)| {
            let comments = self.length_of_comments_before(item, i == 0);
            let value = usize::from(item[0].text_range().len());
            self.is_short(item) && (comments == 0 || comments + value < 10)
        })
    }

    /// Builds the items of a list with `build`, having taken out the
    /// comments in front of the first item: they are returned apart, to be
    /// printed where they do not make the items take a line each.
    pub(super) fn with_first_comments_apart<T>(
        &self,
        items: &[SyntaxElement],
        build: impl FnOnce() -> T,
    ) -> (Vec<Doc>, T) {
        let first = items.first().and_then(first_of);
        let trivia = first
            .as_ref()
            .and_then(|first| self.trivia(first))
            .filter(|trivia| !trivia.leading.is_empty());
        let (Some(first), Some(trivia)) = (first.as_ref(), trivia) else {
            return (Vec::new(), build());
        };
        let start = first.text_range().start();
        if self.skip_leading.get() == Some(start) {
            return (Vec::new(), build());
        }
        let mut comments = Vec::new();
        self.leading_comments_spaced(trivia, true, &mut comments);
        let previous = self.skip_leading.replace(Some(start));
        let doc = build();
        self.skip_leading.set(previous);
        (comments, doc)
    }

    /// How many items the source puts on each line of a list that it
    /// writes as a table, or `None` if it is not written as one.
    ///
    /// As google-java-format sees it, a table has at least two rows. Each
    /// row starts in the column of the first item, which may itself be on
    /// the line of the opening bracket, and nothing starts to the left of
    /// that column. All rows are as long as the first, except that the last
    /// of three or more may be shorter. And the columns hold like things:
    /// the first items of all rows are one kind of expression, and in every
    /// other column more than half of the rows agree on one.
    fn table_width(&self, items: &[&[SyntaxElement]]) -> Option<usize> {
        // One that starts on a line after `+=` or the like is not seen.
        if follows_compound_assignment(&first_of(items.first()?.first()?)?) {
            return None;
        }
        let mut rows: Vec<Vec<&SyntaxElement>> = Vec::new();
        let mut margin = 0;
        for (i, item) in items.iter().enumerate() {
            let value = item.first()?;
            let column = self.source_column(&with_comments_before(first_of(value)?));
            if i == 0 {
                margin = column;
            }
            match column.cmp(&margin) {
                std::cmp::Ordering::Less => return None,
                std::cmp::Ordering::Equal => rows.push(vec![value]),
                std::cmp::Ordering::Greater => rows.last_mut()?.push(value),
            }
        }
        let width = rows.first()?.len();
        let (last, full) = rows.split_last()?;
        let regular = match full.len() {
            0 => false,
            1 => last.len() == width,
            _ => full.iter().all(|row| row.len() == width) && last.len() <= width,
        };
        if !regular {
            return None;
        }
        let agree = |column: usize, at_least: usize| {
            let mut kinds: Vec<String> = rows
                .iter()
                .filter_map(|row| row.get(column))
                .map(|value| expression_kind(value))
                .collect();
            kinds.sort();
            kinds
                .chunk_by(|a, b| a == b)
                .any(|same| same.len() >= at_least)
        };
        (agree(0, rows.len()) && (1..width).all(|column| agree(column, rows.len() / 2 + 1)))
            .then_some(width)
    }

    /// An item of a list, with its comma, and apart from it the comments in
    /// front of it: for a caller that groups the item, which comments on
    /// lines of their own must not break.
    fn item_with_comments_apart(&self, item: &[SyntaxElement]) -> (Vec<Doc>, Doc) {
        self.with_first_comments_apart(item, || self.spaced(item))
    }

    pub(super) fn comma_separated(&self, items: &[SyntaxElement]) -> Doc {
        let mut docs = Vec::new();
        // A comment after a parameter indents its `,`, but one in front of
        // it does not indent the parameter.
        if items.first().is_some_and(|item| item.kind() == PARAM) {
            for (i, item) in items.split_inclusive(|el| el.kind() == COMMA).enumerate() {
                if i > 0 {
                    docs.push(Doc::Line);
                }
                let (comments, param) = self.item_with_comments_apart(item);
                docs.extend(comments);
                docs.push(self.continued(param));
            }
            return concat(docs);
        }
        for (i, item) in items.iter().enumerate() {
            docs.push(self.element(item));
            if item.kind() == COMMA && i + 1 < items.len() {
                docs.push(Doc::Line);
            }
        }
        concat(docs)
    }

    /// `{a, b}`, or with the braces on their own lines if it does not fit.
    /// Values written as a table (see [`Formatter::table_width`]) keep
    /// their rows; a row that is too long fills further, indented lines.
    pub(super) fn array_init(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let (open, rest) = elements.split_first()?;
        let (close, items) = rest.split_last()?;
        let close = close.as_token()?;
        let ends_line = self.ends_in_line_comment(open);
        let (open, opening_comments) = self.open_brace(open.as_token()?);
        if items.is_empty() && opening_comments.is_none() && !self.has_dangling_comments(close) {
            let line = ends_line.then_some(Doc::HardLine);
            return Some(concat(
                [Some(open), line, Some(self.token(close))]
                    .into_iter()
                    .flatten()
                    .collect(),
            ));
        }
        // `/* a */ }`: the brace keeps the comment with it.
        let close_is_commented = self.trivia(close).is_some_and(|trivia| {
            trivia.newlines_before == 0
                && !trivia.leading.is_empty()
                && trivia
                    .leading
                    .iter()
                    .all(|c| !c.is_line && c.newlines_before == 0)
        });
        if close_is_commented && items.is_empty() && opening_comments.is_none() {
            return Some(concat(vec![open, self.token(close)]));
        }
        // `{,}`
        if let [comma] = items
            && comma.kind() == COMMA
            && opening_comments.is_none()
            && !node
                .descendants_with_tokens()
                .any(|el| el.kind().is_comment())
        {
            return Some(concat(vec![open, self.element(comma), self.token(close)]));
        }
        let opening_comments = opening_comments.map(|comments| {
            if items.is_empty() {
                comments
            } else {
                indent(self.block_indent(), comments)
            }
        });
        let values: Vec<&[SyntaxElement]> =
            items.split_inclusive(|el| el.kind() == COMMA).collect();
        let trailing_comma = items.last().is_some_and(|last| last.kind() == COMMA);
        // A table one value wide is one only if its first row is an array
        // with values of its own.
        let first = values.first().and_then(|value| value[0].as_node());
        let table = self
            .table_width(&values)
            .filter(|width| *width > 1 || first.is_some_and(is_table_row));
        if let Some(width) = table {
            let mut inner = Vec::from_iter(opening_comments);
            for row in values.chunks(width) {
                inner.push(Doc::HardLine);
                let (comments, (first, rest)) =
                    self.with_first_comments_apart(row[0], || self.filled_from(row[0], &row[1..]));
                inner.extend(comments);

                // What does not fit is indented, but not behind an array.
                let columns = if matches!(row[0][0].kind(), ARRAY_INIT | ARRAY_CREATION_EXPR) {
                    0
                } else {
                    self.continuation_indent()
                };
                inner.push(group(indent(columns, concat(vec![first, rest]))));
            }
            self.dangling_comments(close, &mut inner);
            return Some(concat(vec![
                open,
                indent(self.block_indent(), concat(inner)),
                self.before_close(close),
                self.token_without_leading(close),
            ]));
        }
        let commented_last = items
            .last()
            .is_some_and(|last| self.ends_in_line_comment(last));
        // A trailing comma puts the braces on lines of their own, and so
        // does a comment after the last value.
        let first = if trailing_comma || commented_last {
            Doc::HardLine
        } else {
            Doc::SoftLine
        };
        // In an annotation, values that do not fill lines wrap with the
        // braces: one per line as soon as the braces are on their own.
        let in_annotation = node
            .parent()
            .is_some_and(|parent| matches!(parent.kind(), ANNOTATION_ARGS | ANNOTATION_PAIR));
        let mut inner = if self.fills(&values) {
            vec![first, group(self.filled(&values))]
        } else if in_annotation {
            vec![first, self.comma_separated(items)]
        } else {
            // Comments in front of the first value do not make the values
            // wrap either.
            let (comments, values) =
                self.with_first_comments_apart(items, || self.comma_separated(items));
            let mut inner = vec![first];
            inner.extend(comments);
            inner.push(group(values));
            inner
        };
        if let Some(comments) = opening_comments {
            inner.insert(0, comments);
        }
        if close_is_commented {
            inner.push(Doc::SoftLine);
            return Some(group(concat(vec![
                open,
                indent(self.block_indent(), concat(inner)),
                self.token(close),
            ])));
        }
        // Comments before the `}` have lines to themselves, but do not make
        // the values wrap.
        let mut comments = Vec::new();
        self.dangling_comments(close, &mut comments);
        if !comments.is_empty() {
            return Some(concat(vec![
                group(concat(vec![
                    open,
                    indent(self.block_indent(), concat(inner)),
                ])),
                indent(self.block_indent(), concat(comments)),
                Doc::HardLine,
                self.token_without_leading(close),
            ]));
        }
        Some(group(concat(vec![
            open,
            indent(self.block_indent(), concat(inner)),
            Doc::SoftLine,
            self.token_without_leading(close),
        ])))
    }
}

/// The first of the comments in front of a token on its line, or the token.
fn with_comments_before(token: SyntaxToken) -> SyntaxToken {
    let before = std::iter::successors(token.prev_token(), SyntaxToken::prev_token);
    before
        .take_while(|before| {
            !before.text().contains('\n')
                && (before.kind() == WHITESPACE || before.kind().is_comment())
        })
        .filter(|before| before.kind().is_comment())
        .last()
        .unwrap_or(token)
}

/// Whether `+=`, or another operator like it, is in front of a token on its
/// line.
fn follows_compound_assignment(token: &SyntaxToken) -> bool {
    std::iter::successors(token.prev_token(), SyntaxToken::prev_token)
        .take_while(|before| !before.text().contains('\n'))
        .any(|before| before.kind().is_assignment_op() && before.text() != "=")
}

/// Whether a value is an array of two values or more, or one that has only
/// such an array in it. An array with an empty array among its values does
/// not count.
fn is_table_row(value: &SyntaxNode) -> bool {
    let Some(array) = nested_array(value) else {
        return false;
    };
    let mut values = array.children();
    match (values.next(), values.next()) {
        (None, _) => false,
        _ if ends_in_comma(&array) => true,
        (Some(only), None) => is_table_row(&only),
        (Some(_), Some(_)) => !array.children().any(|value| has_empty_array(&value)),
    }
}

/// The braces of `{a, b}` or `new int[] {a, b}`.
fn nested_array(value: &SyntaxNode) -> Option<SyntaxNode> {
    match value.kind() {
        ARRAY_INIT => Some(value.clone()),
        ARRAY_CREATION_EXPR => child_node(value, ARRAY_INIT),
        _ => None,
    }
}

fn has_empty_array(value: &SyntaxNode) -> bool {
    nested_array(value).is_some_and(|array| {
        array.children().next().is_none() || array.children().any(|value| has_empty_array(&value))
    })
}

fn ends_in_comma(array: &SyntaxNode) -> bool {
    let commas = significant_children(array).filter(|child| child.kind() == COMMA);
    commas.count() == array.children().count()
}

/// What kind of expression an item of a list is, as far as lining up the
/// columns of a table goes: `1` and `-2` are alike, `1` and `"a"` are not,
/// and neither are `a + b` and `a - b`.
fn expression_kind(element: &SyntaxElement) -> String {
    let NodeOrToken::Node(node) = element else {
        return format!("{:?}", element.kind());
    };
    let tokens = || {
        significant_children(node)
            .filter_map(|el| el.into_token())
            .map(|token| token.text().to_string())
            .collect::<String>()
    };
    match node.kind() {
        LITERAL => {
            let Some(token) = first_token(node) else {
                return "literal".to_string();
            };
            let text = token.text();
            match token.kind() {
                INT_LITERAL if text.ends_with(['l', 'L']) => "long",
                INT_LITERAL => "int",
                FLOAT_LITERAL if text.ends_with(['f', 'F']) => "float",
                FLOAT_LITERAL => "double",
                CHAR_LITERAL => "char",
                STRING_LITERAL | TEXT_BLOCK => "string",
                NULL_KW => "null",
                _ => "boolean",
            }
            .to_string()
        }
        // `-1` is like `1`, and `!a` like `a`.
        PREFIX_EXPR | POSTFIX_EXPR => node
            .children()
            .next()
            .map(|operand| expression_kind(&NodeOrToken::Node(operand)))
            .unwrap_or_default(),
        BINARY_EXPR => format!("binary {}", tokens()),
        ASSIGN_EXPR => format!("assign {}", tokens()),
        FIELD_ACCESS | CLASS_LITERAL => "select".to_string(),
        NAME_EXPR | THIS_EXPR | SUPER_EXPR => "name".to_string(),
        ARRAY_CREATION_EXPR | ARRAY_INIT => "array".to_string(),
        kind => format!("{kind:?}"),
    }
}

/// Whether an argument is a format string: a string literal or text block
/// with a `%` or a `{0}` in it, or a concatenation of string literals with
/// one.
fn is_format_string(argument: &[SyntaxElement]) -> bool {
    let Some(NodeOrToken::Node(value)) = argument.first() else {
        return false;
    };
    let tokens: Vec<SyntaxToken> = value
        .descendants_with_tokens()
        .filter_map(|el| el.into_token())
        .filter(|token| !token.kind().is_trivia())
        .collect();
    let placeholder = |text: &str| {
        text.contains('%')
            || text
                .as_bytes()
                .windows(3)
                .any(|window| window[0] == b'{' && window[1].is_ascii_digit() && window[2] == b'}')
    };
    tokens
        .iter()
        .all(|token| matches!(token.kind(), STRING_LITERAL | TEXT_BLOCK | PLUS))
        && tokens.iter().any(|token| placeholder(token.text()))
}
