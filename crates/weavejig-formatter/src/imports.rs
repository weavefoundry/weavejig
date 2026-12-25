//! Unused imports, and the order of the import section.
//!
//! Before it formats a file, google-java-format removes the imports nothing
//! uses and then sorts the rest. [`fix`] does both to the source text, and
//! the formatter lays the result out. The rules, as observed:
//!
//! - A single-type or static import is used when its simple name is: when
//!   an identifier in the code has that name ([`code_names`]), or a Javadoc
//!   reference on a declaration starts with it (`{@link Name}`,
//!   `@see Name#member(Name)`, and so on). Javadoc elsewhere, ordinary
//!   comments, `{@code Name}`, member names (`x.Name`) and the names
//!   declarations introduce do not count.
//! - Wildcard and module imports always stay. Non-static imports from `java.lang` or
//!   from the file's own package always go, used or not.
//! - Each import carries the comments that follow it: a `//` comment on its
//!   line, then `//` comments that start in the first column of each line
//!   directly below it. Sorting moves them with the import. Comments before
//!   the first import stay at the top.
//! - Anything else ends the import section: a blank line or another kind
//!   of comment, followed by more imports, is refused by google-java-format.
//!   For such a file, unused imports are removed here and the formatter
//!   sorts what is left in its own way.
//! - The comments of a removed import join those of the import before it,
//!   or the comments at the top when there is none.

use std::collections::HashSet;

use weavejig_syntax::{
    NodeOrToken, SyntaxElement,
    SyntaxKind::{self, *},
    SyntaxNode, SyntaxToken, TextRange, TextSize, child_node, first_token, last_token,
    prev_significant_token, significant_children,
};

use crate::Edit;

/// Nodes whose own identifiers are names they declare, not references.
const DECLARES_NAMES: [SyntaxKind; 15] = [
    CLASS_DECL,
    INTERFACE_DECL,
    ENUM_DECL,
    RECORD_DECL,
    ANNOTATION_TYPE_DECL,
    METHOD_DECL,
    CONSTRUCTOR_DECL,
    VARIABLE_DECLARATOR,
    PARAM,
    TYPE_PARAM,
    ENUM_CONSTANT,
    TYPE_PATTERN,
    LABELED_STMT,
    BREAK_STMT,
    CONTINUE_STMT,
];

/// Declarations whose Javadoc google-java-format reads for references.
pub(crate) const DOCUMENTED: [SyntaxKind; 11] = [
    PACKAGE_DECL,
    MODULE_DECL,
    CLASS_DECL,
    INTERFACE_DECL,
    ENUM_DECL,
    RECORD_DECL,
    ANNOTATION_TYPE_DECL,
    METHOD_DECL,
    CONSTRUCTOR_DECL,
    FIELD_DECL,
    ENUM_CONSTANT,
];

/// The kinds of import, in the order their blocks come in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum ImportKind {
    /// `import static a.B.c;`
    Static,
    /// `import module a.b;`
    Module,
    /// `import a.B;`
    Type,
}

/// Whether `node` is an import declaration of any kind.
pub(crate) fn is_import(node: &SyntaxNode) -> bool {
    matches!(node.kind(), IMPORT_DECL | MODULE_IMPORT_DECL)
}

/// The kind of an import declaration and the dotted name it names.
pub(crate) fn import_name(import: &SyntaxNode) -> (ImportKind, String) {
    let mut kind = ImportKind::Type;
    let mut name = String::new();
    if import.kind() == MODULE_IMPORT_DECL {
        kind = ImportKind::Module;
        name.extend(child_node(import, NAME).map(|name| code(&name.into())));
    } else {
        for element in significant_children(import) {
            match element.kind() {
                IMPORT_KW | SEMI => {}
                STATIC_KW => kind = ImportKind::Static,
                _ => name.push_str(&code(&element)),
            }
        }
    }
    (kind, name)
}

/// The text of a name, less the whitespace and comments in it.
fn code(element: &SyntaxElement) -> String {
    match element {
        NodeOrToken::Token(token) => token.text().to_string(),
        NodeOrToken::Node(node) => node
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .filter(|token| !token.kind().is_trivia())
            .map(|token| token.text().to_string())
            .collect(),
    }
}

/// The package the file declares.
pub(crate) fn package_name(root: &SyntaxNode) -> Option<String> {
    let name = child_node(&child_node(root, PACKAGE_DECL)?, NAME)?;
    Some(code(&name.into()))
}

/// Whether an import does nothing: it imports a class, or every class, from
/// `java.lang` or from the file's own package, which are in scope anyway.
pub(crate) fn is_redundant(kind: ImportKind, name: &str, package: Option<&str>) -> bool {
    match name.rsplit_once('.') {
        Some((qualifier, _)) if kind == ImportKind::Type => {
            qualifier == "java.lang" || Some(qualifier) == package
        }
        _ => false,
    }
}

/// The simple names the code refers to: every identifier outside the
/// package and import declarations, except a member's name (after `.` or
/// `::`) and a name a declaration introduces.
pub(crate) fn code_names(root: &SyntaxNode) -> HashSet<String> {
    let mut names = HashSet::new();
    for token in root
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| token.kind() == IDENT)
    {
        let Some(parent) = token.parent() else {
            continue;
        };
        let in_header = parent.ancestors().any(|node| {
            is_import(&node)
                || (node.kind() == NAME && node.parent().is_some_and(|p| p.kind() == PACKAGE_DECL))
        });
        let is_member = prev_significant_token(&token)
            .is_some_and(|prev| matches!(prev.kind(), DOT | COLON_COLON));
        if !in_header && !is_member && !DECLARES_NAMES.contains(&parent.kind()) {
            names.insert(token.text().to_string());
        }
    }
    names
}

fn is_javadoc(comment: &str) -> bool {
    comment.starts_with("/**") && comment.len() > 4
}

/// Adds the names that Javadoc on declarations refers to.
fn javadoc_names(root: &SyntaxNode, names: &mut HashSet<String>) {
    for node in root
        .descendants()
        .filter(|node| DOCUMENTED.contains(&node.kind()))
    {
        let mut token = first_token(&node).and_then(|first| first.prev_token());
        // The lines of a comment in Markdown, last first, which documents
        // the declaration if no other Javadoc comes after it.
        let mut markdown: Vec<SyntaxToken> = Vec::new();
        let mut found = false;
        while let Some(trivia) = token.filter(|token| token.kind().is_trivia()) {
            if trivia.kind() == BLOCK_COMMENT && is_javadoc(trivia.text()) {
                references(trivia.text(), names);
                found = true;
            } else if trivia.kind() == LINE_COMMENT && trivia.text().starts_with("///") {
                markdown.push(trivia.clone());
            }
            let run_ends = !matches!(trivia.kind(), LINE_COMMENT if trivia.text().starts_with("///"))
                && !(trivia.kind() == WHITESPACE && trivia.text().matches('\n').count() < 2);
            if run_ends && !markdown.is_empty() {
                if !found {
                    markdown_references(&markdown, names);
                }
                found = true;
                markdown.clear();
            }
            token = trivia.prev_token();
        }
        if !found && !markdown.is_empty() {
            markdown_references(&markdown, names);
        }
    }
}

/// Adds the names a Javadoc comment's references start with: those of
/// `{@link}`, `{@linkplain}`, `{@value}`, `@see`, `@throws` and
/// `@exception`, and the parameter types of a referenced method.
fn references(comment: &str, names: &mut HashSet<String>) {
    let body = comment
        .strip_prefix("/**")
        .and_then(|body| body.strip_suffix("*/"))
        .unwrap_or(comment);
    let lines: Vec<&str> = body
        .lines()
        .map(|line| {
            let line = line.trim_start();
            line.strip_prefix('*').unwrap_or(line).trim_start()
        })
        .collect();
    for line in &lines {
        for tag in ["@see", "@throws", "@exception", "@uses", "@provides"] {
            if let Some(rest) = line.strip_prefix(tag)
                && rest.starts_with(char::is_whitespace)
            {
                reference(rest, names);
            }
        }
        // `@serialField name Type`.
        if let Some(rest) = line.strip_prefix("@serialField ")
            && let Some((_, ty)) = rest.trim_start().split_once(char::is_whitespace)
        {
            reference(ty, names);
        }
    }
    let text = lines.join("\n");
    let mut rest = text.as_str();
    while let Some(at) = rest.find("{@") {
        rest = &rest[at + 2..];
        let tag_end = rest
            .find(|c: char| !c.is_ascii_alphabetic())
            .unwrap_or(rest.len());
        let (tag, after) = rest.split_at(tag_end);
        if matches!(tag, "link" | "linkplain" | "value" | "inheritDoc")
            && after.starts_with(char::is_whitespace)
        {
            reference(after, names);
        }
    }
}

/// Adds the names that a comment of `///` lines, given last to first, refers
/// to: like in other Javadoc, and in links such as `[Foo#bar(Baz)]`,
/// `[text][Foo]` and `[Foo][]`.
fn markdown_references(lines: &[SyntaxToken], names: &mut HashSet<String>) {
    let text: Vec<&str> = lines
        .iter()
        .rev()
        .map(|line| line.text().trim_start_matches('/'))
        .collect();
    let text = text.join("\n");
    references(&text, names);

    let mut in_fence = false;
    let mut prose = String::new();
    for line in text.lines() {
        let is_fence = line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~");
        if !is_fence && !in_fence {
            prose.push_str(line);
        }
        prose.push('\n');
        in_fence ^= is_fence;
    }
    // Where each `[` that is open is; `None` for the one of an image.
    let mut open: Vec<Option<usize>> = Vec::new();
    let mut at = 0;
    while let Some(c) = prose[at..].chars().next() {
        let rest = &prose[at..];
        at += c.len_utf8();
        match c {
            '\\' => at += prose[at..].chars().next().map_or(0, char::len_utf8),
            '`' => {
                let marks = rest.len() - rest.trim_start_matches('`').len();
                at += marks - 1;
                at += crate::javadoc::code_span(rest).map_or(0, |end| end - marks);
            }
            '{' if rest.starts_with("{@") => at += rest.find('}').unwrap_or(0),
            '[' => open.push((!prose[..at - 1].ends_with('!')).then_some(at)),
            ']' => {
                let Some(Some(start)) = open.pop() else {
                    continue;
                };
                let after = &prose[at..];
                // `[text](target)`, or `[text][reference]`: the brackets
                // after it are the ones that count.
                let has_target = after
                    .strip_prefix('(')
                    .and_then(|after| after.split_once(')'))
                    .is_some_and(|(target, _)| is_link_target(target))
                    || after.starts_with('[') && !after.starts_with("[]");
                let target = prose[start..at - 1].trim();
                let is_name = !target.contains(|c: char| c.is_whitespace() || c == '`')
                    || target.contains('(');
                if !has_target && is_name && !after.starts_with(':') {
                    reference(&target.replace('\\', ""), names);
                }
            }
            _ => {}
        }
    }
}

/// Whether this is what goes between the parentheses of a Markdown link: an
/// address, and perhaps a title.
fn is_link_target(text: &str) -> bool {
    let text = text.trim();
    text.starts_with('<')
        || text
            .split_once(char::is_whitespace)
            .is_none_or(|(_, title)| title.trim_start().starts_with(['"', '\'', '(']))
}

/// Adds the names that a Javadoc reference such as `Foo.Bar#baz(Qux, int)`
/// at the start of `text` begins with. One that is not written right refers
/// to nothing.
fn reference(text: &str, names: &mut HashSet<String>) {
    let mut reader = Reference {
        rest: text.trim_start(),
        names: Vec::new(),
    };
    let ends = |rest: &str| rest.is_empty() || rest.starts_with([' ', '\t', '\r', '\n', '}']);
    if reader.member().is_some() && ends(reader.rest) {
        names.extend(reader.names);
    }
}

/// Reads a reference. Each method returns `None` if what is next is not what
/// it reads.
struct Reference<'a> {
    rest: &'a str,
    /// The names it starts with, and those that the types in it do.
    names: Vec<String>,
}

impl Reference<'_> {
    fn eat(&mut self, expected: char) -> Option<()> {
        self.rest = self.rest.strip_prefix(expected)?;
        Some(())
    }

    fn name(&mut self) -> Option<String> {
        let rest = self
            .rest
            .trim_start_matches(|c: char| c.is_alphanumeric() || c == '_' || c == '$');
        let name = &self.rest[..self.rest.len() - rest.len()];
        self.rest = rest;
        (!name.is_empty() && !name.starts_with(|c: char| c.is_ascii_digit()))
            .then(|| name.to_string())
    }

    fn space(&mut self) {
        self.rest = self.rest.trim_start();
    }

    /// `module/Type#name(Type, Type)`, `Type`, `#name` or `Type##anchor`.
    fn member(&mut self) -> Option<()> {
        if let Some((module, rest)) = self.rest.split_once('/')
            && module
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '$'))
        {
            self.rest = rest;
        }
        if !self.rest.starts_with('#') {
            self.ty()?;
        }
        if self.eat('#').is_none() {
            return Some(());
        }
        if self.eat('#').is_some() {
            self.rest = self
                .rest
                .trim_start_matches(|c: char| !c.is_whitespace() && c != '}');
            return Some(());
        }
        self.name()?;
        if self.eat('(').is_none() {
            return Some(());
        }
        self.space();
        if self.eat(')').is_some() {
            return Some(());
        }
        loop {
            self.space();
            self.ty()?;
            if let Some(rest) = self.rest.strip_prefix("...") {
                self.rest = rest;
            }
            self.space();
            // Parameters may have names.
            if self
                .rest
                .starts_with(|c: char| c.is_alphabetic() || c == '_')
            {
                self.name()?;
                self.space();
            }
            if self.eat(')').is_some() {
                return Some(());
            }
            self.eat(',')?;
        }
    }

    /// `a.b.C<D, ? extends E>[]`
    fn ty(&mut self) -> Option<()> {
        let first = self.name()?;
        self.names.push(first);
        loop {
            if self.eat('<').is_some() {
                loop {
                    self.space();
                    if self.eat('?').is_some() {
                        self.space();
                        let bound = ["extends ", "super "]
                            .iter()
                            .find_map(|word| self.rest.strip_prefix(word));
                        if let Some(rest) = bound {
                            self.rest = rest.trim_start();
                            self.ty()?;
                        }
                    } else {
                        self.ty()?;
                    }
                    self.space();
                    if self.eat('>').is_some() {
                        break;
                    }
                    self.eat(',')?;
                }
            }
            if self.rest.starts_with("..") || self.eat('.').is_none() {
                break;
            }
            self.name()?;
        }
        while self.eat('[').is_some() {
            self.space();
            self.eat(']')?;
        }
        Some(())
    }
}

/// An import declaration and the comments that travel with it.
struct Entry {
    kind: ImportKind,
    name: String,
    /// The declaration as written, `import` to `;`.
    range: TextRange,
    /// Comments, and whether each is on the import's own line.
    comments: Vec<(bool, String)>,
    keep: bool,
    /// Whether there is a comment inside it.
    commented: bool,
}

fn line_breaks(whitespace: &str) -> usize {
    whitespace
        .replace("\r\n", "\n")
        .matches(['\n', '\r'])
        .count()
}

/// The comments that travel with the import ending in `semi`, where they
/// end, and the first token after them that is not whitespace.
fn trailing(semi: &SyntaxToken) -> (Vec<(bool, String)>, TextSize, Option<SyntaxToken>) {
    let mut comments = Vec::new();
    let mut end = semi.text_range().end();
    let mut same_line = true;
    // Whether a `//` comment here would still belong to the import.
    let mut open = true;
    let mut token = semi.next_token();
    while let Some(next) = token {
        match next.kind() {
            WHITESPACE => {
                let breaks = line_breaks(next.text());
                if breaks > 0 {
                    // A blank line ends the comments, as does a comment
                    // that does not start its line.
                    if breaks > 1 || !next.text().ends_with(['\n', '\r']) {
                        open = false;
                    }
                    same_line = false;
                }
            }
            LINE_COMMENT if open => {
                comments.push((same_line, next.text().trim_end().to_string()));
                end = next.text_range().end();
            }
            _ => return (comments, end, Some(next)),
        }
        token = next.next_token();
    }
    (comments, end, None)
}

/// The edits that remove unused imports and sort the import section.
pub(crate) fn fix(text: &str, root: &SyntaxNode) -> Vec<Edit> {
    let imports: Vec<SyntaxNode> = root.children().filter(is_import).collect();
    if imports.is_empty() {
        return Vec::new();
    }
    let mut used = code_names(root);
    javadoc_names(root, &mut used);
    let package = package_name(root);

    let mut entries = Vec::new();
    let mut contiguous = true;
    let mut section_end = TextSize::default();
    for (i, import) in imports.iter().enumerate() {
        let (Some(first), Some(semi)) = (first_token(import), last_token(import)) else {
            return Vec::new();
        };
        let (kind, name) = import_name(import);
        // Removing it would lose the comment.
        let commented = import
            .descendants_with_tokens()
            .any(|element| element.kind().is_comment());
        let keep = commented
            || !is_redundant(kind, &name, package.as_deref())
                && (kind == ImportKind::Module
                    || name.ends_with('*')
                    || name
                        .rsplit('.')
                        .next()
                        .is_some_and(|simple| used.contains(simple)));
        let (comments, end, next) = trailing(&semi);
        if let Some(following) = imports.get(i + 1) {
            let next_start = next.map(|token| token.text_range().start());
            contiguous &= next_start == first_token(following).map(|t| t.text_range().start());
        }
        section_end = end;
        entries.push(Entry {
            kind,
            name,
            range: TextRange::new(first.text_range().start(), semi.text_range().end()),
            comments,
            keep,
            commented,
        });
    }

    if !contiguous {
        return entries
            .iter()
            .filter(|entry| !entry.keep)
            .map(|entry| Edit {
                range: entry.range,
                text: String::new(),
            })
            .collect();
    }

    // Comments of removed imports, with no kept import before them.
    let mut top: Vec<String> = Vec::new();
    let mut kept: Vec<Entry> = Vec::new();
    for entry in entries.drain(..) {
        if entry.keep {
            kept.push(entry);
            continue;
        }
        let moved = entry.comments.into_iter().map(|(_, comment)| comment);
        match kept.last_mut() {
            Some(last) => last.comments.extend(moved.map(|comment| (false, comment))),
            None => top.extend(moved),
        }
    }
    kept.sort_by(|a, b| (a.kind, &a.name).cmp(&(b.kind, &b.name)));
    // Of duplicates, the first stays, and keeps the comments of the others.
    let mut unique: Vec<Entry> = Vec::new();
    for entry in kept {
        match unique.last_mut() {
            Some(last)
                if !entry.commented && last.kind == entry.kind && last.name == entry.name =>
            {
                last.comments.extend(
                    entry
                        .comments
                        .into_iter()
                        .map(|(_, comment)| (false, comment)),
                )
            }
            _ => unique.push(entry),
        }
    }

    let mut out = String::new();
    for comment in &top {
        out.push_str(comment);
        out.push('\n');
    }
    for (i, entry) in unique.iter().enumerate() {
        if i > 0 {
            out.push('\n');
            if unique[i - 1].kind != entry.kind {
                out.push('\n');
            }
        }
        out.push_str(&text[entry.range]);
        for (same_line, comment) in &entry.comments {
            out.push_str(if *same_line { " " } else { "\n" });
            out.push_str(comment);
        }
    }
    let start = imports
        .first()
        .and_then(first_token)
        .map_or_else(TextSize::default, |token| token.text_range().start());
    let after = &text[usize::from(section_end)..];
    let rest = after.trim_start();
    let rest_start = section_end + TextSize::of(&after[..after.len() - rest.len()]);
    if !out.is_empty() {
        out.push_str(if rest.is_empty() { "\n" } else { "\n\n" });
    } else if line_breaks(&after[..after.len() - rest.len()]) > 1 {
        // What comes before the imports stays apart from what comes after.
        out.push('\n');
    }
    let range = TextRange::new(start, rest_start);
    if text[range] == out {
        return Vec::new();
    }
    vec![Edit { range, text: out }]
}
