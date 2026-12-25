//! Expressions other than chains of calls.

use weavejig_syntax::{
    NodeOrToken, SyntaxElement, SyntaxKind::*, SyntaxNode, child_node, significant_children,
};

use super::{Formatter, declares_several, first_of, last_of};
use crate::doc::{
    Doc, comment_indent, concat, fill_break, group, group_if, indent, indent_if, space,
    tagged_group,
};

impl Formatter<'_> {
    /// `target = value`, for assignments, variable initializers and
    /// annotation arguments: the value moves to the next line if the whole
    /// does not fit.
    pub(super) fn assignment(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let operator = elements
            .iter()
            .position(|el| el.as_token().is_some_and(|t| t.kind().is_assignment_op()))?;
        let value = elements.get(operator + 1)?;
        if elements.len() != operator + 2 {
            return None;
        }
        // The lines that the target goes on to are indented once more than
        // the value.
        let whole = self.tag();
        let target = self.spaced(&elements[..operator]);
        let mut docs = vec![
            match node.kind() {
                ASSIGN_EXPR => indent_if(whole, self.continuation_indent(), target),
                _ => target,
            },
            space(),
            self.element(&elements[operator]),
        ];
        if node.kind() != VARIABLE_DECLARATOR && self.is_commented(&elements[..=operator]) {
            let continuation = self.continuation_indent();
            docs.push(indent(
                continuation,
                concat(vec![Doc::Line, self.element(value)]),
            ));
            return Some(group(comment_indent(continuation, concat(docs))));
        }
        let is_one_of_several = node.kind() == VARIABLE_DECLARATOR
            && node
                .parent()
                .is_some_and(|parent| declares_several(&parent));
        if value.kind() == ARRAY_INIT && !is_one_of_several {
            docs.push(self.array_after_assign(value));
        } else if node.kind() == VARIABLE_DECLARATOR && self.has_only_comments(value) {
            docs.push(space());
            docs.push(indent(self.continuation_indent(), self.element(value)));
        } else {
            let value = indent(
                self.continuation_indent(),
                concat(vec![
                    self.line_after(&elements[..=operator]),
                    self.element(value),
                ]),
            );
            if node.kind() == ASSIGN_EXPR {
                docs.push(value);
                return Some(self.continued(tagged_group(whole, concat(docs))));
            }
            docs.push(group(value));
        }
        let doc = concat(docs);
        Some(match node.kind() {
            VARIABLE_DECLARATOR => doc,
            _ => self.continued(doc),
        })
    }

    /// The `{...}` after `int[] a =`, whose brace stays on that line. After a
    /// comment on a line of its own, it is not indented either.
    pub(super) fn array_after_assign(&self, array: &SyntaxElement) -> Doc {
        let (mut docs, array) = self.split_comments(array);
        docs.insert(0, space());
        docs.push(array);
        concat(docs)
    }

    /// Whether this creates an array, or an object of an anonymous class,
    /// with nothing but comments in it.
    fn has_only_comments(&self, value: &SyntaxElement) -> bool {
        value
            .as_node()
            .and_then(|value| match value.kind() {
                NEW_EXPR => child_node(value, CLASS_BODY),
                ARRAY_CREATION_EXPR => child_node(value, ARRAY_INIT),
                _ => None,
            })
            .is_some_and(|body| {
                significant_children(&body).count() == 2
                    && body
                        .children_with_tokens()
                        .any(|child| child.kind().is_comment())
            })
    }

    /// A chain of binary operators of one precedence, such as `a + b - c`,
    /// breaks before every operator or before none.
    pub(super) fn binary(&self, node: &SyntaxNode) -> Option<Doc> {
        let precedence = binary_precedence(node)?;
        // The tree is left-nested; walk down the left spine iteratively so
        // that very long chains cannot overflow the stack.
        let mut tail = Vec::new();
        let mut current = node.clone();
        let first = loop {
            let elements: Vec<SyntaxElement> = significant_children(&current).collect();
            let (left, rest) = elements.split_first()?;
            let (right, operator) = rest.split_last()?;
            let left = left.as_node()?.clone();
            tail.push((operator.to_vec(), right.clone()));
            if left.kind() == BINARY_EXPR && binary_precedence(&left) == Some(precedence) {
                current = left;
            } else {
                break left;
            }
        };
        // As google-java-format does, operands that are all short fill
        // lines, `a + b + c` wrapping only where the next one does not fit.
        // Otherwise a wrapped expression breaks before every operator.
        let fills = self.is_short(&[NodeOrToken::Node(first.clone())])
            && tail
                .iter()
                .all(|(_, operand)| self.is_short(std::slice::from_ref(operand)));
        let is_text_block = |operand: &SyntaxElement| {
            last_of(operand).is_some_and(|last| last.kind() == TEXT_BLOCK)
        };
        let mut after_text_block = is_text_block(&NodeOrToken::Node(first.clone()));
        let mut rest = Vec::new();
        for (operator, operand) in tail.iter().rev() {
            // A shift is several adjacent `>` tokens.
            let mut item: Vec<Doc> = operator.iter().map(|token| self.element(token)).collect();
            item.push(space());
            item.push(self.element(operand));
            // Nothing more goes on the line that a text block ends on.
            if fills && !after_text_block {
                rest.push(fill_break(concat(item)));
            } else {
                rest.push(Doc::Line);
                rest.extend(item);
            }
            after_text_block = is_text_block(operand);
        }
        // The first operand is indented too: if it wraps, its lines sit to
        // the right of the operators that follow it.
        let mut operands = vec![self.node(&first)];
        operands.extend(rest);
        Some(group(indent(self.continuation_indent(), concat(operands))))
    }

    pub(super) fn conditional(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let [condition, question, then, colon, otherwise] = elements.as_slice() else {
            return None;
        };
        // The condition is indented too: if it wraps, its lines sit to the
        // right of the `?` and `:` that follow it.
        Some(group(indent(
            self.continuation_indent(),
            concat(vec![
                self.element(condition),
                Doc::Line,
                self.element(question),
                space(),
                self.element(then),
                Doc::Line,
                self.element(colon),
                space(),
                self.element(otherwise),
            ]),
        )))
    }

    /// `value instanceof Type`: wraps before `instanceof`, like a binary
    /// operator.
    pub(super) fn instance_of(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let keyword = elements
            .iter()
            .position(|el| el.kind() == INSTANCEOF_KW)
            .filter(|keyword| *keyword == 1)?;
        Some(group(indent(
            self.continuation_indent(),
            concat(vec![
                self.element(&elements[0]),
                Doc::Line,
                self.element(&elements[keyword]),
                group(concat(vec![
                    Doc::Line,
                    self.spaced(&elements[keyword + 1..]),
                ])),
            ]),
        )))
    }

    /// `target::name`: wraps before the `::` if it does not fit.
    pub(super) fn method_ref(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let colons = elements
            .iter()
            .position(|el| el.kind() == COLON_COLON)
            .filter(|colons| *colons == 1)?;
        Some(group(indent(
            self.continuation_indent(),
            concat(vec![
                self.element(&elements[0]),
                Doc::SoftLine,
                self.spaced(&elements[colons..]),
            ]),
        )))
    }

    /// `outer.new Inner(..)`: wraps before the `.`, which is not indented. The
    /// body of an anonymous class does not make it.
    pub(super) fn inner_creation(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        if elements.get(1)?.kind() != DOT {
            return None;
        }
        let (body, creation) = match elements.split_last() {
            Some((body, creation)) if body.kind() == CLASS_BODY => (Some(body), creation),
            _ => (None, elements.as_slice()),
        };
        let mut docs = vec![group(concat(vec![
            self.element(&creation[0]),
            Doc::SoftLine,
            self.spaced(&creation[1..]),
        ]))];
        if let Some(body) = body {
            docs.push(space());
            docs.push(self.element(body));
        }
        Some(concat(docs))
    }

    /// `new Type[a][b]` or `new Type[] {..}`: a dimension that does not fit
    /// moves to the next line as a whole.
    pub(super) fn array_creation(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let first = elements
            .iter()
            .skip(2)
            .position(|el| matches!(el.kind(), DIM_EXPR | L_BRACK | ANNOTATION))?
            + 2;
        let (ty, rest) = elements.split_at(first);
        let mut docs = vec![self.spaced(ty)];
        let mut values = Vec::new();
        let mut rest = rest.iter();
        while let Some(part) = rest.next() {
            if part.kind() == ARRAY_INIT {
                values.push(space());
                values.push(self.element(part));
                continue;
            }
            let mut dimension = vec![part.clone()];
            while dimension.last().is_some_and(|el| el.kind() == ANNOTATION) {
                dimension.extend(rest.next().cloned());
            }
            if dimension.last().is_some_and(|el| el.kind() == L_BRACK) {
                dimension.extend(rest.next().cloned());
            }
            if first_of(part).is_some_and(|first| first.kind() == AT) {
                docs.push(space());
            }
            let commented = self.is_commented(&dimension);
            let dimension = self.spaced(&dimension);
            docs.push(if commented {
                dimension
            } else {
                group(concat(vec![Doc::SoftLine, dimension]))
            });
        }
        values.insert(0, indent(self.continuation_indent(), concat(docs)));
        Some(self.continued(concat(values)))
    }

    /// `(Type) value`: the value moves to the next line if it does not fit.
    pub(super) fn cast(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let (value, cast) = elements.split_last()?;
        if cast.last()?.kind() != R_PAREN {
            return None;
        }
        let continuation = self.continuation_indent();
        let tag = self.tag();

        Some(self.continued(concat(vec![
            tagged_group(tag, indent(continuation, self.spaced(cast))),
            group_if(
                tag,
                indent(continuation, concat(vec![Doc::Line, self.element(value)])),
            ),
        ])))
    }

    pub(super) fn lambda(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let (body, head) = elements.split_last()?;
        if body.kind() == BLOCK {
            return None;
        }
        Some(concat(vec![
            self.spaced(head),
            group(indent(
                self.continuation_indent(),
                concat(vec![self.line_after(head), self.element(body)]),
            )),
        ]))
    }
}

/// The precedence class of a binary expression's operator. Operators in one
/// class (`+` and `-`, say) wrap together as one chain.
fn binary_precedence(node: &SyntaxNode) -> Option<u8> {
    let operator: String = significant_children(node)
        .filter_map(|el| el.into_token())
        .map(|token| token.text().to_string())
        .collect();
    Some(match operator.as_str() {
        "||" => 1,
        "&&" => 2,
        "|" => 3,
        "^" => 4,
        "&" => 5,
        "==" | "!=" => 6,
        "<" | ">" | "<=" | ">=" => 7,
        "<<" | ">>" | ">>>" => 8,
        "+" | "-" => 9,
        "*" | "/" | "%" => 10,
        _ => return None,
    })
}
