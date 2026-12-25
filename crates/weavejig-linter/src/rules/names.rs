//! PMD's rules about what names look like, beyond the patterns of the
//! naming conventions: too short, too long, or promising what the
//! declaration does not deliver.

use weavejig_syntax::{
    NodeOrToken, SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, child_node,
    first_token,
};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, scope};

/// Where a diagnostic about a declaration goes: its name.
fn name_range(node: &SyntaxNode) -> TextRange {
    ast::name(node)
        .map(|token| token.text_range())
        .or_else(|| first_token(node).map(|token| token.text_range()))
        .unwrap_or_else(|| node.text_range())
}

/// What kind of variable a declaration declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Variable {
    Field,
    Local,
    ForInit,
    ForEach,
    Parameter,
    LambdaParameter,
    CatchParameter,
    Resource,
    Pattern,
    RecordComponent,
    EnumConstant,
}

/// The kind of variable `node` declares, if it declares one.
fn variable(node: &SyntaxNode) -> Option<Variable> {
    let parent = node.parent()?;
    Some(match node.kind() {
        VARIABLE_DECLARATOR => match parent.kind() {
            FIELD_DECL => Variable::Field,
            LOCAL_VAR_DECL => match parent.parent().map(|outer| outer.kind()) {
                Some(FOR_STMT) => Variable::ForInit,
                Some(FOREACH_STMT) => Variable::ForEach,
                _ => Variable::Local,
            },
            _ => return None,
        },
        PARAM => match parent.kind() {
            CATCH_CLAUSE => Variable::CatchParameter,
            LAMBDA_EXPR | LAMBDA_PARAMS => Variable::LambdaParameter,
            PARAM_LIST
                if parent
                    .parent()
                    .is_some_and(|owner| owner.kind() == RECORD_DECL) =>
            {
                Variable::RecordComponent
            }
            _ => Variable::Parameter,
        },
        RESOURCE if ast::declared_type(node).is_some() => Variable::Resource,
        TYPE_PATTERN => Variable::Pattern,
        ENUM_CONSTANT => Variable::EnumConstant,
        _ => return None,
    })
}

// --- Short and long names -----------------------------------------------------

/// A one- or two-letter name says nothing about what the variable holds.
pub(crate) struct ShortVariable;

static SHORT_VARIABLE_META: RuleMeta =
    RuleMeta::new("short-variable", "variable names should not be very short")
        .pmd("codestyle", "ShortVariable")
        .opt_in()
        .options(&[OptionSpec {
            name: "minimum",
            default: OptionDefault::Int(3),
            help: "the fewest characters a variable name may have",
        }]);

impl Rule for ShortVariable {
    fn meta(&self) -> &'static RuleMeta {
        &SHORT_VARIABLE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // Loop variables, lambda parameters and caught exceptions live for
        // a few lines, where a short name is the custom.
        let Some(kind) = variable(node) else {
            return;
        };
        if matches!(
            kind,
            Variable::ForInit
                | Variable::ForEach
                | Variable::LambdaParameter
                | Variable::CatchParameter
        ) {
            return;
        }
        let Some(name) = ast::name(node) else {
            return;
        };
        let minimum = usize::try_from(ctx.options.int("minimum")).unwrap_or(0);
        if name.text().chars().count() < minimum {
            out.push(Diagnostic::new(
                &SHORT_VARIABLE_META,
                name.text_range(),
                format!(
                    "variable name `{}` is shorter than {minimum} characters",
                    name.text()
                ),
            ));
        }
    }
}

/// A very long name is hard to tell from its neighbours and pushes the
/// code that uses it off the line.
pub(crate) struct LongVariable;

static LONG_VARIABLE_META: RuleMeta =
    RuleMeta::new("long-variable", "variable names should not be very long")
        .pmd("codestyle", "LongVariable")
        .opt_in()
        .options(&[OptionSpec {
            name: "minimum",
            default: OptionDefault::Int(17),
            help: "the most characters a variable name may have",
        }]);

impl Rule for LongVariable {
    fn meta(&self) -> &'static RuleMeta {
        &LONG_VARIABLE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if variable(node).is_none() {
            return;
        }
        let Some(name) = ast::name(node) else {
            return;
        };
        let minimum = usize::try_from(ctx.options.int("minimum")).unwrap_or(0);
        if name.text().chars().count() > minimum {
            out.push(Diagnostic::new(
                &LONG_VARIABLE_META,
                name.text_range(),
                format!(
                    "variable name `{}` is longer than {minimum} characters",
                    name.text()
                ),
            ));
        }
    }
}

/// A method name of one or two letters does not say what the method does.
pub(crate) struct ShortMethodName;

static SHORT_METHOD_META: RuleMeta =
    RuleMeta::new("short-method-name", "method names should not be very short")
        .pmd("codestyle", "ShortMethodName")
        .opt_in()
        .options(&[OptionSpec {
            name: "minimum",
            default: OptionDefault::Int(3),
            help: "the fewest characters a method name may have",
        }]);

impl Rule for ShortMethodName {
    fn meta(&self) -> &'static RuleMeta {
        &SHORT_METHOD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(name) = ast::name(node) else {
            return;
        };
        let minimum = usize::try_from(ctx.options.int("minimum")).unwrap_or(0);
        if name.text().chars().count() < minimum {
            out.push(Diagnostic::new(
                &SHORT_METHOD_META,
                name.text_range(),
                format!(
                    "method name `{}` is shorter than {minimum} characters",
                    name.text()
                ),
            ));
        }
    }
}

/// A class name of a few letters is an abbreviation that only its author
/// can expand.
pub(crate) struct ShortClassName;

static SHORT_CLASS_META: RuleMeta =
    RuleMeta::new("short-class-name", "class names should not be very short")
        .pmd("codestyle", "ShortClassName")
        .opt_in()
        .options(&[OptionSpec {
            name: "minimum",
            default: OptionDefault::Int(5),
            help: "the fewest characters a class name may have",
        }]);

impl Rule for ShortClassName {
    fn meta(&self) -> &'static RuleMeta {
        &SHORT_CLASS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL, INTERFACE_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(name) = ast::name(node) else {
            return;
        };
        let minimum = usize::try_from(ctx.options.int("minimum")).unwrap_or(0);
        if name.text().chars().count() < minimum {
            out.push(Diagnostic::new(
                &SHORT_CLASS_META,
                name.text_range(),
                format!(
                    "class name `{}` is shorter than {minimum} characters",
                    name.text()
                ),
            ));
        }
    }
}

// --- Dollar signs -------------------------------------------------------------

/// `$` in a name is what the compiler uses for the classes it generates:
/// `Outer$Inner`. A name written with one looks generated, and can collide
/// with one that is.
pub(crate) struct AvoidDollarSigns;

static DOLLAR_META: RuleMeta = RuleMeta::new("avoid-dollar-signs", "names should not contain `$`")
    .pmd("codestyle", "AvoidDollarSigns")
    .opt_in();

impl Rule for AvoidDollarSigns {
    fn meta(&self) -> &'static RuleMeta {
        &DOLLAR_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let named =
            node.kind().is_type_decl() || node.kind() == METHOD_DECL || variable(node).is_some();
        if !named {
            return;
        }
        if let Some(name) = ast::name(node).filter(|name| name.text().contains('$')) {
            out.push(Diagnostic::new(
                &DOLLAR_META,
                name.text_range(),
                format!(
                    "`{}` has a `$` in its name, as compiler-generated names do",
                    name.text()
                ),
            ));
        }
    }
}

// --- No package ---------------------------------------------------------------

/// A class in the unnamed package cannot be imported by a class in any
/// other.
pub(crate) struct NoPackage;

static NO_PACKAGE_META: RuleMeta =
    RuleMeta::new("no-package", "types should be declared in a named package")
        .pmd("codestyle", "NoPackage")
        .opt_in();

impl Rule for NoPackage {
    fn meta(&self) -> &'static RuleMeta {
        &NO_PACKAGE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        crate::ast::TYPE_DECLS
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // Once for a file: at its first type.
        let first_type = ctx
            .root
            .children()
            .find(|child| child.kind().is_type_decl());
        if first_type.as_ref() == Some(node) && child_node(ctx.root, PACKAGE_DECL).is_none() {
            out.push(Diagnostic::new(
                &NO_PACKAGE_META,
                name_range(node),
                format!("`{}` is in the unnamed package", ast::name_text(node)),
            ));
        }
    }
}

// --- Upper case in a package name -----------------------------------------------

/// Package names are all lower case, so that they are not taken for types,
/// and name the same directories on every file system.
pub(crate) struct PackageCase;

static PACKAGE_CASE_META: RuleMeta =
    RuleMeta::new("package-case", "package names should be in lower case")
        .pmd("codestyle", "PackageCase")
        .opt_in();

impl Rule for PackageCase {
    fn meta(&self) -> &'static RuleMeta {
        &PACKAGE_CASE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[PACKAGE_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(name) = child_node(node, NAME) else {
            return;
        };
        let written = ast::compact(&name);
        if written.contains(char::is_uppercase) {
            out.push(Diagnostic::new(
                &PACKAGE_CASE_META,
                name.text_range(),
                format!("the package name `{written}` has upper-case letters"),
            ));
        }
    }
}

// --- Names that promise something else ----------------------------------------

/// `getReady()` that returns a `boolean` asks a question; the convention
/// for those is `isReady()`.
pub(crate) struct BooleanGetMethodName;

static BOOLEAN_GET_META: RuleMeta = RuleMeta::new(
    "boolean-get-method-name",
    "a `get` method that returns a boolean should be named `is…`",
)
.pmd("codestyle", "BooleanGetMethodName")
.opt_in()
.options(&[
    OptionSpec {
        name: "check-parameterized-methods",
        default: OptionDefault::Bool(false),
        help: "check methods that take parameters too",
    },
    OptionSpec {
        name: "include-wrapped-type",
        default: OptionDefault::Bool(true),
        help: "check methods that return `Boolean` too",
    },
]);

impl Rule for BooleanGetMethodName {
    fn meta(&self) -> &'static RuleMeta {
        &BOOLEAN_GET_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::has_annotation(node, "Override") {
            return;
        }
        let Some(name) = ast::name(node).filter(|name| name.text().starts_with("get")) else {
            return;
        };
        let returns_boolean = ast::declared_type(node).is_some_and(|ty| match ty.kind() {
            PRIMITIVE_TYPE => ast::compact(&ty) == "boolean",
            NAMED_TYPE => {
                ctx.options.bool("include-wrapped-type")
                    && matches!(
                        scope::type_text(&ty).as_str(),
                        "Boolean" | "java.lang.Boolean"
                    )
            }
            _ => false,
        });
        if returns_boolean
            && (ast::params(node).is_empty() || ctx.options.bool("check-parameterized-methods"))
        {
            out.push(Diagnostic::new(
                &BOOLEAN_GET_META,
                name.text_range(),
                format!(
                    "`{}` returns a boolean; name it `is…` or `has…`",
                    name.text()
                ),
            ));
        }
    }
}

/// Whether a parameter is declared as `Object`.
fn is_object(param: &SyntaxNode) -> bool {
    ast::declared_type(param).is_some_and(|ty| {
        ty.kind() == NAMED_TYPE
            && matches!(
                scope::type_text(&ty).as_str(),
                "Object" | "java.lang.Object"
            )
            && !ast::tokens(param).any(|token| token.kind() == ELLIPSIS)
    })
}

/// `equals(Foo)` and `equal(Object)` look like `Object.equals` and are
/// not: collections and `Objects.equals` will never call them.
pub(crate) struct SuspiciousEqualsMethodName;

static SUSPICIOUS_EQUALS_META: RuleMeta = RuleMeta::new(
    "suspicious-equals-method-name",
    "a method should not be almost, but not quite, `equals(Object)`",
)
.pmd("errorprone", "SuspiciousEqualsMethodName")
.opt_in();

impl Rule for SuspiciousEqualsMethodName {
    fn meta(&self) -> &'static RuleMeta {
        &SUSPICIOUS_EQUALS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(name) = ast::name(node) else {
            return;
        };
        let params = ast::params(node);
        let suspicious = match (name.text(), params.as_slice()) {
            ("equal", [only]) => is_object(only),
            ("equals", []) => true,
            ("equals", [only]) => !is_object(only),
            // Two parameters is a comparison of two things, unless one
            // is an `Object`, as the parameter of `equals` is.
            ("equals", [first, second]) => is_object(first) || is_object(second),
            _ => false,
        };
        if suspicious {
            out.push(Diagnostic::new(
                &SUSPICIOUS_EQUALS_META,
                name.text_range(),
                format!(
                    "`{}` looks like `equals(Object)` but does not override it",
                    name.text()
                ),
            ));
        }
    }
}

/// `hashcode()` is not `hashCode()`: hash tables call the one in
/// `Object`, and this one is never used.
pub(crate) struct SuspiciousHashcodeMethodName;

static SUSPICIOUS_HASHCODE_META: RuleMeta = RuleMeta::new(
    "suspicious-hashcode-method-name",
    "a method should not be named almost, but not quite, `hashCode`",
)
.pmd("errorprone", "SuspiciousHashcodeMethodName")
.opt_in();

impl Rule for SuspiciousHashcodeMethodName {
    fn meta(&self) -> &'static RuleMeta {
        &SUSPICIOUS_HASHCODE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !ast::params(node).is_empty() {
            return;
        }
        let Some(name) = ast::name(node) else {
            return;
        };
        let returns_int = ast::declared_type(node)
            .is_some_and(|ty| ty.kind() == PRIMITIVE_TYPE && ast::compact(&ty) == "int");
        if returns_int && name.text() != "hashCode" && name.text().eq_ignore_ascii_case("hashcode")
        {
            out.push(Diagnostic::new(
                &SUSPICIOUS_HASHCODE_META,
                name.text_range(),
                format!(
                    "`{}` is not `hashCode` and does not override it",
                    name.text()
                ),
            ));
        }
    }
}

/// A method named after its class reads as a constructor and is not one:
/// usually a constructor given a return type by mistake.
pub(crate) struct MethodWithSameNameAsEnclosingClass;

static SAME_NAME_META: RuleMeta = RuleMeta::new(
    "method-with-same-name-as-enclosing-class",
    "a method should not have the name of its class",
)
.pmd("errorprone", "MethodWithSameNameAsEnclosingClass")
.opt_in();

impl Rule for MethodWithSameNameAsEnclosingClass {
    fn meta(&self) -> &'static RuleMeta {
        &SAME_NAME_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !ast::owner(node)
            .is_some_and(|owner| matches!(owner.kind(), CLASS_DECL | INTERFACE_DECL))
        {
            return;
        }
        let Some(name) = ast::name(node) else {
            return;
        };
        let same = node.ancestors().skip(1).any(|ancestor| {
            matches!(ancestor.kind(), CLASS_DECL | INTERFACE_DECL)
                && ast::name_text(&ancestor) == name.text()
        });
        if same {
            out.push(Diagnostic::new(
                &SAME_NAME_META,
                name.text_range(),
                format!(
                    "method `{}` has the name of its class and looks like a constructor",
                    name.text()
                ),
            ));
        }
    }
}

// --- Native code --------------------------------------------------------------

/// `System.loadLibrary` ties the program to a library built for one
/// platform.
pub(crate) struct AvoidUsingNativeCode;

static NATIVE_META: RuleMeta = RuleMeta::new(
    "avoid-using-native-code",
    "native libraries should not be loaded",
)
.pmd("codestyle", "AvoidUsingNativeCode")
.opt_in();

impl Rule for AvoidUsingNativeCode {
    fn meta(&self) -> &'static RuleMeta {
        &NATIVE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, _)) = ast::call(node) else {
            return;
        };
        let on_system = ast::receiver(node).is_some_and(|receiver| {
            matches!(
                ast::compact(&receiver).as_str(),
                "System" | "java.lang.System"
            )
        });
        if name.text() == "loadLibrary" && on_system {
            out.push(Diagnostic::new(
                &NATIVE_META,
                first_token(node)
                    .map_or(node.text_range(), |token: SyntaxToken| token.text_range()),
                "loading a native library ties the program to one platform",
            ));
        }
    }
}

// --- Names that say one thing and types that say another ----------------------

/// A name is a promise about a type: `isReady` is a boolean, `getName`
/// returns something, `setName` does not, `toList` returns the list. A
/// declaration that breaks the promise misleads everyone who reads a call.
pub(crate) struct LinguisticNaming;

static LINGUISTIC_META: RuleMeta = RuleMeta::new(
    "linguistic-naming",
    "names should agree with the types they suggest",
)
.pmd("codestyle", "LinguisticNaming")
.opt_in()
.options(&[
    OptionSpec {
        name: "ignored-annotations",
        default: OptionDefault::List(&["java.lang.Override"]),
        help: "annotations of a method that has no say in its name",
    },
    OptionSpec {
        name: "check-boolean-method",
        default: OptionDefault::Bool(true),
        help: "check that methods named as questions return a boolean",
    },
    OptionSpec {
        name: "check-getters",
        default: OptionDefault::Bool(true),
        help: "check that `get…` methods return something",
    },
    OptionSpec {
        name: "check-setters",
        default: OptionDefault::Bool(true),
        help: "check that `set…` methods return nothing",
    },
    OptionSpec {
        name: "check-prefixed-transform-methods",
        default: OptionDefault::Bool(true),
        help: "check that methods named `to…` or `as…` return something",
    },
    OptionSpec {
        name: "check-transform-methods",
        default: OptionDefault::Bool(false),
        help: "check that methods with `To` or `As` inside their name return something",
    },
    OptionSpec {
        name: "boolean-method-prefixes",
        default: OptionDefault::List(&["is", "has", "can", "have", "will", "should"]),
        help: "the prefixes that make a method name a question",
    },
    OptionSpec {
        name: "transform-method-names",
        default: OptionDefault::List(&["to", "as"]),
        help: "the words that make a method name a conversion",
    },
    OptionSpec {
        name: "check-fields",
        default: OptionDefault::Bool(true),
        help: "check that fields named as questions are booleans",
    },
    OptionSpec {
        name: "check-variables",
        default: OptionDefault::Bool(true),
        help: "check that local variables named as questions are booleans",
    },
    OptionSpec {
        name: "boolean-field-prefixes",
        default: OptionDefault::List(&["is", "has", "can", "have", "will", "should"]),
        help: "the prefixes that make a field or variable name a question",
    },
]);

/// Whether `name` is `prefix` followed by a new word: `isReady` for `is`,
/// but not `island`.
fn has_prefix(name: &str, prefix: &str) -> bool {
    name.strip_prefix(prefix)
        .and_then(|rest| rest.chars().next())
        .is_some_and(|next| next.is_uppercase())
}

/// Whether `name` has one of `prefixes` as its first word.
fn has_any_prefix(name: &str, prefixes: &[String]) -> bool {
    prefixes.iter().any(|prefix| has_prefix(name, prefix))
}

/// Whether `name` starts with one of the words for a conversion, as PMD
/// reads those: the word may be all of the name, as in `to`, and anything
/// but a small letter may follow it, as in `to_list`.
fn has_transform_prefix(name: &str, prefixes: &[String]) -> bool {
    prefixes.iter().any(|prefix| {
        name.strip_prefix(prefix.as_str())
            .is_some_and(|rest| !rest.chars().next().is_some_and(char::is_lowercase))
    })
}

/// Whether `name` has `word`, capitalized, as a word inside it: `grapeToWine`
/// for `to`.
fn has_inner_word(name: &str, word: &str) -> bool {
    let mut capitalized = String::new();
    let mut chars = word.chars();
    if let Some(first) = chars.next() {
        capitalized.extend(first.to_uppercase());
        capitalized.push_str(chars.as_str());
    }
    name.match_indices(&capitalized).any(|(at, found)| {
        at > 0
            && name[at + found.len()..]
                .chars()
                .next()
                .is_some_and(|next| next.is_uppercase())
    })
}

/// Whether a type is a boolean: the primitive, its wrapper, or the atomic
/// one.
fn is_boolean(ty: &SyntaxNode) -> bool {
    let written = scope::type_text(ty);
    matches!(
        written.as_str(),
        "boolean"
            | "Boolean"
            | "java.lang.Boolean"
            | "AtomicBoolean"
            | "java.util.concurrent.atomic.AtomicBoolean"
            // Its type is known only to the compiler.
            | "var"
    ) || is_predicate(ty, &written)
}

/// The interfaces PMD takes for a boolean in waiting: `Predicate`, and
/// Guava's, which extends it. `IntPredicate` and `BooleanSupplier` are not
/// among them.
const PREDICATES: [&str; 2] = [
    "java.util.function.Predicate",
    "com.google.common.base.Predicate",
];

/// Whether a type is a predicate: one of [`PREDICATES`], going by the
/// file's imports, or a type of this file that extends or implements one.
/// A value that answers a question may be named as one.
fn is_predicate(ty: &SyntaxNode, written: &str) -> bool {
    fn known(root: &SyntaxNode, written: &str, depth: usize) -> bool {
        // A name that nothing imports is of the file's own package.
        let own = |predicate: &str| {
            predicate.rsplit_once('.').is_some_and(|(package, simple)| {
                written == simple
                    && ast::package_name(root) == package
                    && !ast::imports(root).iter().any(|(_, import)| {
                        !import.is_static && import.simple_name() == Some(simple)
                    })
            })
        };
        if PREDICATES
            .iter()
            .any(|predicate| crate::classes::refers_to(root, written, predicate) || own(predicate))
        {
            return true;
        }
        let simple = crate::classes::simple_name(written);
        depth < 4
            && ast::names(root).types(simple).iter().any(|class| {
                class
                    .children()
                    .filter(|child| matches!(child.kind(), EXTENDS_CLAUSE | IMPLEMENTS_CLAUSE))
                    .flat_map(|clause| clause.children().collect::<Vec<_>>())
                    .filter(|supertype| ast::is_type(supertype.kind()))
                    .any(|supertype| known(root, &scope::type_text(&supertype), depth + 1))
            })
    }
    let root = ty.ancestors().last().unwrap_or_else(|| ty.clone());
    known(&root, written, 0)
}

/// Whether `ty`, the type a method returns, is the type the method is
/// declared in, written as that type would write itself: `Builder<T>` in
/// `class Builder<T>`, and not `Builder`, `Builder<?>` or `Builder<String>`,
/// which are other types to PMD. A setter may return its own object, to
/// be chained.
fn returns_own_type(method: &SyntaxNode, ty: &SyntaxNode) -> bool {
    let Some(owner) = ast::enclosing_type(method) else {
        return false;
    };
    if ty.kind() != NAMED_TYPE {
        return false;
    }
    // The names of the type, each with the type arguments after it.
    let mut names: Vec<(String, Option<Vec<String>>)> = Vec::new();
    for element in ty.children_with_tokens() {
        match element {
            NodeOrToken::Token(token) if token.kind() == IDENT => {
                names.push((token.text().to_string(), None));
            }
            NodeOrToken::Node(node) if node.kind() == TYPE_ARGS => {
                if let Some(last) = names.last_mut() {
                    last.1 = Some(node.children().map(|arg| ast::compact(&arg)).collect());
                }
            }
            _ => {}
        }
    }
    let parameters = |declaration: &SyntaxNode| -> Vec<String> {
        child_node(declaration, TYPE_PARAMS)
            .map(|list| {
                list.children()
                    .filter(|child| child.kind() == TYPE_PARAM)
                    .map(|parameter| ast::name_text(&parameter))
                    .collect()
            })
            .unwrap_or_default()
    };
    let is = |(name, arguments): &(String, Option<Vec<String>>), declaration: &SyntaxNode| {
        *name == ast::name_text(declaration)
            && arguments.clone().unwrap_or_default() == parameters(declaration)
    };
    let Some((last, qualifier)) = names.split_last() else {
        return false;
    };
    if !is(last, &owner) {
        return false;
    }
    // `Outer.Inner` leaves `Outer` raw where it has type parameters and
    // `Inner` is not static.
    let inner = owner.kind() == CLASS_DECL && !ast::has_modifier(&owner, STATIC_KW);
    match (qualifier.last(), ast::enclosing_type(&owner)) {
        (Some(outer), Some(declaration)) if inner && outer.0 == ast::name_text(&declaration) => {
            is(outer, &declaration)
        }
        _ => true,
    }
}

fn is_void(ty: &SyntaxNode) -> bool {
    ty.kind() == PRIMITIVE_TYPE && ast::compact(ty) == "void"
}

impl Rule for LinguisticNaming {
    fn meta(&self) -> &'static RuleMeta {
        &LINGUISTIC_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let options = ctx.options;
        match node.kind() {
            METHOD_DECL => {
                let Some(name) = ast::name(node) else {
                    return;
                };
                let Some(ty) = ast::declared_type(node) else {
                    return;
                };
                let ignored = options.list("ignored-annotations");
                if ast::annotations(node).iter().any(|annotation| {
                    let written = ast::annotation_name(annotation);
                    ignored
                        .iter()
                        .any(|listed| crate::classes::refers_to(ctx.root, &written, listed))
                }) {
                    return;
                }
                let text = name.text();
                let returned = scope::type_text(&ty);
                let message = if options.bool("check-boolean-method")
                    && has_any_prefix(text, options.list("boolean-method-prefixes"))
                    && !is_boolean(&ty)
                    // A question that answers nothing is another matter.
                    && !is_void(&ty)
                {
                    format!(
                        "method `{text}` is named as a question but returns `{returned}`, not a boolean"
                    )
                } else if options.bool("check-getters") && has_prefix(text, "get") && is_void(&ty) {
                    format!("getter `{text}` returns nothing")
                } else if options.bool("check-setters")
                    && has_prefix(text, "set")
                    && !is_void(&ty)
                    && !returns_own_type(node, &ty)
                {
                    format!("setter `{text}` returns `{returned}`; a setter returns nothing")
                } else if is_void(&ty)
                    && ((options.bool("check-prefixed-transform-methods")
                        && has_transform_prefix(text, options.list("transform-method-names")))
                        || (options.bool("check-transform-methods")
                            && options
                                .list("transform-method-names")
                                .iter()
                                .any(|word| has_inner_word(text, word))))
                {
                    format!("method `{text}` is named as a conversion but returns nothing")
                } else {
                    return;
                };
                out.push(Diagnostic::new(
                    &LINGUISTIC_META,
                    name.text_range(),
                    message,
                ));
            }
            VARIABLE_DECLARATOR => {
                let (what, option) = match variable(node) {
                    Some(Variable::Field) => ("field", "check-fields"),
                    Some(Variable::Local) => ("variable", "check-variables"),
                    _ => return,
                };
                let Some(name) = ast::name(node) else {
                    return;
                };
                let Some(declared) = node.parent().and_then(|decl| ast::declared_type(&decl))
                else {
                    return;
                };
                if options.bool(option)
                    && has_any_prefix(name.text(), options.list("boolean-field-prefixes"))
                    && !is_boolean(&declared)
                {
                    out.push(Diagnostic::new(
                        &LINGUISTIC_META,
                        name.text_range(),
                        format!(
                            "{what} `{}` is named as a question but is a `{}`, not a boolean",
                            name.text(),
                            scope::type_text(&declared)
                        ),
                    ));
                }
            }
            _ => {}
        }
    }
}
