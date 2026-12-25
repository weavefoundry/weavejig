//! Code that says what would be so without it: a class that extends
//! `Object`, a method that only calls the one it overrides.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node, first_token};

use super::jdk_usage::{declared_here, supertypes};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, scope};

/// Every class extends `Object`; saying so adds nothing.
pub(crate) struct ExtendsObject;

static EXTENDS_OBJECT_META: RuleMeta = RuleMeta::new(
    "extends-object",
    "a class need not say that it extends `Object`",
)
.pmd("codestyle", "ExtendsObject")
.opt_in();

impl Rule for ExtendsObject {
    fn meta(&self) -> &'static RuleMeta {
        &EXTENDS_OBJECT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let extended =
            child_node(node, EXTENDS_CLAUSE).and_then(|clause| ast::declared_type(&clause));
        if let Some(ty) = extended
            && matches!(
                scope::type_text(&ty).as_str(),
                "Object" | "java.lang.Object"
            )
            && let Some(token) = first_token(&ty)
        {
            out.push(Diagnostic::new(
                &EXTENDS_OBJECT_META,
                token.text_range(),
                "every class extends `Object`: leave `extends Object` out",
            ));
        }
    }
}

/// A `for` with only a condition is a `while` with more punctuation.
pub(crate) struct ForLoopShouldBeWhileLoop;

static FOR_LOOP_SHOULD_BE_WHILE_LOOP_META: RuleMeta = RuleMeta::new(
    "for-loop-should-be-while-loop",
    "a `for` loop with only a condition should be a `while` loop",
)
.pmd("codestyle", "ForLoopShouldBeWhileLoop")
.opt_in();

impl Rule for ForLoopShouldBeWhileLoop {
    fn meta(&self) -> &'static RuleMeta {
        &FOR_LOOP_SHOULD_BE_WHILE_LOOP_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FOR_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // What stands between the parentheses, by the `;` before it.
        let mut section = 0;
        let mut parts = [0; 3];
        for element in node.children_with_tokens() {
            match element.as_token().map(|token| token.kind()) {
                Some(SEMI) => section += 1,
                Some(R_PAREN) => break,
                Some(_) => {}
                None if section < 3 => parts[section] += 1,
                None => {}
            }
        }
        if parts == [0, 1, 0]
            && let Some(token) = first_token(node)
        {
            out.push(Diagnostic::new(
                &FOR_LOOP_SHOULD_BE_WHILE_LOOP_META,
                token.text_range(),
                "this loop has only a condition: write it as `while`",
            ));
        }
    }
}

/// `new Integer(i).toString()` makes an object to throw away. The wrapper
/// classes have a static `toString` that takes the number.
pub(crate) struct UnnecessaryConversionTemporary;

static UNNECESSARY_CONVERSION_TEMPORARY_META: RuleMeta = RuleMeta::new(
    "unnecessary-conversion-temporary",
    "a number should be made a string without a wrapper object in between",
)
.pmd("errorprone", "UnnecessaryConversionTemporary")
.opt_in();

impl Rule for UnnecessaryConversionTemporary {
    fn meta(&self) -> &'static RuleMeta {
        &UNNECESSARY_CONVERSION_TEMPORARY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let is_to_string = ast::call(node).is_some_and(|(name, arguments)| {
            name.text() == "toString" && ast::arguments(&arguments).is_empty()
        });
        if !is_to_string {
            return;
        }
        let wrapper = ast::receiver(node)
            .map(|receiver| ast::unparenthesized(&receiver))
            .and_then(|receiver| classes::instantiated(&receiver))
            .map(|ty| scope::type_text(&ty))
            .map(|ty| ty.strip_prefix("java.lang.").unwrap_or(&ty).to_string())
            .filter(|ty| {
                matches!(
                    ty.as_str(),
                    "Byte" | "Short" | "Integer" | "Long" | "Float" | "Double"
                )
            });
        if let Some(wrapper) = wrapper
            && let Some(token) = first_token(node)
        {
            out.push(Diagnostic::new(
                &UNNECESSARY_CONVERSION_TEMPORARY_META,
                token.text_range(),
                format!("use `{wrapper}.toString(…)` rather than make a `{wrapper}` to ask"),
            ));
        }
    }
}

/// A method that does nothing but call the method it overrides, with the
/// arguments it was given, is the method it overrides.
pub(crate) struct UselessOverridingMethod;

static USELESS_OVERRIDING_METHOD_META: RuleMeta = RuleMeta::new(
    "useless-overriding-method",
    "a method should do more than call the method it overrides",
)
.pmd("design", "UselessOverridingMethod")
.opt_in();

/// How visible a member is: 0 for `private`, up to 3 for `public`.
fn visibility(member: &SyntaxNode) -> u8 {
    if ast::has_modifier(member, PUBLIC_KW) {
        3
    } else if ast::has_modifier(member, PROTECTED_KW) {
        2
    } else if ast::has_modifier(member, PRIVATE_KW) {
        0
    } else {
        1
    }
}

/// Classes of the JDK that code extends or holds, for when a file brings
/// one in with `import java.util.*`, or without an import at all.
const JDK_CLASSES: &[&str] = &[
    "java.io.BufferedInputStream",
    "java.io.BufferedOutputStream",
    "java.io.BufferedReader",
    "java.io.BufferedWriter",
    "java.io.ByteArrayInputStream",
    "java.io.ByteArrayOutputStream",
    "java.io.FilterInputStream",
    "java.io.FilterOutputStream",
    "java.io.FilterReader",
    "java.io.FilterWriter",
    "java.io.IOException",
    "java.io.InputStream",
    "java.io.ObjectInputStream",
    "java.io.ObjectOutputStream",
    "java.io.OutputStream",
    "java.io.PrintStream",
    "java.io.PrintWriter",
    "java.io.Reader",
    "java.io.Writer",
    "java.lang.Boolean",
    "java.lang.Byte",
    "java.lang.CharSequence",
    "java.lang.Character",
    "java.lang.Class",
    "java.lang.ClassLoader",
    "java.lang.Double",
    "java.lang.Error",
    "java.lang.Exception",
    "java.lang.Float",
    "java.lang.IllegalArgumentException",
    "java.lang.IllegalStateException",
    "java.lang.InheritableThreadLocal",
    "java.lang.Integer",
    "java.lang.Long",
    "java.lang.Number",
    "java.lang.Object",
    "java.lang.Short",
    "java.lang.String",
    "java.lang.StringBuffer",
    "java.lang.StringBuilder",
    "java.lang.RuntimeException",
    "java.lang.Thread",
    "java.lang.ThreadLocal",
    "java.lang.Throwable",
    "java.lang.UnsupportedOperationException",
    "java.util.AbstractCollection",
    "java.util.AbstractList",
    "java.util.AbstractMap",
    "java.util.AbstractQueue",
    "java.util.AbstractSet",
    "java.util.ArrayDeque",
    "java.util.ArrayList",
    "java.util.HashMap",
    "java.util.HashSet",
    "java.util.Hashtable",
    "java.util.LinkedHashMap",
    "java.util.LinkedHashSet",
    "java.util.LinkedList",
    "java.util.Properties",
    "java.util.TimerTask",
    "java.util.TreeMap",
    "java.util.TreeSet",
    "java.util.Vector",
];

/// Packages under `javax` that come with the JDK.
const JDK_JAVAX: &[&str] = &[
    "javax.crypto.",
    "javax.management.",
    "javax.naming.",
    "javax.net.",
    "javax.security.",
    "javax.sql.",
    "javax.swing.",
    "javax.xml.",
];

/// Whether a name written in full is of a class or package of the JDK.
pub(super) fn is_jdk_name(name: &str) -> bool {
    name.starts_with("java.") || JDK_JAVAX.iter().any(|package| name.starts_with(package))
}

/// Whether a class written as `written` is one of the JDK's, which PMD
/// knows the methods of without being shown the code.
pub(super) fn is_jdk_class(ctx: &Context<'_>, written: &str) -> bool {
    let in_jdk = is_jdk_name;
    if written.contains('.') {
        return in_jdk(written);
    }
    let imported = ast::imports(ctx.root)
        .into_iter()
        .map(|(_, import)| import)
        .find(|import| !import.is_static && import.simple_name() == Some(written));
    match imported {
        Some(import) => in_jdk(&import.name),
        None => JDK_CLASSES
            .iter()
            .any(|qualified| classes::refers_to(ctx.root, written, qualified)),
    }
}

/// What PMD knows of the method that `method`, declared in `owner`,
/// overrides, having only this file and the JDK to go by.
enum Overridden {
    /// A method of a class of this file, with this visibility.
    Here(u8),
    /// A method of a class of the JDK.
    Jdk,
    /// One of the methods every object has.
    OfObject,
    /// Nothing: the class it is in is not one PMD has seen.
    Unknown,
}

fn overridden(ctx: &Context<'_>, owner: &SyntaxNode, method: &SyntaxNode) -> Overridden {
    let name = ast::name_text(method);
    let params = ast::params(method);
    let of_object = match name.as_str() {
        "toString" | "hashCode" => params.is_empty(),
        "equals" => {
            params.len() == 1
                && ast::declared_type(&params[0]).is_some_and(|ty| {
                    matches!(
                        scope::type_text(&ty).as_str(),
                        "Object" | "java.lang.Object"
                    )
                })
        }
        _ => false,
    };
    let fallback = if of_object {
        Overridden::OfObject
    } else {
        Overridden::Unknown
    };
    // The class above: what a class extends, or an anonymous one is made
    // from.
    let mut above = match owner.kind() {
        CLASS_DECL => classes::superclass(owner),
        NEW_EXPR => classes::instantiated(owner).map(|ty| scope::type_text(&ty)),
        _ => None,
    };
    for _ in 0..8 {
        let Some(written) = above else {
            return fallback;
        };
        let Some(class) = declared_here(ctx, &written) else {
            return if is_jdk_class(ctx, &written) {
                Overridden::Jdk
            } else {
                fallback
            };
        };
        let found = ast::members(class).into_iter().find(|member| {
            member.kind() == METHOD_DECL
                && ast::name_text(member) == name
                && ast::params(member).len() == params.len()
        });
        if let Some(found) = found {
            return Overridden::Here(visibility(&found));
        }
        above = match class.kind() {
            CLASS_DECL => supertypes(class)
                .into_iter()
                .next()
                .filter(|_| child_node(class, EXTENDS_CLAUSE).is_some()),
            _ => None,
        };
    }
    fallback
}

impl Rule for UselessOverridingMethod {
    fn meta(&self) -> &'static RuleMeta {
        &USELESS_OVERRIDING_METHOD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if child_node(node, TYPE_PARAMS).is_some() {
            return;
        }
        // A method made `final` or `synchronized` has a reason to be
        // there, and so has one with an annotation of its own.
        let changes_something = [ABSTRACT_KW, FINAL_KW, NATIVE_KW, SYNCHRONIZED_KW, STATIC_KW]
            .into_iter()
            .any(|modifier| ast::has_modifier(node, modifier))
            || ast::annotations(node).iter().any(|annotation| {
                !matches!(
                    ast::annotation_name(annotation).as_str(),
                    "Override"
                        | "java.lang.Override"
                        | "SuppressWarnings"
                        | "java.lang.SuppressWarnings"
                )
            });
        let name = ast::name_text(node);
        if changes_something || matches!(name.as_str(), "clone" | "finalize") {
            return;
        }
        let Some(statement) = ast::body(node).and_then(|body| {
            let mut statements = body.children();
            let only = statements.next()?;
            statements.next().is_none().then_some(only)
        }) else {
            return;
        };
        let call = match statement.kind() {
            EXPR_STMT | RETURN_STMT => statement.children().next(),
            _ => None,
        }
        .map(|value| match statement.kind() {
            RETURN_STMT => ast::unparenthesized(&value),
            _ => value,
        });
        let Some(call) = call else {
            return;
        };
        let params = ast::params(node);
        let passes_on = ast::call(&call).is_some_and(|(called, arguments)| {
            let arguments = ast::arguments(&arguments);
            called.text() == name
                && child_node(&call, TYPE_ARGS).is_none()
                && ast::receiver(&call).is_some_and(|receiver| {
                    receiver.kind() == SUPER_EXPR && receiver.children().next().is_none()
                })
                && arguments.len() == params.len()
                && arguments.iter().zip(&params).all(|(argument, param)| {
                    let argument = ast::unparenthesized(argument);
                    argument.kind() == NAME_EXPR
                        && ast::name_text(&argument) == ast::name_text(param)
                })
        });
        if !passes_on {
            return;
        }
        let Some(owner) = ast::enclosing_type(node) else {
            return;
        };
        // A method that makes the one above it more visible, or a
        // `protected` one of another package visible in this one, is not
        // useless.
        let own = visibility(node);
        let useless = match overridden(ctx, &owner, node) {
            Overridden::Here(theirs) => theirs == own,
            Overridden::Jdk | Overridden::OfObject => own == 3,
            Overridden::Unknown => false,
        };
        if useless && let Some(token) = ast::name(node) {
            out.push(Diagnostic::new(
                &USELESS_OVERRIDING_METHOD_META,
                token.text_range(),
                format!("`{name}` only calls the method it overrides: leave it out"),
            ));
        }
    }
}

/// If both branches do the same, either the condition is of no use or one
/// of the branches was meant to be different.
pub(crate) struct IdenticalConditionalBranches;

static IDENTICAL_META: RuleMeta = RuleMeta::new(
    "identical-conditional-branches",
    "the branches of an `if` or `?:` should not be the same",
)
.pmd("errorprone", "IdenticalConditionalBranches")
.opt_in();

/// The words of a branch, without the braces of any blocks around it and
/// without empty statements.
fn words(branch: &SyntaxNode) -> Box<dyn Iterator<Item = String>> {
    match branch.kind() {
        BLOCK => Box::new(branch.children().flat_map(|statement| words(&statement))),
        EMPTY_STMT => Box::new(std::iter::empty()),
        _ => Box::new(
            branch
                .descendants_with_tokens()
                .filter_map(|element| element.into_token())
                .filter(|token| !token.kind().is_trivia())
                .map(|token| token.text().to_string()),
        ),
    }
}

impl Rule for IdenticalConditionalBranches {
    fn meta(&self) -> &'static RuleMeta {
        &IDENTICAL_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[IF_STMT, CONDITIONAL_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let mut branches = node.children().skip(1);
        let (Some(then), Some(otherwise)) = (branches.next(), branches.next()) else {
            return;
        };
        if words(&then).eq(words(&otherwise)) {
            out.push(Diagnostic::new(
                &IDENTICAL_META,
                node.text_range(),
                "both branches do the same, whatever the condition",
            ));
        }
    }
}
