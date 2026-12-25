//! Formatting rules: syntax tree in, layout document out.
//!
//! [`Formatter::node`] dispatches on the node kind. Kinds without a rule of
//! their own fall back to [`Formatter::generic`], which lays the node's
//! children out on one line using the spacing table. A rule exists wherever
//! a construct needs line breaks or indentation.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use weavejig_syntax::{
    NodeOrToken, SyntaxElement, SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange,
    TextSize, child_node, first_token, last_token, significant_children,
};

use crate::FormatOptions;
use crate::comments::{Comment, Comments, TokenTrivia};
use crate::doc::{
    Doc, Lambda, Tag, align, close_comment, comment_indent, comment_indent_unless, comment_line,
    concat, fill_break, fill_break_after, group, group_if, indent, indent_if, lambda, space,
    tagged_group, tagged_group_if, text,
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

/// Whether an annotation is given any values: `@A(1)`, but not `@A()`.
fn has_arguments(annotation: &SyntaxElement) -> bool {
    annotation.as_node().is_some_and(|a| {
        a.children()
            .filter(|c| c.kind() == ANNOTATION_ARGS)
            .any(|args| significant_children(&args).count() > 2)
    })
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

/// Whether a declaration has more than one variable: `int a, b;`.
fn declares_several(declaration: &SyntaxNode) -> bool {
    let variables = declaration.children();
    variables
        .filter(|child| child.kind() == VARIABLE_DECLARATOR)
        .count()
        > 1
}

/// Whether a member of a class is a field like `int a, b;`.
fn is_variable_list(member: &SyntaxNode) -> bool {
    member.kind() == FIELD_DECL && declares_several(member)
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

    // --- Tokens and comments ---------------------------------------------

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
            trivia.newlines_before == 0 && trivia.leading.last().is_some_and(|c| !c.is_line)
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

    // --- Generic layout ----------------------------------------------------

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

    // --- Compilation units -------------------------------------------------

    fn compilation_unit(&self, root: &SyntaxNode) -> Doc {
        let children: Vec<SyntaxNode> = root.children().collect();
        let imports: Vec<&SyntaxNode> = children.iter().filter(|child| is_import(child)).collect();
        // The members of a compact source file are spaced like those of a
        // class.
        let compact = children
            .iter()
            .any(|child| matches!(child.kind(), FIELD_DECL | METHOD_DECL));
        let mut docs = Vec::new();
        let mut imports_done = false;
        let mut previous: Option<&SyntaxNode> = None;
        for child in &children {
            if is_import(child) {
                if !imports_done {
                    docs.push(Doc::BlankLine);
                    docs.push(self.imports(&imports));
                    imports_done = true;
                }
                continue;
            }
            docs.push(match previous {
                Some(previous) if compact => self.member_separator(Some(previous), child),
                _ => Doc::BlankLine,
            });
            docs.push(self.with_comments(&NodeOrToken::Node(child.clone())));
            previous = Some(child);
        }
        for comment in &self.comments.at_end {
            docs.push(if comment.newlines_before >= 2 {
                Doc::BlankLine
            } else {
                Doc::HardLine
            });
            docs.push(comment_doc(comment, false));
        }
        concat(docs)
    }

    /// Imports in google-java-format order: static imports, module imports,
    /// then the rest, with a blank line between; each block sorted by name,
    /// duplicates removed.
    fn imports(&self, imports: &[&SyntaxNode]) -> Doc {
        let mut docs = Vec::new();
        // Comments above the first import usually describe the file or the
        // whole import section, so they stay on top whatever sorts first.
        let first = imports.first().and_then(|import| first_token(import));
        if let Some(trivia) = first.as_ref().and_then(|first| self.trivia(first)) {
            self.leading_comments(trivia, &mut docs);
            // One on the line of the import is set apart from it.
            if !trivia.leading.is_empty() && trivia.newlines_before == 0 {
                docs.push(Doc::BlankLine);
            }
        }
        self.skip_leading
            .set(first.map(|first| first.text_range().start()));

        let mut entries: Vec<(ImportKind, String, &SyntaxNode)> = imports
            .iter()
            .map(|import| {
                let (kind, name) = import_name(import);
                (kind, name, *import)
            })
            .collect();
        entries.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
        // One that comes with a comment stays, or the comment would be lost.
        let has_comment = |import: &SyntaxNode| {
            import
                .descendants_with_tokens()
                .filter_map(|element| element.into_token())
                .filter_map(|token| self.trivia(&token))
                .any(|trivia| !trivia.leading.is_empty() || !trivia.trailing.is_empty())
        };
        entries.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1 && !has_comment(a.2));

        let mut previous_kind = None;
        for (kind, _, import) in entries {
            let changed_block = previous_kind.is_some_and(|previous| previous != kind);
            previous_kind = Some(kind);
            if !changed_block {
                docs.push(Doc::HardLine);
                docs.push(self.generic(import));
                continue;
            }
            // Comments between imports belong to the import above them (see
            // `imports`), so those before the first of a block stay with the
            // block before, above the blank line.
            let start = first_token(import).map(|token| token.text_range().start());
            if let Some(start) = start.filter(|start| self.skip_leading.get() != Some(*start))
                && let Some(trivia) = self.comments.of(start)
                && !trivia.leading.is_empty()
            {
                docs.push(Doc::HardLine);
                self.leading_comments(trivia, &mut docs);
                docs.push(Doc::BlankLine);
                let previous = self.skip_leading.replace(Some(start));
                docs.push(self.generic(import));
                self.skip_leading.set(previous);
                continue;
            }
            docs.push(Doc::BlankLine);
            docs.push(self.generic(import));
        }
        self.skip_leading.set(None);
        concat(docs)
    }

    fn module_decl(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let open = elements.iter().position(|el| el.kind() == L_BRACE)?;
        let close = elements
            .last()?
            .as_token()
            .filter(|t| t.kind() == R_BRACE)?;
        if open + 2 == elements.len() && !self.has_dangling_comments(close) {
            return Some(concat(vec![
                self.spaced(&elements[..=open]),
                self.token(close),
            ]));
        }
        // Directives of one kind (`requires`, `exports`, ...) are packed
        // together, and a blank line sets each kind apart from the next,
        // whatever blank lines the source has.
        let mut body = Vec::new();
        let mut previous: Option<String> = None;
        for directive in elements[open + 1..elements.len() - 1].iter() {
            let kind = first_of(directive).map(|first| first.text().to_string());
            // A blank line above a comment is the author's, and stays.
            let commented = directive
                .as_node()
                .is_some_and(|node| self.has_leading_comments(node));
            body.push(match (&previous, directive.as_node()) {
                (Some(previous), _) if Some(previous) != kind.as_ref() => Doc::BlankLine,
                (_, Some(node)) if commented => self.separator(node),
                _ => Doc::HardLine,
            });
            body.push(self.with_comments(directive));
            previous = kind;
        }
        self.dangling_comments(close, &mut body);
        Some(concat(vec![
            self.spaced(&elements[..=open]),
            indent(self.block_indent(), concat(body)),
            Doc::HardLine,
            self.token_without_leading(close),
        ]))
    }

    /// `exports a.b to c, d;`: the names after `to` or `with` take a line
    /// each, under the directive.
    fn module_directive(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let is_word = |el: &SyntaxElement, words: &[&str]| {
            el.as_token()
                .is_some_and(|token| token.kind() == IDENT && words.contains(&token.text()))
        };
        if !is_word(elements.first()?, &["exports", "opens", "provides"]) {
            return None;
        }
        // The first `to` or `with` that is a word of its own, not part of
        // a dotted name.
        let keyword = (2..elements.len()).find(|&i| {
            is_word(&elements[i], &["to", "with"])
                && elements[i - 1].kind() != DOT
                && elements.get(i + 1).is_some_and(|next| next.kind() != DOT)
        })?;
        let names: Vec<&[SyntaxElement]> = elements[keyword + 1..]
            .split_inclusive(|el| el.kind() == COMMA)
            .collect();
        // Each name takes a line, even when there is only one.
        let mut list = Vec::new();
        for name in &names {
            list.push(Doc::HardLine);
            list.push(self.spaced(name));
        }
        Some(group(concat(vec![
            self.spaced(&elements[..=keyword]),
            indent(self.continuation_indent(), concat(list)),
        ])))
    }

    // --- Declarations ------------------------------------------------------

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
    fn annotation_lines(&self, modifiers: &SyntaxNode) -> usize {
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
    fn declaration_annotations(&self, modifiers: &SyntaxNode) -> usize {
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

    fn modifiers(&self, node: &SyntaxNode) -> Doc {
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

    /// `public static class Name`: a name that is too long for the line
    /// takes what is in front of it to the next.
    fn type_name(&self, node: &SyntaxNode, elements: &[SyntaxElement]) -> Doc {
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

    /// `class Name<T> extends A implements B, C {`: each clause moves to a
    /// line of its own if it does not fit where it is, and the types it
    /// lists then wrap one per line.
    fn type_decl(&self, node: &SyntaxNode) -> Option<Doc> {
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

    /// `extends A, B` or `throws A, B`: a keyword and the types after it,
    /// which wrap one per line if they do not fit.
    fn type_list_clause(&self, clause: &SyntaxNode) -> Option<Doc> {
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
    fn angle_list(&self, node: &SyntaxNode) -> Option<Doc> {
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

    /// A method or constructor header.
    ///
    /// Three places may break, each on its own: after the type parameters,
    /// after the return type, and after `(`. Everything after a break that
    /// was taken is indented once more. If the header still does not fit,
    /// `throws` moves to its own line.
    fn method_decl(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn var_decl(&self, node: &SyntaxNode) -> Option<Doc> {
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

    /// `A | B` in a `catch`: wraps before every `|` or before none.
    fn union_type(&self, node: &SyntaxNode) -> Option<Doc> {
        Some(group(self.union_parts(node)))
    }

    fn union_parts(&self, node: &SyntaxNode) -> Doc {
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

    /// A parameter: the name moves to the next line if the type leaves no
    /// room for it. Annotations in front of it leave it the next line if it
    /// does not fit on theirs.
    fn param(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn annotations_have_lines(&self, modifiers: &SyntaxNode) -> bool {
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
    fn annotations_together(&self, annotations: &[SyntaxElement]) -> Doc {
        let mut docs = Vec::new();
        for annotation in annotations {
            if !docs.is_empty() {
                docs.push(Doc::Line);
            }
            docs.push(self.element(annotation));
        }
        group(concat(docs))
    }

    /// `catch (A e) { ... }`: the parameter goes to the next line if it does
    /// not fit, unless it lists more types than one.
    fn catch_clause(&self, node: &SyntaxNode) -> Option<Doc> {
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

    /// `Point(int x, var y)`: wraps like a list of parameters.
    fn record_pattern(&self, node: &SyntaxNode) -> Option<Doc> {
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

    /// The braces of a class, interface, enum, record or annotation body.
    fn class_body(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn member_separator(&self, previous: Option<&SyntaxNode>, member: &SyntaxNode) -> Doc {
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
    fn empty_block_stays_closed(&self, block: &SyntaxNode) -> bool {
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

    // --- Statements --------------------------------------------------------

    /// `{ ... }` holding statements or switch entries, one per line. Blank
    /// lines between them are kept; blank lines at either end are dropped.
    fn block(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn switch_group(&self, node: &SyntaxNode) -> Doc {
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
    fn case_label(&self, node: &SyntaxNode, wrapped: Tag, before_guard: Doc) -> Option<Doc> {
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
    fn switch_rule(&self, node: &SyntaxNode) -> Option<Doc> {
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

    fn if_stmt(&self, node: &SyntaxNode) -> Option<Doc> {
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
        Some(if self.starts_with_comment(&elements[..4]) {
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
    fn condition(&self, header: &[SyntaxElement]) -> Doc {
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
    fn note_condition(&self, header: &[SyntaxElement]) {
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
    fn for_stmt(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn foreach_stmt(&self, node: &SyntaxNode) -> Option<Doc> {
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

    fn loop_stmt(&self, node: &SyntaxNode) -> Option<Doc> {
        let elements: Vec<SyntaxElement> = significant_children(node).collect();
        let (body, header) = elements.split_last()?;
        body.as_node()?;
        self.note_condition(header);
        Some(concat(vec![self.condition(header), self.body(body)]))
    }

    /// `synchronized (lock) { .. }`: a lock that does not fit has a line of
    /// its own.
    fn synchronized_stmt(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn do_stmt(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn labeled_stmt(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn assert_stmt(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn resource_list(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn resource(&self, node: &SyntaxNode) -> Option<Doc> {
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

    // --- Expressions -------------------------------------------------------

    /// `target = value`, for assignments, variable initializers and
    /// annotation arguments: the value moves to the next line if the whole
    /// does not fit.
    fn assignment(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn array_after_assign(&self, array: &SyntaxElement) -> Doc {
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
    fn binary(&self, node: &SyntaxNode) -> Option<Doc> {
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

    fn conditional(&self, node: &SyntaxNode) -> Option<Doc> {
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

    /// A chain of field accesses and calls, `a.b(c).d[i].e()`.
    ///
    /// Its first links may form a head, which stays on one line for as long
    /// as it fits. If the chain wraps, every link after the head takes a
    /// line of its own. The head runs up to the last `.stream()`, up to the
    /// only call of the chain, or over a qualified name.
    fn chain(&self, node: &SyntaxNode) -> Doc {
        let Links { base, mut links } = self.links_of(node);
        let continuation = self.continuation_indent();
        let base_kind = base.node.kind();
        // `f(x)`, a call without a receiver.
        let base_is_call = base_kind == METHOD_CALL;
        let base_parts: Vec<SyntaxElement> = if base_is_call {
            significant_children(&base.node).collect()
        } else {
            vec![NodeOrToken::Node(base.node.clone())]
        };
        // A value other than a name or a call gives its line to itself more
        // readily, and its `[i]` belongs to what comes after.
        let simple = matches!(
            base_kind,
            NAME_EXPR
                | THIS_EXPR
                | SUPER_EXPR
                | METHOD_CALL
                | CLASS_LITERAL
                | PRIMITIVE_TYPE
                | ARRAY_TYPE
                | NAMED_TYPE
        );
        let mut base_indexes = base.indexes;
        if !simple && let Some(first) = links.first_mut() {
            first.before = std::mem::take(&mut base_indexes);
        }
        // `new int[] {..}[i]` and `(a)[i]`: the indexes have a line of their
        // own if it wraps.
        if !simple && links.is_empty() && !base_indexes.is_empty() {
            let base = self.spaced(&base_parts);
            let indexes = self.indexes(&base_indexes);
            return self.continued(group(indent(
                continuation,
                concat(vec![base, Doc::SoftLine, indexes]),
            )));
        }

        // Up to where the links stay with the base.
        let mut head = self.name_links(&base.node, &base_indexes, &links);
        let mut names = head;
        let streams: Vec<usize> = (0..links.len()).filter(|&i| links[i].is_stream()).collect();
        let plain_calls: Vec<usize> = (0..links.len()).filter(|&i| links[i].is_call()).collect();
        let lone_call = match plain_calls.as_slice() {
            [call] if !(base_is_call && base_indexes.is_empty()) => Some(*call),
            _ => None,
        };
        if let Some(last) = streams.last() {
            // A short name holds on to its first link, unless a `.stream()`
            // further on decides how the head wraps.
            if base_is_call
                || (base_kind == NAME_EXPR
                    && !is_class_name(base.node.to_string().trim())
                    && head == 1)
            {
                (head, names) = (0, 0);
            }
            head = head.max(last + 1);
        } else if let Some(call) = lone_call
            && (simple || call > 0)
        {
            head = head.max(call + 1);
        }
        // What follows the body of an anonymous class stays on its `}`: all
        // of it after a body with members, the first link after `{}`.
        let body = child_node(&base.node, CLASS_BODY);
        let after_comment = links
            .first()
            .and_then(|link| link.parts.first())
            .and_then(|part| self.trivia(part.as_token()?))
            .is_some_and(|trivia| trivia.leading.iter().any(Comment::starts_line));
        let after_body = match &body {
            // A comment there does not make them wrap either.
            Some(_) if after_comment => links.len(),
            Some(body) if significant_children(body).count() == 2 => links.len().min(1),
            Some(_) => links.len(),
            None => 0,
        };
        let head = head.max(after_body);

        let (head, rest) = links.split_at(head);

        // The last call of all has nothing after it.
        let last = if rest.is_empty() {
            head.len()
        } else {
            usize::MAX
        };
        // Behind such a value the head has a line of its own if the chain
        // wraps at all.
        let below = !simple && after_body == 0;
        let in_condition = self.condition_chains.borrow().contains(&node.text_range());
        if in_condition && !below {
            let mut places = self.lambda_places.borrow_mut();
            let on_line = head.iter().enumerate().filter(|(i, link)| {
                *i < after_body
                    || Some(*i) == lone_call
                    || (*i == 0 && link.is_stream())
                    || *i < names && !link.is_indexed_call()
            });
            for (_, link) in on_line {
                for part in &link.parts {
                    if part.kind() == ARG_LIST {
                        places.insert(part.text_range().start(), LambdaPlace::InCondition);
                    }
                }
            }
        }
        if !rest.is_empty() || !streams.is_empty() {
            let mut places = self.lambda_places.borrow_mut();
            // Up to a `.stream()`, each call after the name has a line of
            // its own, so a lambda is left hanging before nothing.
            let calls = head
                .iter()
                .enumerate()
                .filter(|(i, link)| {
                    i + 1 != last && (streams.is_empty() || *i < names || link.is_stream())
                })
                .flat_map(|(_, link)| link.parts.iter().cloned())
                .filter(|part| !below || !has_lone_block_lambda(part));
            for element in base_parts
                .iter()
                .cloned()
                .chain(base.node.children_with_tokens())
                .chain(calls)
            {
                if element.kind() == ARG_LIST {
                    places
                        .entry(element.text_range().start())
                        .or_insert(LambdaPlace::InChain);
                }
            }
        }

        let whole = self.tag();
        // `when(x.f(..)).thenReturn(..)`, where the argument stays with the
        // short name.
        let held = held_argument(&base_parts)
            .filter(|_| base_is_call && !rest.is_empty())
            .map(|argument| self.held_layout(&argument));
        let base_doc = match (&held, base_parts.as_slice()) {
            (Some(Held { attached: true, .. }), [name, NodeOrToken::Node(arguments)]) => {
                concat(vec![self.element(name), self.generic(arguments)])
            }
            _ => self.spaced(&base_parts),
        };
        let base_doc = match held {
            Some(Held {
                indented: false, ..
            }) => base_doc,
            // The outer `indent` keeps comments in it out of `continued`.
            _ if !rest.is_empty() => indent(0, indent_if(whole, continuation, base_doc)),
            _ => indent_if(whole, continuation, base_doc),
        };
        // `f(..)[i]`
        let base_wrapped = (base_is_call && !base_indexes.is_empty()).then(|| self.tag());
        let base_doc = match base_wrapped {
            Some(tag) => tagged_group(tag, base_doc),
            None => base_doc,
        };
        let base_doc = concat(vec![
            base_doc,
            indent(continuation, self.indexes(&base_indexes)),
        ]);
        let rest_docs = |rest: &[Link]| {
            let mut docs = Vec::new();
            for link in rest {
                docs.push(Doc::SoftLine);
                docs.push(self.link(link));
            }
            indent(continuation, concat(docs))
        };

        // What follows such a head is indented from there: `new Foo()`,
        // `.stream()` under it, `.map(..)` under that.
        if below && !head.is_empty() {
            let after_head = self.tag();
            let around = (!rest.is_empty()).then_some(after_head);
            let head = if streams.is_empty() {
                // Behind `.a(..)[i]` there is another line break to take.
                let (start, links) = if head[0].is_indexed_call() {
                    (concat(Vec::new()), head)
                } else {
                    (self.link(&head[0]), &head[1..])
                };
                self.filled_head(
                    start,
                    links,
                    &HeadLayout {
                        around,
                        ..HeadLayout::default()
                    },
                )
            } else {
                self.stream_head(concat(Vec::new()), head, around)
            };
            return tagged_group(
                whole,
                concat(vec![
                    base_doc,
                    indent(
                        continuation,
                        concat(vec![
                            Doc::SoftLine,
                            tagged_group(after_head, concat(vec![head, rest_docs(rest)])),
                        ]),
                    ),
                ]),
            );
        }

        // Unless the chain has such a head, there is no line break to take
        // after `this` or a short name.
        let glued = names == 1
            && head.len() == 1
            && lone_call.is_none()
            && streams.is_empty()
            && match base_kind {
                NAME_EXPR => {
                    !is_class_name(base.node.to_string().trim())
                        && head[0].name().is_some_and(|name| !is_class_name(&name))
                }
                _ => matches!(base_kind, THIS_EXPR | SUPER_EXPR | METHOD_CALL),
            };
        // The arguments in `a.b(..)[i]` and `f().b(..)`.
        let pushed_in = glued && (base_is_call || (base_kind == NAME_EXPR && head[0].has(L_BRACK)));
        // So do those in `Foo.b(..)[i].c()`.
        let holds = base_kind == NAME_EXPR
            && links.len() > 1
            && (names > 1 || is_class_name(base.node.to_string().trim()));
        let around = (!rest.is_empty()).then_some(whole);
        let layout = HeadLayout {
            named: names,
            glued,
            pushed_in: false,
            in_condition,
            holds,
            before: base_wrapped,
            around,
        };
        let head_doc = if after_body > 0 {
            let (attached, others) = head.split_at(after_body);
            let mut docs = vec![base_doc];
            docs.extend(attached.iter().map(|link| {
                let (name, arguments, indexes) = self.link_parts(link);
                let arguments = indent_if(whole, continuation, arguments);
                concat(vec![name, arguments, indexes])
            }));
            if after_comment {
                return indent(0, concat(docs));
            }
            let start = concat(docs);
            if others.is_empty() {
                start
            } else if others.iter().any(Link::is_stream) {
                self.stream_head(start, others, around)
            } else {
                self.filled_head(
                    start,
                    others,
                    &HeadLayout {
                        named: 0,
                        glued: false,
                        ..layout
                    },
                )
            }
        } else if streams.is_empty() {
            self.filled_head(
                base_doc,
                head,
                &HeadLayout {
                    pushed_in,
                    ..layout
                },
            )
        } else {
            let (named, others) = head.split_at(names.min(streams[0]));
            let named = self.filled_head(base_doc, named, &layout);
            self.stream_head(named, others, around)
        };
        if rest.is_empty() {
            return self.continued(head_doc);
        }
        tagged_group(
            whole,
            concat(vec![self.continued(head_doc), rest_docs(rest)]),
        )
    }

    /// Takes a chain apart.
    fn links_of(&self, node: &SyntaxNode) -> Links {
        let mut links = Vec::new();
        let mut current = node.clone();
        loop {
            // `a.b[i][j]`: the indexes of a link.
            let mut indexes = Vec::new();
            while current.kind() == ARRAY_ACCESS {
                let mut children = significant_children(&current);
                let Some(NodeOrToken::Node(target)) = children.next() else {
                    break;
                };
                let index: Vec<SyntaxElement> = children.collect();
                indexes.splice(0..0, index);
                current = target;
            }
            let elements: Vec<SyntaxElement> = significant_children(&current).collect();
            match (elements.first(), elements.get(1)) {
                (Some(NodeOrToken::Node(receiver)), Some(dot))
                    if dot.kind() == DOT
                        && matches!(current.kind(), METHOD_CALL | FIELD_ACCESS | CLASS_LITERAL) =>
                {
                    let mut parts = elements[1..].to_vec();
                    parts.extend(indexes);
                    links.push(Link {
                        before: Vec::new(),
                        parts,
                    });
                    current = receiver.clone();
                }
                _ => {
                    links.reverse();
                    return Links {
                        base: Base {
                            node: current,
                            indexes,
                        },
                        links,
                    };
                }
            }
        }
    }

    /// How many links belong to the name that a chain starts with: up to the
    /// one after a class name, as in `java.util.Map.Entry` and
    /// `Constants.A_NAME`, the first after `this`, and the first after a
    /// name so short that a line break would not gain anything.
    fn name_links(&self, base: &SyntaxNode, indexes: &[SyntaxElement], links: &[Link]) -> usize {
        if !indexes.is_empty() {
            // `a[0].b()`
            let length = |element: &SyntaxElement| usize::from(element.text_range().len());
            let is_short = base.kind() == NAME_EXPR
                && usize::from(base.text_range().len()) + indexes.iter().map(length).sum::<usize>()
                    <= 4;
            return usize::from(is_short).min(links.len());
        }
        let head = match base.kind() {
            NAME_EXPR => {
                let base = base.to_string();
                let mut names = vec![base.trim().to_string()];
                names.extend(
                    links
                        .iter()
                        .take_while(|link| link.is_plain_name())
                        .filter_map(Link::name),
                );
                match names.iter().rposition(|name| is_class_name(name)) {
                    Some(class) => class + 1,
                    None => usize::from(width(&names[0]) <= 4),
                }
            }
            // `this.x` in `this.x.y`, but not in `Outer.this.x.y`. On its own
            // it may wrap.
            THIS_EXPR | SUPER_EXPR if links.len() == 1 && links[0].is_plain_name() => 0,
            THIS_EXPR | SUPER_EXPR => usize::from(significant_children(base).count() == 1),
            // `f().b()`
            METHOD_CALL => usize::from(width(base.to_string().trim()) <= 4),

            _ => 0,
        };
        head.min(links.len())
    }

    /// Links that stay behind `start` for as long as they fit on the line.
    fn filled_head(&self, start: Doc, links: &[Link], layout: &HeadLayout) -> Doc {
        let HeadLayout {
            named,
            glued,
            pushed_in,
            in_condition,
            holds,
            mut before,
            around,
        } = *layout;
        let continuation = self.continuation_indent();
        let mut docs = vec![start];
        let of_names = self.tag();

        for (i, link) in links.iter().enumerate() {
            let tag = self.tag();
            let after = before.take();
            if link.is_indexed_call() && (i + 1 < links.len() || holds) {
                let (name, arguments, indexes) = self.link_parts(link);
                let wrapped = self.tag();
                before = Some(wrapped);
                let arguments = tagged_group(wrapped, arguments);
                if i < named && holds {
                    docs.push(name);
                    docs.push(match around {
                        Some(around) => indent_if(around, continuation, arguments),
                        None => arguments,
                    });
                    docs.push(indent(continuation, indexes));
                } else {
                    let line = Doc::SoftLine;
                    let link = indent(continuation, concat(vec![line, name, arguments, indexes]));
                    docs.push(match after {
                        Some(after) => tagged_group_if(after, tag, link),
                        None => tagged_group(tag, link),
                    });
                }
                if i + 1 == named {
                    docs = vec![tagged_group(of_names, concat(docs))];
                }
                continue;
            }

            // Only the last of them may wrap after its name.
            if i + 1 < links.len() && !self.dot_is_commented(link) {
                let line = if i == 0 && glued {
                    concat(Vec::new())
                } else {
                    Doc::SoftLine
                };
                let link = concat(vec![line, self.link(link)]);
                let link = indent(continuation, link);
                docs.push(match after {
                    Some(after) => tagged_group_if(after, tag, link),
                    None => tagged_group(tag, link),
                });
                if i + 1 == named {
                    docs = vec![tagged_group(of_names, concat(docs))];
                }
                continue;
            }
            let (name, arguments, indexes) = self.link_parts(link);
            if self.dot_is_commented(link) || (i == 0 && glued) {
                // Type arguments that wrap are indented from the link.
                docs.push(if link.has(TYPE_ARGS) {
                    indent_if(around.unwrap_or(tag), continuation, name)
                } else {
                    name
                });
            } else {
                let name = indent(continuation, concat(vec![Doc::SoftLine, name]));
                let after = after.or((i == named && named > 0).then_some(of_names));
                docs.push(match after {
                    Some(after) => tagged_group_if(after, tag, name),
                    None => tagged_group(tag, name),
                });
            }
            if i + 1 == named {
                docs = vec![tagged_group(of_names, concat(docs))];
            }
            docs.push(
                if pushed_in && (in_condition || !link.parts.iter().any(has_lone_lambda)) {
                    indent(continuation, arguments)
                } else {
                    indent_if(around.unwrap_or(tag), continuation, arguments)
                },
            );
            docs.push(indent(continuation, indexes));
        }
        concat(docs)
    }

    /// Whether a comment ends the line after the dot of a link.
    fn dot_is_commented(&self, link: &Link) -> bool {
        let own_line = |part: &SyntaxElement| {
            first_of(part)
                .and_then(|first| self.trivia(&first))
                .is_some_and(|trivia| trivia.leading.iter().any(Comment::starts_line))
        };
        self.ends_in_line_comment(&link.parts[0]) || link.parts.get(1).is_some_and(own_line)
    }

    /// Links up to the last `.stream()`, which run up to the last of them
    /// that is reached on one line. Each `.stream()` is in a group around
    /// all that comes before: the outermost group that fits stays whole, and
    /// the links of those that do not fit take a line each. What is in the
    /// parentheses of a `.stream(..)` may wrap without breaking its group.
    fn stream_head(&self, start: Doc, links: &[Link], around: Option<Tag>) -> Doc {
        let continuation = self.continuation_indent();
        let streams: Vec<usize> = (0..links.len()).filter(|&i| links[i].is_stream()).collect();
        let tags: Vec<Tag> = streams.iter().map(|_| self.tag()).collect();
        let mut doc = start;
        let mut next = 0;
        for (i, &stream) in streams.iter().enumerate() {
            let mut loose = Vec::new();
            for link in &links[next..stream] {
                loose.push(Doc::SoftLine);
                loose.push(self.link(link));
            }
            let (name, arguments, indexes) = self.link_parts(&links[stream]);
            loose.push(Doc::SoftLine);
            loose.push(name);
            let around = around.unwrap_or(tags[i]);

            doc = concat(vec![
                tagged_group(
                    tags[i],
                    concat(vec![doc, indent(continuation, concat(loose))]),
                ),
                indent_if(around, continuation, arguments),
                indent(continuation, indexes),
            ]);
            next = stream + 1;
        }
        doc
    }

    /// `[i][j]`: each index moves to the next line if it does not fit.
    fn indexes(&self, parts: &[SyntaxElement]) -> Doc {
        let mut docs = Vec::new();
        for part in parts {
            docs.push(match part {
                NodeOrToken::Token(bracket) => self.token(bracket),
                NodeOrToken::Node(index) => group(concat(vec![Doc::SoftLine, self.node(index)])),
            });
        }
        concat(docs)
    }

    /// A link of a chain, `.name(args)[i]`.
    fn link(&self, link: &Link) -> Doc {
        let (name, arguments, indexes) = self.link_parts(link);
        concat(vec![name, arguments, indexes])
    }

    /// `.name`, the `(args)` after it, and the `[i]` after that. The name in
    /// `.<A, B>name(args)` moves to the next line if the type arguments wrap
    /// or leave no room for it.
    fn link_parts(&self, link: &Link) -> (Doc, Doc, Doc) {
        let before = self.indexes(&link.before);
        let link = link.parts.as_slice();

        let position = |kind| link.iter().position(|el| el.kind() == kind);
        let indexes = position(L_BRACK).unwrap_or(link.len());
        let (link, indexes) = link.split_at(indexes);
        let arguments = position(ARG_LIST).unwrap_or(link.len());
        let (name, arguments) = link.split_at(arguments);
        let indexes = self.indexes(indexes);

        let Some(types) = position(TYPE_ARGS).filter(|types| types + 1 < name.len()) else {
            return (
                concat(vec![before, self.spaced(name)]),
                self.spaced(arguments),
                indexes,
            );
        };
        let continuation = self.continuation_indent();
        let tag = self.tag();
        (
            concat(vec![
                before,
                self.spaced(&name[..types]),
                tagged_group(
                    tag,
                    concat(vec![
                        self.element(&name[types]),
                        indent(
                            continuation,
                            concat(vec![Doc::SoftLine, self.spaced(&name[types + 1..])]),
                        ),
                    ]),
                ),
            ]),
            indent_if(tag, continuation, self.spaced(arguments)),
            indexes,
        )
    }

    /// How the only argument of a call with a short name, as in Mockito's
    /// `when(..)`, is laid out.
    fn held_layout(&self, argument: &SyntaxNode) -> Held {
        // A comment in front of it, and it goes on the next line, though
        // not as far to the right as an argument would.
        let commented = self.has_leading_comments(argument)
            || first_token(argument)
                .and_then(|first| weavejig_syntax::prev_significant_token(&first))
                .and_then(|open| self.trivia(&open).map(|t| !t.trailing.is_empty()))
                .unwrap_or(false);
        // `when(x.f(() -> {`: the body is indented from the name.
        let only_lambda = child_node(argument, ARG_LIST).is_some_and(|arguments| {
            let mut children = significant_children(&arguments);
            let only = children.nth(1);
            only.is_some_and(|only| only.kind() == LAMBDA_EXPR) && children.count() == 1
        });
        Held {
            attached: !commented && !is_block_lambda(argument),
            indented: !commented && !only_lambda,
        }
    }

    /// `value instanceof Type`: wraps before `instanceof`, like a binary
    /// operator.
    fn instance_of(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn method_ref(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn inner_creation(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn array_creation(&self, node: &SyntaxNode) -> Option<Doc> {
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

    /// `Outer.Inner<A>`: wraps before a `.` that is followed by a name that
    /// does not fit.
    fn named_type(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn array_type(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn behind_type(&self, elements: &[SyntaxElement]) -> Doc {
        group(indent(
            self.continuation_indent(),
            concat(vec![Doc::SoftLine, self.spaced(elements)]),
        ))
    }

    /// `? extends Type`: the type moves to the next line if it does not fit.
    /// If it does not fit behind annotations, it moves there as a whole.
    fn wildcard_type(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn intersection(&self, types: &[SyntaxElement]) -> Option<Doc> {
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
    fn type_param(&self, node: &SyntaxNode) -> Option<Doc> {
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

    /// `(Type) value`: the value moves to the next line if it does not fit.
    fn cast(&self, node: &SyntaxNode) -> Option<Doc> {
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
    fn list(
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
    fn filled(&self, items: &[&[SyntaxElement]]) -> Doc {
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
    fn is_short(&self, item: &[SyntaxElement]) -> bool {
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
    fn with_first_comments_apart<T>(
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

    fn comma_separated(&self, items: &[SyntaxElement]) -> Doc {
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
    fn array_init(&self, node: &SyntaxNode) -> Option<Doc> {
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
                inner.push(group(concat(vec![first, indent(columns, rest)])));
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

    fn lambda(&self, node: &SyntaxNode) -> Option<Doc> {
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

/// Whether these are the arguments of a call with a lambda as the only one.
fn has_lone_lambda(arguments: &SyntaxElement) -> bool {
    arguments
        .as_node()
        .filter(|arguments| arguments.kind() == ARG_LIST)
        .is_some_and(|arguments| {
            arguments.children().count() == 1 && child_node(arguments, LAMBDA_EXPR).is_some()
        })
}

/// The same, for a lambda with a block.
fn has_lone_block_lambda(arguments: &SyntaxElement) -> bool {
    has_lone_lambda(arguments)
        && arguments
            .as_node()
            .and_then(SyntaxNode::first_child)
            .is_some_and(|lambda| is_block_lambda(&lambda))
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

/// A chain taken apart by [`Formatter::links_of`].
struct Links {
    base: Base,
    links: Vec<Link>,
}

/// What a chain starts with, and the `[i]` behind it.
struct Base {
    node: SyntaxNode,
    indexes: Vec<SyntaxElement>,
}

/// One link of a chain: `.name`, `.name(args)` or `.class`, any of them
/// followed by `[i]`.
struct Link {
    /// The `[i]` of the value in front, if that is laid out with the link.
    before: Vec<SyntaxElement>,
    parts: Vec<SyntaxElement>,
}

impl Link {
    /// Whether this is a call. `.name(args)[i]` is not one as far as the
    /// layout is concerned.
    fn is_call(&self) -> bool {
        self.has(ARG_LIST) && !self.has(L_BRACK)
    }

    /// `.name(args)[i]`
    fn is_indexed_call(&self) -> bool {
        self.has(ARG_LIST) && self.has(L_BRACK)
    }

    fn is_plain_name(&self) -> bool {
        !self.has(ARG_LIST) && !self.has(L_BRACK)
    }

    fn is_stream(&self) -> bool {
        self.is_call()
            && self.name().is_some_and(|name| {
                matches!(name.as_str(), "stream" | "parallelStream" | "toBuilder")
            })
    }

    fn name(&self) -> Option<String> {
        self.parts
            .iter()
            .find(|part| matches!(part.kind(), IDENT | CLASS_KW))
            .map(|part| part.to_string())
    }

    fn has(&self, kind: SyntaxKind) -> bool {
        self.parts.iter().any(|part| part.kind() == kind)
    }
}

/// How [`Formatter::filled_head`] lays out the links of a head.
#[derive(Clone, Copy, Default)]
struct HeadLayout {
    /// How many of them belong to the name in front. Those past them start a
    /// line if the ones before have wrapped.
    named: usize,
    /// Not even the first can start a line.
    glued: bool,
    /// The arguments of the last are always indented once more.
    pushed_in: bool,
    /// A condition starts with the chain, so that no lambda is left hanging.
    in_condition: bool,
    /// The name is that of a class, and holds on to a call `.a(..)[i]`.
    holds: bool,
    /// The arguments of `a(..)[i]` in front, after which a line starts if
    /// they have wrapped.
    before: Option<Tag>,
    /// The group of the links that follow, if any.
    around: Option<Tag>,
}

/// See [`Formatter::held_layout`].
struct Held {
    /// Whether the argument starts on the line of the name, however long
    /// it is.
    attached: bool,
    /// Whether it is indented like the head of any chain that wraps.
    indented: bool,
}

/// The argument of a call like `when(argument)`, if `call` is the elements of
/// one: the name is too short for a line break after the `(` to gain much.
fn held_argument(call: &[SyntaxElement]) -> Option<SyntaxNode> {
    let [name, NodeOrToken::Node(arguments)] = call else {
        return None;
    };
    let is_short = name
        .as_token()
        .is_some_and(|name| name.kind() == IDENT && width(name.text()) <= 4);
    if !is_short || arguments.kind() != ARG_LIST {
        return None;
    }
    match significant_children(arguments)
        .collect::<Vec<_>>()
        .as_slice()
    {
        [_, NodeOrToken::Node(argument), _] => Some(argument.clone()),
        _ => None,
    }
}

fn is_block_lambda(node: &SyntaxNode) -> bool {
    node.kind() == LAMBDA_EXPR
        && node
            .children()
            .last()
            .is_some_and(|body| body.kind() == BLOCK)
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

/// Whether an identifier looks like a class name: `Foo` or `T`, but not
/// `foo` or `MAX_VALUE`.
fn is_class_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(char::is_uppercase)
        && (chars.clone().next().is_none() || chars.any(char::is_lowercase))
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

/// Whether the node `levels` above this one is of this kind.
fn parent_is(node: &SyntaxNode, levels: usize, kind: SyntaxKind) -> bool {
    node.ancestors()
        .nth(levels)
        .is_some_and(|parent| parent.kind() == kind)
}
