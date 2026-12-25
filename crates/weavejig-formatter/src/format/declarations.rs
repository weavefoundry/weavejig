//! Declarations: classes and their members, variables, parameters, and the
//! modifiers and annotations in front of them.

use weavejig_syntax::{
    NodeOrToken, SyntaxElement, SyntaxKind, SyntaxKind::*, SyntaxNode, child_node, first_token,
    last_token, significant_children,
};

use super::{Formatter, declares_several, parent_is};
use crate::comments::Comment;
use crate::doc::{
    Doc, comment_indent, comment_indent_unless, concat, group, group_if, indent, indent_if, space,
    tagged_group, text,
};

impl Formatter<'_> {
    /// How many of the annotations at the front of a modifier list go on
    /// lines of their own, above the declaration.
    ///
    /// Annotations that follow a keyword (`public @Nullable String`) always
    /// stay inline, and so do known type annotations that come right before
    /// the type. Of the rest:
    ///
    /// - on a class, method, constructor or enum constant, all of them get a
    ///   line each;
    /// - on a field or a resource, all or none do: all if any annotation
    ///   takes arguments;
    /// - on a local variable, all or none do: none only for a single
    ///   annotation without arguments;
    /// - on a parameter or a `for` variable, none do.
    pub(super) fn annotation_lines(&self, modifiers: &SyntaxNode) -> usize {
        let elements: Vec<SyntaxElement> = significant_children(modifiers).collect();
        let leading = elements
            .iter()
            .take_while(|el| el.kind() == ANNOTATION)
            .count();
        let Some(parent) = modifiers.parent() else {
            return 0;
        };
        let kind = parent.kind();
        let typed = matches!(kind, METHOD_DECL | FIELD_DECL | LOCAL_VAR_DECL | RESOURCE);
        let type_use = if typed && leading == elements.len() {
            elements
                .iter()
                .rev()
                .take_while(|el| self.is_type_annotation(el))
                .count()
        } else {
            0
        };
        let declaration = leading - type_use;
        let any_arguments = elements[..declaration].iter().any(has_arguments)
            || elements[leading..].iter().any(has_arguments);
        let vertical = match kind {
            CLASS_DECL | INTERFACE_DECL | ENUM_DECL | RECORD_DECL | ANNOTATION_TYPE_DECL
            | METHOD_DECL | CONSTRUCTOR_DECL | ENUM_CONSTANT | PACKAGE_DECL | MODULE_DECL => true,
            FIELD_DECL => any_arguments,
            LOCAL_VAR_DECL => {
                let in_foreach = parent.parent().is_some_and(|p| p.kind() == FOREACH_STMT);
                !in_foreach && (declaration > 1 || any_arguments)
            }
            RESOURCE => any_arguments,
            _ => false,
        };
        if vertical { declaration } else { 0 }
    }

    /// How many annotations at the front of a modifier list annotate the
    /// declaration: all of them, less any known type annotations that come
    /// right before the type.
    pub(super) fn declaration_annotations(&self, modifiers: &SyntaxNode) -> usize {
        let elements: Vec<SyntaxElement> = significant_children(modifiers).collect();
        let leading = elements
            .iter()
            .take_while(|el| el.kind() == ANNOTATION)
            .count();
        if leading < elements.len() {
            return leading;
        }
        let type_use = elements
            .iter()
            .rev()
            .take_while(|el| self.is_type_annotation(el))
            .count();
        leading - type_use
    }

    /// Whether `annotation` is a marker annotation whose simple name was
    /// imported from a package of type annotations.
    fn is_type_annotation(&self, annotation: &SyntaxElement) -> bool {
        if annotation.kind() != ANNOTATION || has_arguments(annotation) {
            return false;
        }
        let name: String = annotation
            .to_string()
            .trim_start_matches('@')
            .split_whitespace()
            .collect();
        self.type_annotations.contains(&name)
    }

    pub(super) fn modifiers(&self, node: &SyntaxNode) -> Doc {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let lines = self.annotation_lines(node);
        if lines == 0 {
            return self.spaced(&elements);
        }
        let mut docs = Vec::new();
        for annotation in &elements[..lines] {
            docs.push(self.element(annotation));
            docs.push(Doc::ForgetBlank);
            docs.push(Doc::HardLine);
        }
        docs.push(self.spaced(&elements[lines..]));
        concat(docs)
    }

    /// `class Name<T> extends A implements B, C {`: each clause moves to a
    /// line of its own if it does not fit where it is, and the types it
    /// lists then wrap one per line.
    pub(super) fn type_decl(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let is_tail = |kind: SyntaxKind| {
            matches!(
                kind,
                TYPE_PARAMS
                    | PARAM_LIST
                    | EXTENDS_CLAUSE
                    | IMPLEMENTS_CLAUSE
                    | PERMITS_CLAUSE
                    | CLASS_BODY
            )
        };
        let split = elements.iter().position(|el| is_tail(el.kind()))?;
        let mut docs = vec![self.type_name(node, &elements[..split])];
        let mut clauses = Vec::new();
        let components_wrap = self.tag();
        // Type parameters, which the first clause is grouped with: if they
        // wrap, so does it.
        let mut before_clauses = Vec::new();
        for (before, element) in elements[split.checked_sub(1)?..]
            .iter()
            .zip(&elements[split..])
        {
            match element {
                NodeOrToken::Node(clause)
                    if matches!(
                        clause.kind(),
                        EXTENDS_CLAUSE | IMPLEMENTS_CLAUSE | PERMITS_CLAUSE
                    ) =>
                {
                    // After a comment that ends the line, the clause starts one
                    // already.
                    let is_first = clauses.is_empty() && before_clauses.is_empty();
                    let after_comment = is_first && self.ends_in_line_comment(before);
                    let line = match (after_comment, node.kind()) {
                        (true, RECORD_DECL) => Doc::HardLine,
                        (true, _) => space(),
                        (false, _) => Doc::Line,
                    };
                    before_clauses.push(indent(
                        self.continuation_indent(),
                        concat(vec![line, self.type_list_clause(clause)?]),
                    ));
                    clauses.push(group_if(
                        components_wrap,
                        concat(std::mem::take(&mut before_clauses)),
                    ));
                }
                NodeOrToken::Node(body) if body.kind() == CLASS_BODY => {
                    let only_name = clauses.is_empty() && before_clauses.is_empty();
                    clauses.append(&mut before_clauses);
                    docs.push(self.continued(concat(std::mem::take(&mut clauses))));
                    // After `class A // comment`, the `{` is one column in.
                    let is_after_comment = matches!(node.kind(), CLASS_DECL | INTERFACE_DECL)
                        && only_name
                        && self.ends_in_line_comment(&elements[split - 1])
                        && !self.has_leading_comments(body);
                    docs.push(if is_after_comment { text(" ") } else { space() });

                    docs.push(self.node(body));
                }
                // Record components wrap on their own: `implements` stays
                // after their `)` if it fits there, unless they take a line
                // each.
                NodeOrToken::Node(components) if components.kind() == PARAM_LIST => {
                    // Without any, the clauses do what the parameters would.
                    let empty = significant_children(components).count() == 2;
                    let type_params = if empty { components_wrap } else { self.tag() };
                    let before = concat(std::mem::take(&mut before_clauses));
                    docs.push(tagged_group(type_params, before));
                    docs.push(self.list(components, Some(components_wrap), Some(type_params))?);
                }
                NodeOrToken::Node(node) if is_tail(node.kind()) => {
                    before_clauses.push(self.node(node));
                }
                _ => return None,
            }
        }
        docs.append(&mut before_clauses);
        Some(concat(docs))
    }

    /// A method or constructor header.
    ///
    /// Three places may break, each on its own: after the type parameters,
    /// after the return type, and after `(`. Everything after a break that
    /// was taken is indented once more. If the header still does not fit,
    /// `throws` moves to its own line.
    pub(super) fn method_decl(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let params = elements.iter().position(|el| el.kind() == PARAM_LIST)?;
        let name = params.checked_sub(1)?;
        if elements[name].kind() != IDENT {
            return None;
        }
        let mut before = &elements[..name];
        let mut docs = Vec::new();
        if let Some((modifiers, rest)) = before.split_first()
            && modifiers.kind() == MODIFIERS
        {
            docs.push(self.element(modifiers));
            docs.push(space());
            before = rest;
        }
        let (type_params, return_type) = match before {
            [] => (None, None),
            [only] if only.kind() == TYPE_PARAMS => (Some(only), None),
            [only] => (None, Some(only)),
            [first, second] if first.kind() == TYPE_PARAMS => (Some(first), Some(second)),
            _ => return None,
        };

        let continuation = self.continuation_indent();
        let one_per_line = self.tag();
        let method_name = if type_params.is_none() && return_type.is_none() {
            // Nor is a constructor indented for a comment in front of it.
            let (comments, method_name) = self.type_comments_apart(&elements[name]);
            docs.extend(comments);
            method_name
        } else {
            self.element(&elements[name])
        };
        let mut tail = vec![
            method_name,
            self.list(elements[params].as_node()?, Some(one_per_line), None)?,
        ];
        let mut body = Vec::new();
        for element in &elements[params + 1..] {
            match element {
                NodeOrToken::Token(token) if matches!(token.kind(), L_BRACK | R_BRACK) => {
                    tail.push(self.token(token));
                }
                // `throws` gets its own line if it does not fit after the
                // `)`, and always when the parameters take a line each.
                NodeOrToken::Node(throws) if throws.kind() == THROWS_CLAUSE => {
                    let clause = indent(
                        continuation,
                        concat(vec![Doc::Line, self.type_list_clause(throws)?]),
                    );
                    // After a comment, the `)` has a line of its own, and
                    // `throws` stays there.
                    let commented = elements[params].as_node().is_some_and(|params| {
                        significant_children(params)
                            .collect::<Vec<_>>()
                            .iter()
                            .nth_back(1)
                            .is_some_and(|last| self.ends_in_line_comment(last))
                    });
                    tail.push(if commented {
                        group(clause)
                    } else {
                        group_if(one_per_line, clause)
                    });
                }
                NodeOrToken::Token(semi) if semi.kind() == SEMI => body.push(self.token(semi)),
                NodeOrToken::Node(node) if node.kind() == BLOCK => {
                    let (mut comments, block) = self.split_comments(element);
                    // Comments on lines of their own take the `{` with them.
                    if matches!(comments.first(), Some(Doc::HardLine)) {
                        let last_line = comments.pop();
                        body.push(indent(
                            continuation,
                            concat(vec![
                                indent(self.block_indent(), concat(comments)),
                                last_line.unwrap_or(Doc::HardLine),
                            ]),
                        ));
                    } else {
                        body.push(space());
                        body.append(&mut comments);
                    }
                    body.push(block);
                }
                NodeOrToken::Node(node) if node.kind() == DEFAULT_VALUE => {
                    tail.push(space());
                    tail.push(self.default_value(node)?);
                }
                _ => return None,
            }
        }

        let (after_params, after_type) = (self.tag(), self.tag());
        let type_group = return_type.map(|return_type| {
            let ty = if type_params.is_none() {
                // A comment between the modifiers and the type must not make
                // the name wrap.
                let (comments, ty) = self.type_comments_apart(return_type);
                docs.extend(comments);
                ty
            } else {
                self.element(return_type)
            };
            tagged_group(
                after_type,
                indent(continuation, concat(vec![ty, Doc::Line])),
            )
        });
        let tail = indent_if(after_type, continuation, concat(tail));
        let header = match type_params {
            Some(type_params) => {
                let mut inner = vec![Doc::Line];
                inner.extend(type_group);
                let (comments, type_params) = self.type_comments_apart(type_params);
                docs.extend(comments);
                concat(vec![
                    tagged_group(
                        after_params,
                        concat(vec![type_params, indent(continuation, concat(inner))]),
                    ),
                    indent_if(after_params, continuation, tail),
                ])
            }
            None => {
                let mut header: Vec<Doc> = type_group.into_iter().collect();
                header.push(tail);
                concat(header)
            }
        };
        body.insert(0, header);
        docs.push(comment_indent(continuation, concat(body)));
        Some(concat(docs))
    }

    /// `default value` of an annotation's method: a value that does not fit
    /// moves to the next line, unless it is an array.
    fn default_value(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let [keyword, value] = elements.as_slice() else {
            return None;
        };
        let value = if value.kind() == ARRAY_INIT {
            concat(vec![space(), self.element(value)])
        } else {
            group(indent(
                self.continuation_indent(),
                concat(vec![Doc::Line, self.element(value)]),
            ))
        };
        Some(concat(vec![self.element(keyword), value]))
    }

    /// A field or local variable declaration. The name moves to the next
    /// line if the type leaves no room for it, and several variables wrap
    /// one per line.
    pub(super) fn var_decl(&self, node: &SyntaxNode) -> Option<Doc> {
        let (declaration, semi, _) = self.var_decl_parts(node)?;
        Some(self.continued(concat(vec![declaration, semi])))
    }

    /// Whether a field's annotations, written on the declaration's line,
    /// will move above it because the declaration is too long for one line.
    /// Such a field is set off by blank lines.
    fn field_wraps_annotations(&self, field: &SyntaxNode) -> bool {
        let first = first_token(field).map(|first| first.text_range().start());
        let previous = self.skip_leading.replace(first);
        let parts = self.var_decl_parts(field);
        self.skip_leading.set(previous);
        let Some((declaration, semi, true)) = parts else {
            return false;
        };
        if declares_several(field) {
            return false;
        }
        // `@A // why` and `@A /** why */`: the declaration is under it
        // because of the comment.
        let after = child_node(field, MODIFIERS)
            .and_then(|modifiers| {
                significant_children(&modifiers)
                    .take_while(|modifier| modifier.kind() == ANNOTATION)
                    .last()
            })
            .and_then(|annotation| last_token(annotation.as_node()?))
            .and_then(|last| last.next_token());
        let comment = match after {
            Some(space) if space.kind() == WHITESPACE && !space.text().contains('\n') => {
                space.next_token()
            }
            after => after,
        };
        if comment.is_some_and(|comment| {
            comment.kind() == LINE_COMMENT || comment.text().starts_with("/**")
        }) {
            return false;
        }
        // Fields sit in class bodies, so their indentation is known.
        let depth = field
            .ancestors()
            .filter(|node| matches!(node.kind(), CLASS_BODY | BLOCK | SWITCH_GROUP))
            .count();
        let indent = depth * self.block_indent() as usize;
        declaration.forces_break()
            || declaration.has_comment_break()
            || indent + declaration.flat_width() + semi.flat_width()
                > crate::FormatOptions::LINE_WIDTH
    }

    /// The parts of a variable declaration: the declaration, the `;` with
    /// its comments (or nothing), and whether the declaration starts with
    /// annotations that share its line.
    fn var_decl_parts(&self, node: &SyntaxNode) -> Option<(Doc, Doc, bool)> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let mut rest = elements.as_slice();
        let mut docs = Vec::new();
        // Annotations that share the declaration's line, which then move
        // above it together if the declaration does not fit on one line.
        let mut inline_annotations = None;
        if let Some((modifiers, after)) = rest.split_first()
            && modifiers.kind() == MODIFIERS
        {
            rest = after;
            let modifiers = modifiers.as_node()?;
            let parts: Vec<SyntaxElement> = significant_children(modifiers).collect();
            let declaration_annotations = self.declaration_annotations(modifiers);
            if parent_is(node, 1, FOR_STMT) {
                docs.push(self.spaced(&parts));
                docs.push(space());
            } else if self.annotation_lines(modifiers) == 0 && declaration_annotations > 0 {
                inline_annotations =
                    Some(self.annotations_together(&parts[..declaration_annotations]));
                if parts.len() > declaration_annotations {
                    docs.push(self.spaced(&parts[declaration_annotations..]));
                    docs.push(space());
                }
            } else {
                docs.push(self.node(modifiers));
                docs.push(space());
            }
        }
        let (ty, mut rest) = rest.split_first()?;
        ty.as_node()?;
        let semi = match rest.split_last() {
            Some((semi, before)) if semi.kind() == SEMI => {
                rest = before;
                Some(semi)
            }
            _ => None,
        };
        let (first, others) = rest.split_first()?;
        if first.kind() != VARIABLE_DECLARATOR {
            return None;
        }

        let continuation = self.continuation_indent();
        let after_type = self.tag();
        let (comments, ty) = self.type_comments_apart(ty);
        docs.extend(comments);
        let mut declaration = Vec::new();
        if others.is_empty() {
            declaration.push(tagged_group(
                after_type,
                concat(vec![
                    indent(continuation, ty),
                    indent(continuation, Doc::Line),
                ]),
            ));
            // What is in `{...}` is not indented along with the name.
            let parts: Vec<SyntaxElement> = first
                .as_node()
                .into_iter()
                .flat_map(significant_children)
                .collect();
            let (name, array) = match parts.as_slice() {
                [name @ .., array] if array.kind() == ARRAY_INIT => {
                    (self.spaced(name), Some(self.array_after_assign(array)))
                }
                _ => (self.element(first), None),
            };
            declaration.push(indent_if(
                after_type,
                continuation,
                comment_indent_unless(after_type, continuation, name),
            ));
            declaration.extend(array);
        } else {
            // Of several variables, the first starts a line if it does not
            // fit after the type, or if the type wraps.
            declaration.push(tagged_group(after_type, indent(continuation, ty)));
            let first = concat(vec![Doc::Line, self.element(first)]);
            declaration.push(group_if(after_type, indent(continuation, first)));
            declaration.push(indent(continuation, self.comma_separated(others)));
        }

        docs.push(self.continued(group(concat(declaration))));
        let semi = semi.map_or_else(|| concat(Vec::new()), |semi| self.element(semi));
        Some(match inline_annotations {
            Some(annotations) => (
                indent(0, group(concat(vec![annotations, Doc::Line, concat(docs)]))),
                semi,
                true,
            ),
            None => (indent(0, concat(docs)), semi, false),
        })
    }

    /// A parameter: the name moves to the next line if the type leaves no
    /// room for it. Annotations in front of it leave it the next line if it
    /// does not fit on theirs.
    pub(super) fn param(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let (name, before) = elements.split_last()?;
        if name.kind() != IDENT {
            return None;
        }
        let (modifiers, ty) = match before.split_first()? {
            (NodeOrToken::Node(modifiers), ty) if modifiers.kind() == MODIFIERS => {
                (Some(modifiers), ty)
            }
            _ => (None, before),
        };
        ty.first()?.as_node()?;
        // A comment above the parameter is not part of what wraps.
        let (mut docs, doc) =
            self.with_first_comments_apart(&elements, || self.param_parts(modifiers, ty, name));
        docs.push(doc);
        Some(concat(docs))
    }

    fn param_parts(
        &self,
        modifiers: Option<&SyntaxNode>,
        ty: &[SyntaxElement],
        name: &SyntaxElement,
    ) -> Doc {
        let continuation = self.continuation_indent();
        let union = ty[0].as_node().filter(|ty| ty.kind() == UNION_TYPE);
        let declaration = if let Some(union) = union {
            // The types and the annotations in front of them wrap together.
            concat(vec![self.union_parts(union), space(), self.element(name)])
        } else {
            // `Type...`
            let ty = match ty.split_last() {
                Some((dots, ty))
                    if dots.kind() == ELLIPSIS
                        && ty.last().is_some_and(|ty| ty.kind() != ANNOTATION)
                        && !self.is_commented(ty) =>
                {
                    concat(vec![
                        self.spaced(ty),
                        self.behind_type(std::slice::from_ref(dots)),
                    ])
                }
                _ => self.spaced(ty),
            };
            concat(vec![
                group(indent(continuation, concat(vec![ty, Doc::Line]))),
                self.element(name),
            ])
        };
        let Some(modifiers) = modifiers else {
            return if union.is_some() {
                group(declaration)
            } else {
                declaration
            };
        };
        let parts: Vec<SyntaxElement> = significant_children(modifiers).collect();
        // Annotations after a keyword, and known type annotations, belong
        // to the type and stay with it.
        let (annotations, others) = parts.split_at(self.declaration_annotations(modifiers));
        let declaration = if others.is_empty() {
            declaration
        } else {
            concat(vec![self.spaced(others), space(), declaration])
        };
        if union.is_some() {
            return if annotations.is_empty() {
                group(declaration)
            } else {
                group(concat(vec![
                    self.spaced(annotations),
                    indent(continuation, Doc::Line),
                    declaration,
                ]))
            };
        }
        // The lines that an annotated parameter goes on to are indented
        // once more.
        let keyword = others.iter().any(|part| part.kind() != ANNOTATION);
        if !annotations.is_empty() {
            let in_catch = parent_is(modifiers, 2, CATCH_CLAUSE);
            let in_lambda = parent_is(modifiers, 3, LAMBDA_EXPR);
            let (annotations, line) =
                if (in_catch || in_lambda) && self.annotations_have_lines(modifiers) {
                    (self.on_lines(annotations), Doc::HardLine)
                } else {
                    (self.annotations_together(annotations), Doc::Line)
                };
            group(indent(
                if in_catch || in_lambda {
                    0
                } else {
                    continuation
                },
                concat(vec![annotations, line, declaration]),
            ))
        } else if keyword && others.iter().any(|part| part.kind() == ANNOTATION) {
            indent(continuation, declaration)
        } else {
            declaration
        }
    }

    /// Whether the annotations of a parameter of a `catch` or a lambda have
    /// a line each: one that has values makes them.
    pub(super) fn annotations_have_lines(&self, modifiers: &SyntaxNode) -> bool {
        self.declaration_annotations(modifiers) > 0
            && modifiers
                .children()
                .filter_map(|annotation| child_node(&annotation, ANNOTATION_ARGS))
                .any(|values| significant_children(&values).count() > 2)
    }

    /// Annotations that have a line each.
    fn on_lines(&self, annotations: &[SyntaxElement]) -> Doc {
        let mut docs = Vec::new();
        for annotation in annotations {
            if !docs.is_empty() {
                docs.push(Doc::HardLine);
            }
            docs.push(self.element(annotation));
        }
        concat(docs)
    }

    /// Annotations that share a line, or have one each if they do not fit.
    pub(super) fn annotations_together(&self, annotations: &[SyntaxElement]) -> Doc {
        let mut docs = Vec::new();
        for annotation in annotations {
            if !docs.is_empty() {
                docs.push(Doc::Line);
            }
            docs.push(self.element(annotation));
        }
        group(concat(docs))
    }

    /// The braces of a class, interface, enum, record or annotation body.
    pub(super) fn class_body(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let open = elements
            .first()?
            .as_token()
            .filter(|t| t.kind() == L_BRACE)?;
        let close = elements
            .last()?
            .as_token()
            .filter(|t| t.kind() == R_BRACE)?;
        let members = &elements[1..elements.len() - 1];
        let (open, opening_comments) = self.open_brace(open);
        if members.is_empty() && opening_comments.is_none() && !self.has_dangling_comments(close) {
            return Some(concat(vec![open, self.token(close)]));
        }

        let in_enum = node.parent().is_some_and(|p| p.kind() == ENUM_DECL);
        let mut body = Vec::from_iter(opening_comments);
        if in_enum {
            body.push(Doc::ForgetBlank);
        }
        let mut previous: Option<SyntaxNode> = None;
        let mut after_constants = false;
        for member in members {
            let member = match member {
                // The `,` and `;` of enum constants stay on the constant's line.
                NodeOrToken::Token(token) => {
                    // After a trailing comma, the `;` gets its own line.
                    let after_comma = token.kind() == SEMI
                        && weavejig_syntax::prev_significant_token(token)
                            .is_some_and(|previous| previous.kind() == COMMA);
                    if previous.is_none() || after_comma {
                        let after_blank = self.has_dangling_comments(token)
                            && after_comma
                            && self.blank_line_before(token);
                        body.push(if after_blank {
                            Doc::BlankLine
                        } else {
                            Doc::HardLine
                        });
                    }
                    body.push(self.token(token));
                    after_constants = token.kind() == SEMI;
                    continue;
                }
                NodeOrToken::Node(member) => member,
            };
            // A blank line before the first enum constant is dropped, unless
            // a comment comes first.
            let is_first = previous.is_none() && in_enum;
            body.push(
                if is_first && !after_constants && !self.has_leading_comments(member) {
                    Doc::HardLine
                } else if is_first && after_constants {
                    self.separator_after_constant(member)
                } else {
                    self.member_separator(previous.as_ref(), member)
                },
            );
            body.push(self.with_comments(&NodeOrToken::Node(member.clone())));
            previous = Some(member.clone());
        }
        let mut comments = Vec::new();
        self.dangling_comments(close, &mut comments);
        // google-java-format does not indent the comments in an enum that has
        // nothing else in it.
        let comments = if in_enum && members.is_empty() {
            concat(comments)
        } else {
            indent(self.block_indent(), concat(comments))
        };
        Some(concat(vec![
            open,
            indent(self.block_indent(), concat(body)),
            comments,
            self.before_close(close),
            self.token_without_leading(close),
        ]))
    }

    /// What goes between a member of a class and the one before it. Enum
    /// constants, and fields without Javadoc or annotation lines, may be
    /// packed together or spaced out as the author chose; everything else
    /// gets a blank line.
    pub(super) fn member_separator(
        &self,
        previous: Option<&SyntaxNode>,
        member: &SyntaxNode,
    ) -> Doc {
        let Some(previous) = previous else {
            return self.separator(member);
        };
        match (previous.kind(), member.kind()) {
            (ENUM_CONSTANT, ENUM_CONSTANT) | (EMPTY_DECL, EMPTY_DECL) => self.separator(member),
            (ENUM_CONSTANT, _) => self.separator_after_constant(member),
            (FIELD_DECL, FIELD_DECL) if self.is_spaced_out(previous) => Doc::BlankLine,
            (FIELD_DECL, FIELD_DECL) if is_variable_list(previous) => {
                self.separator_after_constant(member)
            }
            (FIELD_DECL, FIELD_DECL) if !self.is_spaced_out(member) => self.separator(member),
            _ => Doc::BlankLine,
        }
    }

    /// What goes in front of the first member after an enum's constants. It
    /// is the same after a field that declares several variables: of one
    /// more such field, google-java-format loses the blank line before it.
    fn separator_after_constant(&self, member: &SyntaxNode) -> Doc {
        if member.kind() != FIELD_DECL || self.is_spaced_out(member) {
            Doc::BlankLine
        } else if is_variable_list(member) && !self.has_leading_comments(member) {
            Doc::HardLine
        } else {
            self.separator(member)
        }
    }

    /// Whether a field always has blank lines around it: one with Javadoc,
    /// or with annotations on lines of their own if it declares one variable.
    fn is_spaced_out(&self, member: &SyntaxNode) -> bool {
        if member.kind() != FIELD_DECL {
            return false;
        }
        let javadoc = first_token(member)
            .and_then(|first| {
                self.trivia(&first)
                    .map(|t| t.leading.iter().any(Comment::spaces_out))
            })
            .unwrap_or(false);
        if javadoc || is_variable_list(member) {
            return javadoc;
        }
        member
            .children()
            .find(|child| child.kind() == MODIFIERS)
            .is_some_and(|modifiers| self.annotation_lines(&modifiers) > 0)
            || self.field_wraps_annotations(member)
    }

    /// Whether an empty block is written `{}`. That is so for the body of a
    /// method, lambda or loop; a block that is one of several belonging to a
    /// statement (`if`/`else`, `try`/`catch`) is written with the braces on
    /// separate lines, as is a block standing on its own.
    pub(super) fn empty_block_stays_closed(&self, block: &SyntaxNode) -> bool {
        let Some(parent) = block.parent() else {
            return false;
        };
        match parent.kind() {
            METHOD_DECL | CONSTRUCTOR_DECL | LAMBDA_EXPR | SWITCH_RULE | WHILE_STMT | FOR_STMT
            | FOREACH_STMT | DO_STMT => block.kind() == BLOCK,
            IF_STMT => {
                let has_else = parent.children_with_tokens().any(|el| el.kind() == ELSE_KW);
                let is_else_branch = parent.parent().is_some_and(|p| p.kind() == IF_STMT);
                !has_else && !is_else_branch
            }
            TRY_STMT => !parent
                .children()
                .any(|child| matches!(child.kind(), CATCH_CLAUSE | FINALLY_CLAUSE)),
            _ => false,
        }
    }
}

/// Whether an annotation is given any values: `@A(1)`, but not `@A()`.
fn has_arguments(annotation: &SyntaxElement) -> bool {
    annotation.as_node().is_some_and(|a| {
        a.children()
            .filter(|c| c.kind() == ANNOTATION_ARGS)
            .any(|args| significant_children(&args).count() > 2)
    })
}

/// Whether a member of a class is a field like `int a, b;`.
fn is_variable_list(member: &SyntaxNode) -> bool {
    member.kind() == FIELD_DECL && declares_several(member)
}
