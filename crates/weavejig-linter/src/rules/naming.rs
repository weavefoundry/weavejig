//! Naming conventions. Each rule picks the names it is about and checks
//! them against its `format` option, a regular expression.

use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, child_node, child_token,
};

use crate::ast;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// A naming rule: `names` gives the names a node declares that the rule is
/// about, and `what` says what they are names of.
pub(crate) struct NameRule {
    meta: &'static RuleMeta,
    what: &'static str,
    names: fn(&SyntaxNode) -> Vec<SyntaxToken>,
}

impl Rule for NameRule {
    fn meta(&self) -> &'static RuleMeta {
        self.meta
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let names = (self.names)(node);
        // Rules about fields, methods and types can leave out those of one
        // visibility or another.
        let has = |option: &str| self.meta.options.iter().any(|spec| spec.name == option);
        if names.is_empty()
            || (has("apply-to-public") && !applies_to(ctx, node))
            || (has("tokens") && !ast::in_tokens(ctx.options.list("tokens"), node))
        {
            return;
        }
        report(self.meta, self.what, names, ctx, out);
    }
}

/// Reports the names that do not match the rule's `format`.
fn report(
    meta: &'static RuleMeta,
    what: &str,
    names: Vec<SyntaxToken>,
    ctx: &Context<'_>,
    out: &mut Vec<Diagnostic>,
) {
    for name in names {
        if !ctx.options.matches("format", name.text()) {
            out.push(Diagnostic::new(
                meta,
                name.text_range(),
                format!(
                    "{} name `{}` should match `{}`",
                    what,
                    name.text(),
                    ctx.options
                        .regex("format")
                        .map_or("", |regex| regex.as_str())
                ),
            ));
        }
    }
}

const fn tokens(default: &'static [&'static str], help: &'static str) -> OptionSpec {
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(default),
        help,
    }
}

const fn format(default: &'static str) -> [OptionSpec; 1] {
    [OptionSpec {
        name: "format",
        default: OptionDefault::Regex(default),
        help: "what the name must match",
    }]
}

/// The options of a rule about names that are declared with a visibility:
/// `format`, and which visibilities the rule is about.
const fn format_by_scope(default: &'static str) -> [OptionSpec; 5] {
    const fn apply(name: &'static str, help: &'static str) -> OptionSpec {
        OptionSpec {
            name,
            default: OptionDefault::Bool(true),
            help,
        }
    }
    [
        OptionSpec {
            name: "format",
            default: OptionDefault::Regex(default),
            help: "what the name must match",
        },
        apply("apply-to-public", "whether public ones are checked"),
        apply("apply-to-protected", "whether protected ones are checked"),
        apply(
            "apply-to-package",
            "whether ones without an access modifier are checked",
        ),
        apply("apply-to-private", "whether private ones are checked"),
    ]
}

/// Whether the `apply-to-...` options include a declaration, by how it is
/// declared. The fields and methods of an interface are public; a class,
/// enum or record counts by the modifier it is written with even when it is
/// nested in one, as Checkstyle has it.
fn applies_to(ctx: &Context<'_>, node: &SyntaxNode) -> bool {
    let has = |kind| ast::has_modifier(node, kind);
    let scope = if !node.kind().is_type_decl() {
        ast::declared_scope(node)
    } else if has(PUBLIC_KW) {
        ast::Scope::Public
    } else if has(PROTECTED_KW) {
        ast::Scope::Protected
    } else if has(PRIVATE_KW) {
        ast::Scope::Private
    } else if matches!(node.kind(), INTERFACE_DECL | ANNOTATION_TYPE_DECL) {
        // Checkstyle has an interface or annotation type that says nothing
        // as public, wherever it is declared.
        ast::Scope::Public
    } else {
        ast::Scope::Package
    };
    let option = match scope {
        ast::Scope::Public => "apply-to-public",
        ast::Scope::Protected => "apply-to-protected",
        ast::Scope::Private => "apply-to-private",
        _ => "apply-to-package",
    };
    ctx.options.bool(option)
}

const CAMEL: &str = "^[a-z][a-zA-Z0-9]*$";
const CAMEL_OR_UNNAMED: &str = "^([a-z][a-zA-Z0-9]*|_)$";
const ONE_CAPITAL: &str = "^[A-Z]$";

fn declarators(decl: &SyntaxNode) -> Vec<SyntaxToken> {
    decl.children()
        .filter(|child| child.kind() == VARIABLE_DECLARATOR)
        .filter_map(|declarator| ast::name(&declarator))
        .collect()
}

fn in_interface(member: &SyntaxNode) -> bool {
    ast::owner(member).is_some_and(|owner| ast::is_interface(&owner))
}

/// The declarators of a field that is (`constant`) or is not a constant: a
/// `static final` field, or any field of an interface.
fn fields(node: &SyntaxNode, is_static: bool, constant: bool) -> Vec<SyntaxToken> {
    if node.kind() != FIELD_DECL {
        return Vec::new();
    }
    let interface = in_interface(node);
    let node_static = interface || ast::has_modifier(node, STATIC_KW);
    let node_constant = interface || (node_static && ast::has_modifier(node, FINAL_KW));
    if node_constant != constant || (!constant && node_static != is_static) {
        return Vec::new();
    }
    declarators(node)
}

// --- Variables ----------------------------------------------------------------

static CONSTANT_NAME_OPTIONS: [OptionSpec; 5] = format_by_scope("^[A-Z][A-Z0-9]*(_[A-Z0-9]+)*$");
static CONSTANT_NAME_META: RuleMeta = RuleMeta::new(
    "constant-name",
    "constants (`static final` fields) should be named in upper case with underscores",
)
.checkstyle("ConstantName")
.opt_in()
.options(&CONSTANT_NAME_OPTIONS);
// registry: constant-name => CONSTANT_NAME
pub(crate) static CONSTANT_NAME: NameRule = NameRule {
    meta: &CONSTANT_NAME_META,
    what: "constant",
    names: |node| {
        // A constant of a class declared inside a method is left alone.
        let local = node.ancestors().any(|ancestor| {
            matches!(
                ancestor.kind(),
                METHOD_DECL | CONSTRUCTOR_DECL | INITIALIZER_BLOCK | LAMBDA_EXPR
            )
        });
        if local {
            return Vec::new();
        }
        // Serialization looks for these two by name.
        fields(node, true, true)
            .into_iter()
            .filter(|name| !matches!(name.text(), "serialVersionUID" | "serialPersistentFields"))
            .collect()
    },
};

static STATIC_VARIABLE_NAME_OPTIONS: [OptionSpec; 5] = format_by_scope(CAMEL);
static STATIC_VARIABLE_NAME_META: RuleMeta = RuleMeta::new(
    "static-variable-name",
    "static fields that are not constants should be named in camel case",
)
.checkstyle("StaticVariableName")
.options(&STATIC_VARIABLE_NAME_OPTIONS);
// registry: static-variable-name => STATIC_VARIABLE_NAME
pub(crate) static STATIC_VARIABLE_NAME: NameRule = NameRule {
    meta: &STATIC_VARIABLE_NAME_META,
    what: "static variable",
    names: |node| fields(node, true, false),
};

static MEMBER_NAME_OPTIONS: [OptionSpec; 5] = format_by_scope(CAMEL);
static MEMBER_NAME_META: RuleMeta = RuleMeta::new(
    "member-name",
    "instance fields should be named in camel case",
)
.checkstyle("MemberName")
.options(&MEMBER_NAME_OPTIONS);
// registry: member-name => MEMBER_NAME
pub(crate) static MEMBER_NAME: NameRule = NameRule {
    meta: &MEMBER_NAME_META,
    what: "field",
    names: |node| fields(node, false, false),
};

static LOCAL_VARIABLE_NAME_OPTIONS: [OptionSpec; 2] = [
    OptionSpec {
        name: "format",
        default: OptionDefault::Regex(CAMEL_OR_UNNAMED),
        help: "what the name must match",
    },
    OptionSpec {
        name: "allow-one-char-var-in-for-loop",
        default: OptionDefault::Bool(false),
        help: "whether the variable of a `for` loop may have a name of one character whatever `format` says",
    },
];
static LOCAL_VARIABLE_NAME_META: RuleMeta = RuleMeta::new(
    "local-variable-name",
    "local variables should be named in camel case",
)
.checkstyle("LocalVariableName")
.options(&LOCAL_VARIABLE_NAME_OPTIONS);

pub(crate) struct LocalVariableName;

// registry: local-variable-name => LOCAL_VARIABLE_NAME
pub(crate) static LOCAL_VARIABLE_NAME: LocalVariableName = LocalVariableName;

impl Rule for LocalVariableName {
    fn meta(&self) -> &'static RuleMeta {
        &LOCAL_VARIABLE_NAME_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[LOCAL_VAR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let in_for = node
            .parent()
            .is_some_and(|parent| matches!(parent.kind(), FOR_STMT | FOREACH_STMT));
        let names = if in_for && ctx.options.bool("allow-one-char-var-in-for-loop") {
            // As Checkstyle has it: with the option, a loop's variable is
            // checked when its name is longer, final or not.
            declarators(node)
                .into_iter()
                .filter(|name| name.text().chars().count() != 1)
                .collect()
        } else if ast::has_modifier(node, FINAL_KW) {
            return;
        } else {
            declarators(node)
        };
        report(&LOCAL_VARIABLE_NAME_META, "local variable", names, ctx, out);
    }
}

static LOCAL_FINAL_VARIABLE_NAME_OPTIONS: [OptionSpec; 2] = [
    OptionSpec {
        name: "format",
        default: OptionDefault::Regex(CAMEL_OR_UNNAMED),
        help: "what the name must match",
    },
    tokens(
        &["variable", "parameter", "resource"],
        "what is checked: `variable`, `parameter` (of a `catch`), `resource`",
    ),
];
static LOCAL_FINAL_VARIABLE_NAME_META: RuleMeta = RuleMeta::new(
    "local-final-variable-name",
    "final local variables, and the resources of a `try`, should be named in camel case",
)
.checkstyle("LocalFinalVariableName")
.options(&LOCAL_FINAL_VARIABLE_NAME_OPTIONS);
// registry: local-final-variable-name => LOCAL_FINAL_VARIABLE_NAME
pub(crate) static LOCAL_FINAL_VARIABLE_NAME: NameRule = NameRule {
    meta: &LOCAL_FINAL_VARIABLE_NAME_META,
    what: "final local variable",
    names: |node| match node.kind() {
        LOCAL_VAR_DECL if ast::has_modifier(node, FINAL_KW) => declarators(node),
        // A resource that declares a variable, which is final without
        // saying so.
        RESOURCE if ast::declared_type(node).is_some() && child_token(node, EQ).is_some() => {
            ast::name(node).into_iter().collect()
        }
        PARAM
            if ast::has_modifier(node, FINAL_KW)
                && node.parent().is_some_and(|p| p.kind() == CATCH_CLAUSE) =>
        {
            ast::name(node).into_iter().collect()
        }
        _ => Vec::new(),
    },
};

// --- Parameters ---------------------------------------------------------------

/// The parameter's name, if it is a parameter of what `owner` matches.
fn param_of(node: &SyntaxNode, owner: fn(&SyntaxNode) -> bool) -> Vec<SyntaxToken> {
    if node.kind() != PARAM || child_token(node, THIS_KW).is_some() {
        return Vec::new();
    }
    let Some(parent) = node.parent() else {
        return Vec::new();
    };
    // In a list, the parameter belongs to what the list belongs to; a
    // `catch` and a one-parameter lambda hold theirs directly.
    let holder = match parent.kind() {
        PARAM_LIST | LAMBDA_PARAMS => parent.parent(),
        _ => Some(parent),
    };
    match holder {
        Some(holder) if owner(&holder) => ast::name(node).into_iter().collect(),
        _ => Vec::new(),
    }
}

static PARAMETER_NAME_OPTIONS: [OptionSpec; 3] = [
    OptionSpec {
        name: "format",
        default: OptionDefault::Regex(CAMEL),
        help: "what the name must match",
    },
    OptionSpec {
        name: "access-modifiers",
        default: OptionDefault::List(&["public", "protected", "package", "private"]),
        help: "the visibilities of the methods whose parameters are checked",
    },
    OptionSpec {
        name: "ignore-overridden",
        default: OptionDefault::Bool(false),
        help: "whether the parameters of methods marked `@Override` are let be",
    },
];
static PARAMETER_NAME_META: RuleMeta = RuleMeta::new(
    "parameter-name",
    "parameters of methods and constructors should be named in camel case",
)
.checkstyle("ParameterName")
.options(&PARAMETER_NAME_OPTIONS);

pub(crate) struct ParameterName;

// registry: parameter-name => PARAMETER_NAME
pub(crate) static PARAMETER_NAME: ParameterName = ParameterName;

impl Rule for ParameterName {
    fn meta(&self) -> &'static RuleMeta {
        &PARAMETER_NAME_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[PARAM]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let names = param_of(node, |owner| {
            matches!(owner.kind(), METHOD_DECL | CONSTRUCTOR_DECL)
        });
        let Some(method) = node.parent().and_then(|list| list.parent()) else {
            return;
        };
        if names.is_empty() {
            return;
        }
        // Written as `@Override`, and first: Checkstyle does not know the
        // qualified name, and looks no further than the first modifier.
        let overridden = || {
            ast::modifiers(&method)
                .and_then(|modifiers| {
                    modifiers
                        .children_with_tokens()
                        .find(|element| !element.kind().is_trivia())
                })
                .and_then(|first| first.into_node())
                .is_some_and(|first| {
                    first.kind() == ANNOTATION && ast::annotation_name(&first) == "Override"
                })
        };
        if ctx.options.bool("ignore-overridden") && overridden() {
            return;
        }
        let access = ast::declared_scope(&method).name();
        if !ctx
            .options
            .list("access-modifiers")
            .iter()
            .any(|wanted| wanted == access)
        {
            return;
        }
        report(&PARAMETER_NAME_META, "parameter", names, ctx, out);
    }
}

static CATCH_PARAMETER_NAME_OPTIONS: [OptionSpec; 1] = format("^(e|t|ex|[a-z][a-z][a-zA-Z]+|_)$");
static CATCH_PARAMETER_NAME_META: RuleMeta = RuleMeta::new(
    "catch-parameter-name",
    "`catch` parameters should be named `e`, `t`, `ex`, or a camel-case word of three letters or more",
)
.checkstyle("CatchParameterName")
.opt_in()
.options(&CATCH_PARAMETER_NAME_OPTIONS);
// registry: catch-parameter-name => CATCH_PARAMETER_NAME
pub(crate) static CATCH_PARAMETER_NAME: NameRule = NameRule {
    meta: &CATCH_PARAMETER_NAME_META,
    what: "`catch` parameter",
    names: |node| param_of(node, |owner| owner.kind() == CATCH_CLAUSE),
};

static LAMBDA_PARAMETER_NAME_OPTIONS: [OptionSpec; 1] = format(CAMEL_OR_UNNAMED);
static LAMBDA_PARAMETER_NAME_META: RuleMeta = RuleMeta::new(
    "lambda-parameter-name",
    "lambda parameters should be named in camel case",
)
.checkstyle("LambdaParameterName")
.options(&LAMBDA_PARAMETER_NAME_OPTIONS);
// registry: lambda-parameter-name => LAMBDA_PARAMETER_NAME
pub(crate) static LAMBDA_PARAMETER_NAME: NameRule = NameRule {
    meta: &LAMBDA_PARAMETER_NAME_META,
    what: "lambda parameter",
    names: |node| param_of(node, |owner| owner.kind() == LAMBDA_EXPR),
};

static RECORD_COMPONENT_NAME_OPTIONS: [OptionSpec; 1] = format(CAMEL);
static RECORD_COMPONENT_NAME_META: RuleMeta = RuleMeta::new(
    "record-component-name",
    "record components should be named in camel case",
)
.checkstyle("RecordComponentName")
.options(&RECORD_COMPONENT_NAME_OPTIONS);
// registry: record-component-name => RECORD_COMPONENT_NAME
pub(crate) static RECORD_COMPONENT_NAME: NameRule = NameRule {
    meta: &RECORD_COMPONENT_NAME_META,
    what: "record component",
    names: |node| param_of(node, |owner| owner.kind() == RECORD_DECL),
};

static PATTERN_VARIABLE_NAME_OPTIONS: [OptionSpec; 1] = format(CAMEL_OR_UNNAMED);
static PATTERN_VARIABLE_NAME_META: RuleMeta = RuleMeta::new(
    "pattern-variable-name",
    "pattern variables should be named in camel case",
)
.checkstyle("PatternVariableName")
.options(&PATTERN_VARIABLE_NAME_OPTIONS);
// registry: pattern-variable-name => PATTERN_VARIABLE_NAME
pub(crate) static PATTERN_VARIABLE_NAME: NameRule = NameRule {
    meta: &PATTERN_VARIABLE_NAME_META,
    what: "pattern variable",
    names: |node| match node.kind() {
        TYPE_PATTERN => ast::name(node).into_iter().collect(),
        _ => Vec::new(),
    },
};

// --- Types and packages -------------------------------------------------------

static TYPE_NAME_OPTIONS: [OptionSpec; 6] = {
    let [format, public, protected, package, private] = format_by_scope("^[A-Z][a-zA-Z0-9]*$");
    [
        format,
        public,
        protected,
        package,
        private,
        tokens(
            &["class", "interface", "enum", "annotation", "record"],
            "the kinds of type that are checked",
        ),
    ]
};
static TYPE_NAME_META: RuleMeta = RuleMeta::new(
    "type-name",
    "classes, interfaces, enums, records and annotation types should be named in upper camel case",
)
.checkstyle("TypeName")
.options(&TYPE_NAME_OPTIONS);
// registry: type-name => TYPE_NAME
pub(crate) static TYPE_NAME: NameRule = NameRule {
    meta: &TYPE_NAME_META,
    what: "type",
    names: |node| match node.kind().is_type_decl() {
        true => ast::name(node).into_iter().collect(),
        false => Vec::new(),
    },
};

/// The type parameters of `node`, if it is of kind `owner`.
fn type_params(node: &SyntaxNode, owner: fn(&SyntaxNode) -> bool) -> Vec<SyntaxToken> {
    if !owner(node) {
        return Vec::new();
    }
    child_node(node, TYPE_PARAMS)
        .map(|params| {
            params
                .children()
                .filter(|child| child.kind() == TYPE_PARAM)
                .filter_map(|param| ast::name(&param))
                .collect()
        })
        .unwrap_or_default()
}

static CLASS_TYPE_PARAMETER_NAME_OPTIONS: [OptionSpec; 1] = format(ONE_CAPITAL);
static CLASS_TYPE_PARAMETER_NAME_META: RuleMeta = RuleMeta::new(
    "class-type-parameter-name",
    "type parameters of classes should be a single capital letter",
)
.checkstyle("ClassTypeParameterName")
.opt_in()
.options(&CLASS_TYPE_PARAMETER_NAME_OPTIONS);
// registry: class-type-parameter-name => CLASS_TYPE_PARAMETER_NAME
pub(crate) static CLASS_TYPE_PARAMETER_NAME: NameRule = NameRule {
    meta: &CLASS_TYPE_PARAMETER_NAME_META,
    what: "type parameter",
    names: |node| type_params(node, |owner| owner.kind() == CLASS_DECL),
};

static INTERFACE_TYPE_PARAMETER_NAME_OPTIONS: [OptionSpec; 1] = format(ONE_CAPITAL);
static INTERFACE_TYPE_PARAMETER_NAME_META: RuleMeta = RuleMeta::new(
    "interface-type-parameter-name",
    "type parameters of interfaces should be a single capital letter",
)
.checkstyle("InterfaceTypeParameterName")
.opt_in()
.options(&INTERFACE_TYPE_PARAMETER_NAME_OPTIONS);
// registry: interface-type-parameter-name => INTERFACE_TYPE_PARAMETER_NAME
pub(crate) static INTERFACE_TYPE_PARAMETER_NAME: NameRule = NameRule {
    meta: &INTERFACE_TYPE_PARAMETER_NAME_META,
    what: "type parameter",
    names: |node| type_params(node, |owner| owner.kind() == INTERFACE_DECL),
};

static RECORD_TYPE_PARAMETER_NAME_OPTIONS: [OptionSpec; 1] = format(ONE_CAPITAL);
static RECORD_TYPE_PARAMETER_NAME_META: RuleMeta = RuleMeta::new(
    "record-type-parameter-name",
    "type parameters of records should be a single capital letter",
)
.checkstyle("RecordTypeParameterName")
.opt_in()
.options(&RECORD_TYPE_PARAMETER_NAME_OPTIONS);
// registry: record-type-parameter-name => RECORD_TYPE_PARAMETER_NAME
pub(crate) static RECORD_TYPE_PARAMETER_NAME: NameRule = NameRule {
    meta: &RECORD_TYPE_PARAMETER_NAME_META,
    what: "type parameter",
    names: |node| type_params(node, |owner| owner.kind() == RECORD_DECL),
};

static METHOD_TYPE_PARAMETER_NAME_OPTIONS: [OptionSpec; 1] = format(ONE_CAPITAL);
static METHOD_TYPE_PARAMETER_NAME_META: RuleMeta = RuleMeta::new(
    "method-type-parameter-name",
    "type parameters of methods should be a single capital letter",
)
.checkstyle("MethodTypeParameterName")
.opt_in()
.options(&METHOD_TYPE_PARAMETER_NAME_OPTIONS);
// registry: method-type-parameter-name => METHOD_TYPE_PARAMETER_NAME
pub(crate) static METHOD_TYPE_PARAMETER_NAME: NameRule = NameRule {
    meta: &METHOD_TYPE_PARAMETER_NAME_META,
    what: "type parameter",
    names: |node| type_params(node, |owner| owner.kind() == METHOD_DECL),
};

// --- Rules with more to them than a format ------------------------------------

/// Package names: lower case, with no underscores in the first part.
pub(crate) struct PackageName;

static PACKAGE_NAME_OPTIONS: [OptionSpec; 1] = format(r"^[a-z]+(\.[a-zA-Z_]\w*)*$");
static PACKAGE_NAME_META: RuleMeta =
    RuleMeta::new("package-name", "package names should be lower case")
        .checkstyle("PackageName")
        .options(&PACKAGE_NAME_OPTIONS);

impl Rule for PackageName {
    fn meta(&self) -> &'static RuleMeta {
        &PACKAGE_NAME_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[PACKAGE_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(name) = child_node(node, NAME) else {
            return;
        };
        let text = ast::compact(&name);
        if !ctx.options.matches("format", &text) {
            out.push(Diagnostic::new(
                &PACKAGE_NAME_META,
                name.text_range(),
                format!("package name `{text}` should be lower case"),
            ));
        }
    }
}

/// Method names: camel case, and not the name of the class, which would
/// make the method look like a constructor.
pub(crate) struct MethodName;

static METHOD_NAME_OPTIONS: [OptionSpec; 6] = [
    OptionSpec {
        name: "format",
        default: OptionDefault::Regex(CAMEL),
        help: "what the name must match",
    },
    OptionSpec {
        name: "allow-class-name",
        default: OptionDefault::Bool(false),
        help: "allow a method to have the name of its class",
    },
    OptionSpec {
        name: "apply-to-public",
        default: OptionDefault::Bool(true),
        help: "whether public ones are checked",
    },
    OptionSpec {
        name: "apply-to-protected",
        default: OptionDefault::Bool(true),
        help: "whether protected ones are checked",
    },
    OptionSpec {
        name: "apply-to-package",
        default: OptionDefault::Bool(true),
        help: "whether ones without an access modifier are checked",
    },
    OptionSpec {
        name: "apply-to-private",
        default: OptionDefault::Bool(true),
        help: "whether private ones are checked",
    },
];
static METHOD_NAME_META: RuleMeta = RuleMeta::new(
    "method-name",
    "methods should be named in camel case, and not after their class",
)
.checkstyle("MethodName")
.opt_in()
.options(&METHOD_NAME_OPTIONS);

impl Rule for MethodName {
    fn meta(&self) -> &'static RuleMeta {
        &METHOD_NAME_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // An overriding method's name is not its author's to choose.
        // Nor is the name of an annotation's element a method name.
        if node.kind() != METHOD_DECL
            || ast::has_annotation(node, "Override")
            || ast::owner(node).is_some_and(|owner| owner.kind() == ANNOTATION_TYPE_DECL)
        {
            return;
        }
        let Some(name) = ast::name(node) else {
            return;
        };
        // The `apply-to-...` options are about the format only.
        if applies_to(ctx, node) && !ctx.options.matches("format", name.text()) {
            out.push(Diagnostic::new(
                &METHOD_NAME_META,
                name.text_range(),
                format!(
                    "method name `{}` should match `{}`",
                    name.text(),
                    ctx.options
                        .regex("format")
                        .map_or("", |regex| regex.as_str())
                ),
            ));
        }
        let class = ast::owner(node).filter(|owner| owner.kind().is_type_decl());
        if !ctx.options.bool("allow-class-name")
            && class.is_some_and(|class| ast::name_text(&class) == name.text())
        {
            out.push(Diagnostic::new(
                &METHOD_NAME_META,
                name.text_range(),
                format!("method `{}` has the name of its class", name.text()),
            ));
        }
    }
}

/// Runs of capitals in a camel-case name hide where its words begin:
/// `XMLHTTPRequest` against `XmlHttpRequest`.
pub(crate) struct AbbreviationAsWordInName;

static ABBREVIATION_OPTIONS: [OptionSpec; 7] = [
    tokens(
        &[
            "class",
            "interface",
            "enum",
            "annotation",
            "annotation-field",
            "parameter",
            "variable",
            "method",
            "pattern-variable",
            "record",
            "record-component",
        ],
        "the kinds of declaration that are checked; `enum-constant` is one more",
    ),
    OptionSpec {
        name: "allowed-abbreviation-length",
        default: OptionDefault::Int(3),
        help: "how many capitals may follow one another, not counting the one that starts the next word",
    },
    OptionSpec {
        name: "allowed-abbreviations",
        default: OptionDefault::List(&[]),
        help: "abbreviations that may be written in capitals whatever their length",
    },
    OptionSpec {
        name: "ignore-final",
        default: OptionDefault::Bool(true),
        help: "do not check final variables that are not static",
    },
    OptionSpec {
        name: "ignore-static",
        default: OptionDefault::Bool(true),
        help: "do not check static variables that are not final",
    },
    OptionSpec {
        name: "ignore-static-final",
        default: OptionDefault::Bool(true),
        help: "do not check constants",
    },
    OptionSpec {
        name: "ignore-overridden-methods",
        default: OptionDefault::Bool(true),
        help: "do not check methods annotated `@Override`",
    },
];
static ABBREVIATION_META: RuleMeta = RuleMeta::new(
    "abbreviation-as-word-in-name",
    "names should not contain long runs of capital letters",
)
.checkstyle("AbbreviationAsWordInName")
.opt_in()
.options(&ABBREVIATION_OPTIONS);

/// The first run of capitals in `name` that is longer than allowed. The
/// last capital of a run is taken to start the next word, so it does not
/// count; nor does the last character of the name.
fn long_abbreviation(name: &str, allowed: usize, exempt: &[String]) -> Option<String> {
    let chars: Vec<char> = name.chars().collect();
    let mut start = None;
    for (i, c) in chars.iter().enumerate() {
        match (c.is_uppercase(), start) {
            (true, None) => start = Some(i),
            (false, Some(begin)) => {
                start = None;
                let end = i - 1;
                let run: String = chars[begin..end].iter().collect();
                if end - begin > allowed && !exempt.contains(&run) {
                    return Some(run);
                }
            }
            _ => {}
        }
    }
    let begin = start?;
    let end = chars.len() - 1;
    let run: String = chars[begin..end].iter().collect();
    (end - begin > allowed && !exempt.contains(&run)).then_some(run)
}

impl Rule for AbbreviationAsWordInName {
    fn meta(&self) -> &'static RuleMeta {
        &ABBREVIATION_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let options = ctx.options;
        if !ast::in_tokens(options.list("tokens"), node) {
            return;
        }
        let names: Vec<SyntaxToken> = match node.kind() {
            ENUM_CONSTANT => ast::name(node).into_iter().collect(),
            FIELD_DECL | LOCAL_VAR_DECL => {
                let interface = node.kind() == FIELD_DECL && in_interface(node);
                let is_static = interface || ast::has_modifier(node, STATIC_KW);
                let is_final = interface || ast::has_modifier(node, FINAL_KW);
                let ignored = match (is_static, is_final) {
                    (true, true) => options.bool("ignore-static-final"),
                    (true, false) => options.bool("ignore-static"),
                    (false, true) => options.bool("ignore-final"),
                    (false, false) => false,
                };
                if ignored {
                    return;
                }
                declarators(node)
            }
            METHOD_DECL => {
                if options.bool("ignore-overridden-methods")
                    && ast::has_annotation(node, "Override")
                {
                    return;
                }
                ast::name(node).into_iter().collect()
            }
            PARAM if child_token(node, THIS_KW).is_none() => ast::name(node).into_iter().collect(),
            TYPE_PATTERN => ast::name(node).into_iter().collect(),
            kind if kind.is_type_decl() => ast::name(node).into_iter().collect(),
            _ => return,
        };
        let allowed = usize::try_from(options.int("allowed-abbreviation-length")).unwrap_or(0);
        for name in names {
            if long_abbreviation(name.text(), allowed, options.list("allowed-abbreviations"))
                .is_some()
            {
                out.push(Diagnostic::new(
                    &ABBREVIATION_META,
                    name.text_range(),
                    format!(
                        "`{}` has more than {} capital letters in a row",
                        name.text(),
                        allowed + 1
                    ),
                ));
            }
        }
    }
}

// --- Names the language has taken ---------------------------------------------

/// Words that newer versions of the language give a meaning to, such as
/// `var`, `record` and `yield`, can still name things in some places, and
/// read as something else when they do. So can names with a `$`, which
/// compilers make up names with. What may not be a name is for `format`
/// to say.
pub(crate) struct IllegalIdentifierName;

static ILLEGAL_IDENTIFIER_NAME_OPTIONS: [OptionSpec; 2] = [
    OptionSpec {
        name: "format",
        default: OptionDefault::Regex(r"^(?!var$|\S*\$)\S+$"),
        help: "what a name must match",
    },
    tokens(
        &[
            "class",
            "interface",
            "enum",
            "annotation",
            "annotation-field",
            "parameter",
            "variable",
            "method",
            "enum-constant",
            "pattern-variable",
            "record",
            "record-component",
            "lambda",
        ],
        "what is checked; `lambda` is the parameters of lambdas that are written without a type",
    ),
];
static ILLEGAL_IDENTIFIER_NAME_META: RuleMeta = RuleMeta::new(
    "illegal-identifier-name",
    "names should not be words the language has a use for",
)
.checkstyle("IllegalIdentifierName")
.opt_in()
.options(&ILLEGAL_IDENTIFIER_NAME_OPTIONS);

impl Rule for IllegalIdentifierName {
    fn meta(&self) -> &'static RuleMeta {
        &ILLEGAL_IDENTIFIER_NAME_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let kind = match node.kind() {
            CONSTRUCTOR_DECL | RESOURCE | LAMBDA_EXPR | INITIALIZER_BLOCK => return,
            PARAM if child_token(node, THIS_KW).is_some() => return,
            PARAM
                if ast::declared_type(node).is_none()
                    && node.ancestors().nth(1).is_some_and(|holder| {
                        holder.kind() == LAMBDA_EXPR
                            || node.parent().is_some_and(|list| list.kind() == LAMBDA_EXPR)
                    }) =>
            {
                "lambda"
            }
            _ => match ast::declaration_kind(node) {
                Some(kind) => kind,
                None => return,
            },
        };
        if !ctx.options.list("tokens").iter().any(|token| token == kind) {
            return;
        }
        let names = match node.kind() {
            FIELD_DECL | LOCAL_VAR_DECL => declarators(node),
            _ => ast::name(node).into_iter().collect(),
        };
        for name in names {
            if !ctx.options.matches("format", name.text()) {
                out.push(Diagnostic::new(
                    &ILLEGAL_IDENTIFIER_NAME_META,
                    name.text_range(),
                    format!(
                        "the name `{}` should match `{}`",
                        name.text(),
                        ctx.options
                            .regex("format")
                            .map_or("", |regex| regex.as_str())
                    ),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::long_abbreviation;

    #[test]
    fn abbreviations() {
        let long = |name: &str| long_abbreviation(name, 3, &[]);
        assert_eq!(long("counterXYZ"), None);
        assert_eq!(long("customerID"), None);
        assert_eq!(long("XMLReader"), None);
        // Five capitals in a row: the last starts `Server`, four are left.
        assert_eq!(long("HTTPServer"), Some("HTTP".to_string()));
        assert_eq!(long("XMLHTTPRequest"), Some("XMLHTTP".to_string()));
        assert_eq!(long("counterABCDE"), Some("ABCD".to_string()));
        assert_eq!(long("CURRENT_COUNTER"), Some("CURREN".to_string()));
        assert_eq!(long("test_LANG_1311"), None);
        assert_eq!(
            long_abbreviation("XMLHTTPRequest", 3, &["XMLHTTP".to_string()]),
            None
        );
    }
}
