//! What a rule knows about the file it is checking.

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

use weavejig_syntax::{LineIndex, SyntaxNode, SyntaxToken, TextRange, TextSize};

use crate::Options;
use crate::javadoc::Javadoc;

/// A source file to lint: its text, and its path if it has one.
#[derive(Debug, Clone, Copy)]
pub struct Source<'a> {
    pub text: &'a str,
    /// Where the file is, for rules about file names. `None` for text that
    /// did not come from a file, such as standard input.
    pub path: Option<&'a Path>,
}

impl<'a> Source<'a> {
    pub fn new(text: &'a str, path: Option<&'a Path>) -> Source<'a> {
        Source { text, path }
    }
}

impl<'a> From<&'a str> for Source<'a> {
    fn from(text: &'a str) -> Source<'a> {
        Source { text, path: None }
    }
}

impl<'a> From<&'a String> for Source<'a> {
    fn from(text: &'a String) -> Source<'a> {
        Source { text, path: None }
    }
}

/// What several rules want to know about a file, worked out once, when the
/// first of them asks.
#[derive(Default)]
pub(crate) struct Facts<'a> {
    javadocs: OnceCell<Vec<(SyntaxToken, Option<SyntaxNode>)>>,
    /// Javadoc comments taken apart, by where they start.
    parsed_javadocs: RefCell<HashMap<TextSize, Rc<Javadoc<'a>>>>,
    types: OnceCell<HashMap<String, SyntaxNode>>,
    indent: OnceCell<String>,
    types_of: OnceCell<crate::types::Types>,
    flow: OnceCell<crate::flow::Flow>,
}

/// The file being checked, and the options of the rule checking it.
pub struct Context<'a> {
    pub text: &'a str,
    pub path: Option<&'a Path>,
    pub root: &'a SyntaxNode,
    pub options: &'a Options,
    /// The directory of the configuration, which the files that options
    /// name are relative to. `None` for the working directory.
    pub base: Option<&'a Path>,
    lines: &'a LineIndex,
    facts: &'a Facts<'a>,
    /// The kinds of token the option `tokens` lists, for the rules that
    /// take Checkstyle's names there.
    tokens: OnceCell<crate::layout::CsSet>,
}

impl<'a> Context<'a> {
    pub(crate) fn new(
        source: Source<'a>,
        root: &'a SyntaxNode,
        lines: &'a LineIndex,
        options: &'a Options,
        base: Option<&'a Path>,
        facts: &'a Facts<'a>,
    ) -> Context<'a> {
        Context {
            text: source.text,
            path: source.path,
            root,
            options,
            base,
            lines,
            facts,
            tokens: OnceCell::new(),
        }
    }

    /// Whether the option `tokens` of the rule lists a kind of token.
    pub(crate) fn checks(&self, kind: crate::layout::Cs) -> bool {
        self.tokens
            .get_or_init(|| crate::layout::CsSet::of(self.options.list("tokens")))
            .has(kind)
    }

    /// One step of indentation, as the file seems to write it: the least
    /// that any of its lines is indented by. Four spaces where no line is
    /// indented. Fixes that open a new level of nesting use it.
    pub(crate) fn indent_unit(&self) -> &'a str {
        self.facts.indent.get_or_init(|| {
            let mut least: Option<&str> = None;
            for line in self.text.lines() {
                let rest = line.trim_start_matches([' ', '\t']);
                let indent = &line[..line.len() - rest.len()];
                // A line of a block comment is indented by one more
                // space than the code around it.
                if indent.is_empty() || rest.is_empty() || rest.starts_with('*') {
                    continue;
                }
                if least.is_none_or(|least| indent.len() < least.len()) {
                    least = Some(indent);
                }
            }
            least.unwrap_or("    ").to_string()
        })
    }

    /// The file's Javadoc comments, each with the declaration it documents;
    /// `None` for a comment that is not where Javadoc would read it.
    pub(crate) fn javadocs(&self) -> &'a [(SyntaxToken, Option<SyntaxNode>)] {
        self.facts.javadocs.get_or_init(|| {
            // Most files without `/**` are test fixtures; skip the walk.
            if self.text.contains("/**") {
                crate::javadoc::comments(self.root)
            } else {
                Vec::new()
            }
        })
    }

    /// A Javadoc comment of the file, taken apart.
    pub(crate) fn javadoc(&self, comment: &SyntaxToken) -> Rc<Javadoc<'a>> {
        let range = comment.text_range();
        let mut parsed = self.facts.parsed_javadocs.borrow_mut();
        let doc = parsed
            .entry(range.start())
            .or_insert_with(|| Rc::new(Javadoc::parse(&self.text[range], range.start())));
        Rc::clone(doc)
    }

    /// The class, interface, enum or record the file declares under a
    /// simple name: the first, if there are several.
    pub(crate) fn type_named(&self, simple: &str) -> Option<&'a SyntaxNode> {
        self.facts
            .types
            .get_or_init(|| {
                let mut types = HashMap::new();
                for node in self.root.descendants() {
                    if node.kind().is_type_decl() {
                        types.entry(crate::ast::name_text(&node)).or_insert(node);
                    }
                }
                types
            })
            .get(simple)
    }

    /// The types of the file's expressions.
    pub(crate) fn types(&self) -> &'a crate::types::Types {
        self.facts
            .types_of
            .get_or_init(|| crate::types::Types::new(self.root))
    }

    /// What becomes of the values given to the file's variables.
    pub(crate) fn flow(&self) -> &'a crate::flow::Flow {
        self.facts.flow.get_or_init(|| crate::flow::of(self.root))
    }

    /// The Javadoc comments that document a declaration.
    pub(crate) fn documenting(&self) -> impl Iterator<Item = (&'a SyntaxToken, &'a SyntaxNode)> {
        self.javadocs()
            .iter()
            .filter_map(|(comment, target)| Some((comment, target.as_ref()?)))
    }

    /// The 1-based line `offset` is on.
    pub fn line(&self, offset: TextSize) -> u32 {
        self.lines.line_col(self.text, offset).line
    }

    /// The 1-based line a token starts on.
    pub fn line_of(&self, token: &SyntaxToken) -> u32 {
        self.line(token.text_range().start())
    }

    /// The 1-based line a node's first token starts on.
    pub fn first_line(&self, node: &SyntaxNode) -> u32 {
        match weavejig_syntax::first_token(node) {
            Some(token) => self.line_of(&token),
            None => self.line(node.text_range().start()),
        }
    }

    /// The 1-based line a node's last token ends on.
    pub fn last_line(&self, node: &SyntaxNode) -> u32 {
        match weavejig_syntax::last_token(node) {
            Some(token) => self.line(token.text_range().end()),
            None => self.line(node.text_range().end()),
        }
    }

    /// The 1-based column, in characters, of `offset`.
    pub fn column(&self, offset: TextSize) -> u32 {
        self.lines.line_col(self.text, offset).column
    }

    /// How many lines the file has. A final line terminator does not start
    /// another line.
    pub fn line_count(&self) -> u32 {
        let count = self.lines.line_count() as u32;
        if self.text.is_empty() || self.text.ends_with(['\n', '\r']) {
            count - 1
        } else {
            count
        }
    }

    /// The range of a 1-based line, without its terminator.
    pub fn line_range(&self, line: u32) -> TextRange {
        self.lines.line_range(self.text, line)
    }

    /// The text of a 1-based line, without its terminator.
    pub fn line_text(&self, line: u32) -> &'a str {
        &self.text[self.line_range(line)]
    }
}
