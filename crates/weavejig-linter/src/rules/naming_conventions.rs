//! PMD's naming conventions. Where Checkstyle has a check for each kind of
//! name, PMD has a rule for each kind of declaration, with a pattern for
//! every variety of it: one rule for fields, with patterns for constants,
//! final fields, static fields and the rest.
//!
//! A pattern must match the whole name, so the defaults are anchored.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, child_token};

use crate::ast;
use crate::classes;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

const PASCAL: &str = "^[A-Z][a-zA-Z0-9]*$";
const CAMEL: &str = "^[a-z][a-zA-Z0-9]*$";
const UPPER: &str = "^[A-Z][A-Z_0-9]*$";

const fn pattern(name: &'static str, default: &'static str, help: &'static str) -> OptionSpec {
    OptionSpec {
        name,
        default: OptionDefault::Regex(default),
        help,
    }
}

/// Reports `name` unless it matches the pattern option `option`.
fn check(
    meta: &'static RuleMeta,
    ctx: &Context<'_>,
    out: &mut Vec<Diagnostic>,
    name: &SyntaxToken,
    what: &str,
    option: &str,
) {
    if ctx.options.matches(option, name.text()) {
        return;
    }
    out.push(Diagnostic::new(
        meta,
        name.text_range(),
        format!(
            "{what} name `{}` should match `{}`",
            name.text(),
            ctx.options.regex(option).map_or("", |regex| regex.as_str())
        ),
    ));
}

// --- Types --------------------------------------------------------------------

/// Names of classes, interfaces, enums, records and annotation types, with
/// a pattern for each, and for utility classes and test classes.
pub(crate) struct ClassNamingConventions;

static CLASS_OPTIONS: [OptionSpec; 7] = [
    pattern(
        "class-pattern",
        PASCAL,
        "what a concrete class's name must match",
    ),
    pattern(
        "abstract-class-pattern",
        PASCAL,
        "what an abstract class's name must match",
    ),
    pattern(
        "interface-pattern",
        PASCAL,
        "what an interface's name must match",
    ),
    pattern("enum-pattern", PASCAL, "what an enum's name must match"),
    pattern(
        "annotation-pattern",
        PASCAL,
        "what an annotation type's name must match",
    ),
    pattern(
        "utility-class-pattern",
        PASCAL,
        "what the name of a class with only static members must match",
    ),
    pattern(
        "test-class-pattern",
        "^(Test|IT).*$|^[A-Z][a-zA-Z0-9]*(Test|Tests|TestCase|IT|ITCase)$",
        "what a test class's name must match",
    ),
];
static CLASS_META: RuleMeta = RuleMeta::new(
    "class-naming-conventions",
    "types should be named in Pascal case, and test classes as tests",
)
.pmd("codestyle", "ClassNamingConventions")
.opt_in()
.options(&CLASS_OPTIONS);

impl Rule for ClassNamingConventions {
    fn meta(&self) -> &'static RuleMeta {
        &CLASS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let (what, option) = match node.kind() {
            INTERFACE_DECL => ("interface", "interface-pattern"),
            ENUM_DECL => ("enum", "enum-pattern"),
            ANNOTATION_TYPE_DECL => ("annotation", "annotation-pattern"),
            RECORD_DECL => ("record", "class-pattern"),
            CLASS_DECL if ast::has_modifier(node, ABSTRACT_KW) => {
                ("abstract class", "abstract-class-pattern")
            }
            CLASS_DECL if classes::is_test_class(node) => ("test class", "test-class-pattern"),
            CLASS_DECL if classes::is_utility_class(node) => {
                ("utility class", "utility-class-pattern")
            }
            CLASS_DECL => ("class", "class-pattern"),
            _ => return,
        };
        if let Some(name) = ast::name(node) {
            check(&CLASS_META, ctx, out, &name, what, option);
        }
    }
}

// --- Fields -------------------------------------------------------------------

/// Names of fields and enum constants: constants in capitals, the rest in
/// camel case.
pub(crate) struct FieldNamingConventions;

static FIELD_OPTIONS: [OptionSpec; 7] = [
    pattern(
        "public-constant-pattern",
        UPPER,
        "what a public constant's name must match",
    ),
    pattern(
        "constant-pattern",
        UPPER,
        "what the name of a `static final` field that is not public must match",
    ),
    pattern(
        "enum-constant-pattern",
        UPPER,
        "what an enum constant's name must match",
    ),
    pattern(
        "final-field-pattern",
        CAMEL,
        "what the name of a final field that is not static must match",
    ),
    pattern(
        "static-field-pattern",
        CAMEL,
        "what the name of a static field that is not final must match",
    ),
    pattern(
        "default-field-pattern",
        CAMEL,
        "what any other field's name must match",
    ),
    OptionSpec {
        name: "exclusions",
        default: OptionDefault::List(&["serialVersionUID", "serialPersistentFields"]),
        help: "names of fields that are not checked",
    },
];
static FIELD_META: RuleMeta = RuleMeta::new(
    "field-naming-conventions",
    "constants should be named in capitals, and other fields in camel case",
)
.pmd("codestyle", "FieldNamingConventions")
.opt_in()
.options(&FIELD_OPTIONS);

impl Rule for FieldNamingConventions {
    fn meta(&self) -> &'static RuleMeta {
        &FIELD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        match node.kind() {
            ENUM_CONSTANT => {
                if let Some(name) = ast::name(node) {
                    check(
                        &FIELD_META,
                        ctx,
                        out,
                        &name,
                        "enum constant",
                        "enum-constant-pattern",
                    );
                }
            }
            FIELD_DECL => {
                let interface = ast::owner(node).is_some_and(|owner| ast::is_interface(&owner));
                let is_static = interface || ast::has_modifier(node, STATIC_KW);
                let is_final = interface || ast::has_modifier(node, FINAL_KW);
                let is_public = interface || ast::has_modifier(node, PUBLIC_KW);
                let (what, option) = match (is_static, is_final) {
                    (true, true) if is_public => ("public constant", "public-constant-pattern"),
                    (true, true) => ("constant", "constant-pattern"),
                    (false, true) => ("final field", "final-field-pattern"),
                    (true, false) => ("static field", "static-field-pattern"),
                    (false, false) => ("field", "default-field-pattern"),
                };
                let excluded = ctx.options.list("exclusions");
                for declarator in node
                    .children()
                    .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                {
                    let Some(name) = ast::name(&declarator) else {
                        continue;
                    };
                    if excluded.iter().any(|excluded| excluded == name.text()) {
                        continue;
                    }
                    check(&FIELD_META, ctx, out, &name, what, option);
                }
            }
            _ => {}
        }
    }
}

// --- Parameters ---------------------------------------------------------------

/// Names of the parameters of methods, constructors and lambdas.
pub(crate) struct FormalParameterNamingConventions;

static PARAMETER_OPTIONS: [OptionSpec; 4] = [
    pattern(
        "method-parameter-pattern",
        CAMEL,
        "what a parameter's name must match",
    ),
    pattern(
        "final-method-parameter-pattern",
        CAMEL,
        "what a final parameter's name must match",
    ),
    pattern(
        "lambda-parameter-pattern",
        CAMEL,
        "what the name of a lambda parameter without a type must match",
    ),
    pattern(
        "explicit-lambda-parameter-pattern",
        CAMEL,
        "what the name of a lambda parameter with a type must match",
    ),
];
static PARAMETER_META: RuleMeta = RuleMeta::new(
    "formal-parameter-naming-conventions",
    "parameters of methods and lambdas should be named in camel case",
)
.pmd("codestyle", "FormalParameterNamingConventions")
.opt_in()
.options(&PARAMETER_OPTIONS);

impl Rule for FormalParameterNamingConventions {
    fn meta(&self) -> &'static RuleMeta {
        &PARAMETER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[PARAM]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if child_token(node, THIS_KW).is_some() {
            return;
        }
        let Some(parent) = node.parent() else {
            return;
        };
        let (what, option) = match parent.kind() {
            LAMBDA_EXPR | LAMBDA_PARAMS => {
                // `var` is not a type of the parameter's own.
                if ast::declared_type(node).is_some_and(|ty| ast::compact(&ty) != "var") {
                    (
                        "explicitly typed lambda parameter",
                        "explicit-lambda-parameter-pattern",
                    )
                } else {
                    ("lambda parameter", "lambda-parameter-pattern")
                }
            }
            PARAM_LIST
                if parent.parent().is_some_and(|owner| {
                    matches!(owner.kind(), METHOD_DECL | CONSTRUCTOR_DECL)
                }) =>
            {
                if ast::has_modifier(node, FINAL_KW) {
                    ("final parameter", "final-method-parameter-pattern")
                } else {
                    ("parameter", "method-parameter-pattern")
                }
            }
            _ => return,
        };
        // An unnamed parameter has no name to judge.
        if let Some(name) = ast::name(node).filter(|name| name.text() != "_") {
            check(&PARAMETER_META, ctx, out, &name, what, option);
        }
    }
}

// --- Local variables ----------------------------------------------------------

/// Names of local variables and of the parameters of `catch` clauses.
pub(crate) struct LocalVariableNamingConventions;

static LOCAL_OPTIONS: [OptionSpec; 3] = [
    pattern(
        "local-var-pattern",
        CAMEL,
        "what a local variable's name must match",
    ),
    pattern(
        "final-var-pattern",
        CAMEL,
        "what a final local variable's name must match",
    ),
    pattern(
        "catch-parameter-pattern",
        CAMEL,
        "what the name of a `catch` clause's parameter must match",
    ),
];
static LOCAL_META: RuleMeta = RuleMeta::new(
    "local-variable-naming-conventions",
    "local variables should be named in camel case",
)
.pmd("codestyle", "LocalVariableNamingConventions")
.opt_in()
.options(&LOCAL_OPTIONS);

impl Rule for LocalVariableNamingConventions {
    fn meta(&self) -> &'static RuleMeta {
        &LOCAL_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let by_finality = |declaration: &SyntaxNode| {
            if ast::has_modifier(declaration, FINAL_KW) {
                ("final local variable", "final-var-pattern")
            } else {
                ("local variable", "local-var-pattern")
            }
        };
        let (names, (what, option)): (Vec<SyntaxToken>, _) = match node.kind() {
            // The variable of a `for (x : xs)` loop is not checked, nor is
            // a resource of a `try`.
            LOCAL_VAR_DECL
                if node
                    .parent()
                    .is_none_or(|parent| parent.kind() != FOREACH_STMT) =>
            {
                (
                    node.children()
                        .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                        .filter_map(|declarator| ast::name(&declarator))
                        .collect(),
                    by_finality(node),
                )
            }
            PARAM
                if node
                    .parent()
                    .is_some_and(|parent| parent.kind() == CATCH_CLAUSE) =>
            {
                (
                    ast::name(node).into_iter().collect(),
                    ("catch parameter", "catch-parameter-pattern"),
                )
            }
            _ => return,
        };
        for name in names.iter().filter(|name| name.text() != "_") {
            check(&LOCAL_META, ctx, out, name, what, option);
        }
    }
}

// --- Type parameters ----------------------------------------------------------

/// Names of the type parameters of generic types and methods.
pub(crate) struct TypeParameterNamingConventions;

static TYPE_PARAMETER_OPTIONS: [OptionSpec; 1] = [pattern(
    "type-parameter-name-pattern",
    "^[A-Z]$",
    "what a type parameter's name must match",
)];
static TYPE_PARAMETER_META: RuleMeta = RuleMeta::new(
    "type-parameter-naming-conventions",
    "type parameters should be named with one capital letter",
)
.pmd("codestyle", "TypeParameterNamingConventions")
.opt_in()
.options(&TYPE_PARAMETER_OPTIONS);

impl Rule for TypeParameterNamingConventions {
    fn meta(&self) -> &'static RuleMeta {
        &TYPE_PARAMETER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[TYPE_PARAM]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if let Some(name) = ast::name(node) {
            check(
                &TYPE_PARAMETER_META,
                ctx,
                out,
                &name,
                "type parameter",
                "type-parameter-name-pattern",
            );
        }
    }
}

// --- Methods ------------------------------------------------------------------

/// Names of methods, annotation elements included, with a pattern for
/// static and native methods and for the tests of each JUnit. A method
/// that overrides another is not named by its author, and is let be.
///
/// `method-name` is Checkstyle's version.
pub(crate) struct MethodNamingConventions;

static METHOD_OPTIONS: [OptionSpec; 6] = [
    pattern(
        "method-pattern",
        CAMEL,
        "what an instance method's name must match",
    ),
    pattern(
        "static-pattern",
        CAMEL,
        "what a static method's name must match",
    ),
    pattern(
        "native-pattern",
        CAMEL,
        "what a native method's name must match",
    ),
    pattern(
        "test-case-pattern",
        "^test[A-Z0-9][a-zA-Z0-9]*$",
        "what the name of a JUnit 3 test, `test...` in a `TestCase`, must match",
    ),
    pattern(
        "junit-test-pattern",
        CAMEL,
        "what the name of a JUnit 4 test must match",
    ),
    pattern(
        "jupiter-test-pattern",
        CAMEL,
        "what the name of a JUnit Jupiter test must match",
    ),
];
static METHOD_META: RuleMeta = RuleMeta::new(
    "method-naming-conventions",
    "methods should be named in camel case, and JUnit 3 tests `test...`",
)
.pmd("codestyle", "MethodNamingConventions")
.opt_in()
.options(&METHOD_OPTIONS);

/// The annotations that make a method a JUnit Jupiter test.
const JUPITER_TESTS: [&str; 5] = [
    "org.junit.jupiter.api.Test",
    "org.junit.jupiter.api.RepeatedTest",
    "org.junit.jupiter.api.TestFactory",
    "org.junit.jupiter.api.TestTemplate",
    "org.junit.jupiter.params.ParameterizedTest",
];

impl Rule for MethodNamingConventions {
    fn meta(&self) -> &'static RuleMeta {
        &METHOD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::has_annotation(node, "Override") {
            return;
        }
        let Some(name) = ast::name(node) else {
            return;
        };
        let annotated = |qualified: &str| {
            ast::annotations(node)
                .iter()
                .any(|annotation| super::junit::names_annotation(annotation, ctx.root, qualified))
        };
        let is_static = ast::has_modifier(node, STATIC_KW);
        let test_case = !is_static
            && ast::has_modifier(node, PUBLIC_KW)
            && name.text().starts_with("test")
            && ast::owner(node).is_some_and(|owner| {
                owner.kind() == CLASS_DECL && classes::is_test_case_subclass(&owner, ctx.root)
            });
        let (what, option) = if ast::has_modifier(node, NATIVE_KW) {
            ("native method", "native-pattern")
        } else if is_static {
            ("static method", "static-pattern")
        } else if JUPITER_TESTS.iter().any(|qualified| annotated(qualified)) {
            ("JUnit Jupiter test", "jupiter-test-pattern")
        } else if annotated("org.junit.Test") {
            ("JUnit 4 test", "junit-test-pattern")
        } else if test_case {
            ("JUnit 3 test", "test-case-pattern")
        } else {
            ("method", "method-pattern")
        };
        check(&METHOD_META, ctx, out, &name, what, option);
    }
}
