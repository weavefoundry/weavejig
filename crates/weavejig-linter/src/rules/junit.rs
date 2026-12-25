//! Rules about unit tests: JUnit 3, 4 and Jupiter, and TestNG.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes};

/// The annotations that make a method run as a test.
const TEST_ANNOTATIONS: [&str; 5] = [
    "Test",
    "RepeatedTest",
    "TestFactory",
    "TestTemplate",
    "ParameterizedTest",
];

fn has_test_annotation(method: &SyntaxNode) -> bool {
    classes::annotation_names(method)
        .iter()
        .any(|name| TEST_ANNOTATIONS.contains(&name.as_str()))
}

// --- Test methods without `@Test` ---------------------------------------------

/// `public void testParse()` in a test class, without `@Test`: JUnit 4,
/// JUnit Jupiter and TestNG run only annotated methods, so it is never run.
pub(crate) struct UnitTestShouldUseTestAnnotation;

static USE_TEST_META: RuleMeta = RuleMeta::new(
    "unit-test-should-use-test-annotation",
    "a test method should be annotated as one",
)
.pmd("bestpractices", "UnitTestShouldUseTestAnnotation")
.opt_in()
.options(&[OptionSpec {
    name: "test-class-pattern",
    default: OptionDefault::Regex("Test"),
    help: "a regex that the name of a test class contains",
}]);

impl Rule for UnitTestShouldUseTestAnnotation {
    fn meta(&self) -> &'static RuleMeta {
        &USE_TEST_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if has_test_annotation(node) {
            return;
        }
        let Some(name) = ast::name(node) else {
            return;
        };
        let Some(class) = ast::owner(node) else {
            return;
        };
        let public = ast::has_modifier(node, PUBLIC_KW) || ast::is_interface(&class);
        let test_class = ctx
            .options
            .regex("test-class-pattern")
            .is_some_and(|pattern| pattern.is_match(&ast::name_text(&class)))
            || classes::is_test_case_subclass(&class, ctx.root);
        if !name.text().starts_with("test") || !public || !test_class {
            return;
        }
        out.push(Diagnostic::new(
            &USE_TEST_META,
            name.text_range(),
            format!(
                "`{}` is not annotated as a test, and is not run",
                name.text()
            ),
        ));
    }
}

// --- Detached test cases --------------------------------------------------------

/// `public void checkParse()` in a test class: it has the shape of a test,
/// visible, not static, without parameters, returning nothing, but has no
/// annotation, so it is not run. A helper should be private; a test left
/// out on purpose should say so with `@Disabled` or `@Ignore`.
pub(crate) struct DetachedTestCase;

static DETACHED_META: RuleMeta = RuleMeta::new(
    "detached-test-case",
    "a test class should not have a method shaped like a test that is not one",
)
.pmd("errorprone", "DetachedTestCase")
.opt_in();

impl Rule for DetachedTestCase {
    fn meta(&self) -> &'static RuleMeta {
        &DETACHED_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !ast::annotations(node).is_empty()
            || !ast::params(node).is_empty()
            || ast::has_modifier(node, PRIVATE_KW)
            || ast::has_modifier(node, PROTECTED_KW)
            || ast::has_modifier(node, STATIC_KW)
            || ast::has_modifier(node, ABSTRACT_KW)
            || !ast::declared_type(node).is_some_and(|ty| ast::compact(&ty) == "void")
        {
            return;
        }
        let Some(name) = ast::name(node) else {
            return;
        };
        let Some(class) = ast::owner(node) else {
            return;
        };
        if class.kind() != CLASS_DECL
            || ast::has_modifier(&class, ABSTRACT_KW)
            || !has_test_case(&class, ctx.root)
        {
            return;
        }
        out.push(Diagnostic::new(
            &DETACHED_META,
            name.text_range(),
            format!(
                "`{}` looks like a test but is not annotated as one",
                name.text()
            ),
        ));
    }
}

/// Whether a class has a test: a method annotated as one, or, in a JUnit 3
/// `TestCase`, a public method whose name starts with `test`.
fn has_test_case(class: &SyntaxNode, root: &SyntaxNode) -> bool {
    let junit3 = extends_test_case(class, root);
    ast::members(class).iter().any(|member| {
        member.kind() == METHOD_DECL
            && (has_test_annotation(member)
                || junit3
                    && ast::has_modifier(member, PUBLIC_KW)
                    && ast::name_text(member).starts_with("test"))
    })
}

/// The test annotations of JUnit 4, JUnit Jupiter and TestNG, in full.
const QUALIFIED_TEST_ANNOTATIONS: [&str; 7] = [
    "org.junit.Test",
    "org.junit.jupiter.api.Test",
    "org.junit.jupiter.api.RepeatedTest",
    "org.junit.jupiter.api.TestFactory",
    "org.junit.jupiter.api.TestTemplate",
    "org.junit.jupiter.params.ParameterizedTest",
    "org.testng.annotations.Test",
];

/// Whether a method has a test annotation that the file names as one of
/// the frameworks': in full, or imported by name or with `*`. A `@Test`
/// the file does not import is taken for some other annotation.
fn has_known_test_annotation(method: &SyntaxNode, root: &SyntaxNode) -> bool {
    has_annotation_of(method, root, &QUALIFIED_TEST_ANNOTATIONS)
}

/// Whether a method is a JUnit Jupiter test.
fn is_jupiter_test(method: &SyntaxNode, root: &SyntaxNode) -> bool {
    method.kind() == METHOD_DECL
        && has_annotation_of(method, root, &QUALIFIED_TEST_ANNOTATIONS[1..6])
}

/// Whether a declaration has one of the annotations `known`, written in
/// full or imported by name or with `*`.
pub(super) fn has_annotation_of(node: &SyntaxNode, root: &SyntaxNode, known: &[&str]) -> bool {
    ast::annotations(node).iter().any(|annotation| {
        known
            .iter()
            .any(|qualified| names_annotation(annotation, root, qualified))
    })
}

/// Whether a method is a test: annotated as one, or a JUnit 3 test, public,
/// returning nothing and named `test…` in a concrete class that extends
/// `TestCase`.
pub(super) fn is_test(method: &SyntaxNode, root: &SyntaxNode) -> bool {
    if method.kind() != METHOD_DECL
        || ast::has_modifier(method, STATIC_KW)
        || ast::has_modifier(method, PRIVATE_KW)
    {
        return false;
    }
    has_known_test_annotation(method, root)
        || ast::has_modifier(method, PUBLIC_KW)
            && ast::name_text(method).starts_with("test")
            && ast::declared_type(method).is_some_and(|ty| ast::compact(&ty) == "void")
            && ast::owner(method).is_some_and(|class| {
                !ast::has_modifier(&class, ABSTRACT_KW) && extends_test_case(&class, root)
            })
}

/// The calls in a test that assert: those named `assert…`, `check…` or
/// `verify…`, `fail()`, and those the options name.
fn assertions(method: &SyntaxNode, extra: &[String], in_lambdas: bool) -> Vec<SyntaxNode> {
    let Some(body) = ast::body(method) else {
        return Vec::new();
    };
    body.descendants()
        .filter(|node| node.kind() == METHOD_CALL)
        .filter(|call| {
            // Not those in a class of the test's own, nor, unless asked
            // for, in a lambda.
            let between: Vec<SyntaxNode> =
                call.ancestors().take_while(|node| node != &body).collect();
            let lambdas = between.iter().filter(|n| n.kind() == LAMBDA_EXPR).count();
            between.iter().all(|node| node.kind() != CLASS_BODY)
                && lambdas <= usize::from(in_lambdas)
        })
        .filter(|call| {
            ast::call(call).is_some_and(|(name, _)| {
                let name = name.text();
                name.starts_with("assert")
                    || name == "fail"
                    || name.starts_with("check")
                    || name.starts_with("verify")
                    || extra.iter().any(|e| e == name)
            })
        })
        .collect()
}

const EXTRA_ASSERTS: OptionSpec = OptionSpec {
    name: "extra-assert-method-names",
    default: OptionDefault::List(&[]),
    help: "the names of more methods that assert",
};

// --- Too many assertions --------------------------------------------------------

/// A test with more than `maximum-asserts` assertions checks more than one
/// thing, and is harder to read and to diagnose when it fails.
pub(crate) struct UnitTestContainsTooManyAsserts;

static TOO_MANY_META: RuleMeta = RuleMeta::new(
    "unit-test-contains-too-many-asserts",
    "a test should not make too many assertions",
)
.pmd("bestpractices", "UnitTestContainsTooManyAsserts")
.opt_in()
.options(&[
    OptionSpec {
        name: "maximum-asserts",
        default: OptionDefault::Int(1),
        help: "the most assertions a test may make",
    },
    EXTRA_ASSERTS,
]);

impl Rule for UnitTestContainsTooManyAsserts {
    fn meta(&self) -> &'static RuleMeta {
        &TOO_MANY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_test(node, ctx.root) {
            return;
        }
        let maximum = ctx.options.int("maximum-asserts");
        let count = assertions(node, ctx.options.list("extra-assert-method-names"), false).len();
        let Some(name) = ast::name(node) else {
            return;
        };
        if count as i64 > maximum {
            out.push(Diagnostic::new(
                &TOO_MANY_META,
                name.text_range(),
                format!(
                    "`{}` makes {count} assertions, more than {maximum}",
                    name.text()
                ),
            ));
        }
    }
}

// --- Tests that assert nothing ----------------------------------------------------

/// A test without an assertion passes as long as it does not throw, which
/// may not be what it means to check.
pub(crate) struct UnitTestShouldIncludeAssert;

static INCLUDE_ASSERT_META: RuleMeta = RuleMeta::new(
    "unit-test-should-include-assert",
    "a test should make an assertion",
)
.pmd("bestpractices", "UnitTestShouldIncludeAssert")
.opt_in()
.options(&[EXTRA_ASSERTS]);

impl Rule for UnitTestShouldIncludeAssert {
    fn meta(&self) -> &'static RuleMeta {
        &INCLUDE_ASSERT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_test(node, ctx.root)
            || ast::body(node).is_none()
            || expects_exception(node, ctx.root)
            || !assertions(node, ctx.options.list("extra-assert-method-names"), true).is_empty()
        {
            return;
        }
        let Some(name) = ast::name(node) else {
            return;
        };
        out.push(Diagnostic::new(
            &INCLUDE_ASSERT_META,
            name.text_range(),
            format!("`{}` makes no assertion", name.text()),
        ));
    }
}

/// Whether a test expects an exception, with JUnit 4's
/// `@Test(expected = ...)` or with a JUnit 4 `ExpectedException` rule's
/// `expect`. Jupiter's `@Test` has no `expected`.
fn expects_exception(method: &SyntaxNode, root: &SyntaxNode) -> bool {
    let expected = ast::annotations(method).iter().any(|annotation| {
        names_annotation(annotation, root, "org.junit.Test")
            && annotation
                .descendants()
                .filter(|node| node.kind() == ANNOTATION_PAIR)
                .any(|pair| ast::name(&pair).is_some_and(|name| name.text() == "expected"))
    });
    expected
        || ast::body(method).is_some_and(|body| {
            body.descendants()
                .filter(|node| node.kind() == METHOD_CALL)
                .any(|call| {
                    ast::call(&call).is_some_and(|(name, _)| name.text().starts_with("expect"))
                        && ast::receiver(&call).is_some_and(|receiver| {
                            receiver.kind() == NAME_EXPR
                                && ast::name(&receiver)
                                    .and_then(|name| crate::scope::resolve(&call, name.text()))
                                    .and_then(|declared| declared.ty)
                                    .is_some_and(|ty| {
                                        crate::scope::type_text(&ty).ends_with("ExpectedException")
                                    })
                        })
                })
        })
}

// --- Set-up and tear-down methods that are not run -----------------------------

/// The `@Test` annotations of the frameworks in which `setUp` and
/// `tearDown` are nothing but names.
const TESTS: [&str; 3] = [
    "org.junit.Test",
    "org.junit.jupiter.api.Test",
    "org.testng.annotations.Test",
];

/// Reports a method without parameters named `name`, in a class with tests,
/// that has none of the annotations `known`.
fn check_lifecycle_method(
    node: &SyntaxNode,
    ctx: &Context<'_>,
    name: &str,
    known: &[&str],
    meta: &'static RuleMeta,
    out: &mut Vec<Diagnostic>,
) {
    if ast::name_text(node) != name
        || !ast::params(node).is_empty()
        || has_annotation_of(node, ctx.root, known)
    {
        return;
    }
    let has_tests = ast::owner(node).is_some_and(|class| {
        ast::members(&class).iter().any(|member| {
            member.kind() == METHOD_DECL && has_annotation_of(member, ctx.root, &TESTS)
        })
    });
    if has_tests && let Some(token) = ast::name(node) {
        out.push(Diagnostic::new(
            meta,
            token.text_range(),
            format!("`{name}` has no annotation that makes the test framework run it"),
        ));
    }
}

/// JUnit 3 ran a method because it was called `setUp`. Later frameworks go
/// by its annotation: without `@Before`, `@BeforeEach` or the like it is
/// never called.
pub(crate) struct UnitTestShouldUseBeforeAnnotation;

static USE_BEFORE_META: RuleMeta = RuleMeta::new(
    "unit-test-should-use-before-annotation",
    "a `setUp` method should be annotated to run before the tests",
)
.pmd("bestpractices", "UnitTestShouldUseBeforeAnnotation")
.opt_in();

impl Rule for UnitTestShouldUseBeforeAnnotation {
    fn meta(&self) -> &'static RuleMeta {
        &USE_BEFORE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let known = [
            "org.junit.Before",
            "org.junit.jupiter.api.BeforeEach",
            "org.junit.jupiter.api.BeforeAll",
            "org.testng.annotations.BeforeMethod",
            "org.testng.annotations.BeforeClass",
        ];
        check_lifecycle_method(node, ctx, "setUp", &known, &USE_BEFORE_META, out);
    }
}

/// As `setUp`, `tearDown` is run for its annotation, not for its name.
pub(crate) struct UnitTestShouldUseAfterAnnotation;

static USE_AFTER_META: RuleMeta = RuleMeta::new(
    "unit-test-should-use-after-annotation",
    "a `tearDown` method should be annotated to run after the tests",
)
.pmd("bestpractices", "UnitTestShouldUseAfterAnnotation")
.opt_in();

impl Rule for UnitTestShouldUseAfterAnnotation {
    fn meta(&self) -> &'static RuleMeta {
        &USE_AFTER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let known = [
            "org.junit.After",
            "org.junit.jupiter.api.AfterEach",
            "org.junit.jupiter.api.AfterAll",
            "org.testng.annotations.AfterMethod",
            "org.testng.annotations.AfterClass",
        ];
        check_lifecycle_method(node, ctx, "tearDown", &known, &USE_AFTER_META, out);
    }
}

/// `setup()` in a JUnit 3 `TestCase` is just another method: the one JUnit
/// calls is `setUp()`.
pub(crate) struct JUnitSpelling;

static SPELLING_META: RuleMeta = RuleMeta::new(
    "junit-spelling",
    "JUnit 3's methods are spelled `setUp` and `tearDown`",
)
.pmd("errorprone", "JUnitSpelling")
.opt_in();

impl Rule for JUnitSpelling {
    fn meta(&self) -> &'static RuleMeta {
        &SPELLING_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_test_case_method(node, ctx.root) {
            return;
        }
        let Some(name) = ast::name(node) else {
            return;
        };
        let meant = ["setUp", "tearDown"]
            .into_iter()
            .find(|meant| meant.eq_ignore_ascii_case(name.text()) && *meant != name.text());
        if let Some(meant) = meant {
            out.push(Diagnostic::new(
                &SPELLING_META,
                name.text_range(),
                format!("JUnit calls `{meant}`, not `{}`", name.text()),
            ));
        }
    }
}

/// Whether a method is one without parameters of a concrete JUnit 3
/// `TestCase`.
pub(super) fn is_test_case_method(node: &SyntaxNode, root: &SyntaxNode) -> bool {
    node.kind() == METHOD_DECL
        && ast::params(node).is_empty()
        && ast::owner(node).is_some_and(|class| {
            class.kind() == CLASS_DECL
                && !ast::has_modifier(&class, ABSTRACT_KW)
                && extends_test_case(&class, root)
        })
}

/// JUnit 3 finds a class's own suite in a method `public static Test
/// suite()`. One that is not public, or not static, is passed over.
pub(crate) struct JUnitStaticSuite;

static STATIC_SUITE_META: RuleMeta = RuleMeta::new(
    "junit-static-suite",
    "a JUnit 3 `suite()` method should be public and static",
)
.pmd("errorprone", "JUnitStaticSuite")
.opt_in();

impl Rule for JUnitStaticSuite {
    fn meta(&self) -> &'static RuleMeta {
        &STATIC_SUITE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_test_case_method(node, ctx.root)
            || ast::name_text(node) != "suite"
            || ast::has_modifier(node, PUBLIC_KW) && ast::has_modifier(node, STATIC_KW)
        {
            return;
        }
        if let Some(name) = ast::name(node) {
            out.push(Diagnostic::new(
                &STATIC_SUITE_META,
                name.text_range(),
                "JUnit calls `suite()` only where it is public and static",
            ));
        }
    }
}

// --- Jupiter tests' access --------------------------------------------------------

/// What a Jupiter test, or a class that has Jupiter tests, says of its
/// access: `None` when it is package-private.
fn jupiter_access(node: &SyntaxNode, root: &SyntaxNode) -> Option<weavejig_syntax::SyntaxToken> {
    let subject = match node.kind() {
        METHOD_DECL => is_jupiter_test(node, root),
        CLASS_DECL => is_jupiter_class(node, root),
        _ => false,
    };
    if !subject {
        return None;
    }
    let written = [PUBLIC_KW, PROTECTED_KW, PRIVATE_KW]
        .into_iter()
        .find_map(|kind| ast::modifier(node, kind));
    // A class in an interface is public without saying so.
    written.or_else(|| {
        (node.kind() == CLASS_DECL
            && ast::owner(node).is_some_and(|owner| ast::is_interface(&owner)))
        .then(|| ast::name(node))
        .flatten()
    })
}

/// Whether a class is one JUnit Jupiter runs: a concrete class, top-level,
/// static or `@Nested`, with tests of its own or from a superclass in this
/// file, or with `@Nested` classes that have, or a parameterized class.
fn is_jupiter_class(class: &SyntaxNode, root: &SyntaxNode) -> bool {
    let nested = ast::owner(class).is_some();
    let in_interface = ast::owner(class).is_some_and(|owner| ast::is_interface(&owner));
    !ast::has_modifier(class, ABSTRACT_KW)
        && (!nested
            || in_interface
            || ast::has_modifier(class, STATIC_KW)
            || classes::annotation_names(class)
                .iter()
                .any(|name| name == "Nested"))
        && (classes::annotation_names(class)
            .iter()
            .any(|name| name == "ParameterizedClass")
            || has_jupiter_tests(class, root, 0))
}

/// The simple names of the types a class extends and implements.
fn supertypes(class: &SyntaxNode) -> Vec<String> {
    class
        .children()
        .filter(|clause| matches!(clause.kind(), EXTENDS_CLAUSE | IMPLEMENTS_CLAUSE))
        .flat_map(|clause| clause.children().filter(|ty| ty.kind() == NAMED_TYPE))
        .map(|ty| classes::simple_name(&classes::type_name(&ty)).to_string())
        .collect()
}

/// Whether a class has Jupiter tests, its own or those of a supertype in
/// this file, or has `@Nested` classes.
fn has_jupiter_tests(class: &SyntaxNode, root: &SyntaxNode, depth: usize) -> bool {
    if depth > 8 {
        return false;
    }
    let members = ast::members(class);
    members.iter().any(|member| is_jupiter_test(member, root))
        || members.iter().any(|member| {
            member.kind() == CLASS_DECL
                && classes::annotation_names(member)
                    .iter()
                    .any(|name| name == "Nested")
        })
        || supertypes(class).iter().any(|simple| {
            ast::names(root)
                .types(simple)
                .iter()
                .filter(|node| matches!(node.kind(), CLASS_DECL | INTERFACE_DECL))
                .any(|supertype| has_jupiter_tests(supertype, root, depth + 1))
        })
}

/// JUnit Jupiter runs tests and test classes that are package-private, so
/// they need not be visible further, and should not be.
pub(crate) struct JUnitJupiterTestShouldBePackagePrivate;

static PACKAGE_PRIVATE_META: RuleMeta = RuleMeta::new(
    "junit-jupiter-test-should-be-package-private",
    "a JUnit Jupiter test and its class should be package-private",
)
.pmd("bestpractices", "JUnitJupiterTestShouldBePackagePrivate")
.opt_in();

impl Rule for JUnitJupiterTestShouldBePackagePrivate {
    fn meta(&self) -> &'static RuleMeta {
        &PACKAGE_PRIVATE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL, CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(access) = jupiter_access(node, ctx.root) else {
            return;
        };
        // A private test is the business of the rule that says so.
        if access.kind() == PRIVATE_KW {
            return;
        }
        let Some(name) = ast::name(node) else {
            return;
        };
        out.push(Diagnostic::new(
            &PACKAGE_PRIVATE_META,
            name.text_range(),
            format!(
                "`{}` is {}; JUnit Jupiter needs it package-private only",
                name.text(),
                access.text()
            ),
        ));
    }
}

/// JUnit Jupiter does not run a private test, nor the tests of a private
/// class.
pub(crate) struct JUnitJupiterTestNoPrivateModifier;

static NO_PRIVATE_META: RuleMeta = RuleMeta::new(
    "junit-jupiter-test-no-private-modifier",
    "a JUnit Jupiter test and its class should not be private",
)
.pmd("errorprone", "JUnitJupiterTestNoPrivateModifier")
.opt_in();

impl Rule for JUnitJupiterTestNoPrivateModifier {
    fn meta(&self) -> &'static RuleMeta {
        &NO_PRIVATE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL, CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !jupiter_access(node, ctx.root).is_some_and(|access| access.kind() == PRIVATE_KW) {
            return;
        }
        let Some(name) = ast::name(node) else {
            return;
        };
        out.push(Diagnostic::new(
            &NO_PRIVATE_META,
            name.text_range(),
            format!(
                "`{}` is private, so JUnit Jupiter does not run it",
                name.text()
            ),
        ));
    }
}

// --- Test classes without tests ---------------------------------------------------

/// `class ParserTest` without a test in it: a class named like a test but
/// that is not one misleads, and a test class that has lost its tests
/// checks nothing.
pub(crate) struct TestClassWithoutTestCases;

static WITHOUT_TESTS_META: RuleMeta = RuleMeta::new(
    "test-class-without-test-cases",
    "a class named like a test should have tests",
)
.pmd("errorprone", "TestClassWithoutTestCases")
.opt_in()
.options(&[OptionSpec {
    name: "test-class-pattern",
    default: OptionDefault::Regex(
        r"^(?:.*\.)?Test[^\.]*$|^(?:.*\.)?.*Tests?$|^(?:.*\.)?.*TestCase$",
    ),
    help: "a regex that the name of a class that should have tests matches; empty for none",
}]);

impl Rule for TestClassWithoutTestCases {
    fn meta(&self) -> &'static RuleMeta {
        &WITHOUT_TESTS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::has_modifier(node, ABSTRACT_KW) {
            return;
        }
        let Some(name) = ast::name(node) else {
            return;
        };
        let named_like_test = ctx
            .options
            .regex("test-class-pattern")
            .is_some_and(|pattern| !pattern.as_str().is_empty() && pattern.is_match(name.text()));
        let nested = has_annotation_of(node, ctx.root, &["org.junit.jupiter.api.Nested"]);
        let local = ast::owner(node).is_none()
            && node
                .parent()
                .is_some_and(|parent| parent.kind() != COMPILATION_UNIT);
        let junit3 = extends_test_case(node, ctx.root);
        if local && !nested
            || !(named_like_test || junit3 || nested)
            || has_tests(node, ctx.root, 0)
        {
            return;
        }
        out.push(Diagnostic::new(
            &WITHOUT_TESTS_META,
            name.text_range(),
            format!(
                "`{}` is named like a test class, but has no tests",
                name.text()
            ),
        ));
    }
}

/// Whether a class is a JUnit 3 test class: a top-level class that extends
/// `TestCase`, itself or through superclasses declared in this file, and
/// not a class of that name in this file.
pub(super) fn extends_test_case(class: &SyntaxNode, root: &SyntaxNode) -> bool {
    let top_level = class
        .parent()
        .is_some_and(|parent| parent.kind() == COMPILATION_UNIT);
    top_level && classes::is_test_case_subclass(class, root)
}

/// Whether a class has tests: its own, as `TestClassWithoutTestCases` sees
/// them, `@Nested` classes, or those of a supertype in this file.
fn has_tests(class: &SyntaxNode, root: &SyntaxNode, depth: usize) -> bool {
    if depth > 8 {
        return false;
    }
    let junit3 = extends_test_case(class, root);
    ast::members(class).iter().any(|member| {
        member.kind() == METHOD_DECL
            && (has_known_test_annotation(member, root)
                || junit3
                    && ast::has_modifier(member, PUBLIC_KW)
                    && ast::name_text(member).starts_with("test"))
            || member.kind() == CLASS_DECL
                && has_annotation_of(member, root, &["org.junit.jupiter.api.Nested"])
    }) || supertypes(class).iter().any(|simple| {
        ast::names(root)
            .types(simple)
            .iter()
            .filter(|node| matches!(node.kind(), CLASS_DECL | INTERFACE_DECL))
            .any(|supertype| has_tests(supertype, root, depth + 1))
    })
}

// --- JUnit 3 suites -----------------------------------------------------------------

/// `public static Test suite()`: JUnit 3's way to declare a suite. JUnit 4
/// declares one with `@RunWith(Suite.class)` and `@SuiteClasses`.
pub(crate) struct JUnit4SuitesShouldUseSuiteAnnotation;

static SUITE_META: RuleMeta = RuleMeta::new(
    "junit-suites-should-use-suite-annotation",
    "a test suite should be declared with `@RunWith(Suite.class)`, not a `suite()` method",
)
.pmd("bestpractices", "JUnit4SuitesShouldUseSuiteAnnotation")
.opt_in();

impl Rule for JUnit4SuitesShouldUseSuiteAnnotation {
    fn meta(&self) -> &'static RuleMeta {
        &SUITE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::name_text(node) != "suite"
            || !ast::params(node).is_empty()
            || !ast::declared_type(node).is_some_and(|ty| {
                matches!(
                    classes::type_name(&ty).as_str(),
                    "Test" | "junit.framework.Test"
                )
            })
        {
            return;
        }
        let Some(name) = ast::name(node) else {
            return;
        };
        out.push(Diagnostic::new(
            &SUITE_META,
            name.text_range(),
            "a JUnit 3 `suite()` method; JUnit 4 declares suites with `@RunWith(Suite.class)`"
                .to_string(),
        ));
    }
}

// --- try/fail/catch ---------------------------------------------------------------

/// `try { parse(); fail(); } catch (ParseException e) {}` in a test says
/// with five lines what `@Test(expected = ParseException.class)` or
/// `assertThrows` says with one.
pub(crate) struct JUnitUseExpected;

static EXPECTED_META: RuleMeta = RuleMeta::new(
    "junit-use-expected",
    "a test should expect an exception with `@Test(expected)` or `assertThrows`, not `try` and `fail`",
)
.pmd("bestpractices", "JUnitUseExpected")
.opt_in();

impl Rule for JUnitUseExpected {
    fn meta(&self) -> &'static RuleMeta {
        &EXPECTED_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[TRY_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(method) = node.ancestors().find(|n| n.kind() == METHOD_DECL) else {
            return;
        };
        if !is_test(&method, ctx.root) {
            return;
        }
        let Some(block) = weavejig_syntax::child_node(node, BLOCK) else {
            return;
        };
        let ends_in_fail = ast::statements(&block).last().is_some_and(|last| {
            last.kind() == EXPR_STMT
                && last.children().next().is_some_and(|call| {
                    call.kind() == METHOD_CALL
                        && ast::call(&call).is_some_and(|(name, _)| name.text() == "fail")
                })
        });
        let catches: Vec<SyntaxNode> = node
            .children()
            .filter(|child| child.kind() == CATCH_CLAUSE)
            .collect();
        let empty_catch = !catches.is_empty()
            && catches.iter().all(|clause| {
                weavejig_syntax::child_node(clause, BLOCK)
                    .is_some_and(|body| ast::statements(&body).is_empty())
            });
        if !ends_in_fail || !empty_catch {
            return;
        }
        let Some(keyword) = node.first_token() else {
            return;
        };
        out.push(Diagnostic::new(
            &EXPECTED_META,
            keyword.text_range(),
            "`try`, `fail` and `catch` expect an exception; `assertThrows` or `@Test(expected)` says so"
                .to_string(),
        ));
    }
}

// --- assertTrue(true) ---------------------------------------------------------------

/// `Assertions.assertTrue(true)` asserts nothing, and
/// `Assertions.assertFalse(true)` always fails, which `fail()` says better.
/// An assertion called without its class, through a static import or an
/// inherited method, is not known for one, and is left alone.
pub(crate) struct UnnecessaryBooleanAssertion;

static BOOLEAN_ASSERTION_META: RuleMeta = RuleMeta::new(
    "unnecessary-boolean-assertion",
    "an assertion should not assert a boolean literal",
)
.pmd("errorprone", "UnnecessaryBooleanAssertion")
.opt_in();

impl Rule for UnnecessaryBooleanAssertion {
    fn meta(&self) -> &'static RuleMeta {
        &BOOLEAN_ASSERTION_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, args)) = ast::call(node) else {
            return;
        };
        // Only an assertion called on its class, as `Assertions.assertTrue`,
        // is known for one.
        let on_class = ast::receiver(node).is_some_and(|receiver| {
            matches!(receiver.kind(), NAME_EXPR | FIELD_ACCESS)
                && ast::compact(&receiver)
                    .rsplit('.')
                    .next()
                    .is_some_and(|last| last.starts_with(|c: char| c.is_uppercase()))
        });
        if !on_class || !matches!(name.text(), "assertTrue" | "assertFalse") {
            return;
        }
        let literal = ast::arguments(&args).iter().any(|arg| {
            let arg = ast::unparenthesized(arg);
            ast::is_literal(&arg, TRUE_KW) || ast::is_literal(&arg, FALSE_KW)
        });
        if literal {
            out.push(Diagnostic::new(
                &BOOLEAN_ASSERTION_META,
                node.text_range(),
                format!("`{}` of a boolean literal asserts nothing", name.text()),
            ));
        }
    }
}

// --- Another framework's annotations ------------------------------------------------

/// The annotations of JUnit 4 that JUnit Jupiter does not run.
const FOREIGN_ANNOTATIONS: [(&str, &str); 16] = [
    ("org.junit.Test", "JUnit 4"),
    ("org.junit.Before", "JUnit 4"),
    ("org.junit.After", "JUnit 4"),
    ("org.junit.BeforeClass", "JUnit 4"),
    ("org.junit.AfterClass", "JUnit 4"),
    ("org.testng.annotations.Test", "TestNG"),
    ("org.testng.annotations.AfterClass", "TestNG"),
    ("org.testng.annotations.AfterGroups", "TestNG"),
    ("org.testng.annotations.AfterMethod", "TestNG"),
    ("org.testng.annotations.AfterSuite", "TestNG"),
    ("org.testng.annotations.AfterTest", "TestNG"),
    ("org.testng.annotations.BeforeClass", "TestNG"),
    ("org.testng.annotations.BeforeGroups", "TestNG"),
    ("org.testng.annotations.BeforeMethod", "TestNG"),
    ("org.testng.annotations.BeforeSuite", "TestNG"),
    ("org.testng.annotations.BeforeTest", "TestNG"),
];

/// `@org.junit.Test` in a codebase that runs its tests with JUnit Jupiter:
/// Jupiter does not run what another framework's annotations mark, so the
/// test is skipped without a word.
///
/// The codebase is taken to use JUnit Jupiter, as PMD takes it when it
/// finds no test framework on its class path.
pub(crate) struct WrongTestAnnotation;

static WRONG_ANNOTATION_META: RuleMeta = RuleMeta::new(
    "wrong-test-annotation",
    "a test should use the annotations of the codebase's test framework",
)
.pmd("errorprone", "WrongTestAnnotation")
.opt_in();

impl Rule for WrongTestAnnotation {
    fn meta(&self) -> &'static RuleMeta {
        &WRONG_ANNOTATION_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for annotation in ast::annotations(node) {
            let Some((qualified, framework)) = FOREIGN_ANNOTATIONS
                .iter()
                .find(|(qualified, _)| names_annotation(&annotation, ctx.root, qualified))
            else {
                continue;
            };
            out.push(Diagnostic::new(
                &WRONG_ANNOTATION_META,
                annotation.text_range(),
                format!("`{qualified}` is from {framework}, and JUnit Jupiter does not run it"),
            ));
        }
    }
}

/// Whether an annotation is the one `qualified` names: written so, or by
/// its simple name with an import of it or of its package.
pub(crate) fn names_annotation(
    annotation: &SyntaxNode,
    root: &SyntaxNode,
    qualified: &str,
) -> bool {
    let written = ast::annotation_name(annotation);
    let (package, simple) = qualified.rsplit_once('.').unwrap_or_default();
    written == qualified
        || written == simple
            && ast::imports(root).iter().any(|(_, import)| {
                !import.is_static
                    && if import.is_wildcard {
                        import.name == package
                    } else {
                        import.name == qualified
                    }
            })
}
