//! Whole files: the package, the imports, modules and what is around them.

use weavejig_syntax::{
    NodeOrToken, SyntaxElement, SyntaxKind::*, SyntaxNode, first_token, significant_children,
};

use super::{Formatter, comment_doc, first_of};
use crate::doc::{Doc, concat, group, indent};
use crate::imports::{ImportKind, import_name, is_import};

impl Formatter<'_> {
    pub(super) fn compilation_unit(&self, root: &SyntaxNode) -> Doc {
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

    pub(super) fn module_decl(&self, node: &SyntaxNode) -> Option<Doc> {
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
    pub(super) fn module_directive(&self, node: &SyntaxNode) -> Option<Doc> {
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
}
