//! Rules about which block tags a Javadoc comment has: those that say
//! nothing where they are, those a project asks for, and those it does not
//! want.

use std::collections::HashSet;

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, first_token};

use super::javadoc_tag_order::{is_throws, leading_name};
use super::javadoc_tags::is_out_of_reach;
use crate::javadoc::{BlockTag, Javadoc};
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes};

// --- Errors in `@throws` ----------------------------------------------------------

/// Errors can come from anywhere, and callers are not meant to handle them:
/// documenting that a method throws one says little. One that the method
/// itself throws is another matter.
pub(crate) struct JavadocNoErrorInThrowsTag;

static NO_ERROR_META: RuleMeta = RuleMeta::new(
    "javadoc-no-error-in-throws-tag",
    "`@throws` should not document errors",
)
.checkstyle("JavadocNoErrorInThrowsTag")
.opt_in();

/// The simple names of what a method itself throws as `throw new X()`, and
/// not in a lambda or a class inside it.
fn thrown(method: &SyntaxNode) -> HashSet<String> {
    let mut names = HashSet::new();
    let mut nodes: Vec<SyntaxNode> = ast::body(method).into_iter().collect();
    while let Some(node) = nodes.pop() {
        if matches!(node.kind(), LAMBDA_EXPR | CLASS_BODY) {
            continue;
        }
        if node.kind() == THROW_STMT
            && let Some(new) = node.children().find(|child| child.kind() == NEW_EXPR)
            && let Some(ty) = ast::declared_type(&new)
        {
            names.insert(classes::simple_name(&classes::type_name(&ty)).to_string());
        }
        nodes.extend(node.children());
    }
    names
}

impl Rule for JavadocNoErrorInThrowsTag {
    fn meta(&self) -> &'static RuleMeta {
        &NO_ERROR_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for (comment, target) in ctx.documenting() {
            if !matches!(target.kind(), METHOD_DECL | CONSTRUCTOR_DECL) {
                continue;
            }
            let doc = ctx.javadoc(comment);
            if doc.malformed {
                continue;
            }
            let mut errors = doc
                .tags
                .iter()
                .filter(|tag| is_throws(tag))
                .map(|tag| (tag, leading_name(&doc, tag, &['.'])))
                .filter(|(_, name)| name.ends_with("Error"))
                .peekable();
            if errors.peek().is_none() {
                continue;
            }
            let thrown = thrown(target);
            for (tag, name) in errors {
                if !thrown.contains(classes::simple_name(&name)) {
                    out.push(Diagnostic::new(
                        &NO_ERROR_META,
                        doc.tag_range(tag),
                        format!("the error `{name}` should not be documented"),
                    ));
                }
            }
        }
    }
}

// --- Tags that mean nothing where they are -------------------------------------------

/// The first token of a declaration, as the place to report what is wrong
/// with its comment.
fn start_of(target: &SyntaxNode) -> TextRange {
    first_token(target).map_or(target.text_range(), |token| token.text_range())
}

/// Reports the tags of `target`'s comment that are in `tags`.
fn inappropriate(
    meta: &'static RuleMeta,
    ctx: &Context<'_>,
    (comment, target): (&SyntaxToken, &SyntaxNode),
    tags: &[&str],
    what: &str,
    out: &mut Vec<Diagnostic>,
) {
    let doc = ctx.javadoc(comment);
    if doc.malformed {
        return;
    }
    for tag in doc.tags.iter().filter(|tag| tags.contains(&tag.name)) {
        out.push(Diagnostic::new(
            meta,
            start_of(target),
            format!("the comment of {what} should not have a `@{}`", tag.name),
        ));
    }
}

/// Fields take nothing and return nothing, and have the author of their
/// class.
pub(crate) struct InappropriateJavadocBlockTagsOnField;

static ON_FIELD_META: RuleMeta = RuleMeta::new(
    "inappropriate-javadoc-block-tags-on-field",
    "the Javadoc of a field should have no tags for methods or types",
)
.checkstyle("InappropriateJavadocBlockTagsOnField")
.opt_in();

impl Rule for InappropriateJavadocBlockTagsOnField {
    fn meta(&self) -> &'static RuleMeta {
        &ON_FIELD_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        const TAGS: &[&str] = &[
            "author",
            "exception",
            "param",
            "provides",
            "return",
            "throws",
            "uses",
            "version",
        ];
        for documented in ctx.documenting() {
            if documented.1.kind() == FIELD_DECL {
                inappropriate(&ON_FIELD_META, ctx, documented, TAGS, "a field", out);
            }
        }
    }
}

/// A type neither returns nor throws anything.
pub(crate) struct InappropriateJavadocBlockTagsOnType;

static ON_TYPE_META: RuleMeta = RuleMeta::new(
    "inappropriate-javadoc-block-tags-on-type",
    "the Javadoc of a type should have no `@return` or `@throws`",
)
.checkstyle("InappropriateJavadocBlockTagsOnType")
.opt_in();

impl Rule for InappropriateJavadocBlockTagsOnType {
    fn meta(&self) -> &'static RuleMeta {
        &ON_TYPE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        const TAGS: &[&str] = &["exception", "return", "throws"];
        for documented in ctx.documenting() {
            if documented.1.kind().is_type_decl() {
                inappropriate(&ON_TYPE_META, ctx, documented, TAGS, "a type", out);
            }
        }
    }
}

/// A package has an author and a version, and none of what methods and
/// modules have.
pub(crate) struct InappropriateJavadocBlockTagsOnPackage;

static ON_PACKAGE_META: RuleMeta = RuleMeta::new(
    "inappropriate-javadoc-block-tags-on-package",
    "the Javadoc of a package should have no tags for methods or modules",
)
.checkstyle("InappropriateJavadocBlockTagsOnPackage")
.opt_in();

impl Rule for InappropriateJavadocBlockTagsOnPackage {
    fn meta(&self) -> &'static RuleMeta {
        &ON_PACKAGE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        const TAGS: &[&str] = &[
            "deprecated",
            "exception",
            "param",
            "provides",
            "return",
            "throws",
            "uses",
        ];
        for documented in ctx.documenting() {
            if documented.1.kind() == PACKAGE_DECL {
                inappropriate(&ON_PACKAGE_META, ctx, documented, TAGS, "a package", out);
            }
        }
    }
}

// --- Tags a project asks for or does not want ---------------------------------------------

/// The name of the tag an option asks for, if it is set. Written without
/// its `@` it is the name of no tag.
fn wanted_tag<'a>(ctx: &Context<'a>) -> Option<&'a str> {
    Some(ctx.options.str("tag")).filter(|tag| !tag.is_empty())
}

fn is_named(tag: &BlockTag<'_>, wanted: &str) -> bool {
    wanted.strip_prefix('@') == Some(tag.name)
}

/// The text of a tag as patterns see it: its lines, the later ones with
/// their asterisks and without what is before those.
fn text_of(doc: &Javadoc<'_>, tag: &BlockTag<'_>) -> String {
    let mut text = String::new();
    // Lines with nothing on them count if another one follows.
    let mut pending = String::new();
    for index in tag.line..=tag.last_line {
        let line = doc.lines[index];
        let start = if index == tag.line {
            tag.at + 1 + tag.name.len()
        } else {
            pending.push('\n');
            line.asterisk.unwrap_or(line.start)
        };
        let is_blank = doc.content(index).trim().is_empty();
        let written = doc.text.get(start..line.end).unwrap_or_default();
        pending.push_str(written);
        if !is_blank {
            text.push_str(&pending);
            pending.clear();
        }
    }
    let text = text.trim_start();
    let trimmed = text.trim_end();
    if trimmed.ends_with(['}', '>']) {
        trimmed.to_string()
    } else {
        text.to_string()
    }
}

const TAG_OPTION: OptionSpec = OptionSpec {
    name: "tag",
    default: OptionDefault::Str(""),
    help: "the tag, with its `@`",
};

/// A tag every Javadoc comment should have, and what it should say. Nothing
/// is checked until `tag` is set.
pub(crate) struct WriteTag;

static WRITE_META: RuleMeta = RuleMeta::new(
    "write-tag",
    "Javadoc comments should have a tag of the project's choice",
)
.checkstyle("WriteTag")
.opt_in()
.options(&[
    TAG_OPTION,
    OptionSpec {
        name: "tag-format",
        default: OptionDefault::Regex(""),
        help: "what the text of the tag should match",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&["interface", "class", "enum", "annotation", "record"]),
        help: "the kinds of declarations to check; `annotation-field`, `compact-constructor`, `constructor`, `enum-constant` and `method` can be added",
    },
]);

impl Rule for WriteTag {
    fn meta(&self) -> &'static RuleMeta {
        &WRITE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(wanted) = wanted_tag(ctx) else {
            return;
        };
        for (comment, target) in ctx.documenting() {
            if !ast::in_tokens(ctx.options.list("tokens"), target) {
                continue;
            }
            let doc = ctx.javadoc(comment);
            if doc.malformed {
                continue;
            }
            let mut tags = doc
                .tags
                .iter()
                .filter(|tag| is_named(tag, wanted))
                .peekable();
            if tags.peek().is_none() {
                out.push(Diagnostic::new(
                    &WRITE_META,
                    start_of(target),
                    format!("the Javadoc comment should have a `{wanted}`"),
                ));
            }
            for tag in tags {
                if !ctx.options.matches("tag-format", &text_of(&doc, tag)) {
                    out.push(Diagnostic::new(
                        &WRITE_META,
                        doc.tag_range(tag),
                        format!(
                            "the text of `{wanted}` should match `{}`",
                            ctx.options
                                .regex("tag-format")
                                .map_or("", |format| format.as_str())
                        ),
                    ));
                }
            }
        }
    }
}

/// A tag that Javadoc comments should not have, or only with a certain
/// text. Nothing is checked until `tag` is set.
pub(crate) struct IllegalBlockTag;

static ILLEGAL_META: RuleMeta = RuleMeta::new(
    "illegal-block-tag",
    "Javadoc comments should not have a tag of the project's choice",
)
.checkstyle("IllegalBlockTag")
.opt_in()
.options(&[
    TAG_OPTION,
    OptionSpec {
        name: "tag-text-pattern",
        default: OptionDefault::Regex("^$"),
        help: "a tag whose text matches this is allowed",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "interface",
            "class",
            "enum",
            "annotation",
            "method",
            "constructor",
            "enum-constant",
            "annotation-field",
            "record",
            "compact-constructor",
        ]),
        help: "the kinds of declarations to check",
    },
]);

/// Whether another block comment is right before a comment. Checkstyle does
/// not look at the second.
fn follows_comment(comment: &SyntaxToken) -> bool {
    let mut before = comment.prev_token();
    while let Some(token) =
        before.take_if(|token| matches!(token.kind(), WHITESPACE | LINE_COMMENT))
    {
        before = token.prev_token();
    }
    before.is_some_and(|before| before.kind() == BLOCK_COMMENT)
}

impl Rule for IllegalBlockTag {
    fn meta(&self) -> &'static RuleMeta {
        &ILLEGAL_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(wanted) = wanted_tag(ctx) else {
            return;
        };
        for (comment, target) in ctx.documenting() {
            if !ast::in_tokens(ctx.options.list("tokens"), target)
                || is_out_of_reach(target)
                || follows_comment(comment)
            {
                continue;
            }
            let doc = ctx.javadoc(comment);
            if doc.malformed {
                continue;
            }
            for tag in doc.tags.iter().filter(|tag| is_named(tag, wanted)) {
                if !ctx.options.matches("tag-text-pattern", &text_of(&doc, tag)) {
                    out.push(Diagnostic::new(
                        &ILLEGAL_META,
                        doc.tag_range(tag),
                        format!("`{wanted}` should not be used like this"),
                    ));
                }
            }
        }
    }
}
