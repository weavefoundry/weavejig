//! Statements and blocks.

use weavejig_syntax::{
    NodeOrToken, SyntaxElement, SyntaxKind::*, SyntaxNode, child_node, first_token,
    significant_children,
};

use super::{Formatter, LambdaPlace, comment_doc, first_of, parent_is};
use crate::doc::{
    Doc, Tag, comment_indent, concat, group, group_if, indent, indent_if, space, tagged_group,
};

impl Formatter<'_> {
    /// `catch (A e) { ... }`: the parameter goes to the next line if it does
    /// not fit, unless it lists more types than one.
    pub(super) fn catch_clause(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let [catch, open, param, close, body] = elements.as_slice() else {
            return None;
        };
        if child_node(param.as_node()?, UNION_TYPE).is_some() {
            return None;
        }
        Some(concat(vec![
            self.element(catch),
            space(),
            self.element(open),
            group(indent(
                self.continuation_indent(),
                concat(vec![Doc::SoftLine, self.element(param)]),
            )),
            self.element(close),
            space(),
            self.element(body),
        ]))
    }

    /// `{ ... }` holding statements or switch entries, one per line. Blank
    /// lines between them are kept; blank lines at either end are dropped.
    pub(super) fn block(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let open = elements
            .first()?
            .as_token()
            .filter(|t| t.kind() == L_BRACE)?;
        let close = elements
            .last()?
            .as_token()
            .filter(|t| t.kind() == R_BRACE)?;
        let statements = &elements[1..elements.len() - 1];
        // A blank line after the `{` is kept in the body of a method and of
        // most statements, and anywhere in front of a comment.
        let keeps_first_blank = node.kind() == BLOCK
            && node.parent().is_some_and(|parent| {
                matches!(
                    parent.kind(),
                    METHOD_DECL
                        | CONSTRUCTOR_DECL
                        | IF_STMT
                        | FOR_STMT
                        | FOREACH_STMT
                        | WHILE_STMT
                        | DO_STMT
                        | TRY_STMT
                        | CATCH_CLAUSE
                        | FINALLY_CLAUSE
                )
            });
        let (open, opening_comments) = self.open_brace(open);
        if statements.is_empty() && opening_comments.is_none() && !self.has_dangling_comments(close)
        {
            return Some(if self.empty_block_stays_closed(node) {
                concat(vec![open, self.token(close)])
            } else if keeps_first_blank && self.blank_line_before(close) {
                concat(vec![open, Doc::BlankLine, self.token(close)])
            } else {
                concat(vec![open, Doc::HardLine, self.token(close)])
            });
        }
        // As google-java-format has it, a comment after the `{` of a block that
        // is not the body of a method is indented one step further.
        let indents_comments = node.kind() == BLOCK
            && !statements.is_empty()
            && node
                .parent()
                .is_none_or(|p| !matches!(p.kind(), METHOD_DECL | CONSTRUCTOR_DECL));
        let mut body = Vec::from_iter(opening_comments.map(|comments| {
            if indents_comments {
                indent(self.block_indent(), comments)
            } else {
                comments
            }
        }));
        if !keeps_first_blank {
            body.push(Doc::ForgetBlank);
        }
        for (i, statement) in statements.iter().enumerate() {
            match statement.as_node() {
                Some(node) if i > 0 || keeps_first_blank || self.has_leading_comments(node) => {
                    body.push(self.separator(node));
                }
                _ => body.push(Doc::HardLine),
            }
            body.push(self.with_comments(statement));
        }
        // A blank line before the `}` is dropped, unless the statement goes
        // on after it: `} else {`, `} catch`, `} while (...)`.
        let continues = !self.has_dangling_comments(close)
            && self.blank_line_before(close)
            && weavejig_syntax::next_significant_token(close).is_some_and(|next| {
                match next.kind() {
                    ELSE_KW | CATCH_KW | FINALLY_KW => true,
                    WHILE_KW => node.parent().is_some_and(|parent| parent.kind() == DO_STMT),
                    _ => false,
                }
            });
        if node.kind() == SWITCH_BLOCK {
            let mut comments = Vec::new();
            self.dangling_comments(close, &mut comments);
            body.push(indent(self.block_indent(), concat(comments)));
        } else {
            self.dangling_comments(close, &mut body);
        }
        Some(concat(vec![
            open,
            indent(self.block_indent(), concat(body)),
            if continues {
                Doc::BlankLine
            } else {
                self.before_close(close)
            },
            self.token_without_leading(close),
        ]))
    }

    /// `case A:` labels, each on its own line, then the indented statements.
    pub(super) fn switch_group(&self, node: &SyntaxNode) -> Doc {
        let mut labels = Vec::new();
        let mut body = Vec::new();
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        for (i, element) in elements.iter().enumerate() {
            match element {
                NodeOrToken::Node(label) if label.kind() == CASE_LABEL => {
                    if !labels.is_empty() {
                        labels.push(self.separator(label));
                    }
                    // Statements right after the label put its guard on a
                    // line of its own.
                    let heads_statements = matches!(
                        &elements[i + 1..],
                        [colon, next, ..]
                            if next.kind() != CASE_LABEL && !self.ends_in_line_comment(colon)
                    );
                    let before_guard = if heads_statements {
                        Doc::HardLine
                    } else {
                        Doc::Line
                    };
                    labels.push(
                        self.case_label(label, self.tag(), before_guard)
                            .unwrap_or_else(|| self.generic(label)),
                    );
                }
                NodeOrToken::Node(statement) => {
                    body.push(
                        if body.is_empty() && !self.has_leading_comments(statement) {
                            Doc::HardLine
                        } else {
                            self.separator(statement)
                        },
                    );
                    body.push(self.with_comments(element));
                }
                NodeOrToken::Token(token) => labels.push(self.token(token)),
            }
        }
        labels.push(indent(self.block_indent(), concat(body)));
        concat(labels)
    }

    /// `case A, B` or `case Type t when condition`: constants after the
    /// first wrap one per line, and a guard moves to a line of its own. The
    /// group that decides is tagged `wrapped`.
    /// In `case ...:`, a guard lines up with the `case`.
    pub(super) fn case_label(
        &self,
        node: &SyntaxNode,
        wrapped: Tag,
        before_guard: Doc,
    ) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let (keyword, rest) = elements.split_first()?;
        if rest.is_empty() {
            return None;
        }
        let in_group = parent_is(node, 1, SWITCH_GROUP);
        let mut first = Vec::new();
        let mut others = Vec::new();
        for (i, element) in rest.iter().enumerate() {
            let target = if others.is_empty() && element.kind() != GUARD {
                &mut first
            } else {
                &mut others
            };
            let doc = self.element(element);
            target.push(match element.kind() {
                TYPE_PATTERN | RECORD_PATTERN if !in_group => {
                    indent(self.continuation_indent(), doc)
                }
                _ => doc,
            });
            let next = rest.get(i + 1);
            // A line may break after each comma, and before a guard.
            if next.is_some_and(|next| next.kind() == GUARD) {
                others.push(before_guard.clone());
            } else if element.kind() == COMMA && next.is_some() {
                others.push(Doc::Line);
            }
        }
        Some(tagged_group(
            wrapped,
            concat(vec![
                self.element(keyword),
                space(),
                concat(first),
                indent(
                    if in_group {
                        0
                    } else {
                        self.continuation_indent()
                    },
                    concat(others),
                ),
            ]),
        ))
    }

    /// `case A -> value;`: a value that is not a block moves to the next
    /// line if it does not fit, and always when the label has wrapped.
    pub(super) fn switch_rule(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let [label, arrow, body] = elements.as_slice() else {
            return None;
        };
        let label_node = label.as_node().filter(|label| label.kind() == CASE_LABEL)?;
        let wrapped = self.tag();
        let label = self
            .case_label(label_node, wrapped, Doc::Line)
            .unwrap_or_else(|| self.generic(label_node));
        let wrap_label = label.has_comment_break();
        let mut docs = vec![label, space(), self.element(arrow)];
        if body.kind() == BLOCK {
            docs.push(space());
            docs.push(self.element(body));
        } else {
            // A `;` after a comment is not part of what wraps.
            let parts: Vec<SyntaxElement> = match body {
                NodeOrToken::Node(node) if node.kind() == EXPR_STMT => {
                    significant_children(node).collect()
                }
                _ => vec![body.clone()],
            };
            let (value, semi) = parts.split_first()?;
            let line = if wrap_label { Doc::HardLine } else { Doc::Line };
            docs.push(group_if(
                wrapped,
                indent(
                    self.continuation_indent(),
                    concat(vec![line, self.element(value)]),
                ),
            ));
            return Some(concat(vec![
                self.continued(concat(docs)),
                self.spaced(semi),
            ]));
        }
        Some(self.continued(concat(docs)))
    }

    /// The body of an `if` or loop: a block stays on the same line, any
    /// other statement moves to the next line if it does not fit.
    fn body(&self, statement: &SyntaxElement) -> Doc {
        if statement.kind() == BLOCK {
            return concat(vec![space(), self.element(statement)]);
        }
        // An empty statement always gets the next line to itself.
        if statement.kind() == EMPTY_STMT {
            return indent(
                self.block_indent(),
                concat(vec![Doc::HardLine, self.element(statement)]),
            );
        }
        // `if (ready) // why`: google-java-format starts the statement on
        // the next line, at the `if`'s own indentation. The comment's line
        // break comes before the body, so only what follows is indented.
        let after_comment = first_of(statement)
            .and_then(|first| weavejig_syntax::prev_significant_token(&first))
            .and_then(|previous| self.trivia(&previous))
            .is_some_and(|trivia| trivia.trailing.iter().any(|comment| comment.is_line));
        if after_comment {
            return indent(self.block_indent(), self.element(statement));
        }
        group(indent(
            self.block_indent(),
            concat(vec![Doc::Line, self.element(statement)]),
        ))
    }

    pub(super) fn if_stmt(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        // `if`, `(`, condition, `)`, then-branch, and optionally `else` and
        // the else-branch.
        if !matches!(elements.len(), 5 | 7) {
            return None;
        }
        let then = &elements[4];
        self.note_condition(&elements[..4]);
        let mut docs = vec![self.condition(&elements[..4]), self.body(then)];
        if let (Some(else_keyword), Some(otherwise)) = (elements.get(5), elements.get(6)) {
            docs.push(if then.kind() == BLOCK {
                space()
            } else {
                concat(vec![Doc::ForgetBlank, Doc::HardLine])
            });
            docs.push(self.element(else_keyword));
            if otherwise.kind() == IF_STMT {
                docs.push(space());
                docs.push(self.element(otherwise));
            } else {
                docs.push(self.body(otherwise));
            }
        }
        let docs = concat(docs);
        // Without an `else`, a comment that is all there is in the block stays
        // on the line: `if (a) {/* b */ }`.
        let is_empty = elements.len() == 5
            && then.kind() == BLOCK
            && then
                .as_node()
                .is_some_and(|then| significant_children(then).count() == 2);
        Some(if is_empty || self.starts_with_comment(&elements[..4]) {
            group(docs)
        } else {
            docs
        })
    }

    /// Whether the condition in `header`, `if (condition)` or the like, has
    /// block comments in front of it on its line.
    fn starts_with_comment(&self, header: &[SyntaxElement]) -> bool {
        header
            .iter()
            .find_map(SyntaxElement::as_node)
            .and_then(first_token)
            .and_then(|first| self.trivia(&first))
            .is_some_and(|trivia| {
                trivia.newlines_before == 0
                    && !trivia.leading.is_empty()
                    && !trivia.leading.iter().any(|c| c.is_line || c.is_javadoc())
            })
    }

    /// `if (condition)`, or the same part of a `while`, `do` or `switch`.
    pub(super) fn condition(&self, header: &[SyntaxElement]) -> Doc {
        let start = header.iter().position(|el| el.as_node().is_some());
        let Some(start) = start.filter(|_| self.starts_with_comment(header)) else {
            return self.spaced(header);
        };
        // google-java-format puts a comment after the `(` at the start of a
        // line, unless the whole statement is on one.
        let mut docs = vec![self.spaced(&header[..start])];
        let first = first_of(&header[start]);
        for comment in first
            .iter()
            .filter_map(|first| self.trivia(first))
            .flat_map(|trivia| &trivia.leading)
        {
            docs.push(if comment.newlines_before >= 2 {
                Doc::IfBroken(Box::new(Doc::BlankLine))
            } else {
                Doc::SoftLine
            });
            docs.push(comment_doc(comment, false));
        }
        docs.push(space());
        docs.push(self.split_comments(&header[start]).1);
        docs.push(self.spaced(&header[start + 1..]));
        concat(docs)
    }

    /// Notes the call that the condition of an `if`, `while` or `switch`
    /// starts with, for [`LambdaPlace::InCondition`].
    pub(super) fn note_condition(&self, header: &[SyntaxElement]) {
        let condition = header.iter().find_map(|el| el.as_node().cloned());
        let first = std::iter::successors(condition, |node| {
            node.first_child().filter(|_| node.kind() != LAMBDA_EXPR)
        })
        .take_while(|node| node.kind() != ARG_LIST);
        let first: Vec<SyntaxNode> = first.collect();
        let links_calls = |node: &SyntaxNode| {
            significant_children(node)
                .nth(1)
                .is_some_and(|dot| dot.kind() == DOT)
        };
        let chain = first.iter().find(|node| {
            matches!(
                node.kind(),
                METHOD_CALL | FIELD_ACCESS | ARRAY_ACCESS | CLASS_LITERAL
            )
        });

        if let Some(chain) = chain {
            self.condition_chains
                .borrow_mut()
                .insert(chain.text_range());
        }
        // The chain knows which of its calls start on this line.
        let first_call = first
            .iter()
            .filter(|node| !links_calls(node))
            .filter_map(|node| child_node(node, ARG_LIST))
            .next_back();

        if let Some(arguments) = first_call {
            self.lambda_places
                .borrow_mut()
                .insert(arguments.text_range().start(), LambdaPlace::InCondition);
        }
    }

    /// `for (init; condition; update)`: the three parts wrap one per line.
    pub(super) fn for_stmt(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let close = elements.iter().rposition(|el| el.kind() == R_PAREN)?;
        let [keyword, open, header @ ..] = &elements[..close] else {
            return None;
        };
        if open.kind() != L_PAREN || close + 2 != elements.len() {
            return None;
        }
        let semis: Vec<&SyntaxElement> = header.iter().filter(|el| el.kind() == SEMI).collect();
        if semis.len() != 2 {
            return None;
        }
        let mut inner = Vec::new();
        for (i, part) in header.split(|el| el.kind() == SEMI).enumerate() {
            if i > 0 {
                inner.push(self.element(semis[i - 1]));
                // `for (...; ...; )`: nothing to put on a line of its own.
                inner.push(if i == 2 && part.is_empty() {
                    space()
                } else {
                    Doc::Line
                });
            }
            inner.push(self.spaced(part));
        }
        Some(concat(vec![
            self.element(keyword),
            space(),
            self.element(open),
            group(indent(self.continuation_indent(), concat(inner))),
            self.element(&elements[close]),
            self.body(&elements[close + 1]),
        ]))
    }

    /// `for (Type name : values)`: the values move to the next line if they
    /// do not fit.
    pub(super) fn foreach_stmt(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let [keyword, open, variable, colon, values, close, body] = elements.as_slice() else {
            return None;
        };
        if colon.kind() != COLON {
            return None;
        }
        Some(concat(vec![
            self.element(keyword),
            space(),
            self.element(open),
            comment_indent(
                self.continuation_indent(),
                concat(vec![
                    self.element(variable),
                    space(),
                    self.element(colon),
                    group(indent(
                        self.continuation_indent(),
                        concat(vec![Doc::Line, self.element(values)]),
                    )),
                ]),
            ),
            self.element(close),
            self.body(body),
        ]))
    }

    pub(super) fn loop_stmt(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let (body, header) = elements.split_last()?;
        body.as_node()?;
        self.note_condition(header);
        Some(concat(vec![self.condition(header), self.body(body)]))
    }

    /// `synchronized (lock) { .. }`: a lock that does not fit has a line of
    /// its own.
    pub(super) fn synchronized_stmt(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let [keyword, open, lock, close, body] = elements.as_slice() else {
            return None;
        };
        Some(concat(vec![
            self.element(keyword),
            space(),
            self.element(open),
            group(indent(
                self.continuation_indent(),
                concat(vec![Doc::SoftLine, self.element(lock)]),
            )),
            self.element(close),
            space(),
            self.element(body),
        ]))
    }

    /// `do body while (condition);`: after a body that is not a block,
    /// `while` starts a line.
    pub(super) fn do_stmt(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let [keyword, body, rest @ ..] = elements.as_slice() else {
            return None;
        };
        if keyword.kind() != DO_KW || rest.first()?.kind() != WHILE_KW {
            return None;
        }
        body.as_node()?;
        Some(concat(vec![
            self.element(keyword),
            self.body(body),
            // `if (a) do b(); while (c);` may be one line; on its own, a
            // loop never is.
            if body.kind() == BLOCK {
                space()
            } else {
                Doc::Line
            },
            self.condition(rest),
        ]))
    }

    /// `label:` on its own line, above the statement it names.
    pub(super) fn labeled_stmt(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let (statement, label) = elements.split_last()?;
        Some(concat(vec![
            self.spaced(label),
            Doc::HardLine,
            self.element(statement),
        ]))
    }

    /// `assert condition : message;`: wraps before the `:`, and then the
    /// lines the condition goes on to are indented past it.
    pub(super) fn assert_stmt(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let [keyword, condition, colon, message, semi] = elements.as_slice() else {
            return None;
        };
        let continuation = self.continuation_indent();
        let wrapped = self.tag();
        Some(concat(vec![
            self.element(keyword),
            space(),
            tagged_group(
                wrapped,
                concat(vec![
                    indent_if(wrapped, continuation, self.element(condition)),
                    indent(
                        continuation,
                        concat(vec![
                            Doc::Line,
                            self.element(colon),
                            space(),
                            self.element(message),
                        ]),
                    ),
                ]),
            ),
            self.element(semi),
        ]))
    }

    /// The header of a `try`. Several resources always take a line each;
    /// one stays on the line of the `try`. A `;` after the last is set off
    /// from the `)`.
    pub(super) fn resource_list(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let (open, rest) = elements.split_first()?;
        let (close, resources) = rest.split_last()?;
        let several = resources.iter().filter(|el| el.kind() == RESOURCE).count() > 1;
        let mut inner = Vec::new();
        for element in resources {
            let first = inner.is_empty();
            match element {
                NodeOrToken::Node(resource)
                    if several && (!first || self.has_leading_comments(resource)) =>
                {
                    // The break counts as the space it stands for: a
                    // resource that ends in the last column is too long.
                    if !first {
                        inner.push(space());
                    }
                    inner.push(Doc::HardLine);
                }
                _ => {}
            }
            inner.push(self.with_comments(element));
        }
        if resources.last().is_some_and(|last| last.kind() == SEMI) {
            inner.push(space());
        }
        let close = self.element(close);
        Some(if several {
            // The `)` is one of the things indented: a comment after the
            // last resource puts it on a line of its own.
            inner.push(close);
            concat(vec![
                self.element(open),
                indent(self.continuation_indent(), concat(inner)),
            ])
        } else {
            concat(vec![self.element(open), concat(inner), close])
        })
    }

    /// `Type name = value` in a `try` header, laid out as a local variable
    /// is.
    pub(super) fn resource(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let (modifiers, rest) = match elements.split_first()? {
            (modifiers, rest) if modifiers.kind() == MODIFIERS => (Some(modifiers), rest),
            _ => (None, elements.as_slice()),
        };
        let [ty, name, equals, value] = rest else {
            return None;
        };
        let continuation = self.continuation_indent();
        let mut docs = Vec::new();
        // Annotations take lines of their own if they have arguments, or if
        // the rest does not fit after them. The rest is then indented.
        let mut inline_annotations = None;
        let mut under_annotations = false;
        if let Some(modifiers) = modifiers.and_then(|modifiers| modifiers.as_node()) {
            under_annotations = self.annotation_lines(modifiers) > 0;
            let parts: Vec<SyntaxElement> = significant_children(modifiers).collect();
            let annotations = self.declaration_annotations(modifiers);
            under_annotations |= parts[annotations..]
                .windows(2)
                .any(|pair| pair[0].kind() != ANNOTATION && pair[1].kind() == ANNOTATION);
            if !under_annotations && annotations > 0 {
                inline_annotations = Some(self.spaced(&parts[..annotations]));
                docs.push(self.spaced(&parts[annotations..]));
            } else {
                docs.push(self.node(modifiers));
            }
            docs.push(space());
        }
        let after_type = self.tag();
        docs.push(tagged_group(
            after_type,
            concat(vec![
                indent(continuation, self.element(ty)),
                indent(continuation, Doc::Line),
            ]),
        ));
        docs.push(indent_if(
            after_type,
            continuation,
            concat(vec![
                self.element(name),
                space(),
                self.element(equals),
                group(indent(
                    continuation,
                    concat(vec![Doc::Line, self.element(value)]),
                )),
            ]),
        ));
        Some(match inline_annotations {
            Some(annotations) => group(concat(vec![
                annotations,
                indent(continuation, concat(vec![Doc::Line, concat(docs)])),
            ])),
            None if under_annotations => indent(continuation, concat(docs)),
            None => concat(docs),
        })
    }
}
