//! Rules about how a class is put together: its constructors, its fields,
//! what it leaves abstract and what it locks.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange, child_node, first_token};

use crate::options::{OptionDefault, OptionSpec};
use crate::types::Type;
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, scope};

/// Where a diagnostic about a declaration goes: its name.
fn name_range(node: &SyntaxNode) -> TextRange {
    ast::name(node)
        .map(|token| token.text_range())
        .or_else(|| first_token(node).map(|token| token.text_range()))
        .unwrap_or_else(|| node.text_range())
}

/// The members of a type of one kind.
fn members_of(ty: &SyntaxNode, kind: weavejig_syntax::SyntaxKind) -> Vec<SyntaxNode> {
    ast::members(ty)
        .into_iter()
        .filter(|member| member.kind() == kind)
        .collect()
}

/// The declarators of a field declaration.
fn declarators(field: &SyntaxNode) -> impl Iterator<Item = SyntaxNode> {
    field
        .children()
        .filter(|child| child.kind() == VARIABLE_DECLARATOR)
}

/// The initializer of a declarator: the expression after `=`.
fn initializer(declarator: &SyntaxNode) -> Option<SyntaxNode> {
    declarator.children().last()
}

/// Whether a declaration has one of the annotations `listed`, each a
/// qualified name: written in full, or by its simple name.
fn has_listed_annotation(node: &SyntaxNode, listed: &[String]) -> bool {
    ast::annotations(node).iter().any(|annotation| {
        let written = ast::annotation_name(annotation);
        listed
            .iter()
            .any(|name| written == *name || written == classes::simple_name(name))
    })
}

/// The explicit constructor call a constructor starts with, `this(…)` or
/// `super(…)`: the keyword's kind.
fn explicit_constructor_call(constructor: &SyntaxNode) -> Option<weavejig_syntax::SyntaxKind> {
    let first = ast::statements(&ast::body(constructor)?)
        .into_iter()
        .next()?;
    if first.kind() != EXPR_STMT {
        return None;
    }
    let call = first.children().next()?;
    if call.kind() != METHOD_CALL {
        return None;
    }
    let target = call.children().next()?;
    // `super(…)` has no name of its own; `super.f()` has.
    let named = ast::tokens(&call).any(|token| token.kind() == IDENT);
    (!named && matches!(target.kind(), THIS_EXPR | SUPER_EXPR)).then(|| target.kind())
}

// --- Calling super() ----------------------------------------------------------

/// A constructor of a class that extends another calls the superclass's
/// constructor whether it says so or not. Saying so shows that it was
/// thought about.
pub(crate) struct CallSuperInConstructor;

static CALL_SUPER_META: RuleMeta = RuleMeta::new(
    "call-super-in-constructor",
    "a constructor of a subclass should call `super()` or `this()`",
)
.pmd("codestyle", "CallSuperInConstructor")
.opt_in();

impl Rule for CallSuperInConstructor {
    fn meta(&self) -> &'static RuleMeta {
        &CALL_SUPER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CONSTRUCTOR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let extends = ast::owner(node).is_some_and(|class| {
            class.kind() == CLASS_DECL && child_node(&class, EXTENDS_CLAUSE).is_some()
        });
        if extends && explicit_constructor_call(node).is_none() {
            out.push(Diagnostic::new(
                &CALL_SUPER_META,
                name_range(node),
                "this constructor does not say which constructor of the superclass it calls",
            ));
        }
    }
}

// --- Fields named like methods ------------------------------------------------

/// A field and a method of the same name make a reader stop at every use
/// to see which is meant.
pub(crate) struct AvoidFieldNameMatchingMethodName;

static FIELD_METHOD_META: RuleMeta = RuleMeta::new(
    "avoid-field-name-matching-method-name",
    "a field should not have the name of a method of its class",
)
.pmd("errorprone", "AvoidFieldNameMatchingMethodName")
.opt_in();

impl Rule for AvoidFieldNameMatchingMethodName {
    fn meta(&self) -> &'static RuleMeta {
        &FIELD_METHOD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(owner) = ast::owner(node) else {
            return;
        };
        let methods: Vec<String> = members_of(&owner, METHOD_DECL)
            .iter()
            .map(|method| ast::name_text(method).to_lowercase())
            .collect();
        for declarator in declarators(node) {
            let name = ast::name_text(&declarator);
            if methods.contains(&name.to_lowercase()) {
                out.push(Diagnostic::new(
                    &FIELD_METHOD_META,
                    name_range(&declarator),
                    format!("field `{name}` has the same name as a method"),
                ));
            }
        }
    }
}

// --- Synchronization ----------------------------------------------------------

/// A `synchronized` block pins a virtual thread to its carrier while it
/// waits. A `ReentrantLock` does not.
pub(crate) struct AvoidSynchronizedStatement;

static SYNC_STMT_META: RuleMeta = RuleMeta::new(
    "avoid-synchronized-statement",
    "`synchronized` blocks should be locks from `java.util.concurrent`",
)
.pmd("multithreading", "AvoidSynchronizedStatement")
.opt_in();

impl Rule for AvoidSynchronizedStatement {
    fn meta(&self) -> &'static RuleMeta {
        &SYNC_STMT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[SYNCHRONIZED_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if node.kind() == SYNCHRONIZED_STMT {
            out.push(Diagnostic::new(
                &SYNC_STMT_META,
                name_range(node),
                "a `synchronized` block; a `ReentrantLock` does not pin virtual threads",
            ));
        }
    }
}

/// A `synchronized` method locks for all of its body, including whatever
/// is added to it later, and pins virtual threads as a `synchronized`
/// block does.
pub(crate) struct AvoidSynchronizedAtMethodLevel;

static SYNC_METHOD_META: RuleMeta = RuleMeta::new(
    "avoid-synchronized-at-method-level",
    "methods should lock the code that needs it, not be `synchronized`",
)
.pmd("multithreading", "AvoidSynchronizedAtMethodLevel")
.opt_in();

impl Rule for AvoidSynchronizedAtMethodLevel {
    fn meta(&self) -> &'static RuleMeta {
        &SYNC_METHOD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::has_modifier(node, SYNCHRONIZED_KW) {
            out.push(Diagnostic::new(
                &SYNC_METHOD_META,
                name_range(node),
                format!(
                    "method `{}` is `synchronized`; lock only the code that needs it",
                    ast::name_text(node)
                ),
            ));
        }
    }
}

/// `volatile` makes a field's value visible across threads and nothing
/// more: `count++` on one still loses updates. The atomic classes do what
/// is usually meant.
pub(crate) struct AvoidUsingVolatile;

static VOLATILE_META: RuleMeta =
    RuleMeta::new("avoid-using-volatile", "fields should not be `volatile`")
        .pmd("multithreading", "AvoidUsingVolatile")
        .opt_in();

impl Rule for AvoidUsingVolatile {
    fn meta(&self) -> &'static RuleMeta {
        &VOLATILE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::has_modifier(node, VOLATILE_KW) {
            out.push(Diagnostic::new(
                &VOLATILE_META,
                declarators(node)
                    .next()
                    .map_or(node.text_range(), |first| name_range(&first)),
                "a `volatile` field; an atomic class or a lock is clearer about what is safe",
            ));
        }
    }
}

// --- Abstract classes ---------------------------------------------------------

/// Whether `node` is an abstract class.
fn is_abstract_class(node: &SyntaxNode) -> bool {
    node.kind() == CLASS_DECL && ast::has_modifier(node, ABSTRACT_KW)
}

/// A method of an abstract class that does nothing, or returns nothing of
/// use, is a default that subclasses inherit without noticing. Abstract, it
/// makes each subclass decide.
pub(crate) struct EmptyMethodInAbstractClassShouldBeAbstract;

static EMPTY_METHOD_META: RuleMeta = RuleMeta::new(
    "empty-method-in-abstract-class-should-be-abstract",
    "an empty method of an abstract class should be abstract",
)
.pmd("codestyle", "EmptyMethodInAbstractClassShouldBeAbstract")
.opt_in();

/// Whether a number literal is zero: `0`, `0L`, `0.0`, `0x0`.
fn is_zero(text: &str) -> bool {
    let digits = text
        .trim_start_matches("0x")
        .trim_start_matches("0X")
        .trim_end_matches(['l', 'L', 'f', 'F', 'd', 'D']);
    !digits.is_empty() && digits.chars().all(|c| matches!(c, '0' | '.' | '_'))
}

/// Whether a method body is empty, or only returns `null`, zero or `""`.
fn does_nothing(body: &SyntaxNode) -> bool {
    let statements = ast::statements(body);
    match statements.as_slice() {
        [] => true,
        [only] if only.kind() == RETURN_STMT => only.children().next().is_some_and(|value| {
            let value = ast::unparenthesized(&value);
            ast::literal(&value).is_some_and(|token| match token.kind() {
                NULL_KW => true,
                STRING_LITERAL => token.text() == "\"\"",
                INT_LITERAL | FLOAT_LITERAL => is_zero(token.text()),
                _ => false,
            })
        }),
        _ => false,
    }
}

impl Rule for EmptyMethodInAbstractClassShouldBeAbstract {
    fn meta(&self) -> &'static RuleMeta {
        &EMPTY_METHOD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::has_modifier(node, ABSTRACT_KW)
            || ast::has_modifier(node, FINAL_KW)
            || !ast::owner(node).is_some_and(|owner| is_abstract_class(&owner))
        {
            return;
        }
        if ast::body(node).is_some_and(|body| does_nothing(&body)) {
            out.push(Diagnostic::new(
                &EMPTY_METHOD_META,
                name_range(node),
                format!(
                    "method `{}` does nothing; in an abstract class it could be abstract",
                    ast::name_text(node)
                ),
            ));
        }
    }
}

/// An abstract class with no abstract method is abstract only so that it
/// cannot be instantiated. A protected constructor says that directly.
pub(crate) struct AbstractClassWithoutAbstractMethod;

static NO_ABSTRACT_METHOD_META: RuleMeta = RuleMeta::new(
    "abstract-class-without-abstract-method",
    "an abstract class should have an abstract method",
)
.pmd("bestpractices", "AbstractClassWithoutAbstractMethod")
.opt_in();

impl Rule for AbstractClassWithoutAbstractMethod {
    fn meta(&self) -> &'static RuleMeta {
        &NO_ABSTRACT_METHOD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_abstract_class(node)
            || child_node(node, EXTENDS_CLAUSE).is_some()
            || child_node(node, IMPLEMENTS_CLAUSE).is_some()
        {
            return;
        }
        let has_abstract = members_of(node, METHOD_DECL)
            .iter()
            .any(|method| ast::has_modifier(method, ABSTRACT_KW));
        if !has_abstract {
            out.push(Diagnostic::new(
                &NO_ABSTRACT_METHOD_META,
                name_range(node),
                format!(
                    "abstract class `{}` has no abstract method",
                    ast::name_text(node)
                ),
            ));
        }
    }
}

/// An abstract class with no methods at all holds data and is abstract to
/// stop it being instantiated. A private or protected constructor does
/// that without suggesting there is something to implement.
pub(crate) struct AbstractClassWithoutAnyMethod;

static NO_METHOD_META: RuleMeta = RuleMeta::new(
    "abstract-class-without-any-method",
    "an abstract class should have methods",
)
.pmd("design", "AbstractClassWithoutAnyMethod")
.opt_in();

impl Rule for AbstractClassWithoutAnyMethod {
    fn meta(&self) -> &'static RuleMeta {
        &NO_METHOD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_abstract_class(node) || child_node(node, EXTENDS_CLAUSE).is_some() {
            return;
        }
        let has_any = ast::members(node)
            .iter()
            .any(|member| matches!(member.kind(), METHOD_DECL | CONSTRUCTOR_DECL));
        if !has_any {
            out.push(Diagnostic::new(
                &NO_METHOD_META,
                name_range(node),
                format!(
                    "abstract class `{}` has no methods; a private or protected constructor would stop it being instantiated",
                    ast::name_text(node)
                ),
            ));
        }
    }
}

// --- Final fields that are constants ------------------------------------------

/// A final field set to a constant has the same value in every object and
/// takes room in each. Static, there is one.
pub(crate) struct FinalFieldCouldBeStatic;

static FINAL_STATIC_META: RuleMeta = RuleMeta::new(
    "final-field-could-be-static",
    "a final field set to a constant should be static",
)
.pmd("design", "FinalFieldCouldBeStatic")
.opt_in();

/// Classes of `java.lang` that have static fields, which need no import.
const JAVA_LANG: [&str; 14] = [
    "Boolean",
    "Byte",
    "Character",
    "Double",
    "Float",
    "Integer",
    "Long",
    "Math",
    "Short",
    "StrictMath",
    "String",
    "System",
    "Thread",
    "Void",
];

/// Whether the simple name `name` is known to be a type: one declared in
/// the file (which is returned), one imported by name, or one of the JDK's
/// that the file can see.
fn known_type(root: &SyntaxNode, name: &str) -> (bool, Vec<SyntaxNode>) {
    let names = ast::names(root);
    let declared = names.types(name);
    if !declared.is_empty() {
        return (true, declared.to_vec());
    }
    let imported = names.imported(name).is_some();
    let from_jdk = JAVA_LANG.contains(&name)
        || (name.starts_with(|c: char| c.is_ascii_uppercase())
            && names.imports.iter().any(|import| {
                !import.is_static
                    && import.is_wildcard
                    && (import.name.starts_with("java.") || import.name.starts_with("javax."))
            }));
    (imported || from_jdk, Vec::new())
}

/// Whether a name read at `site` is a static field: one of the file's, a
/// constant of the enum around it, or a name imported statically.
fn is_static_name(site: &SyntaxNode, name: &str) -> bool {
    if let Some(declared) = scope::resolve(site, name) {
        let Some(field) = declared
            .node
            .parent()
            .filter(|parent| parent.kind() == FIELD_DECL)
        else {
            return false;
        };
        return declared.is_field
            && (ast::has_modifier(&field, STATIC_KW)
                || ast::owner(&field).is_some_and(|owner| ast::is_interface(&owner)));
    }
    let in_enum = site.ancestors().any(|ancestor| {
        ancestor.kind() == ENUM_DECL
            && ast::members(&ancestor)
                .iter()
                .any(|member| member.kind() == ENUM_CONSTANT && ast::name_text(member) == name)
    });
    let root = site.ancestors().last().unwrap_or_else(|| site.clone());
    in_enum
        || ast::imports(&root)
            .iter()
            .any(|(_, import)| import.is_static && import.simple_name() == Some(name))
}

/// Whether `expr` is a chain of names that starts at a type the file knows:
/// `Kind.ONE`, `Thread.State.NEW`.
fn is_static_access(expr: &SyntaxNode) -> bool {
    let Some(receiver) = ast::receiver(expr) else {
        return false;
    };
    let Some(name) = ast::tokens(expr)
        .filter(|token| token.kind() == IDENT)
        .last()
    else {
        return false;
    };
    match receiver.kind() {
        // `this.counter`, where `counter` is static.
        THIS_EXPR => receiver.children().next().is_none() && is_static_name(expr, name.text()),
        NAME_EXPR => {
            let holder = ast::name_text(&receiver);
            // A variable of that name comes before a type of it.
            if scope::resolve(&receiver, &holder).is_some() {
                return false;
            }
            let root = expr.ancestors().last().unwrap_or_else(|| expr.clone());
            let (known, declared) = known_type(&root, &holder);
            if declared.is_empty() {
                return known;
            }
            declared.iter().any(|ty| {
                let constant = ast::members(ty).iter().any(|member| {
                    member.kind() == ENUM_CONSTANT && ast::name_text(member) == name.text()
                });
                let nested = ast::members(ty).iter().any(|member| {
                    member.kind().is_type_decl() && ast::name_text(member) == name.text()
                });
                let field = scope::field(ty, name.text()).is_some_and(|field| {
                    field.node.parent().is_some_and(|decl| {
                        ast::has_modifier(&decl, STATIC_KW) || ast::is_interface(ty)
                    })
                });
                constant || nested || field
            })
        }
        FIELD_ACCESS => is_static_access(&receiver),
        _ => false,
    }
}

/// Whether an expression has the same value in every object: made of
/// literals and static fields, as far as the file shows, or an empty
/// array, which is as immutable as a constant.
fn is_static_value(expr: &SyntaxNode) -> bool {
    match expr.kind() {
        LITERAL | CLASS_LITERAL => true,
        PAREN_EXPR | CAST_EXPR | BINARY_EXPR | CONDITIONAL_EXPR => expr
            .children()
            .filter(|child| !ast::is_type(child.kind()))
            .all(|child| is_static_value(&child)),
        PREFIX_EXPR => {
            !matches!(ast::operator(expr).as_str(), "++" | "--")
                && expr.children().all(|child| is_static_value(&child))
        }
        NAME_EXPR => ast::name(expr).is_some_and(|name| is_static_name(expr, name.text())),
        FIELD_ACCESS => is_static_access(expr),
        ARRAY_CREATION_EXPR => {
            let dims: Vec<SyntaxNode> = expr
                .children()
                .filter(|child| child.kind() == DIM_EXPR)
                .collect();
            match child_node(expr, ARRAY_INIT) {
                Some(init) => init.children().next().is_none(),
                None => {
                    !dims.is_empty()
                        && dims.iter().all(|dim| {
                            dim.children().next().is_some_and(|size| {
                                ast::literal(&size).is_some_and(|token| token.text() == "0")
                            })
                        })
                }
            }
        }
        ARRAY_INIT => expr.children().next().is_none(),
        _ => false,
    }
}

impl Rule for FinalFieldCouldBeStatic {
    fn meta(&self) -> &'static RuleMeta {
        &FINAL_STATIC_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !ast::has_modifier(node, FINAL_KW)
            || ast::has_modifier(node, STATIC_KW)
            || ast::owner(node).is_none_or(|owner| ast::is_interface(&owner))
        {
            return;
        }
        for declarator in declarators(node) {
            let has_value = ast::tokens(&declarator).any(|token| token.kind() == EQ);
            if has_value && initializer(&declarator).is_some_and(|value| is_static_value(&value)) {
                out.push(Diagnostic::new(
                    &FINAL_STATIC_META,
                    name_range(&declarator),
                    format!(
                        "final field `{}` is set to a constant and could be static",
                        ast::name_text(&declarator)
                    ),
                ));
            }
        }
    }
}

// --- Constructors nobody needs ------------------------------------------------

/// The visibility a declaration states: `public`, `protected`, `private`,
/// or none.
fn visibility(node: &SyntaxNode) -> Option<weavejig_syntax::SyntaxKind> {
    [PUBLIC_KW, PROTECTED_KW, PRIVATE_KW]
        .into_iter()
        .find(|kind| ast::has_modifier(node, *kind))
}

/// The visibility of a class: what it states, or public for a member of an
/// interface.
fn class_visibility(class: &SyntaxNode) -> Option<weavejig_syntax::SyntaxKind> {
    if ast::owner(class).is_some_and(|outer| ast::is_interface(&outer)) {
        return Some(PUBLIC_KW);
    }
    visibility(class)
}

/// A constructor that takes nothing, does nothing and is as visible as its
/// class is the one the compiler would have written.
pub(crate) struct UnnecessaryConstructor;

static UNNECESSARY_CONSTRUCTOR_META: RuleMeta = RuleMeta::new(
    "unnecessary-constructor",
    "a constructor identical to the default one should be left out",
)
.pmd("codestyle", "UnnecessaryConstructor")
.opt_in()
.options(&[OptionSpec {
    name: "ignored-annotations",
    default: OptionDefault::List(&[
        "javax.inject.Inject",
        "com.google.inject.Inject",
        "org.springframework.beans.factory.annotation.Autowired",
    ]),
    help: "annotations that give a constructor a purpose",
}]);

impl Rule for UnnecessaryConstructor {
    fn meta(&self) -> &'static RuleMeta {
        &UNNECESSARY_CONSTRUCTOR_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CONSTRUCTOR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(owner) = ast::owner(node) else {
            return;
        };
        // A class declared in a method is left alone.
        if ast::is_local(&owner) {
            return;
        }
        // A compact constructor of a record (`Point {}`) has no parameter
        // list of its own; it is not the constructor the compiler would
        // write, which takes every component.
        if owner.kind() == RECORD_DECL && child_node(node, PARAM_LIST).is_none() {
            return;
        }
        if members_of(&owner, CONSTRUCTOR_DECL).len() != 1
            || !ast::params(node).is_empty()
            || child_node(node, THROWS_CLAUSE).is_some()
            || has_listed_annotation(node, ctx.options.list("ignored-annotations"))
            // A documented constructor is there to carry its documentation.
            || ast::is_documented(node)
        {
            return;
        }
        // The default constructor of an enum is private; of a class, as
        // visible as the class.
        let same_visibility = match owner.kind() {
            ENUM_DECL => matches!(visibility(node), None | Some(PRIVATE_KW)),
            _ => visibility(node) == class_visibility(&owner),
        };
        let Some(body) = ast::body(node) else {
            return;
        };
        let statements = ast::statements(&body);
        let trivial = match statements.as_slice() {
            [] => true,
            [only] => {
                explicit_constructor_call(node) == Some(SUPER_EXPR)
                    && only
                        .descendants()
                        .find(|child| child.kind() == ARG_LIST)
                        .is_some_and(|list| ast::arguments(&list).is_empty())
            }
            _ => false,
        };
        if same_visibility && trivial {
            out.push(Diagnostic::new(
                &UNNECESSARY_CONSTRUCTOR_META,
                name_range(node),
                "this constructor is the one the compiler would generate",
            ));
        }
    }
}

// --- Classes nobody can use ---------------------------------------------------

/// A class whose constructors are all private can only be reached through
/// something static. With nothing static to reach it through, it cannot
/// be used at all.
pub(crate) struct MissingStaticMethodInNonInstantiatableClass;

static UNUSABLE_META: RuleMeta = RuleMeta::new(
    "missing-static-method-in-non-instantiatable-class",
    "a class with only private constructors needs a static method or field",
)
.pmd("errorprone", "MissingStaticMethodInNonInstantiatableClass")
.opt_in()
.options(&[OptionSpec {
    name: "annotations",
    default: OptionDefault::List(&[
        "org.springframework.beans.factory.annotation.Autowired",
        "javax.inject.Inject",
        "com.google.inject.Inject",
        "lombok.Builder",
    ]),
    help: "annotations of a constructor that mean something else calls it",
}]);

impl Rule for MissingStaticMethodInNonInstantiatableClass {
    fn meta(&self) -> &'static RuleMeta {
        &UNUSABLE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !node
            .parent()
            .is_some_and(|parent| parent.kind() == COMPILATION_UNIT)
        {
            return;
        }
        let constructors = members_of(node, CONSTRUCTOR_DECL);
        let listed = ctx.options.list("annotations");
        if constructors.is_empty()
            || !constructors.iter().all(|constructor| {
                ast::has_modifier(constructor, PRIVATE_KW)
                    && !has_listed_annotation(constructor, listed)
            })
        {
            return;
        }
        let reachable = ast::members(node).iter().any(|member| {
            matches!(member.kind(), METHOD_DECL | FIELD_DECL)
                && ast::has_modifier(member, STATIC_KW)
                && !ast::has_modifier(member, PRIVATE_KW)
        });
        // A nested class that makes one, as a builder does, or extends it,
        // is a way in too.
        let name = ast::name_text(node);
        let built_inside = ast::members(node)
            .iter()
            .filter(|member| member.kind().is_type_decl())
            .any(|nested| {
                classes::superclass(nested).is_some_and(|parent| parent == name)
                    || nested.descendants().any(|inner| {
                        inner.kind() == NEW_EXPR
                            && classes::instantiated(&inner)
                                .is_some_and(|ty| classes::type_name(&ty) == name)
                    })
            });
        if !reachable && !built_inside {
            out.push(Diagnostic::new(
                &UNUSABLE_META,
                name_range(node),
                format!(
                    "class `{name}` has only private constructors and nothing static to reach it through"
                ),
            ));
        }
    }
}

// --- Fields of types that should not be fields --------------------------------

/// Where a diagnostic about a field goes: the name of its first variable.
fn field_range(field: &SyntaxNode) -> TextRange {
    declarators(field)
        .next()
        .map_or_else(|| field.text_range(), |first| name_range(&first))
}

/// A `StringBuilder` kept in a field lives as long as its object and keeps
/// whatever it grew to. Built where it is used, it is collected with the
/// call.
pub(crate) struct AvoidStringBufferField;

static STRING_BUFFER_META: RuleMeta = RuleMeta::new(
    "avoid-string-buffer-field",
    "`StringBuffer` and `StringBuilder` should not be fields",
)
.pmd("bestpractices", "AvoidStringBufferField")
.opt_in();

impl Rule for AvoidStringBufferField {
    fn meta(&self) -> &'static RuleMeta {
        &STRING_BUFFER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(ty) = ast::declared_type(node).filter(|ty| ty.kind() == NAMED_TYPE) else {
            return;
        };
        if ["java.lang.StringBuffer", "java.lang.StringBuilder"]
            .iter()
            .any(|class| classes::type_refers_to(&ty, class))
        {
            out.push(Diagnostic::new(
                &STRING_BUFFER_META,
                field_range(node),
                format!(
                    "a `{}` field keeps everything appended to it for as long as its object lives",
                    classes::simple_name(&scope::type_text(&ty))
                ),
            ));
        }
    }
}

/// A `MessageDigest` is not safe to share between threads, and a field is
/// shared by every thread that has the object. One made where it is used
/// needs no locking.
pub(crate) struct AvoidMessageDigestField;

static MESSAGE_DIGEST_META: RuleMeta = RuleMeta::new(
    "avoid-message-digest-field",
    "`MessageDigest` should not be a field",
)
.pmd("bestpractices", "AvoidMessageDigestField")
.opt_in();

impl Rule for AvoidMessageDigestField {
    fn meta(&self) -> &'static RuleMeta {
        &MESSAGE_DIGEST_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let is_digest = ast::declared_type(node).is_some_and(|ty| {
            ty.kind() == NAMED_TYPE && classes::type_refers_to(&ty, "java.security.MessageDigest")
        });
        if is_digest {
            out.push(Diagnostic::new(
                &MESSAGE_DIGEST_META,
                field_range(node),
                "a `MessageDigest` field is shared between threads; make one where it is used",
            ));
        }
    }
}

/// A field named after its class reads as if it were the class.
pub(crate) struct AvoidFieldNameMatchingTypeName;

static FIELD_TYPE_META: RuleMeta = RuleMeta::new(
    "avoid-field-name-matching-type-name",
    "a field should not have the name of its class",
)
.pmd("errorprone", "AvoidFieldNameMatchingTypeName")
.opt_in();

impl Rule for AvoidFieldNameMatchingTypeName {
    fn meta(&self) -> &'static RuleMeta {
        &FIELD_TYPE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(owner) =
            ast::owner(node).filter(|owner| matches!(owner.kind(), CLASS_DECL | INTERFACE_DECL))
        else {
            return;
        };
        let type_name = ast::name_text(&owner);
        for declarator in declarators(node) {
            let name = ast::name_text(&declarator);
            if name.eq_ignore_ascii_case(&type_name) {
                out.push(Diagnostic::new(
                    &FIELD_TYPE_META,
                    name_range(&declarator),
                    format!("field `{name}` has the name of its class, `{type_name}`"),
                ));
            }
        }
    }
}

// --- Initializers -------------------------------------------------------------

/// An initializer block runs before every constructor, from a place no
/// constructor mentions. The same code in a constructor, or in a method
/// the constructors call, is where a reader looks.
pub(crate) struct NonStaticInitializer;

static INITIALIZER_META: RuleMeta = RuleMeta::new(
    "non-static-initializer",
    "classes should not have instance initializer blocks",
)
.pmd("errorprone", "NonStaticInitializer")
.opt_in();

fn is_static_initializer(block: &SyntaxNode) -> bool {
    ast::has_modifier(block, STATIC_KW) || ast::tokens(block).any(|token| token.kind() == STATIC_KW)
}

/// Whether `block` is an instance initializer of an anonymous class or of
/// an enum constant's body.
fn in_anonymous_class(block: &SyntaxNode) -> bool {
    ast::owner(block).is_some_and(|owner| matches!(owner.kind(), NEW_EXPR | ENUM_CONSTANT))
}

impl Rule for NonStaticInitializer {
    fn meta(&self) -> &'static RuleMeta {
        &INITIALIZER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[INITIALIZER_BLOCK]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_static_initializer(node) && !in_anonymous_class(node) {
            out.push(Diagnostic::new(
                &INITIALIZER_META,
                name_range(node),
                "an initializer block runs before every constructor; put this in a constructor",
            ));
        }
    }
}

/// `new ArrayList<>() {{ add(x); }}` declares a class to save a variable:
/// another `.class` file, and an object that holds on to the one that made
/// it.
pub(crate) struct DoubleBraceInitialization;

static DOUBLE_BRACE_META: RuleMeta = RuleMeta::new(
    "double-brace-initialization",
    "objects should not be filled by an anonymous class's initializer",
)
.pmd("bestpractices", "DoubleBraceInitialization")
.opt_in();

impl Rule for DoubleBraceInitialization {
    fn meta(&self) -> &'static RuleMeta {
        &DOUBLE_BRACE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NEW_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let members = ast::members(node);
        if let [only] = members.as_slice()
            && only.kind() == INITIALIZER_BLOCK
            && !is_static_initializer(only)
        {
            out.push(Diagnostic::new(
                &DOUBLE_BRACE_META,
                name_range(only),
                "double-brace initialization declares a class to fill one object",
            ));
        }
    }
}

// --- Constants in interfaces --------------------------------------------------

/// An interface says what a type can do. Constants put in one become part
/// of every class that implements it, for good.
pub(crate) struct ConstantsInInterface;

static CONSTANTS_META: RuleMeta = RuleMeta::new(
    "constants-in-interface",
    "interfaces should not hold constants",
)
.pmd("bestpractices", "ConstantsInInterface")
.opt_in()
.options(&[OptionSpec {
    name: "ignore-if-has-methods",
    default: OptionDefault::Bool(true),
    help: "allow constants in an interface that also declares methods",
}]);

impl Rule for ConstantsInInterface {
    fn meta(&self) -> &'static RuleMeta {
        &CONSTANTS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(owner) = ast::owner(node).filter(|owner| owner.kind() == INTERFACE_DECL) else {
            return;
        };
        if ctx.options.bool("ignore-if-has-methods") && !members_of(&owner, METHOD_DECL).is_empty()
        {
            return;
        }
        out.push(Diagnostic::new(
            &CONSTANTS_META,
            field_range(node),
            format!(
                "interface `{}` holds a constant; a class or an enum is the place for it",
                ast::name_text(&owner)
            ),
        ));
    }
}

// --- Protected members of final classes ---------------------------------------

/// `protected` is for subclasses, and a final class has none. What is
/// meant is private, or visible to the package.
pub(crate) struct ProtectedMemberInFinalClass;

static PROTECTED_META: RuleMeta = RuleMeta::new(
    "protected-member-in-final-class",
    "members of a final class should not be `protected`",
)
.pmd("design", "ProtectedMemberInFinalClass")
.opt_in();

impl Rule for ProtectedMemberInFinalClass {
    fn meta(&self) -> &'static RuleMeta {
        &PROTECTED_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[
            CLASS_DECL,
            INTERFACE_DECL,
            ENUM_DECL,
            RECORD_DECL,
            ANNOTATION_TYPE_DECL,
            FIELD_DECL,
            METHOD_DECL,
            CONSTRUCTOR_DECL,
        ]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let is_member = matches!(node.kind(), FIELD_DECL | METHOD_DECL | CONSTRUCTOR_DECL)
            || node.kind().is_type_decl();
        if !is_member || !ast::has_modifier(node, PROTECTED_KW) {
            return;
        }
        let in_final_class = ast::owner(node)
            .is_some_and(|owner| owner.kind() == CLASS_DECL && ast::has_modifier(&owner, FINAL_KW));
        // An overriding method cannot be less visible than what it overrides.
        if !in_final_class || (node.kind() == METHOD_DECL && ast::has_annotation(node, "Override"))
        {
            return;
        }
        let range = match node.kind() {
            FIELD_DECL => field_range(node),
            _ => name_range(node),
        };
        out.push(Diagnostic::new(
            &PROTECTED_META,
            range,
            "a final class has no subclasses to see a `protected` member",
        ));
    }
}

// --- Final parameters of abstract methods -------------------------------------

/// `final` on a parameter is a promise about a body. A method without a
/// body makes none, and the methods that implement it need not repeat it.
pub(crate) struct FinalParameterInAbstractMethod;

static FINAL_PARAMETER_META: RuleMeta = RuleMeta::new(
    "final-parameter-in-abstract-method",
    "parameters of a method without a body should not be `final`",
)
.pmd("codestyle", "FinalParameterInAbstractMethod")
.opt_in();

impl Rule for FinalParameterInAbstractMethod {
    fn meta(&self) -> &'static RuleMeta {
        &FINAL_PARAMETER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::body(node).is_some() {
            return;
        }
        let finals: Vec<String> = ast::params(node)
            .iter()
            .filter(|param| ast::has_modifier(param, FINAL_KW))
            .map(|param| format!("`{}`", ast::name_text(param)))
            .collect();
        if !finals.is_empty() {
            out.push(Diagnostic::new(
                &FINAL_PARAMETER_META,
                name_range(node),
                format!(
                    "`final` on {} means nothing without a method body",
                    finals.join(", ")
                ),
            ));
        }
    }
}

// --- Singletons ---------------------------------------------------------------

const GET_INSTANCE: &str = "getInstance";

/// A class with several `getInstance` methods has several ways to get
/// "the" instance, and the overloads seldom return the same one.
pub(crate) struct SingleMethodSingleton;

static SINGLE_METHOD_META: RuleMeta = RuleMeta::new(
    "single-method-singleton",
    "a class should not overload `getInstance`",
)
.pmd("errorprone", "SingleMethodSingleton")
.opt_in();

impl Rule for SingleMethodSingleton {
    fn meta(&self) -> &'static RuleMeta {
        &SINGLE_METHOD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL, INTERFACE_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let count = members_of(node, METHOD_DECL)
            .iter()
            .filter(|method| ast::name_text(method) == GET_INSTANCE)
            .count();
        if count > 1 {
            out.push(Diagnostic::new(
                &SINGLE_METHOD_META,
                name_range(node),
                format!(
                    "`{}` has {count} `getInstance` methods",
                    ast::name_text(node)
                ),
            ));
        }
    }
}

/// `getInstance` promises the one instance. A `getInstance` that makes a
/// new object on each call hands every caller its own.
pub(crate) struct SingletonClassReturningNewInstance;

static NEW_INSTANCE_META: RuleMeta = RuleMeta::new(
    "singleton-class-returning-new-instance",
    "`getInstance` should not return a new object on each call",
)
.pmd("errorprone", "SingletonClassReturningNewInstance")
.opt_in();

/// The nodes of a method's own code: not those of lambdas or of classes
/// declared inside it.
fn own_code(method: &SyntaxNode) -> impl Iterator<Item = SyntaxNode> {
    let method = method.clone();
    method.clone().descendants().filter(move |node| {
        !node
            .ancestors()
            .skip(1)
            .take_while(|ancestor| *ancestor != method)
            .any(|ancestor| matches!(ancestor.kind(), LAMBDA_EXPR | CLASS_BODY))
    })
}

/// Whether `value`, returned by `method`, is an object made for the
/// occasion: a `new`, a choice between values of which one is, or a local
/// variable that was given one.
fn is_fresh(value: &SyntaxNode, method: &SyntaxNode) -> bool {
    let value = ast::unparenthesized(value);
    match value.kind() {
        NEW_EXPR => true,
        CONDITIONAL_EXPR => value
            .children()
            .skip(1)
            .any(|branch| is_fresh(&branch, method)),
        NAME_EXPR => {
            let name = ast::name_text(&value);
            let Some(declared) =
                scope::resolve(&value, &name).filter(|declared| !declared.is_field)
            else {
                return false;
            };
            let made = |expr: Option<SyntaxNode>| {
                expr.is_some_and(|expr| ast::unparenthesized(&expr).kind() == NEW_EXPR)
            };
            let initialized = declared.node.kind() == VARIABLE_DECLARATOR
                && ast::tokens(&declared.node).any(|token| token.kind() == EQ)
                && made(initializer(&declared.node));
            initialized
                || own_code(method).any(|node| {
                    node.kind() == ASSIGN_EXPR
                        && ast::operator(&node) == "="
                        && node.children().next().is_some_and(|target| {
                            target.kind() == NAME_EXPR
                                && ast::name_text(&target) == name
                                && scope::resolve(&target, &name).as_ref() == Some(&declared)
                        })
                        && made(node.children().nth(1))
                })
        }
        _ => false,
    }
}

impl Rule for SingletonClassReturningNewInstance {
    fn meta(&self) -> &'static RuleMeta {
        &NEW_INSTANCE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::name_text(node) != GET_INSTANCE {
            return;
        }
        let fresh = own_code(node).any(|statement| {
            statement.kind() == RETURN_STMT
                && statement
                    .children()
                    .next()
                    .is_some_and(|value| is_fresh(&value, node))
        });
        if fresh {
            out.push(Diagnostic::new(
                &NEW_INSTANCE_META,
                name_range(node),
                "`getInstance` returns a new object, so there is no single instance",
            ));
        }
    }
}

/// `if (instance == null) instance = new …` lets two threads both find
/// `null` and both make an instance, or lets one see an object the other
/// has not finished making.
pub(crate) struct NonThreadSafeSingleton;

static THREAD_SAFE_META: RuleMeta = RuleMeta::new(
    "non-thread-safe-singleton",
    "a static field should not be set after an unsynchronized null check",
)
.pmd("multithreading", "NonThreadSafeSingleton")
.opt_in()
.options(&[OptionSpec {
    name: "check-non-static-fields",
    default: OptionDefault::Bool(false),
    help: "look at instance fields too, for lazily made values",
}]);

/// The field an expression names, if it names one of this file's: `name`,
/// `this.name` or `Type.name`. The value is whether the field is static.
fn named_field(expr: &SyntaxNode) -> Option<bool> {
    let expr = ast::unparenthesized(expr);
    let declared = match expr.kind() {
        NAME_EXPR => scope::resolve(&expr, &ast::name_text(&expr))?,
        FIELD_ACCESS => {
            let receiver = ast::receiver(&expr)?;
            let name = ast::tokens(&expr)
                .filter(|token| token.kind() == IDENT)
                .last()?;
            let owner = ast::enclosing_type(&expr)?;
            let own = match receiver.kind() {
                THIS_EXPR => receiver.children().next().is_none(),
                NAME_EXPR => ast::name_text(&receiver) == ast::name_text(&owner),
                _ => false,
            };
            if !own {
                return None;
            }
            scope::field(&owner, name.text())?
        }
        _ => return None,
    };
    if !declared.is_field {
        return None;
    }
    let field = declared
        .node
        .parent()
        .filter(|parent| parent.kind() == FIELD_DECL)?;
    Some(ast::has_modifier(&field, STATIC_KW))
}

impl Rule for NonThreadSafeSingleton {
    fn meta(&self) -> &'static RuleMeta {
        &THREAD_SAFE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[IF_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(method) = node
            .ancestors()
            .find(|ancestor| {
                matches!(
                    ancestor.kind(),
                    METHOD_DECL | CONSTRUCTOR_DECL | INITIALIZER_BLOCK | LAMBDA_EXPR | CLASS_BODY
                )
            })
            .filter(|ancestor| ancestor.kind() == METHOD_DECL)
        else {
            return;
        };
        if ast::has_modifier(&method, SYNCHRONIZED_KW) {
            return;
        }
        let locked = |inner: &SyntaxNode| {
            inner
                .ancestors()
                .take_while(|ancestor| *ancestor != method)
                .any(|ancestor| ancestor.kind() == SYNCHRONIZED_STMT)
        };
        if locked(node) {
            return;
        }
        let instance_fields = ctx.options.bool("check-non-static-fields");
        let wanted = |expr: &SyntaxNode| {
            named_field(expr).is_some_and(|is_static| is_static || instance_fields)
        };
        let mut parts = node.children();
        let (Some(condition), Some(then)) = (parts.next(), parts.next()) else {
            return;
        };
        let null_checked = std::iter::once(condition.clone())
            .chain(condition.descendants())
            .any(|test| {
                test.kind() == BINARY_EXPR && ast::operator(&test) == "==" && {
                    let operands: Vec<SyntaxNode> = test.children().collect();
                    operands.len() == 2
                        && operands
                            .iter()
                            .any(|side| ast::is_literal(&ast::unparenthesized(side), NULL_KW))
                        && operands.iter().any(&wanted)
                }
            });
        let assigned = std::iter::once(then.clone())
            .chain(then.descendants())
            .any(|inner| {
                inner.kind() == ASSIGN_EXPR
                    && inner
                        .children()
                        .next()
                        .is_some_and(|target| wanted(&target))
                    && !locked(&inner)
            });
        if null_checked && assigned {
            out.push(Diagnostic::new(
                &THREAD_SAFE_META,
                name_range(node),
                "two threads can both pass this null check and both set the field",
            ));
        }
    }
}

// --- Classes without constructors ---------------------------------------------

/// A class with no constructor has the default one, which nobody wrote
/// and nobody documented. One written out says how the class is meant to
/// be made.
pub(crate) struct AtLeastOneConstructor;

static ONE_CONSTRUCTOR_META: RuleMeta = RuleMeta::new(
    "at-least-one-constructor",
    "a class should declare a constructor",
)
.pmd("codestyle", "AtLeastOneConstructor")
.opt_in()
.options(&[OptionSpec {
    name: "ignored-annotations",
    default: OptionDefault::List(&[
        "lombok.Data",
        "lombok.Value",
        "lombok.Builder",
        "lombok.NoArgsConstructor",
        "lombok.RequiredArgsConstructor",
        "lombok.AllArgsConstructor",
    ]),
    help: "annotations of a class that give it constructors",
}]);

impl Rule for AtLeastOneConstructor {
    fn meta(&self) -> &'static RuleMeta {
        &ONE_CONSTRUCTOR_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // A static class is skipped, and so is a class nested in an
        // interface, which is static without saying so.
        if node.kind() != CLASS_DECL
            || ast::has_modifier(node, STATIC_KW)
            || ast::owner(node).is_some_and(|outer| ast::is_interface(&outer))
            || !members_of(node, CONSTRUCTOR_DECL).is_empty()
            || has_listed_annotation(node, ctx.options.list("ignored-annotations"))
        {
            return;
        }
        // A class of static members only is never instantiated.
        let members: Vec<SyntaxNode> = ast::members(node)
            .into_iter()
            .filter(|member| matches!(member.kind(), FIELD_DECL | METHOD_DECL))
            .collect();
        if !members.is_empty()
            && members
                .iter()
                .all(|member| ast::has_modifier(member, STATIC_KW))
        {
            return;
        }
        out.push(Diagnostic::new(
            &ONE_CONSTRUCTOR_META,
            name_range(node),
            format!("class `{}` declares no constructor", ast::name_text(node)),
        ));
    }
}

// --- Where fields go ----------------------------------------------------------

/// Fields are what a class is made of. Declared together at the top, they
/// can be read before the methods that use them; scattered among the
/// methods, they have to be hunted for.
pub(crate) struct FieldDeclarationsShouldBeAtStartOfClass;

static FIELDS_FIRST_META: RuleMeta = RuleMeta::new(
    "field-declarations-should-be-at-start-of-class",
    "fields should be declared before methods, constructors and nested types",
)
.pmd("codestyle", "FieldDeclarationsShouldBeAtStartOfClass")
.opt_in()
.options(&[
    OptionSpec {
        name: "ignore-anonymous-class-declarations",
        default: OptionDefault::Bool(true),
        help: "allow a field set to an anonymous class anywhere",
    },
    OptionSpec {
        name: "ignore-interface-declarations",
        default: OptionDefault::Bool(false),
        help: "allow fields after a nested interface",
    },
    OptionSpec {
        name: "ignore-enum-declarations",
        default: OptionDefault::Bool(true),
        help: "allow fields after a nested enum",
    },
]);

impl Rule for FieldDeclarationsShouldBeAtStartOfClass {
    fn meta(&self) -> &'static RuleMeta {
        &FIELDS_FIRST_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_BODY]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let mut seen_other = false;
        for member in node.children() {
            match member.kind() {
                FIELD_DECL => {
                    if !seen_other {
                        continue;
                    }
                    let anonymous = declarators(&member).any(|declarator| {
                        ast::tokens(&declarator).any(|token| token.kind() == EQ)
                            && initializer(&declarator).is_some_and(|value| {
                                value.kind() == NEW_EXPR && child_node(&value, CLASS_BODY).is_some()
                            })
                    });
                    if anonymous && ctx.options.bool("ignore-anonymous-class-declarations") {
                        continue;
                    }
                    out.push(Diagnostic::new(
                        &FIELDS_FIRST_META,
                        field_range(&member),
                        "this field is declared after methods or nested types; fields go first",
                    ));
                }
                ENUM_DECL => seen_other |= !ctx.options.bool("ignore-enum-declarations"),
                INTERFACE_DECL | ANNOTATION_TYPE_DECL => {
                    seen_other |= !ctx.options.bool("ignore-interface-declarations");
                }
                METHOD_DECL | CONSTRUCTOR_DECL | CLASS_DECL | RECORD_DECL => {
                    seen_other = true;
                }
                _ => {}
            }
        }
    }
}

// --- Static state -------------------------------------------------------------

/// A static field that is neither final nor private can be changed by any
/// code that can see the class, with nothing to check the new value or
/// notice the change.
pub(crate) struct MutableStaticState;

static MUTABLE_STATIC_META: RuleMeta = RuleMeta::new(
    "mutable-static-state",
    "static fields should be final or private",
)
.pmd("design", "MutableStaticState")
.opt_in();

impl Rule for MutableStaticState {
    fn meta(&self) -> &'static RuleMeta {
        &MUTABLE_STATIC_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::has_modifier(node, STATIC_KW)
            && !ast::has_modifier(node, FINAL_KW)
            && !ast::has_modifier(node, PRIVATE_KW)
            && !ast::owner(node).is_some_and(|owner| ast::is_interface(&owner))
        {
            out.push(Diagnostic::new(
                &MUTABLE_STATIC_META,
                field_range(node),
                "a static field that is neither final nor private can be changed from anywhere",
            ));
        }
    }
}

// --- Public members of types that are not public ------------------------------

/// `public` on a member of a class that is not public promises more than
/// the class delivers, and the day the class is made public, all of it
/// comes true at once.
pub(crate) struct PublicMemberInNonPublicType;

static PUBLIC_MEMBER_META: RuleMeta = RuleMeta::new(
    "public-member-in-non-public-type",
    "members of a type that is not public should not be `public`",
)
.pmd("design", "PublicMemberInNonPublicType")
.opt_in();

/// The methods every class inherits as public from `Object`, by name and
/// number of parameters.
const OBJECT_METHODS: [(&str, usize); 3] = [("toString", 0), ("hashCode", 0), ("equals", 1)];

/// The names of the types a class body's owner extends or implements, as
/// written, without type arguments.
fn supertypes(owner: &SyntaxNode) -> Vec<String> {
    match owner.kind() {
        NEW_EXPR => classes::instantiated(owner)
            .map(|ty| vec![classes::type_name(&ty)])
            .unwrap_or_default(),
        ENUM_CONSTANT => owner
            .ancestors()
            .find(|ancestor| ancestor.kind() == ENUM_DECL)
            .map(|parent| vec![ast::name_text(&parent)])
            .unwrap_or_default(),
        _ => owner
            .children()
            .filter(|child| matches!(child.kind(), EXTENDS_CLAUSE | IMPLEMENTS_CLAUSE))
            .flat_map(|clause| {
                clause
                    .children()
                    .filter(|child| child.kind() == NAMED_TYPE)
                    .map(|ty| classes::type_name(&ty))
                    .collect::<Vec<_>>()
            })
            .collect(),
    }
}

/// Methods of the JDK's most implemented types, which are public: the
/// type's name, then each method's name and number of parameters.
const JDK_METHODS: [(&str, &[(&str, usize)]); 14] = [
    ("java.lang.Runnable", &[("run", 0)]),
    ("java.lang.Thread", &[("run", 0)]),
    ("java.util.concurrent.Callable", &[("call", 0)]),
    ("java.util.Comparator", &[("compare", 2)]),
    ("java.lang.Comparable", &[("compareTo", 1)]),
    ("java.lang.Iterable", &[("iterator", 0)]),
    (
        "java.util.Iterator",
        &[("hasNext", 0), ("next", 0), ("remove", 0)],
    ),
    ("java.io.Closeable", &[("close", 0)]),
    ("java.lang.AutoCloseable", &[("close", 0)]),
    (
        "java.io.InputStream",
        &[
            ("read", 0),
            ("read", 1),
            ("read", 3),
            ("close", 0),
            ("available", 0),
        ],
    ),
    (
        "java.io.OutputStream",
        &[("write", 1), ("write", 3), ("flush", 0), ("close", 0)],
    ),
    (
        "java.io.Reader",
        &[("read", 0), ("read", 1), ("read", 3), ("close", 0)],
    ),
    (
        "java.io.Writer",
        &[("write", 1), ("write", 3), ("flush", 0), ("close", 0)],
    ),
    ("java.util.function.Supplier", &[("get", 0)]),
];

/// Methods that are protected where a class PMD knows declares them, so
/// that a public one of that shape in a subclass was made public there.
const PROTECTED_METHODS: [(&str, &[(&str, usize)]); 5] = [
    (
        "java.lang.ClassLoader",
        &[
            ("findClass", 1),
            ("loadClass", 2),
            ("findResource", 1),
            ("findResources", 1),
        ],
    ),
    // It makes `findResource` and `findResources` public itself.
    (
        "java.net.URLClassLoader",
        &[("findClass", 1), ("loadClass", 2)],
    ),
    ("java.lang.ThreadLocal", &[("initialValue", 0)]),
    ("java.util.LinkedHashMap", &[("removeEldestEntry", 1)]),
    (
        "com.google.common.util.concurrent.AbstractFuture",
        &[("set", 1), ("setException", 1), ("setFuture", 1)],
    ),
];

/// Whether a table of methods has `name` with `arity` parameters for the
/// class written as `written`, going by the file's imports.
fn listed(
    table: &[(&str, &[(&str, usize)])],
    root: &SyntaxNode,
    written: &str,
    name: &str,
    arity: usize,
) -> bool {
    table.iter().any(|(class, methods)| {
        methods.contains(&(name, arity))
            && (classes::refers_to(root, written, class)
                // A name that nothing imports is of the file's own package.
                || class.rsplit_once('.').is_some_and(|(package, simple)| {
                    written == simple && ast::package_name(root) == package
                }))
    })
}

/// Whether the method `name` with `arity` parameters that a type body's
/// owner inherits is public: `None` where neither the file nor the JDK's
/// best-known types say.
fn inherited_is_public(owner: &SyntaxNode, name: &str, arity: usize, depth: usize) -> Option<bool> {
    if depth > 6 {
        return None;
    }
    let root = owner.ancestors().last().unwrap_or_else(|| owner.clone());
    let mut found = None;
    for parent in supertypes(owner) {
        let simple = classes::simple_name(&parent);
        if listed(&JDK_METHODS, &root, &parent, name, arity) {
            return Some(true);
        }
        if listed(&PROTECTED_METHODS, &root, &parent, name, arity) {
            found = Some(false);
        }
        // A type of the same name as the owner is one from elsewhere.
        for ty in ast::names(&root).types(simple) {
            if ty == owner {
                continue;
            }
            let implicit = ast::is_interface(ty);
            let declared = members_of(ty, METHOD_DECL)
                .into_iter()
                .find(|method| {
                    ast::name_text(method) == name
                        && ast::params(method).len() == arity
                        && !ast::has_modifier(method, STATIC_KW)
                })
                .map(|method| implicit || ast::has_modifier(&method, PUBLIC_KW));
            let component = ty.kind() == RECORD_DECL
                && arity == 0
                && ast::params(ty)
                    .iter()
                    .any(|component| ast::name_text(component) == name);
            match declared
                .or(component.then_some(true))
                .or_else(|| inherited_is_public(ty, name, arity, depth + 1))
            {
                Some(true) => return Some(true),
                Some(false) => found = Some(false),
                None => {}
            }
        }
    }
    found
}

/// Whether a method is known to override a public one, which leaves it no
/// choice but to be public: it has the shape of a public method of
/// `Object` or of a supertype the file shows, or, where the file does not
/// show what it overrides, it is marked `@Override`.
fn overrides_public(ctx: &Context<'_>, method: &SyntaxNode, owner: &SyntaxNode) -> bool {
    if ast::has_modifier(method, STATIC_KW) {
        return false;
    }
    let name = ast::name_text(method);
    let arity = ast::params(method).len();
    // `equals(Point)` overloads `equals(Object)` rather than overriding it.
    let overrides_object = name != "equals"
        || ast::params(method).first().is_some_and(|param| {
            ast::declared_type(param).is_some_and(|ty| {
                matches!(ast::compact(&ty).as_str(), "Object" | "java.lang.Object")
            })
        });
    if OBJECT_METHODS.contains(&(name.as_str(), arity)) && overrides_object {
        return true;
    }
    if let Some(public) = inherited_is_public(owner, &name, arity, 0) {
        return public;
    }
    // `clone` and `finalize` are protected in `Object`: overriding those
    // is a choice to widen them. No class of the JDK widens `finalize`.
    let extends_jdk = || {
        classes::superclass(owner).is_some_and(|parent| super::needless::is_jdk_class(ctx, &parent))
    };
    let protected_in_object = arity == 0
        && matches!(name.as_str(), "clone" | "finalize")
        && (child_node(owner, EXTENDS_CLAUSE).is_none() || (name == "finalize" && extends_jdk()))
        && owner.kind() != NEW_EXPR;
    ast::has_annotation(method, "Override") && !protected_in_object
}

/// Whether the type that owns a member can be seen from outside its
/// package: it and every type around it is public, or a member of an
/// interface.
fn is_public_type(owner: &SyntaxNode) -> bool {
    let mut current = owner.clone();
    loop {
        if !current.kind().is_type_decl() || ast::is_local(&current) {
            return false;
        }
        if class_visibility(&current) != Some(PUBLIC_KW) {
            return false;
        }
        match ast::owner(&current) {
            Some(outer) => current = outer,
            None => return true,
        }
    }
}

impl Rule for PublicMemberInNonPublicType {
    fn meta(&self) -> &'static RuleMeta {
        &PUBLIC_MEMBER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[
            FIELD_DECL,
            METHOD_DECL,
            CONSTRUCTOR_DECL,
            CLASS_DECL,
            INTERFACE_DECL,
            ENUM_DECL,
            ANNOTATION_TYPE_DECL,
        ]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let is_member = matches!(
            node.kind(),
            FIELD_DECL
                | METHOD_DECL
                | CONSTRUCTOR_DECL
                | CLASS_DECL
                | INTERFACE_DECL
                | ENUM_DECL
                | ANNOTATION_TYPE_DECL
        );
        if !is_member || !ast::has_modifier(node, PUBLIC_KW) {
            return;
        }
        let Some(owner) = ast::owner(node) else {
            return;
        };
        if ast::is_interface(&owner) || is_public_type(&owner) {
            return;
        }
        if node.kind() == METHOD_DECL
            && (overrides_public(ctx, node, &owner) || classes::is_main_method(node))
        {
            return;
        }
        let (range, name) = match node.kind() {
            FIELD_DECL => (
                field_range(node),
                declarators(node)
                    .next()
                    .map(|first| ast::name_text(&first))
                    .unwrap_or_default(),
            ),
            _ => (name_range(node), ast::name_text(node)),
        };
        out.push(Diagnostic::new(
            &PUBLIC_MEMBER_META,
            range,
            format!("`{name}` is public, but the type that declares it is not"),
        ));
    }
}

// --- Package-private, on purpose ----------------------------------------------

/// A member with no access modifier is visible to its package. That is
/// also what forgetting to write `private` looks like, so a comment in the
/// modifier's place, `/* default */`, says it was meant.
pub(crate) struct CommentDefaultAccessModifier;

static DEFAULT_ACCESS_META: RuleMeta = RuleMeta::new(
    "comment-default-access-modifier",
    "package-private members should say so in a comment",
)
.pmd("codestyle", "CommentDefaultAccessModifier")
.opt_in()
.options(&[
    OptionSpec {
        name: "regex",
        default: OptionDefault::Regex(r"^/\*\s*(default|package)\s*\*/$"),
        help: "what the comment must match",
    },
    OptionSpec {
        name: "check-top-level-types",
        default: OptionDefault::Bool(false),
        help: "ask for the comment on top-level types too",
    },
    OptionSpec {
        name: "ignored-annotations",
        default: OptionDefault::List(&[
            "com.google.common.annotations.VisibleForTesting",
            "android.support.annotation.VisibleForTesting",
            "co.elastic.clients.util.VisibleForTesting",
            "org.junit.jupiter.api.Test",
            "org.junit.jupiter.api.extension.RegisterExtension",
            "org.junit.jupiter.params.ParameterizedTest",
            "org.junit.jupiter.api.RepeatedTest",
            "org.junit.jupiter.api.TestFactory",
            "org.junit.jupiter.api.TestTemplate",
            "org.junit.jupiter.api.BeforeEach",
            "org.junit.jupiter.api.BeforeAll",
            "org.junit.jupiter.api.AfterEach",
            "org.junit.jupiter.api.AfterAll",
            "org.testng.annotations.Test",
            "org.testng.annotations.AfterClass",
            "org.testng.annotations.AfterGroups",
            "org.testng.annotations.AfterMethod",
            "org.testng.annotations.AfterSuite",
            "org.testng.annotations.AfterTest",
            "org.testng.annotations.BeforeClass",
            "org.testng.annotations.BeforeGroups",
            "org.testng.annotations.BeforeMethod",
            "org.testng.annotations.BeforeSuite",
            "org.testng.annotations.BeforeTest",
        ]),
        help: "annotations of a member that explain why it is package-private",
    },
]);

/// The comments in a modifier's place: those before a declaration, back to
/// the code before it, and those among its annotations and modifiers.
fn modifier_comments(node: &SyntaxNode) -> Vec<String> {
    let mut comments = Vec::new();
    let mut previous = node.prev_sibling_or_token();
    while let Some(element) = previous {
        let Some(token) = element.as_token().filter(|token| token.kind().is_trivia()) else {
            break;
        };
        if token.kind() == BLOCK_COMMENT {
            comments.push(token.text().to_string());
        }
        previous = token.prev_sibling_or_token();
    }
    for element in node.children_with_tokens() {
        match element {
            weavejig_syntax::NodeOrToken::Token(token) if token.kind() == BLOCK_COMMENT => {
                comments.push(token.text().to_string());
            }
            weavejig_syntax::NodeOrToken::Token(token) if token.kind().is_trivia() => {}
            weavejig_syntax::NodeOrToken::Node(modifiers) if modifiers.kind() == MODIFIERS => {
                comments.extend(
                    modifiers
                        .descendants_with_tokens()
                        .filter_map(|inner| inner.into_token())
                        .filter(|token| token.kind() == BLOCK_COMMENT)
                        .map(|token| token.text().to_string()),
                );
            }
            _ => break,
        }
    }
    comments
}

impl Rule for CommentDefaultAccessModifier {
    fn meta(&self) -> &'static RuleMeta {
        &DEFAULT_ACCESS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[
            CLASS_DECL,
            INTERFACE_DECL,
            ENUM_DECL,
            RECORD_DECL,
            ANNOTATION_TYPE_DECL,
            FIELD_DECL,
            METHOD_DECL,
            CONSTRUCTOR_DECL,
        ]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let is_type = node.kind().is_type_decl();
        if !(is_type || matches!(node.kind(), FIELD_DECL | METHOD_DECL | CONSTRUCTOR_DECL))
            || visibility(node).is_some()
        {
            return;
        }
        let top_level = node
            .parent()
            .is_some_and(|parent| parent.kind() == COMPILATION_UNIT);
        let what = match ast::owner(node) {
            // Members of an interface are public, and the constructors of
            // an enum private, without saying so.
            Some(owner) if ast::is_interface(&owner) => return,
            Some(owner) if owner.kind() == ENUM_DECL && node.kind() == CONSTRUCTOR_DECL => return,
            Some(_) => match node.kind() {
                FIELD_DECL => "field",
                METHOD_DECL => "method",
                // A compact constructor is as visible as its record.
                CONSTRUCTOR_DECL if child_node(node, PARAM_LIST).is_none() => return,
                CONSTRUCTOR_DECL => "constructor",
                ENUM_DECL => "nested enum",
                ANNOTATION_TYPE_DECL => "nested annotation",
                RECORD_DECL => "nested record",
                _ => "nested class",
            },
            None if top_level && is_type && ctx.options.bool("check-top-level-types") => {
                match node.kind() {
                    ENUM_DECL => "top-level enum",
                    ANNOTATION_TYPE_DECL => "top-level annotation",
                    RECORD_DECL => "top-level record",
                    _ => "top-level class",
                }
            }
            None => return,
        };
        let root = ctx.root;
        let ignored = ctx.options.list("ignored-annotations");
        if ast::annotations(node).iter().any(|annotation| {
            let written = ast::annotation_name(annotation);
            ignored
                .iter()
                .any(|listed| classes::refers_to(root, &written, listed))
        }) {
            return;
        }
        if modifier_comments(node)
            .iter()
            .any(|comment| ctx.options.matches("regex", comment))
        {
            return;
        }
        let (range, name) = match node.kind() {
            FIELD_DECL => (
                field_range(node),
                declarators(node)
                    .next()
                    .map(|first| ast::name_text(&first))
                    .unwrap_or_default(),
            ),
            _ => (name_range(node), ast::name_text(node)),
        };
        out.push(Diagnostic::new(
            &DEFAULT_ACCESS_META,
            range,
            format!("{what} `{name}` is package-private without a comment that says so"),
        ));
    }
}

// --- Types and their files ----------------------------------------------------

/// Reports a package declaration whose name is not the end of the path of
/// the file's directory: `package a.b;` belongs in `…/a/b/`.
fn check_package(package: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
    let Some(directory) = ctx.path.and_then(|path| path.parent()) else {
        return;
    };
    let name = weavejig_syntax::child_node(package, NAME)
        .map(|name| ast::compact(&name))
        .unwrap_or_default();
    if name.is_empty() {
        return;
    }
    // The directory as a dotted name, so that a directory called `a.b`
    // matches `package a.b;` as `a/b` does.
    let dotted: Vec<String> = directory
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect();
    let dotted = dotted.join(".");
    if dotted == name || dotted.ends_with(&format!(".{name}")) {
        return;
    }
    out.push(Diagnostic::new(
        &TYPE_NAME_META,
        package.text_range(),
        format!("package `{name}` is not the directory the file is in"),
    ));
}

/// A top-level type is looked for in the file of its name, and a file in
/// the directory of its package. One declared elsewhere is found only by
/// searching.
pub(crate) struct TypeNameMismatch;

static TYPE_NAME_META: RuleMeta = RuleMeta::new(
    "type-name-mismatch",
    "a top-level type should be in a file of its name",
)
.pmd("bestpractices", "TypeNameMismatch")
.opt_in();

impl Rule for TypeNameMismatch {
    fn meta(&self) -> &'static RuleMeta {
        &TYPE_NAME_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[
            CLASS_DECL,
            INTERFACE_DECL,
            ENUM_DECL,
            RECORD_DECL,
            ANNOTATION_TYPE_DECL,
            PACKAGE_DECL,
        ]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if node.kind() == PACKAGE_DECL {
            check_package(node, ctx, out);
            return;
        }
        if !node.kind().is_type_decl()
            || !node
                .parent()
                .is_some_and(|parent| parent.kind() == COMPILATION_UNIT)
        {
            return;
        }
        let Some(stem) = ctx
            .path
            .and_then(|path| path.file_stem())
            .and_then(|stem| stem.to_str())
        else {
            return;
        };
        let name = ast::name_text(node);
        if name != stem {
            out.push(Diagnostic::new(
                &TYPE_NAME_META,
                name_range(node),
                format!("top-level type `{name}` should be in a file called `{name}.java`"),
            ));
        }
    }
}

/// A class has the interfaces of its superclass and of its other
/// interfaces anyway.
pub(crate) struct UnnecessaryInterfaceDeclaration;

static INTERFACE_META: RuleMeta = RuleMeta::new(
    "unnecessary-interface-declaration",
    "a class should not name an interface that another of its supertypes has",
)
.pmd("codestyle", "UnnecessaryInterfaceDeclaration")
.opt_in();

impl Rule for UnnecessaryInterfaceDeclaration {
    fn meta(&self) -> &'static RuleMeta {
        &INTERFACE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL, INTERFACE_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let types = ctx.types();
        let supertypes: Vec<(SyntaxNode, Type)> = node
            .children()
            .filter(|clause| matches!(clause.kind(), EXTENDS_CLAUSE | IMPLEMENTS_CLAUSE))
            .flat_map(|clause| clause.children().collect::<Vec<_>>())
            .filter(|ty| ast::is_type(ty.kind()))
            .map(|node| {
                let ty = types.written(&node);
                (node, ty)
            })
            .collect();
        for (index, (written, interface)) in supertypes.iter().enumerate() {
            let is_superclass = node.kind() == CLASS_DECL
                && written
                    .parent()
                    .is_some_and(|clause| clause.kind() == EXTENDS_CLAUSE);
            let Some(name) = interface.class_name() else {
                continue;
            };
            // Being serializable is worth saying again.
            if is_superclass || name == "java.io.Serializable" {
                continue;
            }
            let provider = supertypes.iter().enumerate().find(|(other, (_, ty))| {
                *other != index
                    && ty.class_name() != Some(name)
                    && types.as_super(ty, name).is_some_and(|provided| {
                        // The raw interface is less than what is there.
                        interface.args().is_empty() || provided == *interface
                    })
            });
            if let Some((_, (provider, _))) = provider {
                out.push(Diagnostic::new(
                    &INTERFACE_META,
                    written.text_range(),
                    format!(
                        "`{}` is already provided by `{}`",
                        scope::type_text(written),
                        scope::type_text(provider)
                    ),
                ));
            }
        }
    }
}
