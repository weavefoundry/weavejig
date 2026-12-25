//! Rules about the block tags of Javadoc comments: where they go, in what
//! order, and how they are written.

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, child_node};

use crate::javadoc::{BlockTag, Javadoc};
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta, ast};

// --- An empty line before the tags ----------------------------------------------

/// The block tags of a Javadoc comment are set off from its description by
/// an empty line. A comment that is nothing but tags needs none.
pub(crate) struct RequireEmptyLineBeforeBlockTagGroup;

static EMPTY_LINE_META: RuleMeta = RuleMeta::new(
    "require-empty-line-before-block-tag-group",
    "the first Javadoc block tag should come after an empty line",
)
.checkstyle("RequireEmptyLineBeforeBlockTagGroup")
.opt_in()
.fixable();

impl Rule for RequireEmptyLineBeforeBlockTagGroup {
    fn meta(&self) -> &'static RuleMeta {
        &EMPTY_LINE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for (comment, _) in ctx.documenting() {
            let doc = ctx.javadoc(comment);
            if doc.malformed {
                continue;
            }
            let Some(tag) = doc.tags.first() else {
                continue;
            };
            let blank = |line: usize| doc.content(line).trim().is_empty();
            // A tag on the line of `/**` has no line before it at all.
            let set_off = tag.line > 0 && ((0..tag.line).all(blank) || blank(tag.line - 1));
            if set_off {
                continue;
            }
            let mut diagnostic = Diagnostic::new(
                &EMPTY_LINE_META,
                doc.tag_range(tag),
                format!("`@{}` should be preceded by an empty line", tag.name),
            );
            // The new line starts as the tag's line does, up to its asterisk.
            let line = doc.lines[tag.line];
            if let Some(asterisk) = line.asterisk.filter(|_| tag.line > 0) {
                let newline = if doc.text.contains("\r\n") {
                    "\r\n"
                } else {
                    "\n"
                };
                let prefix = &doc.text[line.start..=asterisk];
                diagnostic = diagnostic.with_fix(
                    "add an empty line",
                    vec![Edit::insert(
                        doc.range(line.start, line.start).start(),
                        format!("{prefix}{newline}"),
                    )],
                );
            }
            out.push(diagnostic);
        }
    }
}

// --- The order of tags ---------------------------------------------------------

/// Block tags read best in one order everywhere: who wrote it, what goes
/// in, what comes out, what can go wrong, and so on. Tags that are not in
/// the `tag-order` option may be anywhere.
pub(crate) struct AtclauseOrder;

static ORDER_META: RuleMeta = RuleMeta::new(
    "atclause-order",
    "Javadoc block tags should appear in a fixed order",
)
.checkstyle("AtclauseOrder")
.opt_in()
.options(&[
    OptionSpec {
        name: "tag-order",
        default: OptionDefault::List(&[
            "@author",
            "@version",
            "@param",
            "@return",
            "@throws",
            "@exception",
            "@see",
            "@since",
            "@serial",
            "@serialField",
            "@serialData",
            "@deprecated",
        ]),
        help: "the tags, in the order they should appear",
    },
    OptionSpec {
        name: "target",
        default: OptionDefault::List(&[
            "class",
            "interface",
            "enum",
            "record",
            "method",
            "constructor",
            "field",
        ]),
        help: "the declarations whose comments are checked: `class`, `interface`, `enum`, `record`, `annotation`, `method`, `constructor`, `field`, `enum-constant`, `annotation-element` or `package`",
    },
]);

/// Whether Checkstyle does not find what a comment is on, and so lets it
/// be: a declaration without modifiers that starts with type parameters
/// or with a type written with its package or outer class.
pub(super) fn is_out_of_reach(target: &SyntaxNode) -> bool {
    let bare = ast::modifiers(target).is_none_or(|modifiers| modifiers.text_range().is_empty());
    if !bare || !matches!(target.kind(), METHOD_DECL | CONSTRUCTOR_DECL | FIELD_DECL) {
        return false;
    }
    child_node(target, TYPE_PARAMS).is_some()
        || ast::declared_type(target).is_some_and(|ty| {
            let written = ast::compact(&ty);
            written
                .split(['<', '['])
                .next()
                .is_some_and(|name| name.contains('.'))
        })
}

/// What the `target` option calls a kind of declaration.
fn target_name(node: &SyntaxNode) -> &'static str {
    match node.kind() {
        CLASS_DECL => "class",
        INTERFACE_DECL => "interface",
        ENUM_DECL => "enum",
        RECORD_DECL => "record",
        ANNOTATION_TYPE_DECL => "annotation",
        METHOD_DECL
            if node
                .parent()
                .and_then(|body| body.parent())
                .is_some_and(|owner| owner.kind() == ANNOTATION_TYPE_DECL) =>
        {
            "annotation-element"
        }
        METHOD_DECL => "method",
        CONSTRUCTOR_DECL => "constructor",
        FIELD_DECL => "field",
        ENUM_CONSTANT => "enum-constant",
        PACKAGE_DECL => "package",
        _ => "",
    }
}

impl Rule for AtclauseOrder {
    fn meta(&self) -> &'static RuleMeta {
        &ORDER_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let order = ctx.options.list("tag-order");
        let targets = ctx.options.list("target");
        for (comment, target) in ctx.documenting() {
            let name = target_name(target);
            if !targets.iter().any(|allowed| allowed.trim() == name) || is_out_of_reach(target) {
                continue;
            }
            let doc = ctx.javadoc(comment);
            if doc.malformed {
                continue;
            }
            // A tag is out of order when one that belongs after it has
            // already been seen.
            let mut latest = 0;
            for tag in &doc.tags {
                let Some(rank) = order
                    .iter()
                    .position(|listed| listed.trim().strip_prefix('@') == Some(tag.name))
                else {
                    continue;
                };
                if rank < latest {
                    out.push(Diagnostic::new(
                        &ORDER_META,
                        doc.tag_range(tag),
                        format!(
                            "`@{}` is out of order; block tags should appear in the order {}",
                            tag.name,
                            order
                                .iter()
                                .map(|tag| tag.trim())
                                .collect::<Vec<_>>()
                                .join(", ")
                        ),
                    ));
                }
                latest = latest.max(rank);
            }
        }
    }
}

// --- Tags that say nothing ---------------------------------------------------------

/// A `@param`, `@return`, `@throws`, `@deprecated` or `@since` tag with
/// nothing after it documents nothing. Either say something or remove it.
pub(crate) struct NonEmptyAtclauseDescription;

static NON_EMPTY_META: RuleMeta = RuleMeta::new(
    "non-empty-atclause-description",
    "Javadoc block tags should have a description",
)
.checkstyle("NonEmptyAtclauseDescription")
.opt_in()
.options(&[OptionSpec {
    name: "javadoc-tokens",
    default: OptionDefault::List(&[
        "param",
        "return",
        "throws",
        "exception",
        "deprecated",
        "since",
    ]),
    help: "the block tags that need a description",
}]);

/// Whether a tag has a description. The first word after `@param` and
/// `@throws` is what they are about, not a description of it; what is
/// stuck to it that could not be part of a name is one, though, as
/// Checkstyle reads it: the `:` of `@param key:`.
fn has_description(doc: &Javadoc<'_>, tag: &BlockTag<'_>) -> bool {
    let body = doc.tag_body(tag);
    let mut words = body.split_whitespace();
    let extra: &[char] = if tag.name == "param" {
        &['<', '>']
    } else {
        &['.']
    };
    let name_ends = |word: &str| {
        word.find(|c: char| {
            !(c.is_ascii_alphanumeric() || c == '_' || c == '$' || extra.contains(&c))
        })
    };
    if matches!(tag.name, "param" | "throws" | "exception")
        && let Some(word) = words.next()
        && name_ends(word).is_some_and(|end| end > 0)
    {
        return true;
    }
    words.next().is_some()
}

impl Rule for NonEmptyAtclauseDescription {
    fn meta(&self) -> &'static RuleMeta {
        &NON_EMPTY_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for (comment, _) in ctx.documenting() {
            let doc = ctx.javadoc(comment);
            if doc.malformed {
                continue;
            }
            for tag in &doc.tags {
                let checked = ctx
                    .options
                    .list("javadoc-tokens")
                    .iter()
                    .any(|wanted| wanted == tag.name);
                if checked && !has_description(&doc, tag) {
                    out.push(Diagnostic::new(
                        &NON_EMPTY_META,
                        doc.tag_range(tag),
                        format!("`@{}` has no description", tag.name),
                    ));
                }
            }
        }
    }
}

// --- Continuation lines ------------------------------------------------------------

/// When the text of a block tag runs on to further lines, those lines are
/// indented, by at least four spaces by default, so that the tags stand
/// out.
pub(crate) struct JavadocTagContinuationIndentation;

static CONTINUATION_META: RuleMeta = RuleMeta::new(
    "javadoc-tag-continuation-indentation",
    "continuation lines of Javadoc block tags should be indented",
)
.checkstyle("JavadocTagContinuationIndentation")
.opt_in()
.options(&[OptionSpec {
    name: "offset",
    default: OptionDefault::Int(4),
    help: "how many spaces a continuation line is indented by, at least",
}]);

/// Whichever of `needles` comes last in `text`.
fn last_of<'n>(text: &str, needles: &[&'n str]) -> Option<&'n str> {
    needles
        .iter()
        .filter_map(|needle| Some((text.rfind(needle)?, *needle)))
        .max()
        .map(|(_, needle)| needle)
}

impl Rule for JavadocTagContinuationIndentation {
    fn meta(&self) -> &'static RuleMeta {
        &CONTINUATION_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let offset = usize::try_from(ctx.options.int("offset")).unwrap_or(0);
        for (comment, _) in ctx.documenting() {
            let doc = ctx.javadoc(comment);
            if doc.malformed {
                continue;
            }
            let (inline, _) = crate::javadoc::inline_tag_ranges(doc.text);
            for tag in &doc.tags {
                // Preformatted text is laid out as its author meant it.
                let mut preformatted = doc.content(tag.line).contains("<pre");
                for index in tag.line + 1..=tag.last_line {
                    let content = doc.content(index);
                    let text = content.trim_start();
                    let was_preformatted = preformatted;
                    if let Some(tag) = last_of(content, &["<pre", "</pre"]) {
                        preformatted = tag == "<pre";
                    }
                    // A line that goes on with an inline tag begun on the
                    // line before is in the middle of something.
                    let start = doc.lines[index].content + (content.len() - text.len());
                    let mid_tag = inline
                        .iter()
                        .any(|(open, close)| *open < start && start <= *close);
                    // So is one inside the parameter list of what a `@see`
                    // tag refers to.
                    let mid_reference = tag.name == "see" && {
                        let before = &doc.text[tag.at..doc.lines[index].start];
                        before.matches('(').count() > before.matches(')').count()
                    };
                    if text.is_empty() || was_preformatted || mid_tag || mid_reference {
                        continue;
                    }
                    // One space separates the asterisk from the text; the
                    // indentation is what comes after it.
                    let indent = content.len() - text.len();
                    if indent < offset + 1 {
                        let line = doc.lines[index];
                        let at = line.content + indent;
                        out.push(Diagnostic::new(
                            &CONTINUATION_META,
                            doc.range(at, line.end),
                            format!(
                                "continuation line of `@{}` should be indented by at least {offset} spaces",
                                tag.name
                            ),
                        ));
                    }
                }
            }
        }
    }
}

// --- Tags in single-line comments ----------------------------------------------------

/// A Javadoc comment written on one line is for a short description. One
/// that has block tags should be written over several lines.
pub(crate) struct SingleLineJavadoc;

static SINGLE_LINE_META: RuleMeta = RuleMeta::new(
    "single-line-javadoc",
    "a Javadoc comment with block tags should span several lines",
)
.checkstyle("SingleLineJavadoc")
.opt_in()
.options(&[
    OptionSpec {
        name: "ignored-tags",
        default: OptionDefault::List(&[]),
        help: "tags that may be in a single-line comment, written with their `@`",
    },
    OptionSpec {
        name: "ignore-inline-tags",
        default: OptionDefault::Bool(true),
        help: "whether inline tags such as `{@code x}` may be in a single-line comment",
    },
]);

impl Rule for SingleLineJavadoc {
    fn meta(&self) -> &'static RuleMeta {
        &SINGLE_LINE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let ignored = ctx.options.list("ignored-tags");
        let is_ignored = |name: &str| {
            ignored
                .iter()
                .any(|tag| tag.trim().strip_prefix('@') == Some(name))
        };
        for (comment, _) in ctx.documenting() {
            let doc = ctx.javadoc(comment);
            if doc.malformed {
                continue;
            }
            if doc.lines.len() != 1 {
                continue;
            }
            let block = doc.tags.iter().any(|tag| !is_ignored(tag.name));
            let inline = !ctx.options.bool("ignore-inline-tags")
                && crate::javadoc::inline_tags(doc.text)
                    .iter()
                    .any(|name| !is_ignored(name));
            if block || inline {
                out.push(Diagnostic::new(
                    &SINGLE_LINE_META,
                    doc.range(0, 3),
                    "a Javadoc comment with tags should be written over several lines",
                ));
            }
        }
    }
}
