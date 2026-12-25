//! PMD's rules about `clone` and `finalize`: the two methods of `Object`
//! with conventions the compiler does not check.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange, child_node, first_token};

use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes};

/// Where a diagnostic about a declaration goes: its name.
fn name_range(node: &SyntaxNode) -> TextRange {
    ast::name(node)
        .map(|token| token.text_range())
        .or_else(|| first_token(node).map(|token| token.text_range()))
        .unwrap_or_else(|| node.text_range())
}

/// Whether `node` is a method `name` with `arity` parameters.
fn is_method(node: &SyntaxNode, name: &str, arity: usize) -> bool {
    node.kind() == METHOD_DECL && ast::name_text(node) == name && ast::params(node).len() == arity
}

/// Whether `node` is the finalizer: `finalize()`.
fn is_finalizer(node: &SyntaxNode) -> bool {
    is_method(node, "finalize", 0)
}

/// Whether `node` is `clone()`.
fn is_clone(node: &SyntaxNode) -> bool {
    is_method(node, "clone", 0)
}

/// Whether an expression is the call `super.name()`.
fn is_super_call(expr: &SyntaxNode, name: &str) -> bool {
    ast::call(expr).is_some_and(|(called, arguments)| {
        called.text() == name
            && ast::arguments(&arguments).is_empty()
            && ast::receiver(expr).is_some_and(|receiver| receiver.kind() == SUPER_EXPR)
    })
}

/// Whether a statement is `super.finalize();`.
fn is_super_finalize(statement: &SyntaxNode) -> bool {
    statement.kind() == EXPR_STMT
        && statement
            .children()
            .next()
            .is_some_and(|call| is_super_call(&call, "finalize"))
}

// --- finalize -----------------------------------------------------------------

/// A finalizer that does not end by calling `super.finalize()` leaves the
/// superclass's resources unreleased.
pub(crate) struct FinalizeDoesNotCallSuperFinalize;

static SUPER_FINALIZE_META: RuleMeta = RuleMeta::new(
    "finalize-does-not-call-super-finalize",
    "`finalize()` should end by calling `super.finalize()`",
)
.pmd("errorprone", "FinalizeDoesNotCallSuperFinalize")
.opt_in();

impl Rule for FinalizeDoesNotCallSuperFinalize {
    fn meta(&self) -> &'static RuleMeta {
        &SUPER_FINALIZE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_finalizer(node) {
            return;
        }
        let Some(last) = ast::body(node).and_then(|body| ast::statements(&body).pop()) else {
            return;
        };
        // `try { … } finally { super.finalize(); }` ends with the call too.
        let ends_with_call = is_super_finalize(&last)
            || (last.kind() == TRY_STMT
                && child_node(&last, FINALLY_CLAUSE)
                    .and_then(|finally| ast::body(&finally))
                    .and_then(|block| ast::statements(&block).pop())
                    .is_some_and(|statement| is_super_finalize(&statement)));
        if !ends_with_call {
            out.push(Diagnostic::new(
                &SUPER_FINALIZE_META,
                first_token(&last).map_or(last.text_range(), |token| token.text_range()),
                "`finalize()` should end with `super.finalize()`",
            ));
        }
    }
}

/// `finalize` with parameters is not the finalizer, and the garbage
/// collector will never call it.
pub(crate) struct FinalizeOverloaded;

static FINALIZE_OVERLOADED_META: RuleMeta = RuleMeta::new(
    "finalize-overloaded",
    "methods named `finalize` should not take parameters",
)
.pmd("errorprone", "FinalizeOverloaded")
.opt_in();

impl Rule for FinalizeOverloaded {
    fn meta(&self) -> &'static RuleMeta {
        &FINALIZE_OVERLOADED_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::name_text(node) == "finalize" && !ast::params(node).is_empty() {
            out.push(Diagnostic::new(
                &FINALIZE_OVERLOADED_META,
                name_range(node),
                "`finalize` with parameters is not the finalizer and is never called as one",
            ));
        }
    }
}

/// A finalizer that only calls `super.finalize()` does what having no
/// finalizer does, and makes the object slower to collect.
pub(crate) struct FinalizeOnlyCallsSuperFinalize;

static ONLY_SUPER_META: RuleMeta = RuleMeta::new(
    "finalize-only-calls-super-finalize",
    "`finalize()` should do more than call `super.finalize()`",
)
.pmd("errorprone", "FinalizeOnlyCallsSuperFinalize")
.opt_in();

impl Rule for FinalizeOnlyCallsSuperFinalize {
    fn meta(&self) -> &'static RuleMeta {
        &ONLY_SUPER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_finalizer(node) {
            return;
        }
        let statements = ast::body(node)
            .map(|body| ast::statements(&body))
            .unwrap_or_default();
        if let [only] = statements.as_slice()
            && is_super_finalize(only)
        {
            out.push(Diagnostic::new(
                &ONLY_SUPER_META,
                name_range(node),
                "this finalizer only calls `super.finalize()`; leave it out",
            ));
        }
    }
}

/// A public finalizer can be called by anyone, at any time, on an object
/// still in use.
pub(crate) struct FinalizeShouldBeProtected;

static FINALIZE_PROTECTED_META: RuleMeta = RuleMeta::new(
    "finalize-should-be-protected",
    "`finalize()` should be protected",
)
.pmd("errorprone", "FinalizeShouldBeProtected")
.opt_in();

impl Rule for FinalizeShouldBeProtected {
    fn meta(&self) -> &'static RuleMeta {
        &FINALIZE_PROTECTED_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if is_finalizer(node) && !ast::has_modifier(node, PROTECTED_KW) {
            out.push(Diagnostic::new(
                &FINALIZE_PROTECTED_META,
                name_range(node),
                "a finalizer that is not protected can be called from outside",
            ));
        }
    }
}

/// An empty finalizer does nothing but mark its objects for the slow path
/// of garbage collection.
pub(crate) struct EmptyFinalizer;

static EMPTY_FINALIZER_META: RuleMeta =
    RuleMeta::new("empty-finalizer", "`finalize()` should not be empty")
        .pmd("errorprone", "EmptyFinalizer")
        .opt_in();

impl Rule for EmptyFinalizer {
    fn meta(&self) -> &'static RuleMeta {
        &EMPTY_FINALIZER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if is_finalizer(node)
            && ast::body(node).is_some_and(|body| ast::statements(&body).is_empty())
        {
            out.push(Diagnostic::new(
                &EMPTY_FINALIZER_META,
                name_range(node),
                "an empty finalizer only slows garbage collection; remove it",
            ));
        }
    }
}

/// `finalize()` is for the garbage collector to call, once, when the
/// object is unreachable. Code that calls it runs the clean-up on an
/// object still in use, and the collector will run it again.
pub(crate) struct AvoidCallingFinalize;

static CALLING_FINALIZE_META: RuleMeta = RuleMeta::new(
    "avoid-calling-finalize",
    "`finalize()` should not be called",
)
.pmd("errorprone", "AvoidCallingFinalize")
.opt_in();

impl Rule for AvoidCallingFinalize {
    fn meta(&self) -> &'static RuleMeta {
        &CALLING_FINALIZE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, arguments)) = ast::call(node) else {
            return;
        };
        if name.text() != "finalize" || !ast::arguments(&arguments).is_empty() {
            return;
        }
        // A finalizer calling its superclass's is the one call that belongs.
        let in_finalizer = node
            .ancestors()
            .find(|ancestor| {
                matches!(
                    ancestor.kind(),
                    METHOD_DECL | CONSTRUCTOR_DECL | LAMBDA_EXPR | CLASS_BODY
                )
            })
            .is_some_and(|method| is_finalizer(&method));
        if in_finalizer && is_super_call(node, "finalize") {
            return;
        }
        out.push(Diagnostic::new(
            &CALLING_FINALIZE_META,
            name.text_range(),
            "`finalize()` is for the garbage collector to call",
        ));
    }
}

// --- clone --------------------------------------------------------------------

/// The names of the types a type declaration extends or implements, as
/// written, without type arguments.
fn supertypes(ty: &SyntaxNode) -> Vec<String> {
    ty.children()
        .filter(|child| matches!(child.kind(), EXTENDS_CLAUSE | IMPLEMENTS_CLAUSE))
        .flat_map(|clause| {
            clause
                .children()
                .filter(|child| child.kind() == NAMED_TYPE)
                .map(|ty| classes::type_name(&ty))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Whether a type may be `Cloneable`: it says so, a type of this file that
/// it extends or implements is, or it extends a class the file does not
/// show, which may be.
fn may_be_cloneable(ty: &SyntaxNode, depth: usize) -> bool {
    if depth > 6 {
        return true;
    }
    let root = ty.ancestors().last().unwrap_or_else(|| ty.clone());
    let names = ast::names(&root);
    let declared = |name: &str| names.types(name);
    let unknown_superclass = ty.kind() == CLASS_DECL
        && classes::superclass(ty)
            .is_some_and(|parent| declared(classes::simple_name(&parent)).is_empty());
    unknown_superclass
        || supertypes(ty).iter().any(|parent| {
            let simple = classes::simple_name(parent);
            simple == "Cloneable"
                || declared(simple)
                    .iter()
                    .any(|parent| may_be_cloneable(parent, depth + 1))
        })
}

/// `clone()` is protected in `Object` and does nothing useful unless the
/// class is `Cloneable`. A class that has the method without the interface
/// gets `CloneNotSupportedException` from `super.clone()`.
pub(crate) struct CloneMethodMustImplementCloneable;

static CLONEABLE_META: RuleMeta = RuleMeta::new(
    "clone-method-must-implement-cloneable",
    "a class with `clone()` should implement `Cloneable`",
)
.pmd("errorprone", "CloneMethodMustImplementCloneable")
.opt_in();

/// Whether a method body only throws `CloneNotSupportedException`: the way
/// to say that a class cannot be cloned.
fn only_refuses(method: &SyntaxNode) -> bool {
    let statements = ast::body(method)
        .map(|body| ast::statements(&body))
        .unwrap_or_default();
    match statements.as_slice() {
        [only] if only.kind() == THROW_STMT => only.children().next().is_some_and(|thrown| {
            classes::instantiated(&thrown).is_some_and(|ty| {
                classes::simple_name(&classes::type_name(&ty)) == "CloneNotSupportedException"
            })
        }),
        _ => false,
    }
}

impl Rule for CloneMethodMustImplementCloneable {
    fn meta(&self) -> &'static RuleMeta {
        &CLONEABLE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_clone(node) || only_refuses(node) {
            return;
        }
        let Some(owner) =
            ast::owner(node).filter(|owner| matches!(owner.kind(), CLASS_DECL | RECORD_DECL))
        else {
            return;
        };
        if !may_be_cloneable(&owner, 0) {
            out.push(Diagnostic::new(
                &CLONEABLE_META,
                name_range(node),
                format!(
                    "`{}` has a `clone()` method but does not implement `Cloneable`",
                    ast::name_text(&owner)
                ),
            ));
        }
    }
}

/// `clone()` that returns `Object` makes every caller cast. Since Java 5
/// it can return its own class.
pub(crate) struct CloneMethodReturnTypeMustMatchClassName;

static CLONE_RETURN_META: RuleMeta = RuleMeta::new(
    "clone-method-return-type-must-match-class-name",
    "`clone()` should return the class it is declared in",
)
.pmd("errorprone", "CloneMethodReturnTypeMustMatchClassName")
.opt_in();

impl Rule for CloneMethodReturnTypeMustMatchClassName {
    fn meta(&self) -> &'static RuleMeta {
        &CLONE_RETURN_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_clone(node) {
            return;
        }
        let Some(owner) = ast::owner(node).filter(|owner| owner.kind().is_type_decl()) else {
            return;
        };
        let class = ast::name_text(&owner);
        let returns_class = ast::declared_type(node)
            .is_some_and(|ty| ty.kind() == NAMED_TYPE && classes::type_name(&ty) == class);
        if !returns_class {
            out.push(Diagnostic::new(
                &CLONE_RETURN_META,
                name_range(node),
                format!("`clone()` should return `{class}`, so that callers need not cast"),
            ));
        }
    }
}

/// `Object.clone()` is protected; the convention for a class that can be
/// cloned is to make it public, or nothing outside can clone it.
pub(crate) struct CloneMethodMustBePublic;

static CLONE_PUBLIC_META: RuleMeta =
    RuleMeta::new("clone-method-must-be-public", "`clone()` should be public")
        .pmd("errorprone", "CloneMethodMustBePublic")
        .opt_in();

impl Rule for CloneMethodMustBePublic {
    fn meta(&self) -> &'static RuleMeta {
        &CLONE_PUBLIC_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if is_clone(node)
            && !ast::has_modifier(node, PUBLIC_KW)
            && !ast::owner(node).is_some_and(|owner| ast::is_interface(&owner))
        {
            out.push(Diagnostic::new(
                &CLONE_PUBLIC_META,
                name_range(node),
                "`clone()` should be public, as the convention for `Cloneable` has it",
            ));
        }
    }
}

/// `clone()` that makes its copy with `new` returns the wrong class for
/// every subclass. `super.clone()` returns an object of the class it was
/// called on.
pub(crate) struct ProperCloneImplementation;

static PROPER_CLONE_META: RuleMeta = RuleMeta::new(
    "proper-clone-implementation",
    "`clone()` should make its copy with `super.clone()`, not `new`",
)
.pmd("errorprone", "ProperCloneImplementation")
.opt_in();

impl Rule for ProperCloneImplementation {
    fn meta(&self) -> &'static RuleMeta {
        &PROPER_CLONE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_clone(node) {
            return;
        }
        // A final class has no subclasses to get wrong.
        let Some(owner) = ast::owner(node)
            .filter(|owner| owner.kind() == CLASS_DECL && !ast::has_modifier(owner, FINAL_KW))
        else {
            return;
        };
        let class = ast::name_text(&owner);
        let makes_own = ast::body(node).is_some_and(|body| {
            body.descendants().any(|inner| {
                classes::instantiated(&inner).is_some_and(|ty| classes::type_name(&ty) == class)
                    && child_node(&inner, CLASS_BODY).is_none()
            })
        });
        if makes_own {
            out.push(Diagnostic::new(
                &PROPER_CLONE_META,
                name_range(node),
                format!("`clone()` makes a `new {class}`, which is the wrong class for a subclass; use `super.clone()`"),
            ));
        }
    }
}
