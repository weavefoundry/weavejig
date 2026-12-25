//! What can be serialized.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode};

use super::unused::is_suppressed;
use crate::types::{Type, Types};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// An object can be written to a stream only if all that it holds can be.
/// The first field that cannot makes `writeObject` throw.
pub(crate) struct NonSerializableClass;

static META: RuleMeta = RuleMeta::new(
    "non-serializable-class",
    "the fields of a serializable class should be serializable, or `transient`",
)
.pmd("errorprone", "NonSerializableClass")
.opt_in();

const SERIALIZABLE: &str = "java.io.Serializable";

/// Whether what a field of this type holds is certain not to be
/// serializable. Most interfaces and abstract classes say nothing about
/// it: that depends on what implements them.
fn is_not_serializable(types: &Types, ty: &Type) -> bool {
    if !matches!(ty, Type::Class(..)) || ty.is_class("java.lang.Object") {
        return false;
    }
    let is_collection = types.is_a(ty, "java.util.Collection") || types.is_a(ty, "java.util.Map");
    if is_collection && ty.args().iter().any(|arg| is_not_serializable(types, arg)) {
        return true;
    }
    !types.is_abstract(ty) && types.is_known_throughout(ty) && !types.is_a(ty, SERIALIZABLE)
}

/// Whether a class sees to its serialization itself, both ways.
fn serializes_itself(class: &SyntaxNode) -> bool {
    let members = ast::members(class);
    let declares = |name: &str, params: usize| {
        members.iter().any(|member| {
            member.kind() == METHOD_DECL
                && ast::name_text(member) == name
                && ast::params(member).len() == params
        })
    };
    declares("writeObject", 1) && declares("readObject", 1)
        || declares("writeReplace", 0) && declares("readResolve", 0)
}

impl Rule for NonSerializableClass {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        // `new` for the anonymous classes.
        &[CLASS_DECL, ENUM_DECL, NEW_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let fields = ast::members(node).into_iter().filter(|member| {
            member.kind() == FIELD_DECL
                && !ast::has_modifier(member, STATIC_KW)
                && !ast::has_modifier(member, TRANSIENT_KW)
        });
        let fields: Vec<SyntaxNode> = fields.collect();
        let types = ctx.types();
        if fields.is_empty()
            || !types.is_a(&types.declared_by(node), SERIALIZABLE)
            || types.is_a(&types.declared_by(node), "java.io.Externalizable")
            || serializes_itself(node)
        {
            return;
        }
        for field in fields {
            let variables = field
                .children()
                .filter(|child| child.kind() == VARIABLE_DECLARATOR);
            for variable in variables {
                let ty = types.variable_type(&variable);
                if is_not_serializable(types, &ty)
                    && !is_suppressed(&field, "serial")
                    && let Some(name) = ast::name(&variable)
                {
                    out.push(Diagnostic::new(
                        &META,
                        name.text_range(),
                        format!("`{}` cannot be serialized: it is a `{ty}`", name.text()),
                    ));
                }
            }
        }
    }
}
