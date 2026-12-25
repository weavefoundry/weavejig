use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node};

use crate::ast;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// Fields should be private, and reached through methods: a field anyone
/// can set is a field whose invariants nobody can keep.
///
/// `static final` constants are fine, and so is `serialVersionUID`.
pub(crate) struct VisibilityModifier;

static META: RuleMeta = RuleMeta::new(
    "visibility-modifier",
    "fields should be private unless they are `static final`",
)
.checkstyle("VisibilityModifier")
.opt_in()
.options(&[
    OptionSpec {
        name: "package-allowed",
        default: OptionDefault::Bool(false),
        help: "allow package-private fields",
    },
    OptionSpec {
        name: "protected-allowed",
        default: OptionDefault::Bool(false),
        help: "allow protected fields",
    },
    OptionSpec {
        name: "public-member-pattern",
        default: OptionDefault::Regex("^serialVersionUID$"),
        help: "names of fields that may be public",
    },
    OptionSpec {
        name: "allow-public-final-fields",
        default: OptionDefault::Bool(false),
        help: "allow fields that are `final`, public ones included",
    },
    OptionSpec {
        name: "allow-public-immutable-fields",
        default: OptionDefault::Bool(false),
        help: "allow `final` fields of a final class or an enum whose type is a primitive or one of `immutable-class-canonical-names`",
    },
    OptionSpec {
        name: "immutable-class-canonical-names",
        default: OptionDefault::List(&[
            "java.io.File",
            "java.lang.Boolean",
            "java.lang.Byte",
            "java.lang.Character",
            "java.lang.Double",
            "java.lang.Float",
            "java.lang.Integer",
            "java.lang.Long",
            "java.lang.Short",
            "java.lang.StackTraceElement",
            "java.lang.String",
            "java.math.BigDecimal",
            "java.math.BigInteger",
            "java.net.Inet4Address",
            "java.net.Inet6Address",
            "java.net.InetSocketAddress",
            "java.net.URI",
            "java.net.URL",
            "java.util.Locale",
            "java.util.UUID",
        ]),
        help: "fully qualified classes whose objects cannot change, for `allow-public-immutable-fields`",
    },
    OptionSpec {
        name: "ignore-annotations",
        default: OptionDefault::List(&[
            "com.google.common.annotations.VisibleForTesting",
            "org.junit.Rule",
            "org.junit.ClassRule",
        ]),
        help: "fully qualified annotations whose fields may have any visibility",
    },
]);

/// Whether a class, as written, is one of `canonical`: written in full,
/// or by its simple name where the file does not import another class of
/// that name.
pub(super) fn is_listed(written: &str, canonical: &[String], root: &SyntaxNode) -> bool {
    let listed = |name: &str| canonical.iter().any(|canonical| canonical.trim() == name);
    if written.contains('.') {
        return listed(written);
    }
    let imported = ast::imports(root)
        .into_iter()
        .map(|(_, import)| import)
        .find(|import| !import.is_static && import.simple_name() == Some(written));
    match imported {
        Some(import) => listed(&import.name),
        None => canonical.iter().any(|canonical| {
            let canonical = canonical.trim();
            canonical.rsplit('.').next().unwrap_or(canonical) == written
        }),
    }
}

/// Whether objects of a type cannot change: a primitive, a listed class
/// whose type arguments are such types too, or an array of them, which
/// Checkstyle takes for its element.
fn is_immutable(ty: &SyntaxNode, immutable: &[String], root: &SyntaxNode) -> bool {
    match ty.kind() {
        PRIMITIVE_TYPE => true,
        ARRAY_TYPE => ty
            .children()
            .next()
            .is_some_and(|element| is_immutable(&element, immutable, root)),
        NAMED_TYPE => {
            let written: String = ty
                .children_with_tokens()
                .filter_map(|child| child.into_token())
                .filter(|token| matches!(token.kind(), IDENT | DOT))
                .map(|token| token.text().to_string())
                .collect();
            written != "var"
                && is_listed(&written, immutable, root)
                && child_node(ty, TYPE_ARGS).is_none_or(|args| {
                    args.children()
                        .all(|argument| is_immutable(&argument, immutable, root))
                })
        }
        // `? extends T` is as good as `T`; `?` alone is anything.
        WILDCARD_TYPE => ty
            .children()
            .next()
            .is_some_and(|bound| is_immutable(&bound, immutable, root)),
        _ => false,
    }
}

impl Rule for VisibilityModifier {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // The fields of an interface are constants.
        if node.kind() != FIELD_DECL
            || node
                .parent()
                .and_then(|body| body.parent())
                .is_none_or(|owner| ast::is_interface(&owner))
        {
            return;
        }
        let has = |kind| ast::has_modifier(node, kind);
        if has(PRIVATE_KW) || (has(STATIC_KW) && has(FINAL_KW)) {
            return;
        }
        let options = ctx.options;
        let is_public = has(PUBLIC_KW);
        if (has(PROTECTED_KW) && options.bool("protected-allowed"))
            || (!is_public && !has(PROTECTED_KW) && options.bool("package-allowed"))
            || (has(FINAL_KW) && options.bool("allow-public-final-fields"))
        {
            return;
        }
        // A final field of a class that nothing extends, when what it
        // holds cannot change.
        if has(FINAL_KW)
            && options.bool("allow-public-immutable-fields")
            && node
                .parent()
                .and_then(|body| body.parent())
                .is_some_and(|owner| {
                    owner.kind() == ENUM_DECL
                        || (owner.kind() == CLASS_DECL && ast::has_modifier(&owner, FINAL_KW))
                })
            && ast::declared_type(node).is_some_and(|ty| {
                is_immutable(
                    &ty,
                    options.list("immutable-class-canonical-names"),
                    ctx.root,
                )
            })
        {
            return;
        }
        let ignored = ast::annotations(node).iter().any(|annotation| {
            let written = ast::annotation_name(annotation);
            is_listed(&written, options.list("ignore-annotations"), ctx.root)
        });
        if ignored {
            return;
        }
        for declarator in node
            .children()
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
        {
            let Some(name) = ast::name(&declarator) else {
                continue;
            };
            if is_public && options.matches("public-member-pattern", name.text()) {
                continue;
            }
            out.push(Diagnostic::new(
                &META,
                name.text_range(),
                format!("field `{}` should be private", name.text()),
            ));
        }
    }
}
