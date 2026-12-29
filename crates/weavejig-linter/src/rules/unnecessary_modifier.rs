use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, child_node};

use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// A modifier that says what the place of a declaration already says: the
/// members of an interface are public, its fields constants; a nested
/// interface, enum or record is static; a private method, or a method of a
/// final class, cannot be overridden whether or not it is `final`.
///
/// `redundant-modifier` is Checkstyle's version, which draws the line
/// elsewhere: it also reports, for one, the `public` of a constructor of a
/// class that is not public. This one follows PMD.
pub(crate) struct UnnecessaryModifier;

static META: RuleMeta = RuleMeta::new(
    "unnecessary-modifier",
    "modifiers that the place of a declaration implies should be left out",
)
.pmd("codestyle", "UnnecessaryModifier")
.opt_in();

/// The modifiers among `kinds` that `node` has, in the order written.
fn present(node: &SyntaxNode, kinds: &[SyntaxKind]) -> Vec<SyntaxToken> {
    ast::modifiers(node)
        .map(|modifiers| {
            ast::tokens(&modifiers)
                .filter(|token| kinds.contains(&token.kind()))
                .collect()
        })
        .unwrap_or_default()
}

/// What a declaration is called in a message.
fn kind_name(node: &SyntaxNode) -> &'static str {
    match node.kind() {
        METHOD_DECL => "method",
        CONSTRUCTOR_DECL => "constructor",
        FIELD_DECL => "field",
        CLASS_DECL => "class",
        INTERFACE_DECL => "interface",
        ENUM_DECL => "enum",
        RECORD_DECL => "record",
        ANNOTATION_TYPE_DECL => "annotation type",
        _ => "resource",
    }
}

/// The name of a declaration; of a field, that of its first variable.
fn declared_name(node: &SyntaxNode) -> Option<SyntaxToken> {
    match node.kind() {
        FIELD_DECL => child_node(node, VARIABLE_DECLARATOR).and_then(|d| ast::name(&d)),
        _ => ast::name(node),
    }
}

/// Whether methods declared directly in `owner` cannot be overridden: it
/// is a final class, a record, an enum none of whose constants has a body,
/// or the body of an anonymous class or of an enum constant.
fn is_closed(owner: &SyntaxNode) -> Option<&'static str> {
    match owner.kind() {
        CLASS_DECL if ast::has_modifier(owner, FINAL_KW) => Some("its class is final"),
        RECORD_DECL => Some("a record is final"),
        // An enum is final unless one of its constants has a body.
        ENUM_DECL
            if !ast::members(owner).iter().any(|member| {
                member.kind() == ENUM_CONSTANT && child_node(member, CLASS_BODY).is_some()
            }) =>
        {
            Some("an enum whose constants have no bodies is final")
        }
        NEW_EXPR | ENUM_CONSTANT => Some("an anonymous class cannot be extended"),
        _ => None,
    }
}

impl Rule for UnnecessaryModifier {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let owner = ast::owner(node);
        let in_interface = owner.as_ref().is_some_and(ast::is_interface);
        let why_owned: String;
        let (found, why): (Vec<SyntaxToken>, &str) = match node.kind() {
            METHOD_DECL if in_interface => (
                present(node, &[PUBLIC_KW, ABSTRACT_KW]),
                "methods of an interface are public, and abstract unless they have a body",
            ),
            FIELD_DECL if in_interface => (
                present(node, &[PUBLIC_KW, STATIC_KW, FINAL_KW]),
                "fields of an interface are public constants",
            ),
            CLASS_DECL | INTERFACE_DECL | ENUM_DECL | RECORD_DECL | ANNOTATION_TYPE_DECL => {
                let mut kinds = Vec::new();
                let mut reasons = Vec::new();
                // PMD leaves `public` alone on a record or annotation type
                // in an interface.
                if in_interface && matches!(node.kind(), CLASS_DECL | INTERFACE_DECL | ENUM_DECL) {
                    kinds.extend([PUBLIC_KW, STATIC_KW]);
                    reasons.push("types nested in an interface are public and static");
                } else if node.kind() != CLASS_DECL && owner.is_some() {
                    kinds.push(STATIC_KW);
                    reasons
                        .push("nested interfaces, enums, records and annotation types are static");
                }
                if matches!(node.kind(), INTERFACE_DECL | ANNOTATION_TYPE_DECL) {
                    kinds.push(ABSTRACT_KW);
                    reasons.push("interfaces are abstract");
                }
                if node.kind() == RECORD_DECL {
                    kinds.push(FINAL_KW);
                    reasons.push("records are final");
                }
                let found = present(node, &kinds);
                // Only the reasons for what is there.
                let reasons: Vec<&str> = reasons
                    .into_iter()
                    .filter(|reason| {
                        found.iter().any(|token| match token.kind() {
                            PUBLIC_KW | STATIC_KW => reason.contains("static"),
                            ABSTRACT_KW => reason.contains("abstract"),
                            _ => reason.contains("final"),
                        })
                    })
                    .collect();
                why_owned = reasons.join("; ");
                (found, why_owned.as_str())
            }
            CONSTRUCTOR_DECL if owner.as_ref().is_some_and(|o| o.kind() == ENUM_DECL) => (
                present(node, &[PRIVATE_KW]),
                "the constructors of an enum are private",
            ),
            METHOD_DECL => {
                // `@SafeVarargs` is only allowed on a method that says it
                // is final.
                if ast::has_annotation(node, "SafeVarargs") {
                    return;
                }
                let why = if ast::has_modifier(node, PRIVATE_KW) {
                    Some("a private method cannot be overridden")
                } else {
                    ast::enclosing_type(node).as_ref().and_then(is_closed)
                };
                match why {
                    Some(why) => (present(node, &[FINAL_KW]), why),
                    None => return,
                }
            }
            RESOURCE => (
                present(node, &[FINAL_KW]),
                "the resources of a `try` are final",
            ),
            _ => return,
        };
        let (Some(first), Some(name)) = (found.first(), declared_name(node)) else {
            return;
        };
        let listed: Vec<String> = found
            .iter()
            .map(|token| format!("`{}`", token.text()))
            .collect();
        out.push(Diagnostic::new(
            &META,
            TextRange::new(first.text_range().start(), name.text_range().end()),
            format!(
                "{} on {} `{}` {} nothing: {why}",
                listed.join(" and "),
                kind_name(node),
                name.text(),
                if found.len() == 1 { "adds" } else { "add" },
            ),
        ));
    }
}
