//! Finding what a name refers to, within one file.
//!
//! Without the other files of a program there are no types to speak of,
//! but a file does say how its own variables are declared. That is enough
//! for rules that are about, say, variables declared as `String`.

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, TextSize, child_node};

use crate::ast;

/// How a variable is declared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Declared {
    /// The declarator, parameter, resource or pattern that names it.
    pub(crate) node: SyntaxNode,
    /// Its declared type; `None` where there is none to read, as for the
    /// parameter of `x -> x + 1`.
    pub(crate) ty: Option<SyntaxNode>,
    pub(crate) is_field: bool,
}

fn declared(node: &SyntaxNode, is_field: bool) -> Declared {
    let ty = match node.kind() {
        VARIABLE_DECLARATOR => node.parent().and_then(|decl| ast::declared_type(&decl)),
        _ => ast::declared_type(node),
    };
    Declared {
        node: node.clone(),
        ty,
        is_field,
    }
}

fn named(node: &SyntaxNode, name: &str) -> bool {
    ast::name(node).is_some_and(|token| token.text() == name)
}

/// The declarator of `decl` (a local variable or field declaration) that
/// declares `name`.
fn declarator(decl: &SyntaxNode, name: &str) -> Option<SyntaxNode> {
    decl.children()
        .find(|child| child.kind() == VARIABLE_DECLARATOR && named(child, name))
}

/// The field `name` of a type: one declared in its body, or a component of
/// a record. `body_owner` is the type declaration, or the anonymous class
/// or enum constant that has the body.
pub(crate) fn field(body_owner: &SyntaxNode, name: &str) -> Option<Declared> {
    if body_owner.kind() == RECORD_DECL
        && let Some(component) = ast::params(body_owner)
            .into_iter()
            .find(|component| named(component, name))
    {
        return Some(declared(&component, true));
    }
    child_node(body_owner, CLASS_BODY)?
        .children()
        .filter(|member| member.kind() == FIELD_DECL)
        .find_map(|member| declarator(&member, name))
        .map(|declarator| declared(&declarator, true))
}

/// What the simple name `name`, used at `site`, refers to: the nearest
/// local variable or parameter declared before it, or else a field of a
/// class around it. `None` for a name the file does not declare, such as
/// an inherited field.
pub(crate) fn resolve(site: &SyntaxNode, name: &str) -> Option<Declared> {
    let at = site.text_range().start();
    let before = |node: &SyntaxNode| node.text_range().start() < at;
    for scope in site.ancestors().skip(1) {
        let found = match scope.kind() {
            // Statements: the variables declared earlier among them.
            BLOCK | SWITCH_GROUP | SWITCH_RULE => scope
                .children()
                .filter(|child| child.kind() == LOCAL_VAR_DECL && before(child))
                .find_map(|decl| declarator(&decl, name)),
            FOR_STMT | FOREACH_STMT => scope
                .children()
                .filter(|child| child.kind() == LOCAL_VAR_DECL)
                .find_map(|decl| declarator(&decl, name)),
            TRY_STMT => child_node(&scope, RESOURCE_LIST).and_then(|list| {
                list.children().find(|resource| {
                    resource.kind() == RESOURCE && before(resource) && named(resource, name)
                })
            }),
            CATCH_CLAUSE => child_node(&scope, PARAM).filter(|param| named(param, name)),
            LAMBDA_EXPR => scope
                .children()
                .flat_map(|child| match child.kind() {
                    LAMBDA_PARAMS => child.children().collect::<Vec<_>>(),
                    _ => vec![child],
                })
                .find(|param| param.kind() == PARAM && named(param, name)),
            METHOD_DECL | CONSTRUCTOR_DECL => ast::params(&scope)
                .into_iter()
                .find(|param| named(param, name))
                .or_else(|| pattern_variable(&scope, name, at)),
            _ => None,
        };
        if let Some(found) = found {
            return Some(declared(&found, false));
        }
        let has_body = scope.kind().is_type_decl()
            || matches!(scope.kind(), NEW_EXPR | ENUM_CONSTANT)
                && child_node(&scope, CLASS_BODY).is_some();
        if has_body && let Some(found) = field(&scope, name) {
            return Some(found);
        }
    }
    None
}

/// A pattern variable `name` introduced in `method` before `at`. Where a
/// pattern variable is in scope depends on how the code flows; anywhere
/// after the pattern is close enough.
fn pattern_variable(method: &SyntaxNode, name: &str, at: TextSize) -> Option<SyntaxNode> {
    method.descendants().find(|node| {
        node.kind() == TYPE_PATTERN && node.text_range().start() < at && named(node, name)
    })
}

/// Whether a declared type is written as `name`: a simple name, with no
/// package or type arguments. An array of it counts too.
pub(crate) fn is_type_named(ty: &SyntaxNode, name: &str) -> bool {
    match ty.kind() {
        ARRAY_TYPE => ty
            .children()
            .find(|child| ast::is_type(child.kind()))
            .is_some_and(|element| is_type_named(&element, name)),
        NAMED_TYPE => {
            let mut tokens = ast::tokens(ty);
            child_node(ty, TYPE_ARGS).is_none()
                && tokens.next().is_some_and(|token| token.text() == name)
                && tokens.next().is_none()
        }
        _ => false,
    }
}

/// A type as text, without type arguments, annotations or whitespace.
pub(crate) fn type_text(ty: &SyntaxNode) -> String {
    match ty.kind() {
        ARRAY_TYPE => {
            let element = ty
                .children()
                .find(|child| ast::is_type(child.kind()))
                .map(|element| type_text(&element))
                .unwrap_or_default();
            let dims = ast::tokens(ty).filter(|t| t.kind() == L_BRACK).count();
            format!("{element}{}", "[]".repeat(dims))
        }
        NAMED_TYPE => ast::tokens(ty)
            .filter(|token| matches!(token.kind(), IDENT | DOT))
            .map(|token| token.text().to_string())
            .collect(),
        _ => ast::compact(ty),
    }
}

/// The bound of the type parameter `name` in scope at a node:
/// `AccessibleObject` for `<T extends AccessibleObject>`.
pub(crate) fn bound_of(node: &SyntaxNode, name: &str) -> Option<String> {
    node.ancestors()
        .filter_map(|ancestor| child_node(&ancestor, TYPE_PARAMS))
        .flat_map(|params| params.children().collect::<Vec<_>>())
        .find(|param| param.kind() == TYPE_PARAM && ast::name_text(param) == name)
        .and_then(|param| child_node(&param, TYPE_BOUND))
        .and_then(|bound| bound.children().find(|child| ast::is_type(child.kind())))
        .map(|bound| type_text(&bound))
}
