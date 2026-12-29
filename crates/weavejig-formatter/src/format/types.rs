//! Types, type parameters and the patterns made of types.

use weavejig_syntax::{
    NodeOrToken, SyntaxElement, SyntaxKind::*, SyntaxNode, last_token, significant_children,
};

use super::{Formatter, parent_is};
use crate::doc::{
    Doc, comment_indent, concat, fill_break_after, group, group_if, indent, space, tagged_group,
};

impl Formatter<'_> {
    /// `public static class Name`: a name that is too long for the line
    /// takes what is in front of it to the next.
    pub(super) fn type_name(&self, node: &SyntaxNode, elements: &[SyntaxElement]) -> Doc {
        let doc = self.spaced(elements);
        if self.any_comment(elements, |comment| comment.newlines_before > 0) {
            return doc;
        }

        match (node.kind(), elements) {
            (ENUM_DECL | ANNOTATION_TYPE_DECL, [before @ .., name]) => concat(vec![
                self.spaced(before),
                group(indent(
                    if node.kind() == ENUM_DECL {
                        self.continuation_indent()
                    } else {
                        0
                    },
                    concat(vec![Doc::Line, self.element(name)]),
                )),
            ]),
            (_, [NodeOrToken::Node(modifiers), rest @ ..])
                if last_token(modifiers).is_some_and(|last| {
                    last.parent()
                        .is_some_and(|parent| parent.kind() == MODIFIERS)
                }) =>
            {
                concat(vec![
                    self.node(modifiers),
                    group(concat(vec![Doc::Line, self.spaced(rest)])),
                ])
            }
            _ => doc,
        }
    }

    /// `extends A, B` or `throws A, B`: a keyword and the types after it,
    /// which wrap one per line if they do not fit.
    pub(super) fn type_list_clause(&self, clause: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(clause).collect();
        let (keyword, types) = elements.split_first()?;
        let (first, others) = types.split_first()?;
        if clause.kind() == THROWS_CLAUSE {
            let continuation = self.continuation_indent();
            let first = concat(vec![
                self.line_after(std::slice::from_ref(keyword)),
                self.element(first),
            ]);
            let (mut docs, keyword) = self.split_comments(keyword);
            docs.push(comment_indent(
                continuation,
                concat(vec![
                    keyword,
                    group(concat(vec![
                        group(indent(continuation, first)),
                        indent(continuation, self.comma_separated(others)),
                    ])),
                ]),
            ));
            return Some(concat(docs));
        }
        if parent_is(clause, 1, ENUM_DECL) {
            // Those of an enum fill lines instead, below the keyword.
            let types: Vec<&[SyntaxElement]> =
                types.split_inclusive(|el| el.kind() == COMMA).collect();
            let types = concat(vec![Doc::Line, self.filled(&types)]);
            return Some(concat(vec![
                self.element(keyword),
                comment_indent(
                    self.continuation_indent(),
                    group(indent(self.continuation_indent(), types)),
                ),
            ]));
        }
        Some(concat(vec![
            self.element(keyword),
            space(),
            comment_indent(
                self.continuation_indent(),
                group(concat(vec![
                    if others.is_empty() {
                        self.element(first)
                    } else {
                        indent(self.continuation_indent(), self.element(first))
                    },
                    indent(self.continuation_indent(), self.comma_separated(others)),
                ])),
            ),
        ]))
    }

    /// `<A, B>`: type arguments or parameters. If they do not fit they move
    /// to the next line, and if they still do not fit, to a line each.
    pub(super) fn angle_list(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let (open, rest) = elements.split_first()?;
        let (close, items) = rest.split_last()?;
        if items.is_empty() {
            return Some(concat(vec![self.element(open), self.element(close)]));
        }
        let parent = node.parent()?;
        // `this.<T>f()`: the type arguments of a call fill lines.
        if matches!(parent.kind(), METHOD_CALL | NEW_EXPR | METHOD_REF)
            && node.next_sibling_or_token().is_some_and(|next| {
                std::iter::successors(Some(next), |el| el.next_sibling_or_token())
                    .find(|el| !el.kind().is_trivia())
                    .is_some_and(|el| el.kind() == IDENT || parent.kind() == NEW_EXPR)
            })
        {
            let items: Vec<&[SyntaxElement]> =
                items.split_inclusive(|el| el.kind() == COMMA).collect();
            return Some(group(concat(vec![
                self.element(open),
                indent(self.continuation_indent(), self.filled(&items)),
                self.element(close),
            ])));
        }
        // Parameters that are followed by more of the declaration's header
        // are indented twice, to set them apart from it.
        let double = node.kind() == TYPE_PARAMS
            && (matches!(parent.kind(), METHOD_DECL | CONSTRUCTOR_DECL)
                || parent.children().any(|sibling| {
                    matches!(
                        sibling.kind(),
                        EXTENDS_CLAUSE | IMPLEMENTS_CLAUSE | PERMITS_CLAUSE
                    )
                }));
        let columns = self.continuation_indent() * if double { 2 } else { 1 };
        Some(concat(vec![
            self.element(open),
            group(indent(
                columns,
                concat(vec![Doc::SoftLine, group(self.comma_separated(items))]),
            )),
            self.element(close),
        ]))
    }

    /// `A | B` in a `catch`: wraps before every `|` or before none.
    pub(super) fn union_type(&self, node: &SyntaxNode) -> Option<Doc> {
        Some(group(self.union_parts(node)))
    }

    pub(super) fn union_parts(&self, node: &SyntaxNode) -> Doc {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let mut docs = Vec::new();
        for element in &elements {
            if element.kind() == PIPE {
                docs.push(Doc::Line);
                docs.push(self.element(element));
                docs.push(space());
            } else {
                docs.push(self.element(element));
            }
        }
        indent(self.continuation_indent(), concat(docs))
    }

    /// `Point(int x, var y)`: wraps like a list of parameters.
    pub(super) fn record_pattern(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let open = elements.iter().position(|el| el.kind() == L_PAREN)?;
        let (close, items) = elements[open + 1..].split_last()?;
        if items.is_empty() {
            return None;
        }
        Some(concat(vec![
            self.spaced(&elements[..=open]),
            group(indent(
                self.continuation_indent(),
                concat(vec![
                    Doc::SoftLine,
                    self.comma_separated(items),
                    self.element(close),
                ]),
            )),
        ]))
    }

    /// `Outer.Inner<A>`: wraps before a `.` that is followed by a name that
    /// does not fit.
    pub(super) fn named_type(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        if elements.iter().all(|el| el.kind() != DOT) {
            return None;
        }
        let mut docs = Vec::new();
        for (i, part) in elements.chunk_by(|_, next| next.kind() != DOT).enumerate() {
            let types = part.iter().position(|el| el.kind() == TYPE_ARGS);
            let (name, types) = part.split_at(types.unwrap_or(part.len()));
            docs.push(match i {
                0 => self.spaced(name),
                _ => group(indent(
                    self.continuation_indent(),
                    concat(vec![Doc::SoftLine, self.spaced(name)]),
                )),
            });
            docs.push(self.spaced(types));
        }
        Some(concat(docs))
    }

    /// `Type[][]`: the brackets move to the next line if the type wraps. Those
    /// of a variable only do if they do not fit.
    pub(super) fn array_type(&self, node: &SyntaxNode) -> Option<Doc> {
        let mut element = node.clone();
        let mut dimensions = Vec::new();
        while element.kind() == ARRAY_TYPE {
            let mut children = significant_children(&element);
            let inner = children.next()?.into_node()?;
            dimensions.push(children.collect::<Vec<_>>());
            element = inner;
        }
        let brackets: Vec<SyntaxElement> = dimensions.into_iter().rev().flatten().collect();
        if brackets.first()?.kind() != L_BRACK {
            return None;
        }
        let continuation = self.continuation_indent();
        let parent = node.parent().map(|parent| parent.kind());
        if matches!(
            parent,
            Some(FIELD_DECL | LOCAL_VAR_DECL | PARAM | FOREACH_STMT)
        ) {
            return Some(concat(vec![
                self.node(&element),
                self.behind_type(&brackets),
            ]));
        }
        let tag = self.tag();
        let doc = concat(vec![
            tagged_group(tag, self.node(&element)),
            group_if(tag, concat(vec![Doc::SoftLine, self.spaced(&brackets)])),
        ]);
        Some(match parent {
            Some(METHOD_DECL) => doc,
            _ => indent(continuation, doc),
        })
    }

    /// Something short after a type that starts a line, indented, if it does
    /// not fit behind the type.
    pub(super) fn behind_type(&self, elements: &[SyntaxElement]) -> Doc {
        group(indent(
            self.continuation_indent(),
            concat(vec![Doc::SoftLine, self.spaced(elements)]),
        ))
    }

    /// `? extends Type`: the type moves to the next line if it does not fit.
    /// If it does not fit behind annotations, it moves there as a whole.
    pub(super) fn wildcard_type(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let question = elements.iter().position(|el| el.kind() == QUESTION)?;
        let (annotations, wildcard) = elements.split_at(question);
        let mut docs = Vec::new();
        if !annotations.is_empty() {
            docs.push(self.annotations_together(annotations));
            docs.push(Doc::Line);
        }
        if let [question, keyword, bound] = wildcard {
            docs.push(self.element(question));
            docs.push(space());
            docs.push(self.element(keyword));
            docs.push(group(indent(
                self.continuation_indent(),
                concat(vec![Doc::Line, self.element(bound)]),
            )));
        } else {
            docs.push(self.spaced(wildcard));
        }
        Some(group(concat(docs)))
    }

    /// `A & B`: wraps before each `&` whose type does not fit on the line,
    /// or that comes after a type that has wrapped.
    pub(super) fn intersection(&self, types: &[SyntaxElement]) -> Option<Doc> {
        let (first, others) = types.split_first()?;
        let mut previous = self.tag();
        let mut docs = vec![tagged_group(previous, self.element(first))];
        for other in others.chunks(2) {
            let tag = self.tag();
            let other = tagged_group(tag, self.spaced(other));
            docs.push(fill_break_after(previous, other));
            previous = tag;
        }
        Some(indent(self.continuation_indent(), concat(docs)))
    }

    /// `T extends Bound`: the bound moves to the next line if it does not
    /// fit.
    pub(super) fn type_param(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let (bound, name) = elements.split_last()?;
        let bound = bound.as_node().filter(|bound| bound.kind() == TYPE_BOUND)?;
        let parts: Vec<SyntaxElement> = significant_children(bound).collect();
        let (keyword, types) = parts.split_first()?;

        Some(concat(vec![
            self.spaced(name),
            space(),
            self.element(keyword),
            group(indent(
                self.continuation_indent(),
                concat(vec![Doc::Line, self.intersection(types)?]),
            )),
        ]))
    }
}
