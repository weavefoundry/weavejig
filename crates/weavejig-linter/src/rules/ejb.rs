//! Rules about Enterprise JavaBeans, and about code that runs in a
//! container that manages its threads.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange};

use super::jdk_usage::{is_a, names_class};
use crate::flow::initializer;
use crate::types::{Type, Types};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, scope};

// --- Names of beans and their interfaces ------------------------------------

const SESSION_BEAN: [&str; 2] = ["javax.ejb.SessionBean", "jakarta.ejb.SessionBean"];
const MESSAGE_BEAN: [&str; 2] = [
    "javax.ejb.MessageDrivenBean",
    "jakarta.ejb.MessageDrivenBean",
];
const LOCAL_HOME: [&str; 2] = ["javax.ejb.EJBLocalHome", "jakarta.ejb.EJBLocalHome"];
const LOCAL_OBJECT: [&str; 2] = ["javax.ejb.EJBLocalObject", "jakarta.ejb.EJBLocalObject"];
const REMOTE_HOME: [&str; 2] = ["javax.ejb.EJBHome", "jakarta.ejb.EJBHome"];
const REMOTE_OBJECT: [&str; 2] = ["javax.ejb.EJBObject", "jakarta.ejb.EJBObject"];

/// A suffix that a class or interface below one of `supertypes` should
/// have.
struct Suffix {
    supertypes: &'static [&'static [&'static str]],
    suffix: &'static str,
    what: &'static str,
}

fn check_suffix(
    meta: &'static RuleMeta,
    rule: &Suffix,
    ctx: &Context<'_>,
    class: &SyntaxNode,
    out: &mut Vec<Diagnostic>,
) {
    let Some(name) = ast::name(class) else { return };
    if name.text().ends_with(rule.suffix)
        || !classes::supertypes(class)
            .iter()
            .any(|supertype| is_a(ctx, supertype, rule.supertypes))
    {
        return;
    }
    out.push(Diagnostic::new(
        meta,
        name.text_range(),
        format!("the name of {} should end in `{}`", rule.what, rule.suffix),
    ));
}

/// `FooBean` for a session or message-driven bean.
pub(crate) struct BeanNaming;

static BEAN_META: RuleMeta = RuleMeta::new(
    "mdb-and-session-bean-naming-convention",
    "names of session and message-driven beans should end in `Bean`",
)
.pmd("codestyle", "MDBAndSessionBeanNamingConvention")
.opt_in();

impl Rule for BeanNaming {
    fn meta(&self) -> &'static RuleMeta {
        &BEAN_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL, INTERFACE_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let rule = Suffix {
            supertypes: &[&SESSION_BEAN, &MESSAGE_BEAN],
            suffix: "Bean",
            what: "a session or message-driven bean",
        };
        check_suffix(&BEAN_META, &rule, ctx, node, out);
    }
}

/// `FooLocalHome` for the interface that finds and creates a bean within
/// the same virtual machine.
pub(crate) struct LocalHomeNaming;

static LOCAL_HOME_META: RuleMeta = RuleMeta::new(
    "local-home-naming-convention",
    "names of local home interfaces of beans should end in `LocalHome`",
)
.pmd("codestyle", "LocalHomeNamingConvention")
.opt_in();

impl Rule for LocalHomeNaming {
    fn meta(&self) -> &'static RuleMeta {
        &LOCAL_HOME_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL, INTERFACE_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let rule = Suffix {
            supertypes: &[&LOCAL_HOME],
            suffix: "LocalHome",
            what: "a local home interface",
        };
        check_suffix(&LOCAL_HOME_META, &rule, ctx, node, out);
    }
}

/// `FooLocal` for the interface of a bean within the same virtual machine.
pub(crate) struct LocalInterfaceNaming;

static LOCAL_META: RuleMeta = RuleMeta::new(
    "local-interface-session-naming-convention",
    "names of local interfaces of beans should end in `Local`",
)
.pmd("codestyle", "LocalInterfaceSessionNamingConvention")
.opt_in();

impl Rule for LocalInterfaceNaming {
    fn meta(&self) -> &'static RuleMeta {
        &LOCAL_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL, INTERFACE_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let rule = Suffix {
            supertypes: &[&LOCAL_OBJECT],
            suffix: "Local",
            what: "a local interface",
        };
        check_suffix(&LOCAL_META, &rule, ctx, node, out);
    }
}

/// `FooHome` for the interface that finds and creates a remote bean.
pub(crate) struct RemoteHomeNaming;

static REMOTE_HOME_META: RuleMeta = RuleMeta::new(
    "remote-session-interface-naming-convention",
    "names of remote home interfaces of beans should end in `Home`",
)
.pmd("codestyle", "RemoteSessionInterfaceNamingConvention")
.opt_in();

impl Rule for RemoteHomeNaming {
    fn meta(&self) -> &'static RuleMeta {
        &REMOTE_HOME_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL, INTERFACE_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let rule = Suffix {
            supertypes: &[&REMOTE_HOME],
            suffix: "Home",
            what: "a remote home interface",
        };
        check_suffix(&REMOTE_HOME_META, &rule, ctx, node, out);
    }
}

/// `Foo`, not `FooBean`, for the remote interface of a bean: its clients
/// should not have to care that it is one.
pub(crate) struct RemoteInterfaceNaming;

static REMOTE_META: RuleMeta = RuleMeta::new(
    "remote-interface-naming-convention",
    "names of remote interfaces of beans should not end in `Session`, `EJB` or `Bean`",
)
.pmd("codestyle", "RemoteInterfaceNamingConvention")
.opt_in();

impl Rule for RemoteInterfaceNaming {
    fn meta(&self) -> &'static RuleMeta {
        &REMOTE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL, INTERFACE_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(name) = ast::name(node) else { return };
        let Some(suffix) = ["Session", "EJB", "Bean"]
            .into_iter()
            .find(|suffix| name.text().ends_with(suffix))
        else {
            return;
        };
        if classes::supertypes(node)
            .iter()
            .any(|supertype| is_a(ctx, supertype, &[&REMOTE_OBJECT]))
        {
            out.push(Diagnostic::new(
                &REMOTE_META,
                name.text_range(),
                format!("the name of a remote interface should not end in `{suffix}`"),
            ));
        }
    }
}

// --- StaticEJBFieldShouldBeFinal --------------------------------------------

/// A container may run a bean in several virtual machines, each with its
/// own value of a static field.
pub(crate) struct StaticEjbField;

static STATIC_FIELD_META: RuleMeta = RuleMeta::new(
    "static-ejb-field-should-be-final",
    "static fields of Enterprise JavaBeans should be final",
)
.pmd("errorprone", "StaticEJBFieldShouldBeFinal")
.opt_in();

/// The annotations that make a class a bean since EJB 3.0.
const BEAN_ANNOTATIONS: [&str; 8] = [
    "javax.ejb.Stateless",
    "javax.ejb.Stateful",
    "javax.ejb.Singleton",
    "javax.ejb.MessageDriven",
    "jakarta.ejb.Stateless",
    "jakarta.ejb.Stateful",
    "jakarta.ejb.Singleton",
    "jakarta.ejb.MessageDriven",
];

fn is_bean(ctx: &Context<'_>, class: &SyntaxNode) -> bool {
    let is_annotated = ast::annotations(class).iter().any(|annotation| {
        let name = ast::annotation_name(annotation);
        BEAN_ANNOTATIONS
            .iter()
            .any(|bean| names_class(ctx.root, &name, bean))
    });
    is_annotated
        || class
            .children()
            .filter(|clause| clause.kind() == IMPLEMENTS_CLAUSE)
            .flat_map(|clause| clause.children().collect::<Vec<_>>())
            .any(|ty| {
                let known: [&[&str]; 5] = [
                    &SESSION_BEAN,
                    &LOCAL_HOME,
                    &LOCAL_OBJECT,
                    &REMOTE_HOME,
                    &REMOTE_OBJECT,
                ];
                is_a(ctx, &scope::type_text(&ty), &known)
            })
}

impl Rule for StaticEjbField {
    fn meta(&self) -> &'static RuleMeta {
        &STATIC_FIELD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_bean(ctx, node) {
            return;
        }
        let fields = ast::members(node).into_iter().filter(|member| {
            member.kind() == FIELD_DECL
                && ast::has_modifier(member, STATIC_KW)
                && !ast::has_modifier(member, FINAL_KW)
        });
        let names = fields
            .flat_map(|field| field.children().collect::<Vec<_>>())
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
            .filter_map(|variable| ast::name(&variable));
        out.extend(names.map(|name| {
            Diagnostic::new(
                &STATIC_FIELD_META,
                name.text_range(),
                format!(
                    "the static field `{}` of a bean should be final",
                    name.text()
                ),
            )
        }));
    }
}

// --- DoNotUseThreads --------------------------------------------------------

/// Threads are for the container to manage: it does not know of the ones
/// that an application starts by itself.
pub(crate) struct DoNotUseThreads;

static THREADS_META: RuleMeta = RuleMeta::new(
    "do-not-use-threads",
    "a web application should leave threads to its container",
)
.pmd("multithreading", "DoNotUseThreads")
.opt_in();

const USES_THREAD: &str = "threads should be left to the container";
const USES_EXECUTOR: &str = "running tasks in threads should be left to the container";

/// Whether something of this type is a thread, or runs tasks in threads.
fn is_thread(types: &Types, ty: &Type) -> bool {
    types.is_a(ty, "java.lang.Thread") || is_executor(types, ty)
}

fn is_executor(types: &Types, ty: &Type) -> bool {
    types.is_a(ty, "java.util.concurrent.ExecutorService")
}

/// The part of a type that names a thread class: `Thread` in both `Thread`
/// and `Thread.State`.
fn thread_class(types: &Types, ty: &SyntaxNode) -> Option<TextRange> {
    let mut name = String::new();
    ast::tokens(ty)
        .filter(|token| token.kind() == IDENT)
        .find(|part| {
            if !name.is_empty() {
                name.push('.');
            }
            name.push_str(part.text());
            // Not the packages before it.
            part.text().starts_with(char::is_uppercase) && is_thread(types, &types.named(ty, &name))
        })
        .map(|part| TextRange::new(ty.text_range().start(), part.text_range().end()))
}

/// Whether a type is that of a variable that starts out with a thread: the
/// value says as much, and is enough to report.
fn is_said_by_value(types: &Types, ty: &SyntaxNode) -> bool {
    let is_thread_value = |variable: &SyntaxNode| {
        initializer(variable).is_some_and(|value| is_thread(types, &types.of(&value)))
    };
    ty.parent().is_some_and(|parent| match parent.kind() {
        RESOURCE => is_thread_value(&parent),
        FIELD_DECL | LOCAL_VAR_DECL => parent
            .children()
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
            .any(|variable| is_thread_value(&variable)),
        _ => false,
    })
}

/// Whether a call makes an executor, or uses one. What is called on the
/// result of another call is left to be reported there.
fn uses_executor(types: &Types, call: &SyntaxNode) -> bool {
    let Some(receiver) = ast::receiver(call).filter(|receiver| receiver.kind() != METHOD_CALL)
    else {
        return false;
    };
    match types.class_named(&receiver) {
        Some(class) => {
            class.is_class("java.util.concurrent.Executors") || is_executor(types, &class)
        }
        None => is_executor(types, &types.of(&receiver)),
    }
}

/// Whether a class is named to ask the current thread for its class loader:
/// that is how code finds what its application comes with.
fn asks_for_class_loader(class: &SyntaxNode) -> bool {
    let calls = |receiver: &SyntaxNode, name: &str| {
        let mut call = receiver.parent()?;
        while call.kind() == PAREN_EXPR {
            call = call.parent()?;
        }
        (ast::call(&call)?.0.text() == name).then_some(call)
    };
    calls(class, "currentThread")
        .is_some_and(|thread| calls(&thread, "getContextClassLoader").is_some())
}

impl Rule for DoNotUseThreads {
    fn meta(&self) -> &'static RuleMeta {
        &THREADS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NAMED_TYPE, NAME_EXPR, FIELD_ACCESS, METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let types = ctx.types();
        let (range, message) = match node.kind() {
            NAMED_TYPE => match thread_class(types, node) {
                Some(range) if !is_said_by_value(types, node) => (range, USES_THREAD),
                _ => return,
            },
            METHOD_CALL if uses_executor(types, node) => (node.text_range(), USES_EXECUTOR),
            // An operand or an argument is no class, and there are many.
            NAME_EXPR
                if node
                    .parent()
                    .is_some_and(|parent| matches!(parent.kind(), BINARY_EXPR | ARG_LIST)) =>
            {
                return;
            }
            NAME_EXPR | FIELD_ACCESS => match types.class_named(node) {
                Some(class) if is_thread(types, &class) && !asks_for_class_loader(node) => {
                    (node.text_range(), USES_THREAD)
                }
                _ => return,
            },
            _ => return,
        };
        out.push(Diagnostic::new(&THREADS_META, range, message.to_string()));
    }
}
