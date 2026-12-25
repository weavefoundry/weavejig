//! Rules that keep named classes out of declarations and `new`.

use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, child_node, child_token,
};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// The name a type is written with, without type arguments and
/// annotations: `java.util.Map.Entry`. With its first token.
fn written_name(ty: &SyntaxNode) -> Option<(String, SyntaxToken)> {
    let mut tokens = ast::tokens(ty).filter(|token| matches!(token.kind(), IDENT | DOT));
    let first = tokens.next()?;
    let mut name = first.text().to_string();
    for token in tokens {
        name.push_str(token.text());
    }
    Some((name, first))
}

/// Whether a type is the element type of an array: `T[]`, or `T` before a
/// name with brackets after it.
fn is_array_element(ty: &SyntaxNode) -> bool {
    let Some(parent) = ty.parent() else {
        return false;
    };
    match parent.kind() {
        ARRAY_TYPE => true,
        PARAM => child_token(&parent, L_BRACK).is_some(),
        _ => parent
            .children()
            .find(|child| child.kind() == VARIABLE_DECLARATOR)
            .is_some_and(|first| child_token(&first, L_BRACK).is_some()),
    }
}

/// The class a simple name stands for, where a single-type import says.
fn imported(ctx: &Context<'_>, simple: &str) -> Option<String> {
    ast::names(ctx.root).imported(simple).map(str::to_string)
}

// --- Types ------------------------------------------------------------------------

/// Declaring a variable as `HashMap` ties the code that uses it to one
/// implementation, where `Map` would do. This rule reports the types of
/// fields, local variables, parameters and return values, and the bounds
/// of type parameters, that name a class from a list: by default the
/// `java.util` hash and tree collections.
///
/// Creating a `HashMap` is fine; it is the declared type that is checked.
/// Methods annotated `@Override` are left alone: their types are not theirs
/// to choose.
pub(crate) struct IllegalType;

static TYPE_META: RuleMeta = RuleMeta::new(
    "illegal-type",
    "declarations should not use particular classes as types",
)
.checkstyle("IllegalType")
.opt_in()
.options(&[
OptionSpec { name: "tokens", default: OptionDefault::List(&["annotation-field", "class", "interface", "method-call", "method", "method-ref", "parameter", "variable", "pattern-variable", "record", "record-component", "record-pattern"]), help: "where types are looked at: `variable`, `parameter` (of methods), `method` (what it returns and its type parameters), `annotation-field`, `method-call` (its type arguments), `pattern-variable`, `class`, `interface`, `record`, `record-component`" },

    OptionSpec {
        name: "illegal-class-names",
        default: OptionDefault::List(&[
            "HashMap",
            "HashSet",
            "LinkedHashMap",
            "LinkedHashSet",
            "TreeMap",
            "TreeSet",
            "java.util.HashMap",
            "java.util.HashSet",
            "java.util.LinkedHashMap",
            "java.util.LinkedHashSet",
            "java.util.TreeMap",
            "java.util.TreeSet",
        ]),
        help: "classes that should not be used as types, by simple or qualified name",
    },
    OptionSpec {
        name: "ignored-method-names",
        default: OptionDefault::List(&["getEnvironment", "getInitialContext"]),
        help: "methods whose return and parameter types are not checked",
    },
    OptionSpec {
        name: "member-modifiers",
        default: OptionDefault::List(&[]),
        help: "check only declarations that have one of these modifiers, such as `public`; all of them when empty",
    },
    OptionSpec {
        name: "validate-abstract-class-names",
        default: OptionDefault::Bool(false),
        help: "whether classes named as abstract classes are, by `illegal-abstract-class-name-format`, are reported too",
    },
    OptionSpec {
        name: "illegal-abstract-class-name-format",
        default: OptionDefault::Regex("^(.*[.])?Abstract.*$"),
        help: "what the name of an abstract class looks like",
    },
    OptionSpec {
        name: "legal-abstract-class-names",
        default: OptionDefault::List(&[]),
        help: "abstract classes that may be used as types all the same",
    },
]);

impl IllegalType {
    fn is_illegal(ctx: &Context<'_>, name: &str) -> bool {
        let listed = |name: &str| {
            ctx.options
                .list("illegal-class-names")
                .iter()
                .any(|illegal| illegal.trim() == name)
        };
        // A listed name without a package is any class of that name,
        // whatever the type is qualified with; and a listed class that
        // the file imports is known by its simple name from then on.
        let simple = name.rsplit('.').next().unwrap_or(name);
        if listed(name) || listed(simple) || imported(ctx, simple).is_some_and(|full| listed(&full))
        {
            return true;
        }
        ctx.options.bool("validate-abstract-class-names")
            && ctx
                .options
                .matches("illegal-abstract-class-name-format", name)
            && !ctx
                .options
                .list("legal-abstract-class-names")
                .iter()
                .any(|legal| legal.trim() == name)
    }

    /// As Checkstyle has it, the element type of an array is looked at
    /// only when it is a simple name with type arguments: `Map<K, V>[]`,
    /// but not `Map[]` or `java.util.Map<K, V>[]`.
    fn is_looked_at(ty: &SyntaxNode, name: &str) -> bool {
        !is_array_element(ty) || (!name.contains('.') && child_node(ty, TYPE_ARGS).is_some())
    }

    /// Checks a type and the types inside it: type arguments, bounds,
    /// array elements.
    fn check_type(ctx: &Context<'_>, ty: &SyntaxNode, out: &mut Vec<Diagnostic>) {
        if ty.kind() == NAMED_TYPE
            && let Some((name, first)) = written_name(ty)
            && Self::is_illegal(ctx, &name)
            && Self::is_looked_at(ty, &name)
        {
            out.push(Diagnostic::new(
                &TYPE_META,
                first.text_range(),
                format!("`{name}` should not be used as a type here"),
            ));
        }
        for inner in ty.descendants().skip(1) {
            if inner.kind() == NAMED_TYPE
                && let Some((name, first)) = written_name(&inner)
                && Self::is_illegal(ctx, &name)
                && Self::is_looked_at(&inner, &name)
            {
                out.push(Diagnostic::new(
                    &TYPE_META,
                    first.text_range(),
                    format!("`{name}` should not be used as a type here"),
                ));
            }
        }
    }

    fn check_type_params(ctx: &Context<'_>, node: &SyntaxNode, out: &mut Vec<Diagnostic>) {
        if let Some(params) = child_node(node, TYPE_PARAMS) {
            for bound in params
                .descendants()
                .filter(|inner| inner.kind() == TYPE_BOUND)
            {
                for ty in bound.children().filter(|child| ast::is_type(child.kind())) {
                    Self::check_type(ctx, &ty, out);
                }
            }
        }
    }
}

impl Rule for IllegalType {
    fn meta(&self) -> &'static RuleMeta {
        &TYPE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let kind = node.kind();
        let checked = matches!(
            kind,
            FIELD_DECL
                | LOCAL_VAR_DECL
                | METHOD_DECL
                | CLASS_DECL
                | INTERFACE_DECL
                | RECORD_DECL
                | TYPE_PATTERN
        );
        let wanted = ctx.options.list("tokens");
        let wants = |token: &str| wanted.iter().any(|wanted| wanted == token);
        // The type arguments a call is written with: `this.<List>of()`.
        if kind == METHOD_CALL && wants("method-call") {
            if let Some(arguments) = child_node(node, TYPE_ARGS) {
                for ty in arguments
                    .children()
                    .filter(|child| ast::is_type(child.kind()))
                {
                    Self::check_type(ctx, &ty, out);
                }
            }
            return;
        }
        if !checked {
            return;
        }
        let own = ast::in_tokens(wanted, node);
        if !own
            && !(kind == METHOD_DECL && wants("parameter"))
            && !(kind == RECORD_DECL && wants("record-component"))
        {
            return;
        }
        // The components of a record are checked whatever its modifiers.
        if kind == RECORD_DECL && wants("record-component") {
            for component in ast::params(node) {
                if let Some(ty) = ast::declared_type(&component) {
                    Self::check_type(ctx, &ty, out);
                }
            }
        }
        // With `member-modifiers`, only declarations that have one of them.
        let modifiers = ctx.options.list("member-modifiers");
        if !modifiers.is_empty() {
            let has_one = ast::modifiers(node).is_some_and(|list| {
                ast::tokens(&list).any(|token| modifiers.iter().any(|m| m.trim() == token.text()))
            });
            if !has_one {
                return;
            }
        }
        match kind {
            FIELD_DECL | LOCAL_VAR_DECL | TYPE_PATTERN => {
                if let Some(ty) = ast::declared_type(node) {
                    Self::check_type(ctx, &ty, out);
                }
            }
            METHOD_DECL => {
                let name = ast::name_text(node);
                if ast::has_annotation(node, "Override")
                    || ctx
                        .options
                        .list("ignored-method-names")
                        .iter()
                        .any(|ignored| ignored.trim() == name)
                {
                    return;
                }
                if own {
                    Self::check_type_params(ctx, node, out);
                    if let Some(ty) = ast::declared_type(node) {
                        Self::check_type(ctx, &ty, out);
                    }
                }
                if wants("parameter") {
                    for param in ast::params(node) {
                        if let Some(ty) = ast::declared_type(&param) {
                            Self::check_type(ctx, &ty, out);
                        }
                    }
                }
            }
            _ if !own => {}
            _ => {
                Self::check_type_params(ctx, node, out);
                for clause in node
                    .children()
                    .filter(|child| matches!(child.kind(), EXTENDS_CLAUSE | IMPLEMENTS_CLAUSE))
                {
                    // A supertype written with a qualifier is not looked
                    // at, nor are its type arguments, as Checkstyle has it.
                    for ty in clause
                        .children()
                        .filter(|child| ast::is_type(child.kind()))
                        .filter(|ty| child_token(ty, DOT).is_none())
                    {
                        Self::check_type(ctx, &ty, out);
                    }
                }
            }
        }
    }
}

// --- Instantiation -----------------------------------------------------------------

/// Some classes should not be created with `new`: there is a factory that
/// is preferred, as `Boolean.valueOf` is to `new Boolean`. This rule
/// reports the creation of classes from a list, which is empty until it is
/// configured.
///
/// Classes are listed by their qualified names. A simple name in the code
/// is taken to be the listed class if an import, the file's own package or
/// `java.lang` could make it so.
pub(crate) struct IllegalInstantiation;

static INSTANTIATION_META: RuleMeta = RuleMeta::new(
    "illegal-instantiation",
    "particular classes should not be created with `new`",
)
.checkstyle("IllegalInstantiation")
.opt_in()
.options(&[OptionSpec {
    name: "classes",
    default: OptionDefault::List(&[]),
    help: "the qualified names of classes that should not be instantiated",
}]);

impl Rule for IllegalInstantiation {
    fn meta(&self) -> &'static RuleMeta {
        &INSTANTIATION_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NEW_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let classes = ctx.options.list("classes");
        if node.kind() != NEW_EXPR || classes.is_empty() {
            return;
        }
        let Some((name, _)) = node
            .children()
            .find(|child| child.kind() == NAMED_TYPE)
            .and_then(|ty| written_name(&ty))
        else {
            return;
        };
        let Some(keyword) = child_token(node, NEW_KW) else {
            return;
        };
        // What the written name may stand for.
        let mut candidates = vec![name.clone(), format!("java.lang.{name}")];
        let package = ast::package_name(ctx.root);
        if !package.is_empty() {
            candidates.push(format!("{package}.{name}"));
        }
        for (_, import) in ast::imports(ctx.root) {
            if import.is_static {
                continue;
            }
            if import.is_wildcard {
                candidates.push(format!("{}.{name}", import.name));
            } else if import.simple_name() == Some(name.as_str()) {
                candidates.push(import.name);
            }
        }
        let illegal = classes
            .iter()
            .map(|class| class.trim())
            .find(|class| candidates.iter().any(|candidate| candidate == class));
        if let Some(illegal) = illegal {
            out.push(Diagnostic::new(
                &INSTANTIATION_META,
                keyword.text_range(),
                format!("`{illegal}` should not be instantiated"),
            ));
        }
    }
}
