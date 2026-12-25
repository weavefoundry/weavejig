//! Rules about code that says nothing: an annotation element named where
//! it need not be, `this` qualified with the class it is already in,
//! comments too large to be read, and Javadoc comments that document
//! nothing.

use weavejig_syntax::{
    NodeOrToken, SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, TextSize,
    child_node, first_token,
};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, javadoc};

// --- Unnecessary `value =` ----------------------------------------------------

/// `@SuppressWarnings(value = "unchecked")` says no more than
/// `@SuppressWarnings("unchecked")`: an annotation's only element, if it
/// is called `value`, need not be named.
pub(crate) struct UnnecessaryAnnotationValueElement;

static VALUE_META: RuleMeta = RuleMeta::new(
    "unnecessary-annotation-value-element",
    "an annotation's only element should not be named when it is `value`",
)
.pmd("codestyle", "UnnecessaryAnnotationValueElement")
.opt_in();

impl Rule for UnnecessaryAnnotationValueElement {
    fn meta(&self) -> &'static RuleMeta {
        &VALUE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[ANNOTATION]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(args) = child_node(node, ANNOTATION_ARGS) else {
            return;
        };
        let mut pairs = args.children();
        let (Some(pair), None) = (pairs.next(), pairs.next()) else {
            return;
        };
        if pair.kind() == ANNOTATION_PAIR
            && let Some(name) = ast::name(&pair)
            && name.text() == "value"
        {
            let start = first_token(node).map_or(node.text_range().start(), |token| {
                token.text_range().start()
            });
            out.push(Diagnostic::new(
                &VALUE_META,
                TextRange::new(start, name.text_range().end()),
                "`value =` is not needed for an annotation's only element",
            ));
        }
    }
}

// --- Useless qualified `this` -------------------------------------------------

/// The type whose body `site` is in: a type declaration, or the anonymous
/// class or enum constant that has the body. What is written before the
/// body, such as the annotations of a class or the arguments of an
/// anonymous class, is not in it.
fn innermost_type(site: &SyntaxNode) -> Option<SyntaxNode> {
    let mut inside = site.clone();
    for ancestor in site.ancestors().skip(1) {
        if inside.kind() == CLASS_BODY {
            return Some(ancestor);
        }
        inside = ancestor;
    }
    None
}

/// `Foo.this` inside `Foo` itself, and not inside a class nested in it, is
/// just `this`.
pub(crate) struct UselessQualifiedThis;

static THIS_META: RuleMeta = RuleMeta::new(
    "useless-qualified-this",
    "`this` should not be qualified with the class it is already in",
)
.pmd("codestyle", "UselessQualifiedThis")
.opt_in();

impl Rule for UselessQualifiedThis {
    fn meta(&self) -> &'static RuleMeta {
        &THIS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[THIS_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(qualifier) = node.children().next() else {
            return;
        };
        let qualifier = ast::compact(&qualifier);
        let innermost = innermost_type(node);
        if innermost.is_some_and(|ty| {
            ty.kind().is_type_decl() && ast::name_text(&ty) == classes::simple_name(&qualifier)
        }) {
            out.push(Diagnostic::new(
                &THIS_META,
                node.text_range(),
                format!("`{qualifier}.this` is `this` here"),
            ));
        }
    }
}

// --- Comment size -------------------------------------------------------------

/// A comment that runs for many lines, or whose lines are very long, is
/// hard to take in. The comments before the first line of code, where a
/// licence usually is, are not measured.
pub(crate) struct CommentSize;

static SIZE_META: RuleMeta = RuleMeta::new(
    "comment-size",
    "comments should not have too many lines or lines that are too long",
)
.pmd("documentation", "CommentSize")
.opt_in()
.options(&[
    OptionSpec {
        name: "max-lines",
        default: OptionDefault::Int(6),
        help: "the most lines a comment may have, from its first line of text to its last",
    },
    OptionSpec {
        name: "max-line-length",
        default: OptionDefault::Int(80),
        help: "the most characters a line of a comment may have, without the comment markers",
    },
]);

/// The lines of a comment: where each starts in the comment, and its text
/// without the comment markers, a leading `*`, and the space around.
fn comment_lines(comment: &str) -> Vec<(usize, &str)> {
    let mut offset = 0;
    let count = comment.split('\n').count();
    comment
        .split('\n')
        .enumerate()
        .map(|(index, line)| {
            let start = offset + (line.len() - line.trim_start().len());
            offset += line.len() + 1;
            let mut text = line.trim();
            if index + 1 == count && comment.starts_with("/*") {
                text = text.strip_suffix("*/").unwrap_or(text);
            }
            text = if index == 0 {
                ["/**", "/*", "//"]
                    .iter()
                    .find_map(|marker| text.strip_prefix(marker))
                    .unwrap_or(text)
            } else {
                text.strip_prefix('*').unwrap_or(text)
            };
            (start, text.trim())
        })
        .collect()
}

/// The length of a line as the compiler sees it: a Unicode escape such as
/// a backslash, `u` and four digits is one character.
fn line_length(text: &str) -> usize {
    let units: Vec<u16> = text.encode_utf16().collect();
    let is = |index: usize, c: char| units.get(index) == Some(&(c as u16));
    let is_hex = |index: usize| {
        units
            .get(index)
            .and_then(|unit| char::from_u32(u32::from(*unit)))
            .is_some_and(|c| c.is_ascii_hexdigit())
    };
    let (mut index, mut length) = (0, 0);
    while index < units.len() {
        length += 1;
        if is(index, '\\') {
            let mut digits = index + 1;
            while is(digits, 'u') {
                digits += 1;
            }
            if digits > index + 1 && (digits..digits + 4).all(is_hex) {
                index = digits + 4;
                continue;
            }
            // An escaped backslash does not start an escape.
            if is(index + 1, '\\') {
                length += 1;
                index += 1;
            }
        }
        index += 1;
    }
    length
}

/// Where the comments at the top of the file stop being its header. The
/// header runs to the first line of code, but a Javadoc comment on the
/// package declaration or on the first type, when that is what the file
/// starts with, is documentation: the header ends before the last such
/// comment. A file with no code has no header.
fn header_end(root: &SyntaxNode) -> TextSize {
    let mut javadoc = None;
    let mut token = root.first_token();
    while let Some(current) = token {
        if !current.kind().is_trivia() {
            let first = current
                .parent_ancestors()
                .take_while(|ancestor| ancestor != root)
                .last();
            let is_documented = first
                .is_some_and(|first| first.kind() == PACKAGE_DECL || first.kind().is_type_decl());
            return javadoc
                .filter(|_| is_documented)
                .unwrap_or_else(|| current.text_range().start());
        }
        if current.kind() == BLOCK_COMMENT && javadoc::is_javadoc(current.text()) {
            javadoc = Some(current.text_range().start());
        }
        token = current.next_token();
    }
    TextSize::new(0)
}

impl Rule for CommentSize {
    fn meta(&self) -> &'static RuleMeta {
        &SIZE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let max_lines = usize::try_from(ctx.options.int("max-lines")).unwrap_or(0);
        let max_length = usize::try_from(ctx.options.int("max-line-length")).unwrap_or(0);
        let measured_from = header_end(ctx.root);
        for element in ctx.root.descendants_with_tokens() {
            let NodeOrToken::Token(token) = element else {
                continue;
            };
            if !matches!(token.kind(), LINE_COMMENT | BLOCK_COMMENT)
                || token.text_range().start() < measured_from
                || token.text() == "/**/"
            {
                continue;
            }
            let start = token.text_range().start();
            let at = |offset: usize, len: usize| {
                let from = start + TextSize::new(offset as u32);
                TextRange::new(from, from + TextSize::new(len as u32))
            };
            let lines = comment_lines(token.text());
            let first = lines.iter().position(|(_, text)| !text.is_empty());
            let last = lines.iter().rposition(|(_, text)| !text.is_empty());
            if let (Some(first), Some(last)) = (first, last)
                && last - first + 1 > max_lines
            {
                out.push(Diagnostic::new(
                    &SIZE_META,
                    at(0, 2),
                    format!(
                        "comment has {} lines, more than {max_lines}",
                        last - first + 1
                    ),
                ));
            }
            for (offset, text) in &lines {
                let length = line_length(text);
                if length > max_length {
                    // The first character of the line, which may be longer
                    // than one byte.
                    let first = token.text()[*offset..]
                        .chars()
                        .next()
                        .map_or(1, char::len_utf8);
                    out.push(Diagnostic::new(
                        &SIZE_META,
                        at(*offset, first),
                        format!("comment line has {length} characters, more than {max_length}"),
                    ));
                }
            }
        }
    }
}

// --- Dangling Javadoc ---------------------------------------------------------

/// A documentation comment that documents nothing: one that is not the
/// last such comment before a package, type, method, constructor, field or
/// enum constant, as one before an import, an initializer, a statement or
/// a closing brace, or one between a declaration's annotations and the
/// rest of it. Javadoc ignores it.
///
/// Lines that start with `///` are documentation as much as a `/** */`
/// comment is, since Java 23, and PMD reads them so whatever the version:
/// a row of slashes that sets a part of a method off is reported.
pub(crate) struct DanglingJavadoc;

static DANGLING_META: RuleMeta = RuleMeta::new(
    "dangling-javadoc",
    "a Javadoc comment should document a declaration",
)
.pmd("documentation", "DanglingJavadoc")
.opt_in();

/// Whether a comment is a line of documentation: `/// ...`.
fn is_doc_line(token: &SyntaxToken) -> bool {
    token.kind() == LINE_COMMENT && token.text().starts_with("///")
}

/// The line of documentation right above `token`, with nothing but the
/// end of its line between them.
fn doc_line_above(token: &SyntaxToken) -> Option<SyntaxToken> {
    let space = token.prev_token()?;
    let above = if space.kind() == WHITESPACE {
        if space.text().matches('\n').count() != 1 {
            return None;
        }
        space.prev_token()?
    } else {
        space
    };
    is_doc_line(&above).then_some(above)
}

/// The first line of the run of `///` lines that `token` is one of.
fn first_doc_line(token: &SyntaxToken) -> SyntaxToken {
    let mut first = token.clone();
    while let Some(above) = doc_line_above(&first) {
        first = above;
    }
    first
}

/// The documentation of a declaration: the last documentation comment
/// between the previous sibling and the declaration, as where it starts.
fn documentation(node: &SyntaxNode) -> Option<SyntaxToken> {
    let mut previous = node.prev_sibling_or_token();
    while let Some(element) = previous {
        let token = element.as_token()?;
        match token.kind() {
            BLOCK_COMMENT if javadoc::is_javadoc(token.text()) => return Some(token.clone()),
            LINE_COMMENT if is_doc_line(token) => return Some(first_doc_line(token)),
            WHITESPACE | BLOCK_COMMENT | LINE_COMMENT => {}
            _ => return None,
        }
        previous = token.prev_sibling_or_token();
    }
    None
}

impl Rule for DanglingJavadoc {
    fn meta(&self) -> &'static RuleMeta {
        &DANGLING_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let attached: Vec<TextRange> = ctx
            .root
            .descendants()
            .filter(|node| {
                node.kind().is_type_decl()
                    || matches!(
                        node.kind(),
                        PACKAGE_DECL
                            | MODULE_DECL
                            | METHOD_DECL
                            | CONSTRUCTOR_DECL
                            | FIELD_DECL
                            | ENUM_CONSTANT
                    )
            })
            .filter_map(|node| documentation(&node))
            .map(|token| token.text_range())
            .collect();
        let tokens = ctx
            .root
            .descendants_with_tokens()
            .filter_map(NodeOrToken::into_token);
        for token in tokens {
            let documents = match token.kind() {
                BLOCK_COMMENT => javadoc::is_javadoc(token.text()),
                LINE_COMMENT => is_doc_line(&token) && doc_line_above(&token).is_none(),
                _ => false,
            };
            if documents && !attached.contains(&token.text_range()) {
                out.push(Diagnostic::new(
                    &DANGLING_META,
                    token.text_range(),
                    "this Javadoc comment documents no declaration".to_string(),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comment_lines_lose_their_markers() {
        let texts = |comment: &str| -> Vec<String> {
            comment_lines(comment)
                .into_iter()
                .map(|(_, text)| text.to_string())
                .collect()
        };
        assert_eq!(texts("// one"), ["one"]);
        assert_eq!(texts("/** one */"), ["one"]);
        assert_eq!(
            texts("/*\n * one\n ** two\n three */"),
            ["", "one", "* two", "three"]
        );
        assert_eq!(texts("/**\n *\n */"), ["", "", ""]);
        assert_eq!(line_length("a\\u2192b"), 3);
        assert_eq!(line_length("a\\\\u2192b"), 9);
    }
}
