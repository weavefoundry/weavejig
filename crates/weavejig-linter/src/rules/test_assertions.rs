//! What tests assert with, and what they pass to it, as PMD has it.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode};

use super::junit::{extends_test_case, has_annotation_of, is_test, is_test_case_method};
use crate::types::Types;
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes};

/// `assert` in a test: it says no more than that it failed, and is not even
/// run without `java -ea`.
pub(crate) struct AssertStatementInTest;

static ASSERT_META: RuleMeta = RuleMeta::new(
    "assert-statement-in-test",
    "a test should use the assertions of its framework rather than `assert`",
)
.pmd("bestpractices", "AssertStatementInTest")
.opt_in();

/// The annotations of what is run around the tests.
const SETUP_ANNOTATIONS: [&str; 18] = [
    "org.junit.Before",
    "org.junit.BeforeClass",
    "org.junit.After",
    "org.junit.AfterClass",
    "org.junit.jupiter.api.BeforeEach",
    "org.junit.jupiter.api.BeforeAll",
    "org.junit.jupiter.api.AfterEach",
    "org.junit.jupiter.api.AfterAll",
    "org.testng.annotations.BeforeClass",
    "org.testng.annotations.BeforeGroups",
    "org.testng.annotations.BeforeMethod",
    "org.testng.annotations.BeforeSuite",
    "org.testng.annotations.BeforeTest",
    "org.testng.annotations.AfterClass",
    "org.testng.annotations.AfterGroups",
    "org.testng.annotations.AfterMethod",
    "org.testng.annotations.AfterSuite",
    "org.testng.annotations.AfterTest",
];

/// Whether a method is a test, or is run before or after the tests.
fn is_run_for_tests(method: &SyntaxNode, root: &SyntaxNode) -> bool {
    is_test(method, root)
        || has_annotation_of(method, root, &SETUP_ANNOTATIONS)
        || matches!(&*ast::name_text(method), "setUp" | "tearDown")
            && is_test_case_method(method, root)
}

impl Rule for AssertStatementInTest {
    fn meta(&self) -> &'static RuleMeta {
        &ASSERT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[ASSERT_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // What a lambda or another class does, the test may never see.
        let method = node
            .ancestors()
            .find(|node| matches!(node.kind(), METHOD_DECL | LAMBDA_EXPR | CLASS_BODY));
        let is_in_test = method
            .is_some_and(|node| node.kind() == METHOD_DECL && is_run_for_tests(&node, ctx.root));
        if is_in_test {
            out.push(Diagnostic::new(
                &ASSERT_META,
                node.text_range(),
                "`assert` says little when it fails, and is off by default; use an assertion method",
            ));
        }
    }
}

/// `assertTrue(a.equals(b))` can only say that something was not true;
/// `assertEquals(a, b)` says what the two were.
pub(crate) struct SimplifiableTestAssertion;

static SIMPLIFIABLE_META: RuleMeta = RuleMeta::new(
    "simplifiable-test-assertion",
    "a test should use the assertion that fits what it checks",
)
.pmd("bestpractices", "SimplifiableTestAssertion")
.opt_in();

/// The classes that have the assertions, and whether these take their
/// message first.
const ASSERTIONS: [(&str, bool); 5] = [
    ("junit.framework.Assert", true),
    ("junit.framework.TestCase", true),
    ("org.junit.Assert", true),
    ("org.junit.jupiter.api.Assertions", false),
    ("org.testng.Assert", false),
];

/// Where the assertions that a file calls come from.
struct Origins<'a> {
    root: &'a SyntaxNode,
    names: Rc<ast::Names>,
    /// The names of the methods the file declares.
    declared: HashSet<String>,
    /// What each written name of a class refers to.
    classes: HashMap<String, Option<(&'static str, bool)>>,
}

impl Origins<'_> {
    fn new(root: &SyntaxNode) -> Origins<'_> {
        let methods = root.descendants().filter(|node| node.kind() == METHOD_DECL);
        Origins {
            root,
            names: ast::names(root),
            declared: methods.map(|method| ast::name_text(&method)).collect(),
            classes: HashMap::new(),
        }
    }

    /// The class that a call of `name` takes the method from, if it is one
    /// of `ASSERTIONS`.
    fn class_of(&mut self, call: &SyntaxNode, name: &str) -> Option<(&'static str, bool)> {
        let root = self.root;
        if let Some(receiver) = ast::receiver(call) {
            if !matches!(receiver.kind(), NAME_EXPR | FIELD_ACCESS) {
                return None;
            }
            let written = ast::compact(&receiver);
            let find = |written: &String| {
                ASSERTIONS
                    .into_iter()
                    .find(|(class, _)| classes::refers_to(root, written, class))
            };
            return *self.classes.entry(written).or_insert_with_key(find);
        }
        if self.declared.contains(name) {
            return None;
        }
        // JUnit 3 tests inherit them.
        let mut enclosing = call.ancestors().filter(|node| node.kind() == CLASS_DECL);
        if enclosing.any(|class| extends_test_case(&class, root)) {
            return Some(ASSERTIONS[1]);
        }
        ASSERTIONS.into_iter().find(|(class, _)| {
            self.names.imports.iter().any(|import| {
                import.is_static
                    && import.qualifier() == *class
                    && import.simple_name().is_none_or(|member| member == name)
            })
        })
    }
}

/// What a call asserts something about, its message left out.
fn asserted(types: &Types, call: &SyntaxNode, message_first: bool) -> Option<Vec<SyntaxNode>> {
    let (name, args) = ast::call(call)?;
    let mut args = ast::arguments(&args);
    let expected = match name.text() {
        "assertTrue" | "assertFalse" => 1,
        "assertEquals" | "assertNotEquals" => 2,
        _ => return None,
    };
    if args.len() == expected + 1 {
        let message = args.remove(if message_first { 0 } else { expected });
        // It may be how much two numbers may differ, too.
        let is_message =
            expected == 1 || message.kind() == LAMBDA_EXPR || types.of(&message).is_string();
        if !is_message {
            return None;
        }
    }
    (args.len() == expected).then_some(args)
}

/// Whether two literals are certain not to be equal.
fn differ(a: &SyntaxNode, b: &SyntaxNode) -> bool {
    let (Some(a), Some(b)) = (ast::literal(a), ast::literal(b)) else {
        return false;
    };
    let (a, b) = (a.text(), b.text());
    let is_plain = |text: &str| {
        text.starts_with('"') && !text.contains('\\')
            || matches!(text, "true" | "false")
            || text.chars().all(|c| c.is_ascii_digit()) && !text.starts_with('0')
    };
    // `1` and `1L`, or `"a"` and `'a'`, are another matter.
    let kind = |text: &str| text.chars().next().map(|c| (c.is_ascii_digit(), c == '"'));
    a != b && is_plain(a) && is_plain(b) && kind(a) == kind(b)
}

/// The assertion for `assertTrue(condition)`, or for `assertFalse` of it.
fn for_condition(types: &Types, condition: &SyntaxNode, holds: bool) -> Option<&'static str> {
    let condition = ast::unparenthesized(condition);
    let either = |yes, no| Some(if holds { yes } else { no });
    let is_equals = |expr: &SyntaxNode| {
        ast::call(expr)
            .is_some_and(|(name, args)| name.text() == "equals" && ast::arguments(&args).len() == 1)
    };
    if is_equals(&condition) {
        return either("assertEquals", "assertNotEquals");
    }
    let operator = ast::operator(&condition);
    match condition.kind() {
        PREFIX_EXPR if operator == "!" => {
            if is_equals(&ast::unparenthesized(&condition.children().next()?)) {
                return either("assertNotEquals", "assertEquals");
            }
            either("assertFalse", "assertTrue")
        }
        BINARY_EXPR if matches!(&*operator, "==" | "!=") => {
            let holds = holds == (operator == "==");
            let either = |yes, no| Some(if holds { yes } else { no });
            let operands: Vec<SyntaxNode> = condition.children().collect();
            if operands.iter().any(Types::is_null) {
                either("assertNull", "assertNotNull")
            } else if operands
                .iter()
                .any(|operand| types.of(operand).is_primitive())
            {
                either("assertEquals", "assertNotEquals")
            } else {
                either("assertSame", "assertNotSame")
            }
        }
        _ => None,
    }
}

/// The assertion for `assertEquals(a, b)`, or for `assertNotEquals`.
fn for_equality(
    types: &Types,
    a: &SyntaxNode,
    b: &SyntaxNode,
    are_equal: bool,
) -> Option<&'static str> {
    if Types::is_null(a) || Types::is_null(b) {
        return Some(if are_equal {
            "assertNull"
        } else {
            "assertNotNull"
        });
    }
    if are_equal && differ(a, b) {
        return Some("fail");
    }
    [(a, b), (b, a)].into_iter().find_map(|(literal, other)| {
        let is_true = ast::is_literal(literal, TRUE_KW);
        if !is_true && !ast::is_literal(literal, FALSE_KW)
            || ast::literal(other).is_some()
            // What is in a `Boolean` may be missing.
            || !types.of(other).is_primitive()
        {
            return None;
        }
        Some(if is_true == are_equal {
            "assertTrue"
        } else {
            "assertFalse"
        })
    })
}

impl Rule for SimplifiableTestAssertion {
    fn meta(&self) -> &'static RuleMeta {
        &SIMPLIFIABLE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        const NAMES: [&str; 4] = [
            "assertTrue",
            "assertEquals",
            "assertFalse",
            "assertNotEquals",
        ];
        for_assertions(ctx, &NAMES, |call, name, class| {
            check_assertion(call, name, class, ctx.types(), out);
        });
    }
}

fn check_assertion(
    node: &SyntaxNode,
    name: &str,
    (class, message_first): (&'static str, bool),
    types: &Types,
    out: &mut Vec<Diagnostic>,
) {
    let holds = matches!(name, "assertTrue" | "assertEquals");
    let better = match asserted(types, node, message_first).as_deref() {
        Some([condition]) => for_condition(types, condition, holds),
        Some([a, b]) => for_equality(types, a, b, holds),
        _ => return,
    };
    // JUnit 3 does not have that one.
    let is_missing = |name: &str| name == "assertNotEquals" && class.starts_with("junit.framework");
    let Some(better) = better.filter(|better| !is_missing(better) && !is_missing(name)) else {
        return;
    };
    let message = if better == "fail" {
        "the two are never equal; use `fail`".to_string()
    } else {
        format!("`{better}` says more when it fails")
    };
    out.push(Diagnostic::new(
        &SIMPLIFIABLE_META,
        node.text_range(),
        message,
    ));
}

/// Goes through the calls of assertion methods in a file: `check` gets the
/// call, the name of the method, and the class it comes from.
fn for_assertions(
    ctx: &Context<'_>,
    names: &[&str],
    mut check: impl FnMut(&SyntaxNode, &str, (&'static str, bool)),
) {
    let mut origins = Origins::new(ctx.root);
    let calls = ctx
        .root
        .descendants()
        .filter(|node| node.kind() == METHOD_CALL);
    for call in calls {
        let Some((name, _)) = ast::call(&call) else {
            continue;
        };
        if names.contains(&name.text())
            && let Some(class) = origins.class_of(&call, name.text())
        {
            check(&call, name.text(), class);
        }
    }
}

/// An assertion without a message says which values were wrong, not what
/// was meant to be right.
pub(crate) struct AssertionsShouldIncludeMessage;

static MESSAGE_META: RuleMeta = RuleMeta::new(
    "unit-test-assertions-should-include-message",
    "test assertions should have a message that says what they check",
)
.pmd("bestpractices", "UnitTestAssertionsShouldIncludeMessage")
.opt_in();

impl Rule for AssertionsShouldIncludeMessage {
    fn meta(&self) -> &'static RuleMeta {
        &MESSAGE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let types = ctx.types();
        // The assertions, with how many arguments they take besides a
        // message.
        const PLAIN: [(&str, usize); 10] = [
            ("fail", 0),
            ("assertTrue", 1),
            ("assertFalse", 1),
            ("assertNull", 1),
            ("assertNotNull", 1),
            ("assertEquals", 2),
            ("assertArrayEquals", 2),
            ("assertSame", 2),
            ("assertNotSame", 2),
            ("assertThat", 2),
        ];
        let names = PLAIN.map(|(name, _)| name);
        for_assertions(ctx, &names, |call, name, (class, message_first)| {
            let args = ast::call(call).map_or_else(Vec::new, |(_, list)| ast::arguments(&list));
            let without_message = PLAIN
                .iter()
                .any(|(plain, count)| *plain == name && *count == args.len());
            // `assertEquals(1.0, x, 0.1)`: how much the two may differ.
            let has_delta = || {
                matches!(name, "assertEquals" | "assertArrayEquals")
                    && matches!(&args[..], [first, _, delta]
                        if types.of(delta).is_numeric()
                            && !(message_first && types.of(first).is_string()))
            };
            if name == "assertThat" && class != "org.junit.Assert" {
                return;
            }
            if without_message || has_delta() {
                out.push(Diagnostic::new(
                    &MESSAGE_META,
                    call.text_range(),
                    format!("`{name}` without a message does not say what went wrong"),
                ));
            }
        });
    }
}

/// `assertEquals(result(), 3)` fails with "expected 7 but was 3", when it
/// is the 7 that is wrong.
pub(crate) struct AssertEqualsArgumentOrder;

static ORDER_META: RuleMeta = RuleMeta::new(
    "assert-equals-argument-order",
    "`assertEquals` should get the expected value as such, not as the actual one",
)
.pmd("errorprone", "AssertEqualsArgumentOrder")
.opt_in();

/// How sure it is that a value is what a test expects, not what it got.
fn constancy(types: &Types, value: &SyntaxNode) -> u8 {
    let is_literal =
        ast::literal(&ast::unparenthesized(value)).is_some_and(|token| token.kind() != NULL_KW);
    if is_literal {
        2
    } else {
        types.is_constant(value).into()
    }
}

/// The expected and the actual value in a call of `assertEquals`.
fn expected_and_actual(
    types: &Types,
    class: &str,
    message_first: bool,
    args: &[SyntaxNode],
) -> Option<(SyntaxNode, SyntaxNode)> {
    let first = match args {
        // Either a message or how much the two may differ is the third.
        [first, _, third] if message_first => {
            if types.of(first).is_string() {
                1
            } else if types.of(third).is_numeric() {
                0
            } else {
                return None;
            }
        }
        [_, _, _, _] if message_first => 1,
        _ => 0,
    };
    let (a, b) = (args.get(first)?.clone(), args.get(first + 1)?.clone());
    Some(match class {
        // Theirs is the other way around.
        "org.testng.Assert" => (b, a),
        _ => (a, b),
    })
}

impl Rule for AssertEqualsArgumentOrder {
    fn meta(&self) -> &'static RuleMeta {
        &ORDER_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let types = ctx.types();
        for_assertions(ctx, &["assertEquals"], |call, _, (class, message_first)| {
            let args = ast::call(call).map_or_else(Vec::new, |(_, list)| ast::arguments(&list));
            let Some((expected, actual)) = expected_and_actual(types, class, message_first, &args)
            else {
                return;
            };
            if constancy(types, &actual) > constancy(types, &expected) {
                out.push(Diagnostic::new(
                    &ORDER_META,
                    call.text_range(),
                    "the expected and the actual value are the wrong way around",
                ));
            }
        });
    }
}
