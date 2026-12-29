//! The rule about how visible declarations with certain annotations are.

use weavejig_syntax::{
    SyntaxKind::{self, *},
    SyntaxNode, TextRange, child_node, first_token, last_token,
};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// A declaration with one of `annotations` is as visible as `visibility`
/// says. By default that is what `@VisibleForTesting` is for: something
/// that is there for the tests in the same package, and not `public`.
///
/// Without a modifier, a member of an interface is public, the constructor
/// of an enum private, and anything else visible in its package.
pub(crate) struct AnnotatedDeclarationVisibility;

static META: RuleMeta = RuleMeta::new(
    "annotated-declaration-visibility",
    "what is annotated with `@VisibleForTesting` should not be public",
)
.checkstyle("AnnotatedDeclarationVisibility")
.opt_in()
.options(&[
    OptionSpec {
        name: "annotations",
        default: OptionDefault::List(&["com.google.common.annotations.VisibleForTesting"]),
        help: "the annotations, written in full",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "class",
            "interface",
            "enum",
            "record",
            "method",
            "constructor",
            "variable",
            "annotation",
        ]),
        help: "the kinds of declarations to check, where `variable` is a field",
    },
    OptionSpec {
        name: "visibility",
        default: OptionDefault::List(&["protected", "package"]),
        help: "what they may be: `public`, `protected`, `package` or `private`",
    },
]);

/// How visible a declaration is.
fn visibility(node: &SyntaxNode) -> &'static str {
    if ast::has_modifier(node, PUBLIC_KW) {
        "public"
    } else if ast::has_modifier(node, PROTECTED_KW) {
        "protected"
    } else if ast::has_modifier(node, PRIVATE_KW) {
        "private"
    } else {
        match ast::owner(node) {
            Some(owner) if ast::is_interface(&owner) => "public",
            Some(owner) if owner.kind() == ENUM_DECL && node.kind() == CONSTRUCTOR_DECL => {
                "private"
            }
            _ => "package",
        }
    }
}

/// Whether an annotation is one of `listed`: written in full, imported,
/// also with a `*`, or known without an import, being of the same package
/// or of `java.lang`.
fn is_listed(annotation: &SyntaxNode, listed: &[String], root: &SyntaxNode) -> bool {
    let written = child_node(annotation, NAME)
        .map(|name| ast::compact(&name))
        .unwrap_or_default();
    let is_listed = |name: &str| listed.iter().any(|listed| listed.trim() == name);
    let names = ast::names(root);
    if let Some(name) = names.imported(&written) {
        return is_listed(name);
    }
    let wildcards = names
        .imports
        .iter()
        .filter(|import| import.is_wildcard && !import.is_static)
        .map(|import| import.name.as_str());
    is_listed(&written)
        || [names.package.as_str(), "java.lang"]
            .into_iter()
            .chain(wildcards)
            .any(|package| is_listed(&format!("{package}.{written}")))
}

impl Rule for AnnotatedDeclarationVisibility {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[
            CLASS_DECL,
            INTERFACE_DECL,
            ENUM_DECL,
            RECORD_DECL,
            ANNOTATION_TYPE_DECL,
            METHOD_DECL,
            CONSTRUCTOR_DECL,
            FIELD_DECL,
        ]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !ast::in_tokens(ctx.options.list("tokens"), node) {
            return;
        }
        let listed = ctx.options.list("annotations");
        let Some(annotation) = ast::annotations(node)
            .into_iter()
            .find(|annotation| is_listed(annotation, listed, ctx.root))
        else {
            return;
        };
        let visibility = visibility(node);
        let allowed = ctx.options.list("visibility");
        if allowed
            .iter()
            .any(|allowed| allowed.trim().eq_ignore_ascii_case(visibility))
        {
            return;
        }
        let Some((first, last)) = child_node(node, MODIFIERS)
            .as_ref()
            .and_then(|modifiers| first_token(modifiers).zip(last_token(modifiers)))
        else {
            return;
        };
        out.push(Diagnostic::new(
            &META,
            TextRange::new(first.text_range().start(), last.text_range().end()),
            format!(
                "`@{}` is for what is {}, and not {visibility}",
                ast::annotation_name(&annotation),
                allowed.join(" or "),
            ),
        ));
    }
}
