//! The rule about how far code is indented.
//!
//! Every declaration and statement has a level it should be indented to,
//! which follows from what it is nested in: the level a file would have
//! if all of it were indented as asked, not the one the lines around it
//! happen to have. The lines a declaration or an expression runs on to
//! are measured from where its first line really starts, and so is what
//! an expression holds in braces: the body of a lambda, of an anonymous
//! class, and an array initializer.

use std::cell::Cell;
use std::collections::HashSet;

use weavejig_syntax::{
    SyntaxElement, SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, TextSize,
    child_node, child_token, first_token, last_token, next_significant_token,
};

use crate::layout::{blank_before, indentation, line_start};
use crate::options::{OptionDefault, OptionSpec};
use crate::rules::util::expanded_width;
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// Code is indented by its nesting.
pub(crate) struct Indentation;

static META: RuleMeta = RuleMeta::new("indentation", "code should be indented by how deeply it is nested")
    .checkstyle("Indentation")
    .opt_in()
    .fixable()
    .options(&[
        OptionSpec {
            name: "basic-offset",
            default: OptionDefault::Int(4),
            help: "how far a new level of nesting is indented",
        },
        OptionSpec {
            name: "brace-adjustment",
            default: OptionDefault::Int(0),
            help: "how far a brace on a line of its own is indented from what it belongs to",
        },
        OptionSpec {
            name: "case-indent",
            default: OptionDefault::Int(4),
            help: "how far the labels of a `switch` are indented from it",
        },
        OptionSpec {
            name: "throws-indent",
            default: OptionDefault::Int(4),
            help: "how far a `throws` clause on a line of its own is indented from its method",
        },
        OptionSpec {
            name: "array-init-indent",
            default: OptionDefault::Int(4),
            help: "how far the elements of an array initializer are indented",
        },
        OptionSpec {
            name: "line-wrapping-indentation",
            default: OptionDefault::Int(4),
            help: "how far the lines a statement runs on to are indented from its first line, at least",
        },
        OptionSpec {
            name: "force-strict-condition",
            default: OptionDefault::Bool(false),
            help: "whether the lines a statement runs on to must be indented by exactly `line-wrapping-indentation`",
        },
        OptionSpec {
            name: "tab-width",
            default: OptionDefault::Int(8),
            help: "how many columns a tab reaches to",
        },
    ]);

/// The indentations a line may have.
#[derive(Clone, Debug, PartialEq)]
struct Level(Vec<i32>);

impl Level {
    fn one(at: i32) -> Level {
        Level(vec![at])
    }

    fn plus(&self, by: i32) -> Level {
        Level(self.0.iter().map(|at| at + by).collect())
    }

    fn or(mut self, at: i32) -> Level {
        if !self.0.contains(&at) {
            self.0.push(at);
        }
        self
    }

    fn with(mut self, other: &Level) -> Level {
        for at in &other.0 {
            self = self.or(*at);
        }
        self
    }

    fn has(&self, at: i32) -> bool {
        self.0.contains(&at)
    }

    fn least(&self) -> i32 {
        self.0.iter().copied().min().unwrap_or(0)
    }

    fn most(&self) -> i32 {
        self.0.iter().copied().max().unwrap_or(0)
    }
}

/// What nests inside an expression with rules of its own.
#[derive(Clone, Copy, PartialEq)]
enum Skip {
    /// What is in braces: the lines there are not the expression's.
    Bodies,
    /// Calls and object creations as well, which see to their own lines.
    Handled,
}

fn is_body(node: &SyntaxNode) -> bool {
    matches!(node.kind(), BLOCK | CLASS_BODY | ARRAY_INIT | SWITCH_BLOCK)
}

fn is_handled(node: &SyntaxNode) -> bool {
    matches!(
        node.kind(),
        METHOD_CALL | NEW_EXPR | ARRAY_CREATION_EXPR | ARRAY_ACCESS | LAMBDA_EXPR
    )
}

fn is_type(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        CLASS_DECL | INTERFACE_DECL | ENUM_DECL | RECORD_DECL | ANNOTATION_TYPE_DECL
    )
}

struct Walk<'a, 'c> {
    ctx: &'c Context<'a>,
    basic: i32,
    brace: i32,
    case: i32,
    throws: i32,
    array: i32,
    wrap: i32,
    strict: bool,
    tab_width: usize,
    /// The lines that have a diagnostic: one is enough for a line.
    lines: HashSet<u32>,
    /// How far the variable declaration being looked at is indented.
    variable: Option<i32>,
    /// Whether the `;` being looked at has a statement after it.
    semi: bool,
    /// Where the statement starts that comes after comments on its line:
    /// such a line is measured like any other.
    commented: Option<TextSize>,
    /// Whether the last `new` looked at had only its statement to go by.
    unplaced: Cell<bool>,
    out: Vec<Diagnostic>,
}

impl Walk<'_, '_> {
    // -----------------------------------------------------------------
    // Measuring and reporting
    /// A line that is no further out than its level, or at just that
    /// level where the option asks for that.
    fn placed(&mut self, token: &SyntaxToken, level: &Level) {
        if self.strict {
            self.exact(token, level);
        } else {
            self.floor(token, level.least());
        }
    }

    /// A line that starts with a `new`. Where nothing but its statement
    /// says how far in it is, it is only no further out than that.
    fn placed_new(&mut self, token: &SyntaxToken, from: &Level) {
        if self.unplaced.get() {
            self.floor(token, from.least());
        } else {
            self.placed(token, from);
        }
    }

    // -----------------------------------------------------------------

    /// The column a token starts at, counted from 0.
    fn column(&self, token: &SyntaxToken) -> i32 {
        let start = token.text_range().start();
        let before = TextRange::new(line_start(self.ctx.text, start), start);
        expanded_width(&self.ctx.text[before], self.tab_width) as i32
    }

    /// How far the line of a token is indented.
    fn line_indent(&self, token: &SyntaxToken) -> i32 {
        expanded_width(
            indentation(self.ctx.text, token.text_range().start()),
            self.tab_width,
        ) as i32
    }

    /// Whether a token is the first thing on its line. The statement
    /// that comes after comments on its line counts as well.
    fn leads(&self, token: &SyntaxToken) -> bool {
        let start = token.text_range().start();
        blank_before(self.ctx.text, start) || self.commented == Some(start)
    }

    /// Whether a token has only block comments before it on its line,
    /// each of them starting there.
    fn after_comments(&self, token: &SyntaxToken) -> bool {
        let start = token.text_range().start();
        if blank_before(self.ctx.text, start) {
            return false;
        }
        let line = line_start(self.ctx.text, start);
        let mut before = token.prev_token();
        while let Some(prev) = before {
            if prev.text_range().end() <= line {
                break;
            }
            match prev.kind() {
                WHITESPACE => {}
                BLOCK_COMMENT if prev.text_range().start() >= line => {}
                _ => return false,
            }
            before = prev.prev_token();
        }
        true
    }

    fn report(&mut self, token: &SyntaxToken, expected: String, to: i32) {
        // A line that starts with a `,` is left where it is, unless the
        // comma is between the arguments of a call; so is one that starts
        // with a `;`, unless a statement follows on it.
        if token.kind() == COMMA && token.parent().is_none_or(|p| p.kind() != ARG_LIST) {
            return;
        }
        if token.kind() == SEMI && !self.semi {
            return;
        }
        if !self.lines.insert(self.ctx.line_of(token)) {
            return;
        }
        let start = token.text_range().start();
        let line = line_start(self.ctx.text, start);
        let indent = TextSize::of(indentation(self.ctx.text, start));
        let from = TextRange::at(line, indent);
        let message = format!(
            "this line is indented by {}; it should be indented by {expected}",
            self.line_indent(token)
        );
        // Tabs stay tabs where a line has nothing else and they fit.
        let tabs = self.tab_width > 0
            && !self.ctx.text[from].is_empty()
            && self.ctx.text[from].chars().all(|c| c == '\t')
            && (to as usize).is_multiple_of(self.tab_width);
        let replacement = if tabs {
            "\t".repeat(to as usize / self.tab_width)
        } else {
            " ".repeat(to.max(0) as usize)
        };
        self.out.push(
            Diagnostic::new(&META, token.text_range(), message)
                .with_fix("indent the line", vec![Edit::replace(from, replacement)]),
        );
    }

    /// A line that should be at one of the indentations of a level.
    fn exact(&mut self, token: &SyntaxToken, level: &Level) {
        if !self.leads(token) || level.has(self.line_indent(token)) {
            return;
        }
        let mut wanted: Vec<i32> = level.0.clone();
        wanted.sort_unstable();
        let expected = wanted
            .iter()
            .map(i32::to_string)
            .collect::<Vec<_>>()
            .join(" or ");
        let column = self.line_indent(token);
        // The nearest one is the least to change.
        let to = wanted
            .iter()
            .copied()
            .min_by_key(|at| (at - column).abs())
            .unwrap_or(0);
        self.report(token, expected, to);
    }

    /// A line that should be indented by at least so much.
    fn floor(&mut self, token: &SyntaxToken, least: i32) {
        if self.leads(token) && self.line_indent(token) < least {
            self.report(token, format!("at least {least}"), least);
        }
    }

    /// A line a statement runs on to: indented by at least so much, or
    /// by just so much where the option asks for that.
    fn wrapped(&mut self, token: &SyntaxToken, least: i32) {
        if !self.leads(token) {
            return;
        }
        let column = self.line_indent(token);
        if self.strict && column != least {
            self.report(token, least.to_string(), least);
        } else if column < least {
            self.report(token, format!("at least {least}"), least);
        }
    }

    // -----------------------------------------------------------------
    // Finding lines
    // -----------------------------------------------------------------

    /// The tokens of a node that start a line, leaving out what nests in
    /// it with rules of its own.
    fn starts(&self, node: &SyntaxNode, skip: Skip) -> Vec<SyntaxToken> {
        let mut out = Vec::new();
        self.collect(node, skip, &mut out);
        out
    }

    fn collect(&self, node: &SyntaxNode, skip: Skip, out: &mut Vec<SyntaxToken>) {
        for element in node.children_with_tokens() {
            match element {
                SyntaxElement::Token(token) => {
                    if !token.kind().is_trivia() && self.leads(&token) {
                        out.push(token);
                    }
                }
                SyntaxElement::Node(child) => {
                    if is_body(&child) || skip == Skip::Handled && is_handled(&child) {
                        continue;
                    }
                    self.collect(&child, skip, out);
                }
            }
        }
    }

    /// The tokens of a node that start a line after the node's first.
    fn later(&self, node: &SyntaxNode, skip: Skip) -> Vec<SyntaxToken> {
        let Some(first) = first_token(node) else {
            return Vec::new();
        };
        let line = self.ctx.line_of(&first);
        self.starts(node, skip)
            .into_iter()
            .filter(|token| self.ctx.line_of(token) > line)
            .collect()
    }

    // -----------------------------------------------------------------
    // Declarations
    // -----------------------------------------------------------------

    fn file(&mut self) {
        let top = Level::one(0);
        for node in self.ctx.root.children() {
            match node.kind() {
                PACKAGE_DECL | IMPORT_DECL => {
                    // Annotations of a package are above it.
                    let first = match child_token(&node, PACKAGE_KW) {
                        Some(keyword) if child_node(&node, MODIFIERS).is_none() => Some(keyword),
                        _ => first_token(&node),
                    };
                    if let Some(first) = first {
                        self.exact(&first, &top);
                    }
                }
                kind if is_type(kind) => self.type_decl(&node, &top),
                _ => {}
            }
        }
    }

    /// The tokens of a declaration's modifiers that start a line, apart
    /// from its first token: annotations and keywords.
    fn modifier_lines(&self, node: &SyntaxNode) -> (Vec<SyntaxToken>, Vec<SyntaxToken>) {
        let (mut annotations, mut keywords) = (Vec::new(), Vec::new());
        let Some(modifiers) = child_node(node, MODIFIERS) else {
            return (annotations, keywords);
        };
        let first = first_token(node);
        for element in modifiers.children_with_tokens() {
            let token = match &element {
                SyntaxElement::Token(token) if !token.kind().is_trivia() => token.clone(),
                SyntaxElement::Node(annotation) => match first_token(annotation) {
                    Some(at) => at,
                    None => continue,
                },
                SyntaxElement::Token(_) => continue,
            };
            if Some(&token) == first.as_ref() || !self.leads(&token) {
                continue;
            }
            if element.as_node().is_some() {
                annotations.push(token);
            } else {
                keywords.push(token);
            }
        }
        (annotations, keywords)
    }

    /// How far the line of the annotation a token is in is indented,
    /// where the token is in an annotation of a declaration's modifiers.
    fn annotation_start(&self, node: &SyntaxNode, token: &SyntaxToken) -> Option<i32> {
        let modifiers = child_node(node, MODIFIERS)?;
        let annotation = modifiers
            .children()
            .find(|annotation| annotation.text_range().contains_range(token.text_range()))?;
        Some(self.line_indent(&first_token(&annotation)?))
    }

    /// A line in the head of a declaration that an annotation runs on to.
    /// Gives back whether the token was one.
    fn annotation_line(&mut self, node: &SyntaxNode, token: &SyntaxToken) -> bool {
        match self.annotation_start(node, token) {
            Some(start) => {
                self.run_on(token, start);
                true
            }
            None => false,
        }
    }

    /// The `)` of a declaration's parameters on a line of its own: level
    /// with the declaration, or with what follows the `(`. Gives back
    /// whether the token was one.
    fn header_paren(&mut self, node: &SyntaxNode, token: &SyntaxToken, level: &Level) -> bool {
        if token.kind() != R_PAREN {
            return false;
        }
        let Some(open) = token
            .parent()
            .filter(|list| list.kind() == PARAM_LIST && list.parent().as_ref() == Some(node))
            .and_then(|list| child_token(&list, L_PAREN))
        else {
            return false;
        };
        let after = self.column(&open) + 1;
        self.exact(token, &level.clone().or(after));
        true
    }

    /// The first token of a declaration after its leading annotations,
    /// where it starts a line: the line an annotation above leaves free.
    fn after_annotations(&self, node: &SyntaxNode) -> Option<SyntaxToken> {
        let modifiers = child_node(node, MODIFIERS)?;
        let mut last = None;
        for element in modifiers.children_with_tokens() {
            match element {
                SyntaxElement::Node(annotation) => last = Some(annotation),
                SyntaxElement::Token(token) if token.kind().is_trivia() => {}
                SyntaxElement::Token(_) => break,
            }
        }
        let next = next_significant_token(&last_token(&last?)?)?;
        self.leads(&next).then_some(next)
    }

    fn type_decl(&mut self, node: &SyntaxNode, level: &Level) {
        let Some(first) = first_token(node) else {
            return;
        };
        // An annotation type that starts with its `@` may be further in.
        if node.kind() == ANNOTATION_TYPE_DECL && child_node(node, MODIFIERS).is_none() {
            self.placed(&first, level);
        } else {
            self.exact(&first, level);
        }
        let start = self.line_indent(&first);
        let body = child_node(node, CLASS_BODY);
        let body_start = body.as_ref().map(|body| body.text_range().start());
        let (annotations, keywords) = self.modifier_lines(node);
        let after = self.after_annotations(node);
        // An annotation type is held to more than other types are: each
        // of its annotations is level with it, and what follows them is
        // no further out.
        let annotation_type = node.kind() == ANNOTATION_TYPE_DECL;
        for token in self.later_header(node, body_start) {
            if annotations.contains(&token) {
                if annotation_type {
                    self.exact(&token, level);
                }
                continue;
            }
            if annotation_type && let Some(from) = self.annotation_start(node, &token) {
                self.placed(&token, &Level::one(from));
                continue;
            }
            if self.annotation_line(node, &token) {
                continue;
            }
            if keywords.contains(&token) {
                self.exact(&token, level);
            } else if after.as_ref() == Some(&token) {
                // The line an annotation above leaves free.
                if annotation_type {
                    self.placed(&token, level);
                }
            } else if self.header_paren(node, &token, level) {
                // A record's `)` is no further out than the record.
                self.floor(&token, start);
            } else {
                self.wrapped(&token, start + self.wrap);
            }
        }
        self.header_bodies(node, body_start, start, level);
        if let Some(body) = body {
            let members = self.braces(&body, level, true);
            self.members(&body, &members);
        }
    }

    /// The tokens that start a line in the head of a declaration: all of
    /// it before its body.
    fn later_header(&self, node: &SyntaxNode, body_start: Option<TextSize>) -> Vec<SyntaxToken> {
        self.later(node, Skip::Bodies)
            .into_iter()
            .filter(|token| body_start.is_none_or(|end| token.text_range().start() < end))
            .collect()
    }

    /// What the head of a declaration holds in braces: the arrays of its
    /// annotations.
    fn header_bodies(
        &mut self,
        node: &SyntaxNode,
        body_start: Option<TextSize>,
        start: i32,
        level: &Level,
    ) {
        for child in node.children() {
            if body_start.is_some_and(|end| child.text_range().start() >= end) {
                break;
            }
            if child.kind() != CLASS_BODY && child.kind() != BLOCK {
                self.nested(&child, start, level);
            }
        }
    }

    /// The braces of a body: what the `{` on a line of its own and the
    /// `}` are level with. Gives back the level of what is inside.
    fn braces(&mut self, body: &SyntaxNode, level: &Level, declaration: bool) -> Level {
        let open = child_token(body, L_BRACE).filter(|open| self.leads(open));
        let adjusted = level.plus(self.brace);
        if let Some(open) = &open {
            self.exact(open, &adjusted);
        }
        if let Some(shut) = child_token(body, R_BRACE) {
            self.exact(&shut, if open.is_some() { &adjusted } else { level });
        }
        match open {
            None if declaration => level.plus(self.basic),
            None => self.inside(level),
            Some(_) if level.0.len() == 1 => {
                level.plus(self.basic).with(&adjusted.plus(self.basic))
            }
            // Where what the braces belong to may be at more than one
            // level, what it holds follows the `{` it really has.
            Some(open) => {
                Level::one(adjusted.least() + self.basic).or(self.column(&open) + self.basic)
            }
        }
    }

    /// The level of what is inside braces at a level. Where the braces
    /// may be at more than one, a line that runs on from the nearest is
    /// taken as well.
    fn inside(&self, level: &Level) -> Level {
        let inside = level.plus(self.basic);
        if level.0.len() > 1 {
            inside.or(level.least() + self.basic + self.wrap)
        } else {
            inside
        }
    }

    /// The braces an expression holds: the body of a lambda or of an
    /// anonymous class. Gives back the level of what is inside.
    fn held(&mut self, body: &SyntaxNode, close: &Level) -> Level {
        let open = child_token(body, L_BRACE).filter(|open| self.leads(open));
        let adjusted = close.plus(self.brace);
        if let Some(open) = &open {
            self.exact(open, &adjusted);
        }
        if let Some(shut) = child_token(body, R_BRACE) {
            self.exact(&shut, if open.is_some() { &adjusted } else { close });
        }
        match open {
            None => self.inside(close),
            Some(_) if close.0.len() == 1 => {
                close.plus(self.basic).with(&adjusted.plus(self.basic))
            }
            Some(open) => {
                Level::one(adjusted.least() + self.basic).or(self.column(&open) + self.basic)
            }
        }
    }

    fn members(&mut self, body: &SyntaxNode, level: &Level) {
        for member in body.children() {
            self.member(&member, level);
        }
    }

    fn member(&mut self, node: &SyntaxNode, level: &Level) {
        match node.kind() {
            kind if is_type(kind) => self.type_decl(node, level),
            FIELD_DECL => self.variable(node, level, false),
            METHOD_DECL | CONSTRUCTOR_DECL => self.method(node, level),
            INITIALIZER_BLOCK => {
                let Some(block) = child_node(node, BLOCK) else {
                    return;
                };
                if let Some(first) = first_token(node) {
                    self.exact(&first, level);
                }
                if child_node(node, MODIFIERS).is_some() {
                    let inside = self.braces(&block, level, true);
                    self.statements(&block, &inside);
                } else {
                    self.block(&block, level);
                }
            }
            ENUM_CONSTANT => {
                // The constants are not looked at, only what they hold.
                if let Some(body) = child_node(node, CLASS_BODY) {
                    self.members(&body, &level.plus(self.basic));
                }
                let start = first_token(node).map_or(0, |first| self.line_indent(&first));
                for child in node.children().filter(|child| child.kind() != CLASS_BODY) {
                    self.nested(&child, start, level);
                }
            }
            _ => {}
        }
    }

    /// Whether a declaration starts with the name of a type that is
    /// qualified: `Outer.Inner name`, or `Outer<T>.Inner name`.
    fn qualified(first: &SyntaxToken) -> bool {
        if first.kind() != IDENT
            || first
                .parent()
                .is_none_or(|parent| parent.kind() == MODIFIERS)
        {
            return false;
        }
        let mut next = next_significant_token(first);
        // The type arguments of the first name.
        if next.as_ref().is_some_and(|token| token.kind() == LT) {
            let mut depth = 0;
            while let Some(token) = next {
                match token.kind() {
                    LT => depth += 1,
                    GT => depth -= 1,
                    SEMI | L_PAREN | L_BRACE | EQ => return false,
                    _ => {}
                }
                next = next_significant_token(&token);
                if depth <= 0 {
                    break;
                }
            }
        }
        next.is_some_and(|next| next.kind() == DOT)
    }

    fn method(&mut self, node: &SyntaxNode, level: &Level) {
        let Some(first) = first_token(node) else {
            return;
        };
        // One that starts with a qualified type is left where it is.
        if !Walk::qualified(&first) {
            self.exact(&first, level);
        }
        let start = self.line_indent(&first);
        let body = child_node(node, BLOCK);
        let body_start = body.as_ref().map(|body| body.text_range().start());
        let (annotations, _) = self.modifier_lines(node);
        let after = self.after_annotations(node);
        let throws = child_node(node, THROWS_CLAUSE);
        // The `)` of a method without a body can be anywhere.
        let free_paren = child_node(node, PARAM_LIST)
            .filter(|_| body.is_none())
            .and_then(|list| child_token(&list, R_PAREN));
        for token in self.later_header(node, body_start) {
            if annotations.contains(&token)
                || after.as_ref() == Some(&token)
                || free_paren.as_ref() == Some(&token)
                || self.annotation_line(node, &token)
            {
                continue;
            }
            if throws
                .as_ref()
                .is_some_and(|clause| clause.text_range().contains_range(token.text_range()))
            {
                self.wrapped(&token, start + self.throws);
            } else if !self.header_paren(node, &token, level) {
                self.wrapped(&token, start + self.wrap);
            }
        }
        self.header_bodies(node, body_start, start, level);
        if let Some(body) = body {
            let inside = self.braces(&body, level, true);
            self.statements(&body, &inside);
        }
    }

    /// A field or a local variable: the lines it runs on to are measured
    /// from where it starts.
    fn variable(&mut self, node: &SyntaxNode, level: &Level, loose: bool) {
        let Some(first) = first_token(node) else {
            return;
        };
        self.first(&first, level, loose);
        let start = self.line_indent(&first);
        let (annotations, _) = self.modifier_lines(node);
        let after = self.after_annotations(node);
        for token in self.later(node, Skip::Bodies) {
            if annotations.contains(&token)
                || after.as_ref() == Some(&token)
                || self.annotation_line(node, &token)
                || self.anonymous_new(&token)
                || self.value_new(&token)
            {
                continue;
            }
            self.run_on(&token, start);
        }
        let outer = self.variable.replace(start);
        self.nested(node, start, level);
        self.variable = outer;
    }

    /// Whether a token is the `new` of an anonymous class.
    fn anonymous_new(&self, token: &SyntaxToken) -> bool {
        token.kind() == NEW_KW
            && token.parent().is_some_and(|created| {
                created.kind() == NEW_EXPR && child_node(&created, CLASS_BODY).is_some()
            })
    }

    /// Whether a token is the `new` of a creation: where it starts a
    /// line, the creation says how far in it is.
    fn value_new(&self, token: &SyntaxToken) -> bool {
        token.kind() == NEW_KW
            && token
                .parent()
                .is_some_and(|created| matches!(created.kind(), NEW_EXPR | ARRAY_CREATION_EXPR))
    }

    /// A line something runs on to, measured from where it starts. A `)`
    /// may be level with the start.
    fn run_on(&mut self, token: &SyntaxToken, start: i32) {
        if token.kind() == R_PAREN {
            self.placed(token, &Level::one(start));
        } else {
            self.wrapped(token, start + self.wrap);
        }
    }

    /// The first token of a statement: at its level, or anywhere from
    /// there on where it is the body of a statement without braces.
    fn first(&mut self, token: &SyntaxToken, level: &Level, loose: bool) {
        if loose {
            self.floor(token, level.least());
        } else {
            self.exact(token, level);
        }
    }

    // -----------------------------------------------------------------
    // Statements
    // -----------------------------------------------------------------

    fn statements(&mut self, block: &SyntaxNode, level: &Level) {
        let mut before: Option<SyntaxNode> = None;
        for statement in block.children() {
            // A statement after the `;` of the one before, where that
            // `;` starts the line: the line is the statement's.
            if let Some(end) = before.as_ref().and_then(last_token)
                && end.kind() == SEMI
                && self.leads(&end)
                && first_token(&statement)
                    .is_some_and(|first| self.ctx.line_of(&first) == self.ctx.line_of(&end))
            {
                self.semi = true;
                self.exact(&end, level);
                self.semi = false;
            }
            self.statement(&statement, level, false);
            before = Some(statement);
        }
    }

    /// A block that stands on its own: its braces are at its level.
    fn block(&mut self, block: &SyntaxNode, level: &Level) {
        if let Some(open) = child_token(block, L_BRACE) {
            self.exact(&open, level);
        }
        if let Some(shut) = child_token(block, R_BRACE) {
            self.exact(&shut, level);
        }
        self.statements(block, &level.plus(self.basic));
    }

    /// The body of a statement: a block whose braces belong to the
    /// statement, or one statement without braces, further in.
    fn body(&mut self, body: &SyntaxNode, level: &Level) {
        if body.kind() == BLOCK {
            let inside = self.braces(body, level, false);
            self.statements(body, &inside);
        } else {
            self.statement(body, &level.plus(self.basic), true);
        }
    }

    /// The lines of a statement's head between its parentheses.
    fn head(&mut self, node: &SyntaxNode, level: &Level, start: i32, wraps: bool) {
        // What a `switch` is on may be level with it.
        let step = if node.kind() == SWITCH_STMT {
            0
        } else {
            self.basic
        };
        let (Some(open), Some(shut)) = (child_token(node, L_PAREN), child_token(node, R_PAREN))
        else {
            return;
        };
        let within = TextRange::new(open.text_range().end(), shut.text_range().start());
        let inside = |token: &SyntaxToken| within.contains_range(token.text_range());
        for token in self.later(node, Skip::Handled).into_iter().filter(inside) {
            self.floor(&token, level.least() + step);
        }
        // A variable a `for` declares on a line of its own.
        for variable in node
            .children()
            .filter(|child| child.kind() == LOCAL_VAR_DECL)
        {
            if let Some(first) = first_token(&variable)
                && self.ctx.line_of(&first) != self.ctx.line_of(&open)
                && self.leads(&first)
            {
                if self.column(&first) < start + self.wrap {
                    self.wrapped(&first, start + self.wrap);
                }
                self.exact(&first, &level.plus(self.basic));
            }
        }
        if wraps {
            for token in self.later(node, Skip::Bodies).into_iter().filter(inside) {
                // What a `for` goes over, created there, is further in
                // than the `for` should be.
                let gone_over = node.kind() == FOREACH_STMT
                    && self.value_new(&token)
                    && token.parent().and_then(|created| created.parent()).as_ref() == Some(node);
                if gone_over {
                    self.placed(&token, &level.plus(self.basic));
                } else {
                    self.run_on(&token, start);
                }
            }
        }
        // A `)` on a line of its own is level with the statement, or
        // with what follows the `(`.
        if self.ctx.line_of(&shut) != self.ctx.line_of(&open) {
            let after = self.column(&open) + 1;
            self.exact(&shut, &level.clone().or(after));
        }
        for child in node.children() {
            if within.contains_range(child.text_range()) {
                self.nested(&child, start, level);
            }
        }
    }

    fn statement(&mut self, node: &SyntaxNode, level: &Level, loose: bool) {
        let Some(first) = first_token(node) else {
            return;
        };
        let start = self.line_indent(&first);
        // A simple statement in a block is measured by its line even
        // after comments there.
        if !loose
            && matches!(
                node.kind(),
                EXPR_STMT | LOCAL_VAR_DECL | RETURN_STMT | THROW_STMT | BREAK_STMT | CONTINUE_STMT
            )
            && self.after_comments(&first)
        {
            self.commented = Some(first.text_range().start());
        }
        match node.kind() {
            BLOCK => self.block(node, level),
            LOCAL_VAR_DECL => self.variable(node, level, loose),
            kind if is_type(kind) => self.type_decl(node, level),
            EXPR_STMT => {
                // A `new` is where it is asked to be, where lines are to
                // be at just their level.
                let loose_first = loose && !(self.strict && first.kind() == NEW_KW);
                self.first(&first, level, loose_first);
                match node.children().next() {
                    Some(call) if call.kind() == METHOD_CALL => {
                        self.call_statement(&call, level, start, loose)
                    }
                    Some(created) if created.kind() == NEW_EXPR => {
                        let shut = child_node(&created, ARG_LIST)
                            .and_then(|list| child_token(&list, R_PAREN));
                        for token in self.later(node, Skip::Bodies) {
                            if shut.as_ref() != Some(&token) {
                                self.floor(&token, level.least() + self.wrap);
                            }
                        }
                    }
                    _ => {
                        for token in self.later(node, Skip::Handled) {
                            self.floor(&token, level.least() + self.wrap);
                        }
                    }
                }
                self.nested(node, start, level);
            }
            RETURN_STMT | THROW_STMT | YIELD_STMT => {
                self.first(&first, level, loose);
                match node.children().next() {
                    // A chain of calls is left alone.
                    Some(call)
                        if call.kind() == METHOD_CALL
                            && Walk::chain(&call).len() == 1
                            && child_token(&call, DOT).is_none() =>
                    {
                        if let Some(arguments) = child_node(&call, ARG_LIST) {
                            let shut = child_token(&arguments, R_PAREN);
                            for token in self.later(&arguments, Skip::Handled) {
                                if shut.as_ref() != Some(&token) {
                                    self.floor(&token, start + self.basic);
                                }
                            }
                            // And so is an argument that starts with a
                            // call.
                            for argument in arguments.children() {
                                if argument.kind() == METHOD_CALL
                                    && let Some(token) = first_token(&argument)
                                {
                                    self.floor(&token, start + self.basic);
                                }
                            }
                        }
                    }
                    Some(created) if created.kind() == NEW_EXPR => {
                        if let Some(new) = first_token(&created) {
                            self.floor(&new, level.least() + self.wrap);
                        }
                    }
                    _ => {
                        for token in self.later(node, Skip::Handled) {
                            self.floor(&token, level.least() + self.wrap);
                        }
                    }
                }
                self.nested(node, start, level);
            }
            BREAK_STMT | CONTINUE_STMT => self.first(&first, level, loose),
            // Checked only as the body of a statement without braces.
            ASSERT_STMT | EMPTY_STMT => {
                if loose {
                    let semi = std::mem::replace(&mut self.semi, true);
                    self.floor(&first, level.least());
                    self.semi = semi;
                }
            }
            IF_STMT => {
                // The `if` after an `else` is on the `else`'s line.
                self.exact(&first, level);
                self.head(node, level, start, true);
                let mut branches = node.children().filter(|child| {
                    child_token(node, R_PAREN)
                        .is_some_and(|shut| child.text_range().start() >= shut.text_range().end())
                });
                if let Some(then) = branches.next() {
                    self.body(&then, level);
                }
                if let Some(keyword) = child_token(node, ELSE_KW) {
                    self.exact(&keyword, level);
                }
                if let Some(otherwise) = branches.next() {
                    if otherwise.kind() == IF_STMT
                        && first_token(&otherwise).is_some_and(|inner| !self.leads(&inner))
                    {
                        self.statement(&otherwise, level, false);
                    } else {
                        self.body(&otherwise, level);
                    }
                }
            }
            FOR_STMT | FOREACH_STMT | WHILE_STMT | SYNCHRONIZED_STMT => {
                self.exact(&first, level);
                self.head(node, level, start, node.kind() != WHILE_STMT);
                let shut = child_token(node, R_PAREN);
                let body = node
                    .children()
                    .filter(|child| {
                        shut.as_ref().is_some_and(|shut| {
                            child.text_range().start() >= shut.text_range().end()
                        })
                    })
                    .last();
                if let Some(body) = body {
                    self.body(&body, level);
                }
            }
            DO_STMT => {
                self.exact(&first, level);
                if let Some(body) = node.children().next() {
                    self.body(&body, level);
                }
                if let Some(keyword) = child_token(node, WHILE_KW) {
                    self.exact(&keyword, level);
                }
                self.head(node, level, start, false);
            }
            TRY_STMT => {
                self.exact(&first, level);
                for child in node.children() {
                    match child.kind() {
                        RESOURCE_LIST => {
                            let open = child_token(&child, L_PAREN);
                            for resource in child.children() {
                                let Some(first) = first_token(&resource) else {
                                    continue;
                                };
                                // One that starts with a qualified type
                                // is left where it is, and what it runs
                                // on to is measured from there.
                                if Walk::qualified(&first) {
                                    let from = self.line_indent(&first);
                                    for token in self.later(&resource, Skip::Bodies) {
                                        if token.kind() != R_PAREN && !self.value_new(&token) {
                                            self.wrapped(&token, from + self.wrap);
                                        }
                                    }
                                    continue;
                                }
                                // A resource on a line of its own is a
                                // line the `try` runs on to, and what it
                                // runs on to is measured from there.
                                let own_line = open.as_ref().is_some_and(|open| {
                                    self.ctx.line_of(open) != self.ctx.line_of(&first)
                                });
                                // One that starts with an annotation on
                                // the line of the `try` is left where it
                                // is; where lines are to be at just their
                                // level, the annotation can not be.
                                if first.kind() == AT && !own_line {
                                    if self.strict && self.lines.insert(self.ctx.line_of(&first)) {
                                        self.out.push(Diagnostic::new(
                                            &META,
                                            first.text_range(),
                                            format!(
                                                "this annotation is at {}; it should be at {}",
                                                self.column(&first),
                                                level.least()
                                            ),
                                        ));
                                    }
                                    continue;
                                }
                                let from = if own_line {
                                    self.wrapped(&first, level.least() + self.wrap);
                                    level.least() + self.wrap
                                } else {
                                    start
                                };
                                for token in self.later(&resource, Skip::Bodies) {
                                    if token.kind() == R_PAREN {
                                        self.floor(&token, level.least());
                                    } else if !self.value_new(&token) {
                                        self.wrapped(&token, from + self.wrap);
                                    }
                                }
                            }
                            if let Some(shut) = child_token(&child, R_PAREN) {
                                self.floor(&shut, level.least());
                            }
                            self.nested(&child, start, level);
                        }
                        BLOCK => {
                            let inside = self.braces(&child, level, false);
                            self.statements(&child, &inside);
                        }
                        CATCH_CLAUSE | FINALLY_CLAUSE => {
                            if let Some(keyword) = first_token(&child) {
                                self.exact(&keyword, level);
                            }
                            // What a `catch` takes, on lines of its own.
                            if let (Some(open), Some(shut)) =
                                (child_token(&child, L_PAREN), child_token(&child, R_PAREN))
                            {
                                if let Some(parameter) = child_node(&child, PARAM)
                                    && let Some(first) = first_token(&parameter)
                                    && self.ctx.line_of(&first) != self.ctx.line_of(&open)
                                {
                                    self.exact(&first, &level.plus(self.wrap));
                                }
                                // And the lines it runs on to, further in
                                // than where it should start.
                                if let Some(parameter) = child_node(&child, PARAM)
                                    && let Some(first) = first_token(&parameter)
                                {
                                    let own_line =
                                        self.ctx.line_of(&first) != self.ctx.line_of(&open);
                                    let from = level.least() + if own_line { self.wrap } else { 0 };
                                    for token in self.later(&parameter, Skip::Bodies) {
                                        self.floor(&token, from + self.wrap);
                                    }
                                }
                                if self.ctx.line_of(&shut) != self.ctx.line_of(&open) {
                                    let after = self.column(&open) + 1;
                                    self.exact(&shut, &level.clone().or(after));
                                }
                            }
                            if let Some(block) = child_node(&child, BLOCK) {
                                let inside = self.braces(&block, level, false);
                                self.statements(&block, &inside);
                            }
                        }
                        _ => {}
                    }
                }
            }
            SWITCH_STMT => {
                self.exact(&first, level);
                self.head(node, level, start, false);
                if let Some(block) = child_node(node, SWITCH_BLOCK) {
                    self.switch_block(&block, level);
                }
            }
            LABELED_STMT => {
                // The body of a statement without braces is no further
                // out than that asks.
                if loose {
                    self.floor(&first, level.least());
                }
                self.exact(&first, &level.plus(-self.basic).with(level));
                let inner_level = level.clone().with(&level.plus(self.basic));
                // What is labelled, on the line of its label, puts the
                // line where it would be itself.
                if let Some(inner) = node.children().next().and_then(|inner| first_token(&inner))
                    && self.ctx.line_of(&inner) == self.ctx.line_of(&first)
                {
                    self.exact(&first, &inner_level);
                }
                match node.children().next() {
                    // A block under a label is the label's own.
                    Some(block) if block.kind() == BLOCK => {
                        let inside = self.braces(&block, &inner_level, false);
                        self.statements(&block, &inside);
                    }
                    Some(inner) => self.statement(&inner, &inner_level, false),
                    None => {}
                }
            }
            _ => {}
        }
    }

    /// The groups of a `switch`: its labels are further in than it, and
    /// their statements further in than the labels.
    fn switch_block(&mut self, block: &SyntaxNode, level: &Level) {
        if let Some(open) = child_token(block, L_BRACE) {
            self.exact(&open, level);
        }
        if let Some(shut) = child_token(block, R_BRACE) {
            self.exact(&shut, level);
        }
        let labels = level.plus(self.case);
        let inside = labels.plus(self.basic);
        for group in block.children() {
            let start = first_token(&group).map_or(0, |first| self.line_indent(&first));
            // The `:` or `->` of a label, on a line of its own.
            for token in group
                .children_with_tokens()
                .filter_map(|element| element.into_token())
                .filter(|token| matches!(token.kind(), COLON | ARROW))
            {
                self.floor(&token, labels.least() + self.wrap);
            }
            // Whether the group's statements start with a block.
            let mut blocked = None;
            for child in group.children() {
                let leading = *blocked.get_or_insert_with(|| {
                    !matches!(child.kind(), CASE_LABEL | GUARD) && child.kind() == BLOCK
                });
                if matches!(child.kind(), CASE_LABEL | GUARD) {
                    blocked = None;
                }
                match child.kind() {
                    CASE_LABEL => {
                        if let Some(keyword) = first_token(&child) {
                            self.exact(&keyword, &labels);
                        }
                        // The lines a label runs on to are further in.
                        for token in self.later(&child, Skip::Bodies) {
                            self.floor(&token, labels.least() + self.wrap);
                        }
                        self.nested(&child, start, &labels);
                    }
                    GUARD => {
                        for token in self.starts(&child, Skip::Bodies) {
                            self.floor(&token, labels.least() + self.wrap);
                        }
                    }
                    // A block is the group's own: its `}` is level with
                    // the label.
                    BLOCK => {
                        if let Some(open) = child_token(&child, L_BRACE)
                            && self.leads(&open)
                        {
                            self.exact(&open, &labels);
                        }
                        if let Some(shut) = child_token(&child, R_BRACE) {
                            self.exact(&shut, &labels);
                        }
                        self.statements(&child, &inside);
                    }
                    _ if group.kind() == SWITCH_RULE => {
                        // What a rule gives, on a line of its own.
                        if let Some(first) = first_token(&child)
                            && self.leads(&first)
                        {
                            let line = self.line_indent(&first);
                            if child.kind() == THROW_STMT {
                                // A `throw` there is left where it is.
                                self.nested(&child, line, &labels);
                                continue;
                            }
                            let value = labels.plus(self.wrap);
                            self.exact(&first, &value);
                            if let Some(start) = self.variable {
                                self.wrapped(&first, start + self.wrap);
                            }
                            // An anonymous class goes by where the value
                            // should be.
                            let from = if first.kind() == NEW_KW {
                                &value
                            } else {
                                &labels
                            };
                            self.nested(&child, line, from);
                        } else if child.kind() == EXPR_STMT
                            && child
                                .children()
                                .next()
                                .is_some_and(|call| call.kind() == METHOD_CALL)
                        {
                            // A call after the `->` is left as it is.
                            self.nested(&child, start, &inside);
                        } else if child.kind() == EXPR_STMT
                            && child.children().next().is_some_and(|created| {
                                created.kind() == NEW_EXPR
                                    && child_node(&created, CLASS_BODY).is_none()
                            })
                        {
                            // What a creation after the `->` is given
                            // is further in than the line of the label.
                            self.nested(&child, start, &Level::one(start));
                        } else {
                            self.statement(&child, &inside, true);
                        }
                    }
                    // After a block that the group starts with, a
                    // statement that only ends the group is left where
                    // it is, and a call is no further out than the rest.
                    _ if leading => match child.kind() {
                        BREAK_STMT | CONTINUE_STMT | RETURN_STMT | THROW_STMT | YIELD_STMT => {}
                        EXPR_STMT => {
                            if child
                                .children()
                                .next()
                                .is_some_and(|call| call.kind() == METHOD_CALL)
                            {
                                self.statement(&child, &inside, true);
                            }
                        }
                        _ => self.statement(&child, &inside, false),
                    },
                    _ => self.statement(&child, &inside, false),
                }
            }
        }
    }

    // -----------------------------------------------------------------
    // Expressions
    // -----------------------------------------------------------------

    /// The calls of a chain, from the last one in: `a.b().c()` gives the
    /// call of `c`, then the call of `b`.
    fn chain(call: &SyntaxNode) -> Vec<SyntaxNode> {
        let mut calls = vec![call.clone()];
        let mut at = call.clone();
        loop {
            let Some(receiver) = at
                .children()
                .next()
                .filter(|child| child.kind() != ARG_LIST)
            else {
                break;
            };
            match receiver.kind() {
                METHOD_CALL => calls.push(receiver.clone()),
                FIELD_ACCESS | ARRAY_ACCESS | PAREN_EXPR => {}
                _ => break,
            }
            at = receiver;
        }
        calls
    }

    /// How far the lines of a chain of calls that ends in a call are
    /// indented, at least, in a statement at a level.
    fn chain_base(&self, call: &SyntaxNode, level: i32) -> i32 {
        // A call on a field of what another call gave is a step in from
        // that call; on a field of a field, a step in from the statement.
        if let Some(access) = call
            .children()
            .next()
            .filter(|receiver| receiver.kind() == FIELD_ACCESS)
        {
            match access.children().next() {
                Some(inner) if inner.kind() == METHOD_CALL => {
                    return self.chain_base(&inner, level) + self.wrap;
                }
                Some(inner)
                    if inner.kind() == FIELD_ACCESS
                        && inner.descendants().any(|below| below.kind() == METHOD_CALL) =>
                {
                    return level + self.wrap;
                }
                _ => {}
            }
        }
        // The chain is one step in where its first call has a line of
        // its own.
        let calls = Walk::chain(call);
        let stepped = match calls.len() {
            0 | 1 => false,
            count => {
                self.call_line(&calls[count - 1]) != self.call_line(&calls[count - 2])
                    && self.starts_line(&calls[count - 2], &calls[count - 1])
            }
        };
        level + if stepped { self.wrap } else { 0 }
    }

    /// Whether the line the `(` of a call is on starts with the call's
    /// own name or `.`, not with the end of what it is called on.
    fn starts_line(&self, call: &SyntaxNode, receiver: &SyntaxNode) -> bool {
        let Some(open) = child_node(call, ARG_LIST).and_then(|list| first_token(&list)) else {
            return true;
        };
        let mut at = open;
        while !self.leads(&at) {
            match at.prev_token() {
                Some(before) => at = before,
                None => return true,
            }
        }
        !receiver.text_range().contains_range(at.text_range())
    }

    /// Whether an expression is what its statement starts with.
    fn opens_statement(node: &SyntaxNode) -> bool {
        let first = first_token(node);
        node.ancestors()
            .skip(1)
            .take_while(|above| first_token(above) == first)
            .any(|above| matches!(above.kind(), EXPR_STMT | BLOCK | SWITCH_RULE | SWITCH_GROUP))
    }

    /// What a chain of calls starts at.
    fn root(call: &SyntaxNode) -> Option<SyntaxNode> {
        let mut at = call
            .children()
            .next()
            .filter(|child| child.kind() != ARG_LIST)?;
        while matches!(at.kind(), FIELD_ACCESS | ARRAY_ACCESS | PAREN_EXPR) {
            at = at.children().next()?;
        }
        Some(at)
    }

    /// The line the `(` of a call is on.
    fn call_line(&self, call: &SyntaxNode) -> Option<u32> {
        let arguments = child_node(call, ARG_LIST)?;
        Some(self.ctx.line_of(&first_token(&arguments)?))
    }

    /// A call that is a statement. Of the lines of its chain, the ones
    /// that are its own are looked at: those the last call starts on, and
    /// the fields before it.
    fn call_statement(&mut self, call: &SyntaxNode, level: &Level, start: i32, loose: bool) {
        let calls = Walk::chain(call);
        let mut base = self.chain_base(call, level.least());
        // Whether the chain is measured from where the statement should
        // be, which may be one of several levels.
        let mut levelled = true;
        // A chain that starts at a `new` is measured from where it is,
        // and one that goes on from an element of an array, from there.
        match Walk::root(&calls[calls.len() - 1]) {
            Some(root) if root.kind() == NEW_EXPR && calls.len() > 1 => {
                base = start + self.wrap;
                levelled = false;
            }
            _ => {}
        }
        if let Some(access) = call
            .children()
            .next()
            .filter(|receiver| receiver.kind() == ARRAY_ACCESS)
            && let Some(bracket) = child_token(&access, L_BRACK)
        {
            base = self.line_indent(&bracket);
            levelled = false;
        }
        // A call of another constructor is measured from where it is.
        if child_token(call, IDENT).is_none()
            && call
                .children()
                .next()
                .is_some_and(|target| matches!(target.kind(), SUPER_EXPR | THIS_EXPR))
        {
            base = start;
            levelled = false;
        }
        let chained = calls.len() > 1;
        let arguments = child_node(call, ARG_LIST);
        let mut own = Vec::new();
        for element in call.children_with_tokens() {
            match element {
                SyntaxElement::Token(token) => {
                    if !token.kind().is_trivia() {
                        own.push(token);
                    }
                }
                SyntaxElement::Node(receiver) if receiver.kind() == FIELD_ACCESS => {
                    let mut at = Some(receiver);
                    while let Some(access) = at.filter(|access| access.kind() == FIELD_ACCESS) {
                        own.extend(
                            access
                                .children_with_tokens()
                                .filter_map(|element| element.into_token())
                                .filter(|token| !token.kind().is_trivia()),
                        );
                        at = access.children().next();
                    }
                }
                SyntaxElement::Node(_) => {}
            }
        }
        let first_line = first_token(call).map(|first| self.ctx.line_of(&first));
        for token in own {
            if Some(self.ctx.line_of(&token)) != first_line {
                self.floor(&token, base);
            }
        }
        // What the body of a statement without braces is given is left
        // where it is.
        if loose {
            return;
        }
        let Some(arguments) = arguments else {
            return;
        };
        let (Some(open), Some(shut)) = (
            child_token(&arguments, L_PAREN),
            child_token(&arguments, R_PAREN),
        ) else {
            return;
        };
        if self.ctx.line_of(&open) == self.ctx.line_of(&shut) {
            return;
        }
        for token in self.later(&arguments, Skip::Handled) {
            if token == shut {
                continue;
            }
            self.floor(&token, base + self.basic);
        }
        for argument in arguments.children() {
            if matches!(argument.kind(), NEW_EXPR | ARRAY_CREATION_EXPR)
                && let Some(new) = first_token(&argument)
                && self.ctx.line_of(&new) != self.ctx.line_of(&open)
            {
                self.floor(&new, base + self.basic);
            }
        }
        if self.leads(&shut) {
            // Level with the call, or with what follows its `(`.
            let call_level = if levelled {
                level.plus(base - level.least())
            } else {
                Level::one(base)
            };
            let mut level = call_level.or(self.column(&open) + 1);
            // And with the statement, for a call that starts a line of
            // its own in a chain.
            let own_line = child_token(call, DOT).is_none_or(|dot| self.leads(&dot))
                || first_line == Some(self.ctx.line_of(&open));
            if chained && own_line {
                level = level.or(start);
            }
            self.exact(&shut, &level);
        }
        for token in self.later(call, Skip::Bodies) {
            if token != shut && token.kind() != R_BRACE && !self.value_new(&token) {
                self.run_on(&token, start);
            }
        }
    }

    /// What an expression holds in braces, each with rules of its own.
    /// `start` is how far the line the statement starts on is indented.
    fn nested(&mut self, node: &SyntaxNode, start: i32, level: &Level) {
        match node.kind() {
            LAMBDA_EXPR => {
                self.lambda(node, start, level);
                return;
            }
            NEW_EXPR if child_node(node, CLASS_BODY).is_some() => {
                self.anonymous(node, start, level);
                return;
            }
            NEW_EXPR | ARRAY_CREATION_EXPR => {
                if let Some(first) = first_token(node)
                    && first.kind() == NEW_KW
                {
                    if Walk::opens_statement(node) {
                        // What its statement starts with is measured
                        // from where the statement should be.
                        self.created(node, level.least() + self.wrap);
                    } else {
                        let from = self.new_level(node, &first, level);
                        if let Some(from) = &from {
                            self.placed_new(&first, from);
                        }
                        if node.kind() == NEW_EXPR {
                            let least = self.arguments_from(&first, from.as_ref());
                            self.created(node, least + self.wrap);
                        }
                    }
                }
            }
            ARRAY_INIT => {
                let base = match child_token(node, L_BRACE) {
                    Some(open) if !self.leads(&open) => self.line_indent(&open),
                    _ => start,
                };
                self.array(node, &Level::one(base), base, start, true);
                return;
            }
            SWITCH_EXPR => {
                // One in what a `switch` rule gives, on the line of the
                // rule's label, goes by where the label should be.
                let on_label = first_token(node).filter(|first| {
                    node.ancestors()
                        .skip(1)
                        .find(|above| {
                            matches!(above.kind(), SWITCH_RULE | BLOCK | CLASS_BODY | LAMBDA_EXPR)
                        })
                        .filter(|rule| rule.kind() == SWITCH_RULE)
                        .and_then(|rule| first_token(&rule))
                        .is_some_and(|label| self.ctx.line_of(&label) == self.ctx.line_of(first))
                });
                let argument = node.parent().is_some_and(|list| list.kind() == ARG_LIST);
                let by_label = on_label.map(|first| {
                    if argument {
                        // As an argument, by where the line really is.
                        Level::one(self.line_indent(&first))
                    } else {
                        level.plus(-self.basic)
                    }
                });
                let level = by_label.as_ref().unwrap_or(level);
                if let Some(block) = child_node(node, SWITCH_BLOCK) {
                    self.switch_block(&block, level);
                }
                for child in node.children().filter(|child| child.kind() != SWITCH_BLOCK) {
                    self.nested(&child, start, level);
                }
                return;
            }
            BLOCK | CLASS_BODY | SWITCH_BLOCK => return,
            _ => {}
        }
        for child in node.children() {
            self.nested(&child, start, level);
        }
    }

    /// The `(` of the call an expression is an argument of, where the
    /// expression starts a line after the one the `(` is on.
    fn call_before(&self, node: &SyntaxNode, first: &SyntaxToken) -> Option<SyntaxToken> {
        if !self.leads(first) {
            return None;
        }
        let list = node.parent().filter(|list| list.kind() == ARG_LIST)?;
        let open = child_token(&list, L_PAREN)
            .filter(|open| self.ctx.line_of(open) != self.ctx.line_of(first))?;
        // The call a statement is, with its `)` on a line of its own,
        // sees to its arguments itself, anonymous classes aside.
        let anonymous = node.kind() == NEW_EXPR && child_node(node, CLASS_BODY).is_some();
        if !anonymous
            && child_token(&list, R_PAREN).is_some_and(|shut| self.leads(&shut))
            && list
                .parent()
                .and_then(|call| call.parent())
                .is_some_and(|statement| statement.kind() == EXPR_STMT)
        {
            return None;
        }
        Some(open)
    }

    /// The levels the `new` of a creation may be at where it starts a
    /// line: further in than the creation or the call it is an argument
    /// of, a line that what it is the value of runs on to, or else where
    /// its statement should be.
    fn new_level(&self, node: &SyntaxNode, first: &SyntaxToken, level: &Level) -> Option<Level> {
        self.unplaced.set(false);
        if !self.leads(first) {
            return None;
        }
        // An argument of a creation, with whatever is called on it.
        let whole = node
            .ancestors()
            .take_while(|above| first_token(above).as_ref() == Some(first))
            .last()?;
        if let Some(outer) = whole
            .parent()
            .filter(|list| list.kind() == ARG_LIST)
            .and_then(|list| list.parent())
            .filter(|outer| outer.kind() == NEW_EXPR)
            && let Some(outer_first) = first_token(&outer)
        {
            let from = self.new_level(&outer, &outer_first, level);
            self.unplaced.set(false);
            return Some(Level::one(
                self.arguments_from(&outer_first, from.as_ref()) + self.wrap,
            ));
        }
        if let Some(open) = self.call_before(&whole, first) {
            let call = self.line_indent(&open);
            return Some(Level::one(call + self.basic).or(call + self.wrap));
        }
        // What the creation is the start of: a chain of calls on it is
        // the value as much as it is.
        let above = whole.parent()?;
        // The body of a lambda is a line the lambda runs on to, from
        // the line the lambda is on. A lambda that starts a line among
        // arguments has a place of its own: its body may be measured
        // from there as well, and is level with it where the lambda
        // falls short of it.
        if above.kind() == LAMBDA_EXPR
            && let Some(lambda) = first_token(&above)
        {
            let line = self.line_indent(&lambda);
            let Some(open) = self.call_before(&above, &lambda) else {
                return Some(Level::one(line + self.wrap));
            };
            let created = above
                .parent()
                .and_then(|list| list.parent())
                .is_some_and(|owner| owner.kind() == NEW_EXPR);
            let call = self.line_indent(&open);
            let place = if created {
                Level::one(call + self.wrap)
            } else {
                Level::one(call + self.basic).or(call + self.wrap)
            };
            return Some(if line >= place.least() {
                place.plus(self.wrap).or(line + self.wrap)
            } else {
                Level::one(place.least())
            });
        }
        let runs_on = match above.kind() {
            VARIABLE_DECLARATOR | ASSIGN_EXPR | RETURN_STMT | THROW_STMT | YIELD_STMT
            | RESOURCE => true,
            // A cast is in the way, except for what is assigned.
            CAST_EXPR => above
                .parent()
                .is_some_and(|outer| outer.kind() == ASSIGN_EXPR),
            _ => false,
        };
        self.unplaced.set(!runs_on);
        Some(if runs_on {
            level.plus(self.wrap)
        } else {
            level.clone()
        })
    }

    /// What the arguments of a creation are measured from: where its
    /// `new` should be if it starts a line, or else the line it is on.
    fn arguments_from(&self, first: &SyntaxToken, from: Option<&Level>) -> i32 {
        from.map_or_else(|| self.line_indent(first), Level::least)
    }

    /// The token an expression is named after: the operator between two
    /// operands, the first token of anything else. A call, a lambda, a
    /// creation and an element of an array have rules of their own.
    fn main_token(node: &SyntaxNode) -> Option<SyntaxToken> {
        let direct = |kinds: &[SyntaxKind]| {
            node.children_with_tokens()
                .filter_map(|child| child.into_token())
                .find(|token| {
                    kinds.is_empty() && !token.kind().is_trivia() || kinds.contains(&token.kind())
                })
        };
        match node.kind() {
            METHOD_CALL | LAMBDA_EXPR | ARRAY_ACCESS | NEW_EXPR | ARRAY_CREATION_EXPR => None,
            BINARY_EXPR | ASSIGN_EXPR | INSTANCEOF_EXPR | POSTFIX_EXPR => direct(&[]),
            CONDITIONAL_EXPR => direct(&[QUESTION]),
            FIELD_ACCESS | CLASS_LITERAL => direct(&[DOT]),
            METHOD_REF => direct(&[COLON_COLON]),
            _ => first_token(node),
        }
    }

    /// Whether a token is what a call, a lambda or an element of an array
    /// starts with: those have rules of their own.
    fn starts_handled(token: &SyntaxToken) -> bool {
        token
            .parent_ancestors()
            .take_while(|above| first_token(above).as_ref() == Some(token))
            .any(|above| matches!(above.kind(), METHOD_CALL | LAMBDA_EXPR | ARRAY_ACCESS))
    }

    /// The arguments of an object creation inside a statement: the lines
    /// they start are indented by so much at least. They are looked at
    /// only where the first is named after what starts its line.
    fn created(&mut self, node: &SyntaxNode, least: i32) {
        let (Some(first), Some(arguments)) = (first_token(node), child_node(node, ARG_LIST)) else {
            return;
        };
        let looked_at = arguments
            .children()
            .next()
            .and_then(|argument| Walk::main_token(&argument))
            .is_some_and(|token| self.leads(&token));
        if !looked_at {
            return;
        }
        for argument in arguments.children() {
            // What starts with a call, a lambda or an element of an
            // array is not looked at as an argument.
            if matches!(argument.kind(), METHOD_CALL | LAMBDA_EXPR | ARRAY_ACCESS) {
                continue;
            }
            if let Some(token) = first_token(&argument)
                && self.ctx.line_of(&token) > self.ctx.line_of(&first)
                && !Walk::starts_handled(&token)
            {
                if argument.kind() == SWITCH_EXPR {
                    // A `switch` is at just that level.
                    self.exact(&token, &Level::one(least));
                } else {
                    self.floor(&token, least);
                }
            }
            // And so are the lines the argument runs on to, outside the
            // arguments of a call.
            for token in self.later(&argument, Skip::Handled) {
                let apart = token
                    .parent_ancestors()
                    .take_while(|above| above != &argument)
                    .any(|above| matches!(above.kind(), ARG_LIST | ARRAY_INIT | SWITCH_BLOCK));
                if !apart {
                    self.floor(&token, least);
                }
            }
        }
    }

    /// A lambda: its body is measured from the line it starts on. One
    /// among the arguments of a call that started on a line before may
    /// be level with what the call runs on to as well.
    fn lambda(&mut self, node: &SyntaxNode, start: i32, level: &Level) {
        let Some(first) = first_token(node) else {
            return;
        };
        let line = self.line_indent(&first);
        let Some(body) = node.children().last() else {
            return;
        };
        let open = node
            .parent()
            .filter(|list| list.kind() == ARG_LIST)
            .and_then(|list| child_token(&list, L_PAREN))
            .filter(|open| self.ctx.line_of(open) != self.ctx.line_of(&first));
        // An argument on a line of its own is further in than its call,
        // and one of a creation is a line the creation runs on to.
        if let Some(open) = &open {
            let created = node
                .parent()
                .and_then(|list| list.parent())
                .is_some_and(|owner| owner.kind() == NEW_EXPR);
            let call = self.line_indent(open);
            let at = if created {
                Level::one(call + self.wrap)
            } else {
                Level::one(call + self.basic).or(call + self.wrap)
            };
            self.placed(&first, &at);
        }
        if body.kind() != BLOCK {
            self.nested(&body, start, level);
            return;
        }
        let mut close = Level::one(line);
        if open.is_none() && self.leads(&first) {
            // One that starts a line is a line its statement runs on to.
            if self.strict || line < start + self.wrap {
                self.wrapped(&first, start + self.wrap);
            }
            close = Level::one(start + self.wrap);
            if line > start + self.wrap && !self.strict {
                close = close.or(line);
            }
        }
        let created = node
            .parent()
            .and_then(|list| list.parent())
            .is_some_and(|owner| owner.kind() == NEW_EXPR);
        if let Some(open) = open.as_ref().filter(|_| created && !self.leads(&first)) {
            // After another argument of a creation, it goes by the line
            // the creation's `(` is on, or by its own.
            close = Level::one(self.line_indent(open)).or(line);
        } else if let Some(open) = open {
            let call = self.line_indent(&open);
            close = Level::one(call + self.basic).or(call + self.wrap);
            // A lambda that starts its line short of the call's
            // arguments is not what its body goes by.
            if !self.leads(&first) || (line >= call + self.basic && !self.strict) {
                close = close.or(line);
            }
        }
        // A body in a call whose `)` is on a line of its own further
        // down may be a line the call runs on to.
        if let Some(shut) = child_token(&body, R_BRACE)
            && let Some(list) = node.parent().filter(|list| list.kind() == ARG_LIST)
            && let Some(paren) = child_token(&list, R_PAREN)
            && self.leads(&paren)
            && self.ctx.line_of(&paren) != self.ctx.line_of(&shut)
        {
            // Measured from where the statement is, for a call inside
            // another or after another, and from where it should be
            // otherwise.
            let call = list.parent();
            let nested = call
                .as_ref()
                .and_then(|call| call.parent())
                .is_some_and(|above| above.kind() == ARG_LIST);
            let calls = call
                .filter(|call| call.kind() == METHOD_CALL)
                .map(|call| Walk::chain(&call))
                .unwrap_or_default();
            if calls.len() > 1 {
                // In a chain: a step in from the line the call before
                // is on, and two from the statement where the chain
                // has come to a line of its own.
                let before = child_node(&calls[1], ARG_LIST)
                    .and_then(|list| first_token(&list))
                    .map_or(start, |open| self.line_indent(&open));
                let began =
                    first_token(&calls[calls.len() - 1]).map(|first| self.ctx.line_of(&first));
                let later = began != Some(self.ctx.line_of(&first));
                // Inside a lambda that is itself an argument, the step
                // is twice as far once the chain has left its first
                // line.
                let steps = if later && Walk::in_argument_lambda(node) {
                    2
                } else {
                    1
                };
                close = close.or(before + steps * self.wrap);
                if later {
                    close = close.or(start + self.wrap + self.wrap);
                }
            } else {
                close = close.or(if nested { start } else { level.least() } + self.wrap);
            }
        }
        let inside = self.held(&body, &close);
        let outer = self.variable.take();
        self.statements(&body, &inside);
        self.variable = outer;
    }

    /// Whether an expression is an argument of the one call its statement
    /// is, with the call's `)` on a line of its own.
    fn in_statement_call(&self, node: &SyntaxNode) -> bool {
        let Some(list) = node.parent().filter(|list| list.kind() == ARG_LIST) else {
            return false;
        };
        child_token(&list, R_PAREN).is_some_and(|shut| self.leads(&shut))
            && list.parent().is_some_and(|call| {
                call.kind() == METHOD_CALL
                    && Walk::chain(&call).len() == 1
                    && call
                        .parent()
                        .is_some_and(|statement| statement.kind() == EXPR_STMT)
            })
    }

    /// Whether the statement an expression is part of is in the body of
    /// a lambda that is an argument of a call.
    fn in_argument_lambda(node: &SyntaxNode) -> bool {
        node.ancestors()
            .skip(1)
            .find(|above| matches!(above.kind(), BLOCK | CLASS_BODY | SWITCH_BLOCK))
            .filter(|block| block.kind() == BLOCK)
            .and_then(|block| block.parent())
            .filter(|lambda| lambda.kind() == LAMBDA_EXPR)
            .and_then(|lambda| lambda.parent())
            .is_some_and(|list| list.kind() == ARG_LIST)
    }

    /// An anonymous class: its body is measured from the line its `new`
    /// is on, and may be a step further in.
    fn anonymous(&mut self, node: &SyntaxNode, start: i32, level: &Level) {
        let (Some(first), Some(body)) = (first_token(node), child_node(node, CLASS_BODY)) else {
            return;
        };
        // Where its `new` starts a line, that line has a level of its
        // own to be at; otherwise the class goes by the line it is on.
        let opens = Walk::opens_statement(node);
        let from = if opens && !self.leads(&first) {
            // After the `->` of a `case`, it goes by the line it is on.
            Level::one(self.line_indent(&first))
        } else if opens {
            // One that its statement starts with is where the statement
            // should be.
            level.clone()
        } else if self.leads(&first) && self.in_statement_call(node) {
            // An argument of the call a statement is, where the call's
            // `)` is on a line of its own: a line the statement runs on
            // to.
            let from = level.plus(self.wrap);
            self.placed(&first, &from);
            from
        } else if let Some(from) = self.new_level(node, &first, level) {
            self.placed_new(&first, &from);
            from
        } else {
            Level::one(self.line_indent(&first))
        };
        let least = if opens {
            level.least()
        } else {
            self.arguments_from(&first, self.leads(&first).then_some(&from))
        };
        self.created(node, least + self.wrap);
        let close = from
            .clone()
            .with(&from.plus(self.basic))
            .or(from.least() + self.wrap);
        let inside = self.held(&body, &close);
        let outer = self.variable.take();
        self.members(&body, &inside);
        self.variable = outer;
        for child in node.children().filter(|child| child.kind() != CLASS_BODY) {
            self.nested(&child, start, level);
        }
    }

    /// An array initializer: its elements are further in than where it
    /// starts, and its `}` is back there.
    fn array(
        &mut self,
        node: &SyntaxNode,
        base: &Level,
        start: i32,
        statement: i32,
        outermost: bool,
    ) {
        let close = base.clone().or(base.most() + self.wrap);
        let mut inside = base.plus(self.array).or(base.least() + self.wrap);
        let open = child_token(node, L_BRACE);
        // Elements may be level with the first, where it is on the line
        // of the `{`.
        if let Some(open) = &open
            && let Some(first) = node
                .children()
                .next()
                .and_then(|element| first_token(&element))
            && self.ctx.line_of(&first) == self.ctx.line_of(open)
        {
            inside = inside
                .or(self.column(&first))
                .or(self.line_indent(&first) + self.wrap);
        }
        // Among the arguments of a call, every line is one the call runs
        // on to as well.
        let argument = outermost
            && node
                .ancestors()
                .skip(1)
                .take_while(|above| above.kind() == ARRAY_CREATION_EXPR)
                .last()
                .and_then(|created| created.parent())
                .is_some_and(|list| list.kind() == ARG_LIST);
        if argument {
            for element in node
                .children()
                .filter(|element| element.kind() != ARRAY_INIT)
            {
                let starts = first_token(&element).filter(|first| self.leads(first));
                for token in starts.into_iter().chain(self.later(&element, Skip::Bodies)) {
                    if token.kind() != R_BRACE {
                        self.run_on(&token, statement);
                    }
                }
            }
        }
        let own_line = open.as_ref().is_some_and(|open| self.leads(open));
        let braces = if own_line && outermost {
            close.plus(self.brace)
        } else {
            close
        };
        if let Some(open) = &open {
            self.exact(open, &braces);
        }
        if let Some(shut) = child_token(node, R_BRACE) {
            self.exact(&shut, &braces);
        }
        for element in node.children() {
            if element.kind() == ARRAY_INIT {
                self.array(&element, &inside, start, statement, false);
                continue;
            }
            if let Some(first) = first_token(&element) {
                // What starts with a call, a lambda or an element of an
                // array is not looked at as an element.
                if !Walk::starts_handled(&first) {
                    self.exact(&first, &inside);
                }
                // What an element runs on to is further in than elements
                // are, outside the arguments of a call.
                if !matches!(element.kind(), METHOD_CALL | LAMBDA_EXPR | ARRAY_ACCESS) {
                    let least = inside.least() + self.wrap;
                    for token in self.later(&element, Skip::Handled) {
                        let apart = token
                            .parent_ancestors()
                            .take_while(|above| above != &element)
                            .any(|above| {
                                matches!(
                                    above.kind(),
                                    ARG_LIST | ANNOTATION_ARGS | ARRAY_INIT | SWITCH_BLOCK
                                )
                            });
                        if !apart && token != first {
                            self.floor(&token, least);
                        }
                    }
                }
                // A lambda is a line the statement runs on to, wherever
                // the elements are.
                let from = if element.kind() == LAMBDA_EXPR {
                    start
                } else {
                    self.line_indent(&first)
                };
                self.nested(&element, from, &inside);
            }
        }
    }
}

impl Rule for Indentation {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let int = |name: &str| i32::try_from(ctx.options.int(name)).unwrap_or(0);
        let mut walk = Walk {
            ctx,
            basic: int("basic-offset"),
            brace: int("brace-adjustment"),
            case: int("case-indent"),
            throws: int("throws-indent"),
            array: int("array-init-indent"),
            wrap: int("line-wrapping-indentation"),
            strict: ctx.options.bool("force-strict-condition"),
            tab_width: usize::try_from(ctx.options.int("tab-width")).unwrap_or(0),
            lines: HashSet::new(),
            variable: None,
            semi: false,
            commented: None,
            unplaced: Cell::new(false),
            out: Vec::new(),
        };
        walk.file();
        walk.out.sort_by_key(|diagnostic| diagnostic.range.start());
        out.append(&mut walk.out);
    }
}
