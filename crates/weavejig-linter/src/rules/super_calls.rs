//! Rules about calls of the method that a method overrides.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode};

use crate::ast;
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// Whether `method` is a declaration of the no-argument method `name`.
fn declares(method: &SyntaxNode, name: &str) -> bool {
    method.kind() == METHOD_DECL && ast::name_text(method) == name && ast::params(method).is_empty()
}

/// Whether `method` calls `super.name()` anywhere in its body.
fn calls_super(method: &SyntaxNode, name: &str) -> bool {
    method.descendants().any(|node| {
        ast::call(&node).is_some_and(|(called, arguments)| {
            called.text() == name
                && ast::arguments(&arguments).is_empty()
                && ast::receiver(&node).is_some_and(|receiver| receiver.kind() == SUPER_EXPR)
        })
    })
}

/// Reports an override of `name` that has a body and never calls the method
/// it overrides.
fn check_calls_super(
    meta: &'static RuleMeta,
    name: &str,
    node: &SyntaxNode,
    out: &mut Vec<Diagnostic>,
) {
    if !declares(node, name) || ast::body(node).is_none() || calls_super(node, name) {
        return;
    }
    if let Some(token) = ast::name(node) {
        out.push(Diagnostic::new(
            meta,
            token.text_range(),
            format!("`{name}` should call `super.{name}()`"),
        ));
    }
}

/// An override of `finalize` that does not call `super.finalize()` skips
/// the cleanup of the classes above it.
pub(crate) struct SuperFinalize;

static SUPER_FINALIZE: RuleMeta = RuleMeta::new(
    "super-finalize",
    "`finalize` should call `super.finalize()`",
)
.checkstyle("SuperFinalize");

impl Rule for SuperFinalize {
    fn meta(&self) -> &'static RuleMeta {
        &SUPER_FINALIZE
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        check_calls_super(&SUPER_FINALIZE, "finalize", node, out);
    }
}

/// An override of `clone` that does not call `super.clone()` returns an
/// object of the wrong class for every subclass.
pub(crate) struct SuperClone;

static SUPER_CLONE: RuleMeta =
    RuleMeta::new("super-clone", "`clone` should call `super.clone()`").checkstyle("SuperClone");

impl Rule for SuperClone {
    fn meta(&self) -> &'static RuleMeta {
        &SUPER_CLONE
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        check_calls_super(&SUPER_CLONE, "clone", node, out);
    }
}

/// Finalizers run late, or never, on a thread of the collector's choosing,
/// and are deprecated for removal. Use `try`-with-resources or a `Cleaner`.
pub(crate) struct NoFinalizer;

static NO_FINALIZER: RuleMeta =
    RuleMeta::new("no-finalizer", "classes should not define `finalize`").checkstyle("NoFinalizer");

impl Rule for NoFinalizer {
    fn meta(&self) -> &'static RuleMeta {
        &NO_FINALIZER
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !declares(node, "finalize") {
            return;
        }
        if let Some(first) = weavejig_syntax::first_token(node) {
            out.push(Diagnostic::new(
                &NO_FINALIZER,
                first.text_range(),
                "avoid `finalize`: it may run late or never",
            ));
        }
    }
}

/// `clone` and `Cloneable` are easy to get wrong. A copy constructor or a
/// static factory says what a copy is.
pub(crate) struct NoClone;

static NO_CLONE: RuleMeta = RuleMeta::new("no-clone", "classes should not define `clone`")
    .checkstyle("NoClone")
    .opt_in();

impl Rule for NoClone {
    fn meta(&self) -> &'static RuleMeta {
        &NO_CLONE
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !declares(node, "clone") {
            return;
        }
        if let Some(first) = weavejig_syntax::first_token(node) {
            out.push(Diagnostic::new(
                &NO_CLONE,
                first.text_range(),
                "avoid `clone`: prefer a copy constructor or a factory method",
            ));
        }
    }
}

// --- Android ----------------------------------------------------------------------

/// The classes of Android whose methods tell a subclass what happens to it.
const ANDROID_CLASSES: [&str; 3] = [
    "android.app.Activity",
    "android.app.Application",
    "android.app.Service",
];

/// Reports a method of an Android class, one of `names`, whose first or
/// `last` statement is not a call of the method it overrides.
fn check_super_at(
    meta: &'static RuleMeta,
    names: &[&str],
    last: bool,
    method: &SyntaxNode,
    ctx: &Context<'_>,
    out: &mut Vec<Diagnostic>,
) {
    let (Some(name), Some(body)) = (ast::name(method), ast::body(method)) else {
        return;
    };
    if !names.contains(&name.text()) || ast::has_modifier(method, STATIC_KW) {
        return;
    }
    let Some(class) = ast::owner(method).filter(|class| class.kind() == CLASS_DECL) else {
        return;
    };
    let types = ctx.types();
    let class = types.declared_by(&class);
    if !ANDROID_CLASSES
        .iter()
        .any(|android| types.is_a(&class, android))
    {
        return;
    }
    let statements = ast::statements(&body);
    let statement = if last {
        statements.last()
    } else {
        statements.first()
    };
    let calls_super = statement
        .filter(|statement| matches!(statement.kind(), EXPR_STMT | RETURN_STMT))
        .and_then(|statement| statement.children().next())
        .is_some_and(|expr| {
            ast::call(&expr).is_some_and(|(called, _)| called.text() == name.text())
                && ast::receiver(&expr).is_some_and(|receiver| receiver.kind() == SUPER_EXPR)
        });
    if !calls_super {
        let place = if last { "last" } else { "first" };
        out.push(Diagnostic::new(
            meta,
            name.text_range(),
            format!(
                "`{name}` should call `super.{name}` {place}",
                name = name.text()
            ),
        ));
    }
}

/// `onCreate` of an Android activity and the like: the class above has to
/// be ready before its subclass uses it.
pub(crate) struct CallSuperFirst;

static SUPER_FIRST: RuleMeta = RuleMeta::new(
    "call-super-first",
    "a method that starts an Android component should call `super` first",
)
.pmd("errorprone", "CallSuperFirst")
.opt_in();

impl Rule for CallSuperFirst {
    fn meta(&self) -> &'static RuleMeta {
        &SUPER_FIRST
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let names = [
            "onConfigurationChanged",
            "onCreate",
            "onPostCreate",
            "onPostResume",
            "onRestart",
            "onRestoreInstanceState",
            "onResume",
            "onStart",
        ];
        check_super_at(&SUPER_FIRST, &names, false, node, ctx, out);
    }
}

/// `onDestroy` of an Android activity and the like: the class above should
/// still be there while its subclass cleans up.
pub(crate) struct CallSuperLast;

static SUPER_LAST: RuleMeta = RuleMeta::new(
    "call-super-last",
    "a method that ends an Android component should call `super` last",
)
.pmd("errorprone", "CallSuperLast")
.opt_in();

impl Rule for CallSuperLast {
    fn meta(&self) -> &'static RuleMeta {
        &SUPER_LAST
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let names = [
            "finish",
            "onDestroy",
            "onPause",
            "onSaveInstanceState",
            "onStop",
            "onTerminate",
        ];
        check_super_at(&SUPER_LAST, &names, true, node, ctx, out);
    }
}
