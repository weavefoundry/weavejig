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

use crate::{Edit, references};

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
                references::collect(trivia.text(), names);
                found = true;
            } else if trivia.kind() == LINE_COMMENT && trivia.text().starts_with("///") {
                markdown.push(trivia.clone());
            }
            let run_ends = !matches!(trivia.kind(), LINE_COMMENT if trivia.text().starts_with("///"))
                && !(trivia.kind() == WHITESPACE && trivia.text().matches('\n').count() < 2);
            if run_ends && !markdown.is_empty() {
                if !found {
                    references::collect_markdown(&joined(&markdown), names);
                }
                found = true;
                markdown.clear();
            }
            token = trivia.prev_token();
        }
        if !found && !markdown.is_empty() {
            references::collect_markdown(&joined(&markdown), names);
        }
    }
}

/// The text of the comments in `lines`, which are given last to first.
fn joined(lines: &[SyntaxToken]) -> String {
    let lines: Vec<&str> = lines.iter().rev().map(SyntaxToken::text).collect();
    lines.join("\n")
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
