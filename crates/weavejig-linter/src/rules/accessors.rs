//! Private members that other classes of the file use, as PMD has it.

use std::collections::HashSet;

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, TextRange, child_node};

use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes};

/// A private field or method that another class of the file uses.
///
/// Up to Java 10 a nested class could not get at them by itself: the
/// compiler wrote a method for it to call.
pub(crate) struct AccessorMethodGeneration;

static METHOD_META: RuleMeta = RuleMeta::new(
    "accessor-method-generation",
    "a member that another class of the file uses should not be private (Java 10 and older)",
)
.pmd("bestpractices", "AccessorMethodGeneration")
.old_java();

/// A private constructor that another class of the file calls: up to Java
/// 10, the compiler had to write another for it, and a class to tell the
/// two apart.
pub(crate) struct AccessorClassGeneration;

static CLASS_META: RuleMeta = RuleMeta::new(
    "accessor-class-generation",
    "a constructor that another class of the file calls should not be private (Java 10 and older)",
)
.pmd("bestpractices", "AccessorClassGeneration")
.old_java();

/// The body of the class that something is part of.
fn class_body(node: &SyntaxNode) -> Option<SyntaxNode> {
    node.ancestors()
        .skip(1)
        .find(|ancestor| ancestor.kind() == CLASS_BODY)
}

/// Whether a field is a constant, whose value the compiler writes where it
/// is used.
fn is_constant(field: &SyntaxNode, variable: &SyntaxNode) -> bool {
    let is_plain = ast::declared_type(field)
        .is_some_and(|ty| ty.kind() == PRIMITIVE_TYPE || ast::compact(&ty) == "String");
    let value = variable.children().last();
    is_plain
        && ast::has_modifier(field, STATIC_KW)
        && ast::has_modifier(field, FINAL_KW)
        && value.is_some_and(|value| {
            value.descendants().all(|node| {
                !matches!(
                    node.kind(),
                    METHOD_CALL | NEW_EXPR | ARRAY_ACCESS | SWITCH_EXPR | ASSIGN_EXPR
                )
            })
        })
}

/// The private members of a file, fields and methods or `constructors`,
/// that a class other than their own uses.
fn used_elsewhere(ctx: &Context<'_>, constructors: bool) -> Vec<SyntaxNode> {
    let is_private = |member: &SyntaxNode| ast::has_modifier(member, PRIVATE_KW);
    let mut names: HashSet<String> = HashSet::new();
    for member in ctx.root.descendants().filter(is_private) {
        match member.kind() {
            FIELD_DECL if !constructors => names.extend(
                member
                    .children()
                    .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                    .map(|variable| ast::name_text(&variable)),
            ),
            METHOD_DECL if !constructors => {
                names.insert(ast::name_text(&member));
            }
            CONSTRUCTOR_DECL if constructors => {
                names.insert(ast::name_text(&member));
            }
            _ => {}
        }
    }
    if names.is_empty() {
        return Vec::new();
    }
    let types = ctx.types();
    let used = |node: &SyntaxNode| -> Option<SyntaxNode> {
        match node.kind() {
            NAME_EXPR | FIELD_ACCESS if !constructors => {
                let name = ast::tokens(node).filter(|token| token.kind() == IDENT);
                if !names.contains(name.last()?.text()) {
                    return None;
                }
                types.referenced(node)?.node
            }
            METHOD_CALL => {
                // `super(…)` and `this(…)` call constructors.
                let called = ast::call(node);
                let is_candidate = match &called {
                    Some((name, _)) => !constructors && names.contains(name.text()),
                    None => constructors,
                };
                let found = is_candidate.then(|| types.resolve(node, true))??;
                found.method.node
            }
            NEW_EXPR if constructors => {
                let ty = classes::type_name(&child_node(node, NAMED_TYPE)?);
                if !names.contains(classes::simple_name(&ty)) {
                    return None;
                }
                types.resolve(node, true)?.method.node
            }
            _ => None,
        }
    };
    let mut seen: HashSet<TextRange> = HashSet::new();
    let mut found = Vec::new();
    for node in ctx.root.descendants() {
        let Some(member) = used(&node) else {
            continue;
        };
        let declaration = match member.kind() {
            VARIABLE_DECLARATOR => member.parent(),
            // Only an enum itself can make its constants.
            CONSTRUCTOR_DECL
                if ast::owner(&member).is_none_or(|class| class.kind() == ENUM_DECL) =>
            {
                None
            }
            METHOD_DECL | CONSTRUCTOR_DECL => Some(member.clone()),
            _ => None,
        };
        let is_accessed = declaration.is_some_and(|declaration| {
            is_private(&declaration)
                && class_body(&declaration) != class_body(&node)
                && !(declaration.kind() == FIELD_DECL && is_constant(&declaration, &member))
        });
        if is_accessed && seen.insert(member.text_range()) {
            found.push(member);
        }
    }
    found.sort_by_key(|member| member.text_range().start());
    found
}

impl Rule for AccessorMethodGeneration {
    fn meta(&self) -> &'static RuleMeta {
        &METHOD_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for member in used_elsewhere(ctx, false) {
            if let Some(name) = ast::name(&member) {
                out.push(Diagnostic::new(
                    &METHOD_META,
                    name.text_range(),
                    format!(
                        "another class uses `{}`; without `private`, no accessor has to be generated",
                        name.text()
                    ),
                ));
            }
        }
    }
}

impl Rule for AccessorClassGeneration {
    fn meta(&self) -> &'static RuleMeta {
        &CLASS_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for constructor in used_elsewhere(ctx, true) {
            // The compact constructor of a record is as visible as it is.
            if child_node(&constructor, PARAM_LIST).is_none() {
                continue;
            }
            if let Some(name) = ast::name(&constructor) {
                out.push(Diagnostic::new(
                    &CLASS_META,
                    name.text_range(),
                    "another class calls this constructor; without `private`, no accessor has to be generated",
                ));
            }
        }
    }
}
