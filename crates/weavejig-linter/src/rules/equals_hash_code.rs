use weavejig_syntax::{SyntaxKind::*, SyntaxNode, child_node, child_token, first_token};

use super::jdk_usage::{is_a, supertypes};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, scope};

/// Equal objects must have equal hash codes, so a class that overrides
/// `equals` or `hashCode` must override both.
///
/// `override-both-equals-and-hashcode` is PMD's version, which also counts
/// an abstract method as overriding and leaves comparable classes alone.
pub(crate) struct EqualsHashCode;

static META: RuleMeta = RuleMeta::new(
    "equals-hash-code",
    "classes that override `equals` or `hashCode` should override both",
)
.checkstyle("EqualsHashCode");

/// `equals-hash-code` as PMD draws the line: an abstract `equals` or
/// `hashCode` counts as declaring it, which forces subclasses to supply the
/// other, and a class that implements `Comparable`, in its own declaration
/// or through a superclass declared in the same file, is not looked at.
pub(crate) struct OverrideBothEqualsAndHashcode;

static PMD_META: RuleMeta = RuleMeta::new(
    "override-both-equals-and-hashcode",
    "classes that declare `equals` or `hashCode` should declare both",
)
.pmd("errorprone", "OverrideBothEqualsAndHashcode")
.opt_in();

/// A method that defines what it does: one with a body, or a native one.
/// With `abstract_counts`, an abstract method too.
fn is_declared(method: &SyntaxNode, name: &str, abstract_counts: bool) -> bool {
    method.kind() == METHOD_DECL
        && ast::name_text(method) == name
        && (ast::body(method).is_some()
            || ast::has_modifier(method, NATIVE_KW)
            || (abstract_counts && ast::has_modifier(method, ABSTRACT_KW)))
}

/// `equals(Object o)`, where `Object` may be qualified. Whatever its
/// visibility, it is the method collections call.
fn is_equals_declared(method: &SyntaxNode, abstract_counts: bool) -> bool {
    if !is_declared(method, "equals", abstract_counts) || ast::has_modifier(method, STATIC_KW) {
        return false;
    }
    match ast::params(method).as_slice() {
        [param] => is_object(param),
        _ => false,
    }
}

/// Whether the parameter's type is `Object`, as opposed to an array of them.
pub(crate) fn is_object(param: &SyntaxNode) -> bool {
    ast::declared_type(param).is_some_and(|ty| {
        let text = ast::compact(&ty);
        text == "Object" || text == "java.lang.Object"
    }) && child_token(param, L_BRACK).is_none()
}

fn is_hash_code(method: &SyntaxNode, abstract_counts: bool) -> bool {
    is_declared(method, "hashCode", abstract_counts) && ast::params(method).is_empty()
}

/// Reports a class body that has one of `equals` and `hashCode` and not
/// the other: as Checkstyle does, from the first token of the method,
/// annotations included, to its name; as PMD does, at the name.
fn check_body(
    meta: &'static RuleMeta,
    body: &SyntaxNode,
    abstract_counts: bool,
    out: &mut Vec<Diagnostic>,
) {
    let members: Vec<SyntaxNode> = body.children().collect();
    let equals = members
        .iter()
        .find(|member| is_equals_declared(member, abstract_counts));
    let hash_code = members
        .iter()
        .find(|member| is_hash_code(member, abstract_counts));
    let (method, message) = match (equals, hash_code) {
        (Some(equals), None) => (equals, "`equals` is overridden without `hashCode`"),
        (None, Some(hash_code)) => (hash_code, "`hashCode` is overridden without `equals`"),
        _ => return,
    };
    let Some(name) = ast::name(method) else {
        return;
    };
    let range = if abstract_counts {
        name.text_range()
    } else {
        first_token(method).map_or(name.text_range(), |first| {
            first.text_range().cover(name.text_range())
        })
    };
    out.push(Diagnostic::new(meta, range, message));
}

impl Rule for EqualsHashCode {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if node.kind() == CLASS_BODY {
            check_body(&META, node, false, out);
        }
    }
}

/// Whether a class implements `Comparable`, itself or through superclasses
/// declared in the same file. `seen` guards against a cycle of `extends`.
fn is_comparable(class: &SyntaxNode, root: &SyntaxNode, seen: usize) -> bool {
    if seen > 16 {
        return false;
    }
    let implements = child_node(class, IMPLEMENTS_CLAUSE).is_some_and(|clause| {
        clause
            .children()
            .any(|ty| classes::is_type(&ty, "java.lang.Comparable"))
    });
    if implements {
        return true;
    }
    let Some(superclass) = classes::superclass(class) else {
        return false;
    };
    let superclass = superclass.split('<').next().unwrap_or_default();
    let superclass = classes::simple_name(superclass);
    root.descendants()
        .filter(|node| node.kind() == CLASS_DECL && ast::name_text(node) == superclass)
        .any(|declared| is_comparable(&declared, root, seen + 1))
}

impl Rule for OverrideBothEqualsAndHashcode {
    fn meta(&self) -> &'static RuleMeta {
        &PMD_META
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if node.kind() != CLASS_BODY {
            return;
        }
        if node
            .parent()
            .is_some_and(|owner| owner.kind() == CLASS_DECL && is_comparable(&owner, ctx.root, 0))
        {
            return;
        }
        check_body(&PMD_META, node, true, out);
    }
}

/// A class ordered by `compareTo` goes into sorted sets and maps, which
/// take two objects for the same when `compareTo` says so; everything else
/// asks `equals` and `hashCode`. A class that defines the one should define
/// the others, so that the answers agree. A record's own `equals` and
/// `hashCode` will do.
pub(crate) struct OverrideBothEqualsAndHashCodeOnComparable;

static COMPARABLE_META: RuleMeta = RuleMeta::new(
    "override-both-equals-and-hash-code-on-comparable",
    "a class with a `compareTo` should override `equals` and `hashCode`",
)
.pmd("errorprone", "OverrideBothEqualsAndHashCodeOnComparable")
.opt_in();

/// `Comparable`, and the interfaces of the JDK that extend it.
const COMPARABLES: [&str; 6] = [
    "java.lang.Comparable",
    "java.lang.ProcessHandle",
    "java.nio.file.Path",
    "java.util.concurrent.Delayed",
    "java.util.concurrent.RunnableScheduledFuture",
    "java.util.concurrent.ScheduledFuture",
];

impl Rule for OverrideBothEqualsAndHashCodeOnComparable {
    fn meta(&self) -> &'static RuleMeta {
        &COMPARABLE_META
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !matches!(node.kind(), CLASS_DECL | RECORD_DECL | NEW_EXPR) {
            return;
        }
        let members = ast::members(node);
        let Some(compare_to) = members.iter().find(|member| {
            member.kind() == METHOD_DECL
                && ast::name_text(member) == "compareTo"
                && ast::params(member).len() == 1
        }) else {
            return;
        };
        let supertypes = match classes::instantiated(node) {
            Some(ty) => vec![scope::type_text(&ty)],
            None => supertypes(node),
        };
        if !supertypes
            .iter()
            .any(|supertype| is_a(ctx, supertype, &[&COMPARABLES]))
        {
            return;
        }
        let equals = members
            .iter()
            .find(|member| is_equals_declared(member, true));
        let hash_code = members.iter().find(|member| is_hash_code(member, true));
        let (method, message) = match (equals, hash_code) {
            (None, None) if node.kind() != RECORD_DECL => (
                compare_to,
                "a class with a `compareTo` should override `equals` and `hashCode`",
            ),
            (Some(equals), None) => (
                equals,
                "a class with a `compareTo` that overrides `equals` should override `hashCode`",
            ),
            (None, Some(hash_code)) => (
                hash_code,
                "a class with a `compareTo` that overrides `hashCode` should override `equals`",
            ),
            _ => return,
        };
        if let Some(name) = ast::name(method) {
            out.push(Diagnostic::new(
                &COMPARABLE_META,
                name.text_range(),
                message,
            ));
        }
    }
}
