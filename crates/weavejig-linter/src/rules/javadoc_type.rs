use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node, first_token};

use crate::ast::{self, Exclude, Scope};
use crate::javadoc::Javadoc;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// The Javadoc comment of a type should agree with its declaration: a
/// `@param` tag for each type parameter and record component and for
/// nothing else, and no tags that Javadoc does not know. It can also ask
/// for `@author` and `@version` tags of a given form on top-level types.
///
/// A type without a comment is left to `missing-javadoc-type`.
pub(crate) struct JavadocType;

static META: RuleMeta = RuleMeta::new(
    "javadoc-type",
    "the Javadoc tags of a type should match its type parameters and be known tags",
)
.checkstyle("JavadocType")
.opt_in()
.options(&[
OptionSpec { name: "tokens", default: OptionDefault::List(&["class", "interface", "enum", "annotation", "record"]), help: "the kinds of type that are checked" },

    OptionSpec {
        name: "scope",
        default: OptionDefault::Str("private"),
        help: "how visible a type must be to be checked: `public`, `protected`, `package`, `private` or `anoninner`, each including the ones before it",
    },
    OptionSpec {
        name: "exclude-scope",
        default: OptionDefault::Str(""),
        help: "types this visible, in types this visible, are not checked; empty for none",
    },
    OptionSpec {
        name: "author-format",
        default: OptionDefault::Regex(""),
        help: "what the `@author` tags of a top-level type must match; empty to not ask for one",
    },
    OptionSpec {
        name: "version-format",
        default: OptionDefault::Regex(""),
        help: "what the `@version` tags of a top-level type must match; empty to not ask for one",
    },
    OptionSpec {
        name: "allow-missing-param-tags",
        default: OptionDefault::Bool(false),
        help: "whether a type parameter or record component may go without a `@param` tag",
    },
    OptionSpec {
        name: "allow-unknown-tags",
        default: OptionDefault::Bool(false),
        help: "whether tags that Javadoc does not define are allowed",
    },
    OptionSpec {
        name: "allowed-annotations",
        default: OptionDefault::List(&["Generated"]),
        help: "annotations whose types are not checked",
    },
]);

/// The block tags Javadoc defines. Anything else on a type is unknown,
/// the JDK's own `@apiNote`, `@implSpec` and `@implNote` included.
const KNOWN_TAGS: [&str; 15] = [
    "author",
    "deprecated",
    "exception",
    "hidden",
    "param",
    "provides",
    "return",
    "see",
    "serial",
    "serialData",
    "serialField",
    "since",
    "throws",
    "uses",
    "version",
];

/// What a type's `@param` tags may name: its type parameters, as `<T>`,
/// and the components of a record.
fn expected_params(node: &SyntaxNode) -> Vec<(String, bool)> {
    let mut expected = Vec::new();
    if let Some(type_params) = child_node(node, TYPE_PARAMS) {
        for param in type_params
            .children()
            .filter(|child| child.kind() == TYPE_PARAM)
        {
            expected.push((format!("<{}>", ast::name_text(&param)), false));
        }
    }
    if node.kind() == RECORD_DECL {
        for component in ast::params(node) {
            expected.push((ast::name_text(&component), false));
        }
    }
    expected
}

impl Rule for JavadocType {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        crate::ast::TYPE_DECLS
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !node.kind().is_type_decl() || !ast::in_tokens(ctx.options.list("tokens"), node) {
            return;
        }
        let Some(comment) = ast::javadoc(node) else {
            return;
        };
        let scope = Scope::named(ctx.options.str("scope")).unwrap_or(Scope::Private);
        let exclude = Scope::named(ctx.options.str("exclude-scope")).map(Exclude::Within);
        if !ast::in_scope(node, scope, exclude)
            || ast::has_annotation_written(node, ctx.options.list("allowed-annotations"))
        {
            return;
        }
        let Some(first) = first_token(node) else {
            return;
        };
        let doc = Javadoc::of(&comment);
        if doc.malformed {
            return;
        }

        if !ctx.options.bool("allow-unknown-tags") {
            for tag in doc
                .tags
                .iter()
                .filter(|tag| !KNOWN_TAGS.contains(&tag.name))
            {
                out.push(Diagnostic::new(
                    &META,
                    doc.tag_range(tag),
                    format!("`@{}` is not a Javadoc tag", tag.name),
                ));
            }
        }

        let mut expected = expected_params(node);
        for tag in doc.tags_named("param") {
            let (argument, _) = doc.tag_argument(tag);
            match expected
                .iter_mut()
                .find(|(name, documented)| name == &argument && !documented)
            {
                Some((_, documented)) => *documented = true,
                None if argument.is_empty() => out.push(Diagnostic::new(
                    &META,
                    doc.tag_range(tag),
                    "`@param` tag that names nothing",
                )),
                None => out.push(Diagnostic::new(
                    &META,
                    doc.tag_range(tag),
                    format!(
                        "`@param {argument}` names no type parameter or record component that lacks a tag"
                    ),
                )),
            }
        }
        if !ctx.options.bool("allow-missing-param-tags") {
            for (name, _) in expected.iter().filter(|(_, documented)| !documented) {
                out.push(Diagnostic::new(
                    &META,
                    first.text_range(),
                    format!("`{name}` has no `@param` tag in the type's Javadoc comment"),
                ));
            }
        }

        // Only a type that is not inside another is asked for its author
        // and version.
        let top_level = node
            .parent()
            .is_some_and(|parent| parent.kind() == COMPILATION_UNIT);
        if !top_level {
            return;
        }
        for (name, option) in [("author", "author-format"), ("version", "version-format")] {
            let Some(format) = ctx
                .options
                .regex(option)
                .filter(|format| !format.as_str().is_empty())
            else {
                continue;
            };
            let mut tags = doc.tags_named(name).peekable();
            if tags.peek().is_none() {
                out.push(Diagnostic::new(
                    &META,
                    first.text_range(),
                    format!("the type's Javadoc comment has no `@{name}` tag"),
                ));
            }
            for tag in tags {
                if !format.is_match(doc.tag_body(tag).trim()) {
                    out.push(Diagnostic::new(
                        &META,
                        first.text_range(),
                        format!("the `@{name}` tag should match `{}`", format.as_str()),
                    ));
                }
            }
        }
    }
}
