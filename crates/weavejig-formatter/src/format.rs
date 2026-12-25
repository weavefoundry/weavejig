//! Formatting rules: syntax tree in, layout document out.
//!
//! [`Formatter::node`] dispatches on the node kind. Kinds without a rule of
//! their own fall back to [`Formatter::generic`], which lays the node's
//! children out on one line using the spacing table. A rule exists wherever
//! a construct needs line breaks or indentation.
//!
//! What every rule needs is here: tokens and their comments, and the generic
//! layout. The rules are in the modules below, by what they lay out.

mod chains;
mod declarations;
mod expressions;
mod file;
mod lists;
mod statements;
mod types;

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use weavejig_syntax::{
    NodeOrToken, SyntaxElement, SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange,
    TextSize, first_token, last_token, significant_children,
};

use crate::FormatOptions;
use crate::comments::{Comment, Comments, TokenTrivia};
use crate::doc::{
    Doc, Tag, align, close_comment, comment_indent, comment_line, concat, group, indent, space,
    text,
};
use crate::imports::{ImportKind, import_name, is_import};
use crate::spacing::space_between;
use crate::width::width;

pub(crate) struct Formatter<'a> {
    comments: Comments,
    options: &'a FormatOptions,
    /// A token whose leading comments have already been printed elsewhere.
    skip_leading: Cell<Option<TextSize>>,
    /// Simple names of imported annotations that are known to annotate types
    /// rather than declarations, such as JSpecify's `@Nullable`.
    type_annotations: HashSet<String>,
    next_tag: Cell<Tag>,
    /// Set while printing an opening brace whose comments are laid out apart
    /// from it.
    skip_after_brace: Cell<bool>,
    /// Where argument lists are, by start offset, if a lambda that is the only
    /// argument is not laid out there the way it usually is.
    lambda_places: RefCell<HashMap<TextSize, LambdaPlace>>,
    /// The chains that conditions start with, see [`LambdaPlace::InCondition`].
    condition_chains: RefCell<HashSet<TextRange>>,
    /// The offset at which each line of the source starts.
    line_starts: Vec<TextSize>,
    source: String,
}

/// A place where a lambda that is the only argument of a call is laid out in
/// a way of its own.
#[derive(Clone, Copy, PartialEq)]
enum LambdaPlace {
    /// In the head of a chain that goes on after it, or before the body of an
    /// anonymous class. A block lambda is an ordinary argument there:
    /// `new Thread(() -> {` is not left hanging before `.start()`.
    InChain,
    /// At the start of a condition, `if (f(() -> {`, where every lambda is an
    /// ordinary argument.
    InCondition,
}

/// Annotations that google-java-format keeps next to the type they annotate
/// when they are imported by name.
const TYPE_ANNOTATIONS: [&str; 4] = [
    "org.jspecify.annotations.Nullable",
    "org.jspecify.annotations.NonNull",
    "org.checkerframework.checker.nullness.qual.Nullable",
    "org.checkerframework.checker.nullness.qual.NonNull",
];

/// Whether a declaration has more than one variable: `int a, b;`.
fn declares_several(declaration: &SyntaxNode) -> bool {
    let variables = declaration.children();
    variables
        .filter(|child| child.kind() == VARIABLE_DECLARATOR)
        .count()
        > 1
}

fn first_of(element: &SyntaxElement) -> Option<SyntaxToken> {
    match element {
        NodeOrToken::Node(node) => first_token(node),
        NodeOrToken::Token(token) => Some(token.clone()),
    }
}

fn last_of(element: &SyntaxElement) -> Option<SyntaxToken> {
    match element {
        NodeOrToken::Node(node) => last_token(node),
        NodeOrToken::Token(token) => Some(token.clone()),
    }
}

fn comment_doc(comment: &Comment, trailing: bool) -> Doc {
    if comment.is_markdown {
        return Doc::Javadoc(comment.text.clone());
    }

    if comment.is_line {
        // Spaces at the end are not printed, but do count when it is decided
        // what fits on the line.
        return if trailing {
            Doc::Suffix(comment.text.clone())
        } else if comment.newlines_before > 0 {
            Doc::LineComment(close_comment(&comment.text))
        } else {
            text(close_comment(&comment.text))
        };
    }
    if comment.is_javadoc() {
        return Doc::Javadoc(comment.text.clone());
    }
    if let Some(name) = argument_name(&comment.text) {
        return text(format!("/* {name}= */"));
    }
    let lines: Vec<&str> = comment.text.lines().collect();
    if lines.len() < 2 {
        return text(comment.text.clone());
    }
    let rest = &lines[1..];
    let mut docs = vec![text(lines[0].trim_end())];
    // As google-java-format does: if every later line starts with `*`, they
    // line up one column in from the comment's start. Otherwise the comment
    // keeps its shape: later lines lose only the indentation they all share,
    // so commented-out code and diagrams stay intact.
    // One that starts with `/***` is made to be like that.
    if comment.is_banner() || rest.iter().all(|line| line.trim_start().starts_with('*')) {
        for line in rest {
            docs.push(Doc::HardLine);
            let line = line.trim();
            docs.push(text(if line.starts_with('*') {
                format!(" {line}")
            } else {
                format!(" * {line}").trim_end().to_string()
            }));
        }
    } else {
        let shared = rest
            .iter()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.len() - line.trim_start().len())
            .min()
            .unwrap_or(0);
        for line in rest {
            docs.push(Doc::HardLine);
            let line = line.trim_end();
            docs.push(text(line.get(shared..).unwrap_or(line.trim_start())));
        }
    }
    let as_written: Vec<&str> = comment.text.lines().map(str::trim_end).collect();
    Doc::BlockComment(as_written.join("\n"), Box::new(align(concat(docs))))
}

/// The name in `/* name= */` or `/* name...= */`, however it is spaced.
fn argument_name(comment: &str) -> Option<&str> {
    let body = comment.strip_prefix("/*")?.strip_suffix("*/")?;
    let name = body.trim().strip_suffix('=')?.trim_end();
    let mut chars = name.strip_suffix("...").unwrap_or(name).chars();
    let is_name = chars
        .next()
        .is_some_and(|c| c.is_alphabetic() || matches!(c, '_' | '$'))
        && chars.all(|c| c.is_alphanumeric() || matches!(c, '_' | '$'));
    is_name.then_some(name)
}

impl<'a> Formatter<'a> {
    pub(crate) fn new(root: &SyntaxNode, options: &'a FormatOptions) -> Formatter<'a> {
        let type_annotations = root
            .children()
            .filter(is_import)
            .map(|import| import_name(&import))
            .filter(|(kind, name)| {
                *kind == ImportKind::Type && TYPE_ANNOTATIONS.contains(&name.as_str())
            })
            .filter_map(|(_, name)| name.rsplit('.').next().map(str::to_string))
            .collect();
        let source = root.text().to_string();
        let line_starts = std::iter::once(0)
            .chain(source.match_indices('\n').map(|(newline, _)| newline + 1))
            .filter_map(|start| TextSize::try_from(start).ok())
            .collect();
        Formatter {
            line_starts,
            source,
            comments: Comments::collect(root),
            options,
            skip_leading: Cell::new(None),
            type_annotations,
            next_tag: Cell::new(0),
            skip_after_brace: Cell::new(false),
            lambda_places: RefCell::new(HashMap::new()),
            condition_chains: RefCell::new(HashSet::new()),
        }
    }

    fn tag(&self) -> Tag {
        let tag = self.next_tag.get();
        self.next_tag.set(tag + 1);
        tag
    }

    /// The column of a token in the source, counted from 0.
    fn source_column(&self, token: &SyntaxToken) -> usize {
        let offset = token.text_range().start();
        let line = self.line_starts.partition_point(|start| *start <= offset);
        let start = self.line_starts[line.saturating_sub(1)];
        width(&self.source[usize::from(start)..usize::from(offset)])
    }

    fn block_indent(&self) -> u16 {
        self.options.style.block_indent()
    }

    fn continuation_indent(&self) -> u16 {
        self.options.style.continuation_indent()
    }

    fn trivia(&self, token: &SyntaxToken) -> Option<&TokenTrivia> {
        self.comments.of(token.text_range().start())
    }

    /// Whether the source has an empty line before `token` (or before the
    /// comments attached in front of it).
    fn blank_line_before(&self, token: &SyntaxToken) -> bool {
        self.trivia(token)
            .is_some_and(TokenTrivia::blank_line_before)
    }

    /// A line break, or a blank line if the source has one before `node`.
    fn separator(&self, node: &SyntaxNode) -> Doc {
        match first_token(node) {
            Some(first) if self.blank_line_before(&first) => Doc::BlankLine,
            _ => Doc::HardLine,
        }
    }

    fn token(&self, token: &SyntaxToken) -> Doc {
        let token_text = |token: &SyntaxToken| match token.kind() {
            TEXT_BLOCK => Doc::TextBlock(token.text().to_string()),
            // `0 .x` does not mean anything, but it is not `0. x` either.
            INT_LITERAL
                if weavejig_syntax::next_significant_token(token)
                    .is_some_and(|next| next.kind() == DOT) =>
            {
                text(format!("{} ", token.text()))
            }
            _ => text(token.text()),
        };
        let Some(trivia) = self.trivia(token) else {
            return token_text(token);
        };
        let mut docs = Vec::new();
        if self.skip_leading.get() != Some(token.text_range().start()) {
            self.leading_comments_spaced(trivia, true, &mut docs);
        }
        if trivia.leading.is_empty() && trivia.newlines_before >= 2 {
            docs.push(Doc::SourceBlank);
        }
        docs.push(token_text(token));
        if !self.skip_after_brace.get() {
            for comment in &trivia.after_brace {
                docs.push(space());
                docs.push(comment_doc(comment, false));
            }
        }
        for comment in &trivia.trailing {
            docs.push(if comment.newlines_before > 0 {
                Doc::HardLine
            } else {
                space()
            });
            let doc = comment_doc(comment, true);
            // One at the end of a statement or a method's header is not part
            // of what may be broken there.
            let ends_header = token.kind() == R_PAREN
                && token.parent().is_some_and(|list| list.kind() == PARAM_LIST);
            docs.push(if token.kind() == SEMI || ends_header {
                group(doc)
            } else {
                doc
            });
            if comment.is_line {
                docs.push(Doc::CommentBreak);
            }
        }
        concat(docs)
    }

    /// An opening brace, without the comments after it that go on lines of
    /// their own, and those comments: each with a line break in front.
    fn open_brace(&self, brace: &SyntaxToken) -> (Doc, Option<Doc>) {
        self.skip_after_brace.set(true);
        let doc = self.token(brace);
        self.skip_after_brace.set(false);
        let comments = self
            .trivia(brace)
            .map(|trivia| trivia.after_brace.iter())
            .into_iter()
            .flatten()
            .flat_map(|comment| [Doc::HardLine, comment_doc(comment, false)])
            .collect::<Vec<_>>();
        (doc, (!comments.is_empty()).then(|| concat(comments)))
    }

    /// The token without its leading comments, for a closing brace whose
    /// comments were printed inside the block.
    fn token_without_leading(&self, token: &SyntaxToken) -> Doc {
        let previous = self.skip_leading.replace(Some(token.text_range().start()));
        let doc = self.token(token);
        self.skip_leading.set(previous);
        doc
    }

    /// Prints the comments in front of a token.
    fn leading_comments(&self, trivia: &TokenTrivia, docs: &mut Vec<Doc>) {
        self.leading_comments_spaced(trivia, false, docs);
    }

    /// [`Formatter::leading_comments`], which leaves a blank line before the
    /// first comment to the caller. With `keep_blank`, it is kept here: the
    /// comment is inside an expression, where nothing else would.
    fn leading_comments_spaced(&self, trivia: &TokenTrivia, keep_blank: bool, docs: &mut Vec<Doc>) {
        let line = || {
            if keep_blank {
                comment_line()
            } else {
                Doc::HardLine
            }
        };
        for (i, comment) in trivia.leading.iter().enumerate() {
            if comment.newlines_before > 0 {
                let mut lines = Vec::new();
                if (i > 0 || keep_blank) && comment.newlines_before >= 2 {
                    lines.push(Doc::BlankLine);
                }
                lines.push(line());
                if comment.before_code {
                    docs.extend(lines.into_iter().map(|line| Doc::IfBroken(Box::new(line))));
                } else {
                    docs.extend(lines);
                }
            }
            docs.push(comment_doc(comment, false));
            let next = trivia.leading.get(i + 1);
            let newlines_after = next.map_or(trivia.newlines_before, |c| c.newlines_before);
            if let Some(next) = next {
                // Two on one line inside an expression touch: `/* a *//* b */`.
                if newlines_after == 0 && (next.is_line || !keep_blank) {
                    docs.push(line());
                }
            } else if newlines_after >= 2 && !comment.is_javadoc() {
                docs.push(Doc::BlankLine);
                docs.push(line());
            } else if newlines_after >= 1 || comment.is_line || comment.is_javadoc() {
                docs.push(line());
            } else {
                docs.push(space());
            }
        }
    }

    /// Comments before a closing brace, printed at the indentation of the
    /// block's contents.
    fn dangling_comments(&self, close: &SyntaxToken, docs: &mut Vec<Doc>) {
        let Some(trivia) = self.trivia(close).filter(|t| !t.leading.is_empty()) else {
            return;
        };
        let line = if trivia.blank_line_before() {
            Doc::BlankLine
        } else {
            Doc::HardLine
        };
        // `/* ... */ }` may stay on the line of the `{`.
        docs.push(
            if trivia.leading.iter().all(|comment| comment.before_code) {
                Doc::IfBroken(Box::new(line))
            } else {
                line
            },
        );
        self.leading_comments(trivia, docs);
    }

    /// What goes before a closing brace on a line of its own: nothing if a
    /// comment is in front of it there, `/* ... */ }`.
    fn before_close(&self, close: &SyntaxToken) -> Doc {
        let after_comment = self.trivia(close).is_some_and(|trivia| {
            // A line ends with a `//` or Javadoc comment in any case.
            let stays = |comment: &Comment| !comment.is_line && !comment.is_javadoc();
            trivia.newlines_before == 0 && trivia.leading.last().is_some_and(stays)
        });
        if after_comment {
            concat(Vec::new())
        } else {
            concat(vec![Doc::ForgetBlank, Doc::HardLine])
        }
    }

    fn has_leading_comments(&self, node: &SyntaxNode) -> bool {
        first_token(node)
            .and_then(|first| self.trivia(&first).map(|t| !t.leading.is_empty()))
            .unwrap_or(false)
    }

    fn has_dangling_comments(&self, close: &SyntaxToken) -> bool {
        self.trivia(close).is_some_and(|t| !t.leading.is_empty())
    }

    /// A statement or declaration with the comments in front of it printed
    /// first, outside the element's own layout. A comment on its own line
    /// must not make the code after it wrap.
    fn with_comments(&self, element: &SyntaxElement) -> Doc {
        let (mut docs, doc) = self.split_comments(element);
        docs.push(doc);
        concat(docs)
    }

    /// The comments in front of `element`, and `element` without them, for
    /// a caller that puts the element in a group the comments must stay
    /// out of.
    fn split_comments(&self, element: &SyntaxElement) -> (Vec<Doc>, Doc) {
        let Some(first) = first_of(element) else {
            return (Vec::new(), self.element(element));
        };
        let Some(trivia) = self.trivia(&first).filter(|t| !t.leading.is_empty()) else {
            return (Vec::new(), self.element(element));
        };
        // An enclosing element that starts with the same token has printed
        // them already.
        if self.skip_leading.get() == Some(first.text_range().start()) {
            return (Vec::new(), self.element(element));
        }
        let mut comments = Vec::new();
        self.leading_comments(trivia, &mut comments);
        let previous = self.skip_leading.replace(Some(first.text_range().start()));
        let doc = self.element(element);
        self.skip_leading.set(previous);
        (comments, doc)
    }

    /// [`Formatter::split_comments`] for the type of a declaration, which
    /// may have annotations above it that end in a line break.
    fn type_comments_apart(&self, ty: &SyntaxElement) -> (Vec<Doc>, Doc) {
        let (mut comments, doc) = self.split_comments(ty);
        let blank_line_before = first_of(ty)
            .and_then(|first| self.trivia(&first).map(TokenTrivia::blank_line_before))
            .unwrap_or(false);
        if !comments.is_empty() && blank_line_before {
            comments.insert(0, Doc::BlankLine);
        }
        (comments, doc)
    }

    /// `doc`, where the lines that go on after a trailing `//` comment are
    /// indented: `a.b //` and, under it, `    (c)`.
    fn continued(&self, doc: Doc) -> Doc {
        comment_indent(self.continuation_indent(), doc)
    }

    fn element(&self, element: &SyntaxElement) -> Doc {
        match element {
            NodeOrToken::Node(node) => self.node(node),
            NodeOrToken::Token(token) => self.token(token),
        }
    }

    /// Sibling elements on one line, separated according to the spacing table.
    fn spaced(&self, elements: &[SyntaxElement]) -> Doc {
        self.spaced_after(None, elements)
    }

    /// The same, behind a token.
    fn spaced_after(&self, mut previous: Option<SyntaxToken>, elements: &[SyntaxElement]) -> Doc {
        let mut docs = Vec::with_capacity(elements.len() * 2);

        for element in elements {
            let Some(first) = first_of(element) else {
                continue;
            };
            if let Some(previous) = &previous
                && space_between(previous, &first)
            {
                docs.push(space());
            }
            docs.push(self.element(element));
            previous = last_of(element);
        }
        concat(docs)
    }

    fn generic(&self, node: &SyntaxNode) -> Doc {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        self.spaced(&elements)
    }

    pub(crate) fn node(&self, node: &SyntaxNode) -> Doc {
        // Comments in front of an expression come before it, outside its
        // layout: a comment on a line of its own must not make the
        // expression wrap, nor take on the indentation of its later lines.
        if (is_expression(node.kind()) || node.kind() == ANNOTATION_PAIR)
            && let Some(first) = first_token(node)
            && self.skip_leading.get() != Some(first.text_range().start())
            && let Some(trivia) = self.trivia(&first)
            && trivia
                .leading
                .iter()
                .any(|comment| comment.newlines_before > 0)
        {
            let mut docs = Vec::new();
            self.leading_comments_spaced(trivia, true, &mut docs);
            let previous = self.skip_leading.replace(Some(first.text_range().start()));
            docs.push(self.laid_out(node));
            self.skip_leading.set(previous);
            return concat(docs);
        }
        self.laid_out(node)
    }

    fn laid_out(&self, node: &SyntaxNode) -> Doc {
        let doc = match node.kind() {
            COMPILATION_UNIT => Some(self.compilation_unit(node)),
            MODULE_DECL => self.module_decl(node),
            MODULE_DIRECTIVE => self.module_directive(node),
            MODIFIERS => Some(self.modifiers(node)),
            CLASS_DECL | INTERFACE_DECL | ENUM_DECL | RECORD_DECL | ANNOTATION_TYPE_DECL => {
                self.type_decl(node)
            }
            METHOD_DECL | CONSTRUCTOR_DECL => self.method_decl(node),
            FIELD_DECL | LOCAL_VAR_DECL => self.var_decl(node),
            PARAM | TYPE_PATTERN => self.param(node),
            RECORD_PATTERN => self.record_pattern(node),
            TYPE_ARGS | TYPE_PARAMS => self.angle_list(node),
            UNION_TYPE => self.union_type(node),
            CLASS_BODY => self.class_body(node),
            // Where a block's lines start does not depend on what it is part
            // of, which `indent(0, ..)` sees to.
            BLOCK | SWITCH_BLOCK => self.block(node).map(|block| indent(0, block)),
            SWITCH_GROUP => Some(self.switch_group(node)),
            SWITCH_RULE => self.switch_rule(node),
            CASE_LABEL => self.case_label(node, self.tag(), Doc::Line),
            IF_STMT => self.if_stmt(node),
            WHILE_STMT => self.loop_stmt(node),
            SWITCH_STMT | SWITCH_EXPR => {
                let elements: Vec<SyntaxElement> = significant_children(node).collect();
                self.note_condition(&elements);
                Some(self.condition(&elements))
            }
            SYNCHRONIZED_STMT => self.synchronized_stmt(node),
            DO_STMT => self.do_stmt(node),
            FOR_STMT => self.for_stmt(node),
            FOREACH_STMT => self.foreach_stmt(node),
            CATCH_CLAUSE => self.catch_clause(node),
            LABELED_STMT => self.labeled_stmt(node),
            ASSERT_STMT => self.assert_stmt(node),
            BREAK_STMT | CONTINUE_STMT => {
                match significant_children(node).collect::<Vec<_>>().as_slice() {
                    [keyword, name, semicolon] => Some(concat(vec![
                        self.element(keyword),
                        indent(
                            self.continuation_indent(),
                            concat(vec![space(), self.element(name)]),
                        ),
                        self.element(semicolon),
                    ])),
                    _ => None,
                }
            }
            RESOURCE_LIST => self.resource_list(node),
            RESOURCE => self.resource(node).map(|doc| self.continued(doc)),
            VARIABLE_DECLARATOR | ASSIGN_EXPR | ANNOTATION_PAIR => self.assignment(node),
            BINARY_EXPR => self.binary(node),
            CONDITIONAL_EXPR => self.conditional(node),
            METHOD_CALL | FIELD_ACCESS | ARRAY_ACCESS | CLASS_LITERAL => Some(self.chain(node)),
            NEW_EXPR => self.inner_creation(node),
            ARRAY_CREATION_EXPR => self.array_creation(node),
            ARG_LIST | PARAM_LIST | LAMBDA_PARAMS | ANNOTATION_ARGS => self.list(node, None, None),
            CAST_EXPR => self.cast(node),
            INSTANCEOF_EXPR => self.instance_of(node),
            METHOD_REF => self.method_ref(node),

            TYPE_PARAM => self.type_param(node),
            ARRAY_INIT => self.array_init(node),
            LAMBDA_EXPR => self.lambda(node),

            ARRAY_TYPE => self.array_type(node),
            WILDCARD_TYPE => self.wildcard_type(node),

            NAMED_TYPE => self.named_type(node),

            INTERSECTION_TYPE => self.intersection(&Vec::from_iter(significant_children(node))),
            _ => None,
        };
        // A rule returns `None` for a shape it does not expect, which the
        // generic layout then handles.
        doc.unwrap_or_else(|| self.generic(node))
    }

    /// A `Line`, but none after a trailing `//` comment, which has ended the
    /// line already.
    fn line_after(&self, elements: &[SyntaxElement]) -> Doc {
        if elements
            .last()
            .is_some_and(|last| self.ends_in_line_comment(last))
        {
            concat(Vec::new())
        } else {
            Doc::Line
        }
    }

    /// Whether a comment ends a line in the middle of `elements`, or right
    /// after them.
    fn is_commented(&self, elements: &[SyntaxElement]) -> bool {
        self.any_comment(elements, Comment::starts_line)
    }

    /// Whether a line comment follows any token of `elements`, or a comment
    /// that `leads` is in front of one but the first.
    fn any_comment(&self, elements: &[SyntaxElement], leads: fn(&Comment) -> bool) -> bool {
        let tokens = elements.iter().flat_map(|element| match element {
            NodeOrToken::Node(node) => node
                .descendants_with_tokens()
                .filter_map(|element| element.into_token())
                .collect(),
            NodeOrToken::Token(token) => vec![token.clone()],
        });
        tokens
            .filter(|token| !token.kind().is_trivia())
            .enumerate()
            .any(|(i, token)| {
                self.trivia(&token).is_some_and(|trivia| {
                    trivia.trailing.iter().any(|comment| comment.is_line)
                        || (i > 0 && trivia.leading.iter().any(leads))
                })
            })
    }

    /// Whether a trailing `//` comment follows `element`.
    fn ends_in_line_comment(&self, element: &SyntaxElement) -> bool {
        last_of(element)
            .and_then(|last| self.trivia(&last))
            .is_some_and(|trivia| trivia.trailing.iter().any(|comment| comment.is_line))
    }
}

fn is_block_lambda(node: &SyntaxNode) -> bool {
    node.kind() == LAMBDA_EXPR
        && node
            .children()
            .last()
            .is_some_and(|body| body.kind() == BLOCK)
}

/// Whether a node is an expression that has a layout of its own.
fn is_expression(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        BINARY_EXPR
            | CONDITIONAL_EXPR
            | METHOD_CALL
            | FIELD_ACCESS
            | CAST_EXPR
            | INSTANCEOF_EXPR
            | ASSIGN_EXPR
            | LAMBDA_EXPR
            | METHOD_REF
            | NEW_EXPR
            | ARRAY_CREATION_EXPR
            | ARRAY_INIT
            | ARRAY_ACCESS
            | CLASS_LITERAL
            | SWITCH_EXPR
    )
}

/// Whether the node `levels` above this one is of this kind.
fn parent_is(node: &SyntaxNode, levels: usize, kind: SyntaxKind) -> bool {
    node.ancestors()
        .nth(levels)
        .is_some_and(|parent| parent.kind() == kind)
}
