//! What kind of class a class is, as far as one file can tell: a utility
//! class, a test class. PMD's rules draw these lines, and the rules that
//! mirror them draw them the same way.

use std::collections::HashSet;

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, child_node};

use crate::ast;

/// The simple name of a type as written: `Test` for `org.junit.Test`.
pub(crate) fn simple_name(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

/// The simple names of the annotations of a declaration.
pub(crate) fn annotation_names(node: &SyntaxNode) -> Vec<String> {
    ast::annotations(node)
        .iter()
        .map(|annotation| simple_name(&ast::annotation_name(annotation)).to_string())
        .collect()
}

/// The annotations that make a method a test, in JUnit 4, JUnit Jupiter
/// and TestNG.
const TEST_ANNOTATIONS: [&str; 5] = [
    "Test",
    "ParameterizedTest",
    "RepeatedTest",
    "TestFactory",
    "TestTemplate",
];

/// Whether a method is annotated as a test.
pub(crate) fn is_test_method(method: &SyntaxNode) -> bool {
    method.kind() == METHOD_DECL
        && annotation_names(method)
            .iter()
            .any(|name| TEST_ANNOTATIONS.contains(&name.as_str()))
}

/// The type a class extends, as written, without type arguments.
pub(crate) fn superclass(class: &SyntaxNode) -> Option<String> {
    let clause = child_node(class, EXTENDS_CLAUSE)?;
    let ty = ast::declared_type(&clause)?;
    Some(
        ast::tokens(&ty)
            .map(|token| token.text().to_string())
            .collect(),
    )
}

/// Whether a class has a method annotated as a test, or a class nested in
/// it as JUnit Jupiter nests tests, with `@Nested`, has.
fn has_test_method(class: &SyntaxNode) -> bool {
    ast::members(class).iter().any(|member| {
        is_test_method(member)
            || (member.kind() == CLASS_DECL
                && ast::has_annotation(member, "Nested")
                && has_test_method(member))
    })
}

/// Whether a class is a test class: a top-level class that extends JUnit
/// 3's `TestCase`, itself or through superclasses in the file, or has a
/// method annotated as a test, in itself or in a `@Nested` class.
pub(crate) fn is_test_class(class: &SyntaxNode) -> bool {
    class.kind() == CLASS_DECL
        && class
            .parent()
            .is_some_and(|parent| parent.kind() == COMPILATION_UNIT)
        && (class
            .ancestors()
            .last()
            .is_some_and(|root| is_test_case_subclass(class, &root))
            || has_test_method(class))
}

/// Whether a class, top-level or nested, extends JUnit 3's `TestCase`,
/// itself or through superclasses declared in the file `root`. A class of
/// that name declared in the file is not JUnit's.
pub(crate) fn is_test_case_subclass(class: &SyntaxNode, root: &SyntaxNode) -> bool {
    // A qualified name is that of a class from elsewhere.
    let in_file = |class: &SyntaxNode| -> Vec<String> {
        superclass(class)
            .into_iter()
            .filter(|name| class.kind() == CLASS_DECL && !name.contains('.'))
            .collect()
    };
    let is_junit = |class: &SyntaxNode| match superclass(class).as_deref() {
        Some("junit.framework.TestCase") => true,
        Some("TestCase") => !ast::names(root)
            .types("TestCase")
            .iter()
            .any(|declared| declared.kind() == CLASS_DECL),
        _ => false,
    };
    lineage(class, root, in_file)
        .iter()
        .any(|class| class.kind() == CLASS_DECL && is_junit(class))
}

/// The names of the types a type declaration, an anonymous class or an
/// enum constant with a body extends or implements, as written, without
/// type arguments.
pub(crate) fn supertypes(ty: &SyntaxNode) -> Vec<String> {
    match ty.kind() {
        NEW_EXPR => instantiated(ty).iter().map(type_name).collect(),
        ENUM_CONSTANT => ast::owner(ty).iter().map(ast::name_text).collect(),
        _ => ty
            .children()
            .filter(|child| matches!(child.kind(), EXTENDS_CLAUSE | IMPLEMENTS_CLAUSE))
            .flat_map(|clause| clause.children())
            .filter(|child| child.kind() == NAMED_TYPE)
            .map(|ty| type_name(&ty))
            .collect(),
    }
}

/// A type, and what the file `root` declares of the types above it, nearest
/// first: those that `above` names, those that it names for them, and so
/// on. A name stands for every type of the file that has it, wherever that
/// is. Generated code can have hundreds of classes called `Builder` that
/// extend a `Builder` from elsewhere, so each name is followed only once.
pub(crate) fn lineage(
    ty: &SyntaxNode,
    root: &SyntaxNode,
    above: impl Fn(&SyntaxNode) -> Vec<String>,
) -> Vec<SyntaxNode> {
    let names = ast::names(root);
    let mut followed = HashSet::new();
    let mut found = vec![ty.clone()];
    let mut next = 0;
    while let Some(current) = found.get(next) {
        next += 1;
        for name in above(current) {
            let simple = simple_name(&name).to_string();
            let declared = names.types(&simple);
            if followed.insert(simple) {
                found.extend(declared.iter().filter(|other| *other != ty).cloned());
            }
        }
    }
    found
}

/// `public static void main(String[] args)`, or with varargs.
pub(crate) fn is_main_method(method: &SyntaxNode) -> bool {
    method.kind() == METHOD_DECL
        && ast::name_text(method) == "main"
        && ast::has_modifier(method, STATIC_KW)
        && ast::has_modifier(method, PUBLIC_KW)
        && ast::declared_type(method).is_some_and(|ty| ast::compact(&ty) == "void")
        && matches!(ast::params(method).as_slice(), [param]
            if matches!(ast::compact(param).as_str(), text
                if text.contains("String[]") || text.contains("String...")))
}

/// Whether a class is a utility class, as PMD's naming rule has it: a
/// concrete class without a supertype, whose fields, methods, nested
/// classes and initializers are all static, with at least one of them not
/// private, and without a `main` method.
pub(crate) fn is_utility_class(class: &SyntaxNode) -> bool {
    if class.kind() != CLASS_DECL
        || ast::has_modifier(class, ABSTRACT_KW)
        || child_node(class, EXTENDS_CLAUSE).is_some()
        || child_node(class, IMPLEMENTS_CLAUSE).is_some()
    {
        return false;
    }
    let mut has_visible = false;
    for member in ast::members(class) {
        match member.kind() {
            FIELD_DECL | METHOD_DECL | INITIALIZER_BLOCK | CLASS_DECL => {
                if !ast::has_modifier(&member, STATIC_KW) || is_main_method(&member) {
                    return false;
                }
                has_visible |=
                    member.kind() != INITIALIZER_BLOCK && !ast::has_modifier(&member, PRIVATE_KW);
            }
            // Nested interfaces, enums and records are static as they are.
            INTERFACE_DECL | ENUM_DECL | RECORD_DECL | ANNOTATION_TYPE_DECL => {
                has_visible |= !ast::has_modifier(&member, PRIVATE_KW);
            }
            _ => {}
        }
    }
    has_visible
}

/// The name of a type as written, without type arguments or annotations:
/// `java.util.List` for `java.util.List<String>`.
pub(crate) fn type_name(ty: &SyntaxNode) -> String {
    ast::tokens(ty)
        .filter(|token| matches!(token.kind(), IDENT | DOT))
        .map(|token| token.text().to_string())
        .collect()
}

/// Whether a type is written as the class `qualified` names: by its simple
/// name, which is how an import or `java.lang` makes it known, or in full.
pub(crate) fn is_type(ty: &SyntaxNode, qualified: &str) -> bool {
    if ty.kind() != NAMED_TYPE {
        return false;
    }
    let name = type_name(ty);
    name == qualified || name == simple_name(qualified)
}

/// The class a `new` expression instantiates.
pub(crate) fn instantiated(new: &SyntaxNode) -> Option<SyntaxNode> {
    (new.kind() == NEW_EXPR)
        .then(|| ast::declared_type(new))
        .flatten()
}

/// Whether a type written as `written` (without type arguments) is the
/// class `qualified`, going by the file's imports: written in full, or by
/// its simple name where an import, or `java.lang`, brings that name in.
/// A name imported from elsewhere, or declared in the file, is another
/// class.
pub(crate) fn refers_to(root: &SyntaxNode, written: &str, qualified: &str) -> bool {
    if written == qualified {
        return true;
    }
    let Some((package, simple)) = qualified.rsplit_once('.') else {
        return false;
    };
    if written != simple {
        return false;
    }
    let names = ast::names(root);
    let mut on_demand = package == "java.lang";
    for import in &names.imports {
        if import.is_static {
            continue;
        }
        if import.is_wildcard {
            on_demand |= import.name == package;
        } else if import.simple_name() == Some(simple) {
            return import.name == qualified;
        }
    }
    on_demand && names.types(simple).is_empty()
}

/// Whether a declared type is the class `qualified`, as [`refers_to`] tells.
pub(crate) fn type_refers_to(ty: &SyntaxNode, qualified: &str) -> bool {
    let root = ty.ancestors().last().unwrap_or_else(|| ty.clone());
    refers_to(&root, &crate::scope::type_text(ty), qualified)
}
