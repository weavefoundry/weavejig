//! Rules about what is declared and never used, or never changed, as far
//! as one file shows. Private members and local variables cannot be used
//! from anywhere else, so one file is enough to tell.

use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, child_node, first_token,
};

use crate::options::{OptionDefault, OptionSpec};
use crate::usages::{self, Access};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, scope};

// --- What a use does ----------------------------------------------------------

/// The expression around a use, past any parentheses: the assignment or
/// increment it is the target of, if it is one.
fn around(usage: &SyntaxNode) -> Option<SyntaxNode> {
    let mut parent = usage.parent();
    while let Some(node) = &parent
        && node.kind() == PAREN_EXPR
    {
        parent = node.parent();
    }
    parent
}

/// Whether a use takes the variable's value. `x = 1` does not, and neither
/// does `x++;` or `x += 2;` as a statement of its own; `f(x++)` does.
fn reads(usage: &SyntaxNode) -> bool {
    match usages::access(usage) {
        Access::Read => true,
        Access::Write => false,
        Access::ReadWrite => around(usage)
            .and_then(|expr| expr.parent())
            .is_none_or(|statement| statement.kind() != EXPR_STMT),
    }
}

fn writes(usage: &SyntaxNode) -> bool {
    usages::access(usage).writes()
}

/// Names that say the variable is unused on purpose.
pub(crate) fn is_meant_unused(name: &str) -> bool {
    name == "_" || name.starts_with("ignored") || name.starts_with("unused")
}

/// Whether `node`, or a declaration around it, is annotated
/// `@SuppressWarnings("unused")`: the usual way to say that something is
/// unused on purpose, which the rules about unused things all respect.
pub(super) fn is_marked_unused(node: &SyntaxNode) -> bool {
    is_suppressed(node, "unused")
}

/// Whether `node`, or a declaration around it, is annotated
/// `@SuppressWarnings` with `warning`, a name of the compiler's.
pub(super) fn is_suppressed(node: &SyntaxNode, warning: &str) -> bool {
    // Expressions can be nested thousands deep, and have no annotations.
    let may_be_annotated = |kind: SyntaxKind| {
        kind.is_type_decl()
            || matches!(
                kind,
                ENUM_CONSTANT
                    | FIELD_DECL
                    | METHOD_DECL
                    | CONSTRUCTOR_DECL
                    | PARAM
                    | LOCAL_VAR_DECL
                    | RESOURCE
            )
    };
    let mut around = node
        .ancestors()
        .filter(|node| may_be_annotated(node.kind()));
    around.any(|ancestor| {
        ast::annotations(&ancestor).iter().any(|annotation| {
            classes::simple_name(&ast::annotation_name(annotation)) == "SuppressWarnings"
                && annotation.descendants_with_tokens().any(|element| {
                    element.as_token().is_some_and(|token| {
                        token.kind() == STRING_LITERAL && token.text().trim_matches('"') == warning
                    })
                })
        })
    })
}

/// Whether `node` has an annotation that `listed`, a list of qualified
/// names, names: written in full, or by the last part or parts of the name.
fn has_listed_annotation(node: &SyntaxNode, listed: &[String]) -> bool {
    ast::annotations(node).iter().any(|annotation| {
        let written = ast::annotation_name(annotation);
        listed.iter().any(|name| {
            *name == written
                || name
                    .strip_suffix(written.as_str())
                    .is_some_and(|rest| rest.ends_with('.'))
        })
    })
}

// --- Finding uses -------------------------------------------------------------

/// The code a pattern variable can be used in: the method, constructor,
/// initializer or field around it.
fn pattern_scope(pattern: &SyntaxNode) -> Option<SyntaxNode> {
    pattern.ancestors().skip(1).find(|node| {
        matches!(
            node.kind(),
            METHOD_DECL | CONSTRUCTOR_DECL | INITIALIZER_BLOCK | FIELD_DECL | CLASS_BODY
        )
    })
}

/// The uses of a pattern variable: the names after it that no later
/// pattern of the same name, and no other variable, takes.
fn pattern_uses(pattern: &SyntaxNode) -> Vec<SyntaxNode> {
    let (Some(name), Some(within)) = (ast::name(pattern), pattern_scope(pattern)) else {
        return Vec::new();
    };
    let name = name.text();
    let start = pattern.text_range().start();
    let later: Vec<_> = within
        .descendants()
        .filter(|node| {
            node.kind() == TYPE_PATTERN
                && node.text_range().start() > start
                && ast::name(node).is_some_and(|token| token.text() == name)
        })
        .map(|node| node.text_range().start())
        .collect();
    within
        .descendants()
        .filter(|node| {
            let at = node.text_range().start();
            node.kind() == NAME_EXPR
                && at > start
                && ast::name(node).is_some_and(|token| token.text() == name)
                && !later.iter().any(|other| *other < at)
                && scope::resolve(node, name).is_none_or(|found| found.node.kind() == TYPE_PATTERN)
        })
        .collect()
}

/// The uses of a local variable, resource or pattern variable.
fn local_uses(declaration: &SyntaxNode) -> Vec<SyntaxNode> {
    if declaration.kind() == TYPE_PATTERN {
        return pattern_uses(declaration);
    }
    let Some(within) = usages::scope_of(declaration) else {
        return Vec::new();
    };
    let mut uses = usages::uses(&within, declaration);
    // A variable declared under one `case` is in scope under the later
    // ones, where its name can only mean it or a field it hides.
    if within.kind() == SWITCH_GROUP
        && let Some(name) = ast::name(declaration)
    {
        let name = name.text();
        let mut later = within.next_sibling();
        while let Some(group) = later {
            uses.extend(group.descendants().filter(|node| {
                node.kind() == NAME_EXPR
                    && ast::name(node).is_some_and(|token| token.text() == name)
                    && scope::resolve(node, name).is_none_or(|found| found.is_field)
            }));
            later = group.next_sibling();
        }
    }
    uses
}

/// What the receiver of a member access says about whose member it is.
#[derive(PartialEq, Eq)]
enum Whose {
    /// The member of `owner`.
    Ours,
    /// Of some other class.
    Theirs,
    /// The file does not say.
    Unknown,
}

/// Whether `receiver`, in `receiver.member`, is evidently an object or the
/// name of the class `owner`, or evidently something else.
fn whose(receiver: &SyntaxNode, owner: &SyntaxNode) -> Whose {
    let owner_name = if owner.kind().is_type_decl() {
        ast::name_text(owner)
    } else {
        String::new()
    };
    let is_owner = |written: &str| {
        !owner_name.is_empty() && classes::simple_name(written.trim_end_matches("[]")) == owner_name
    };
    let ours = |yes: bool| if yes { Whose::Ours } else { Whose::Theirs };
    let receiver = ast::unparenthesized(receiver);
    match receiver.kind() {
        THIS_EXPR => match receiver.children().next() {
            // `Outer.this`
            Some(qualifier) => ours(is_owner(&ast::compact(&qualifier))),
            None => ours(ast::enclosing_type(&receiver).as_ref() == Some(owner)),
        },
        // A class nested in `owner` may extend it.
        SUPER_EXPR => Whose::Unknown,
        NAME_EXPR => {
            let name = ast::name_text(&receiver);
            match scope::resolve(&receiver, &name) {
                Some(declared) => match scope::declared_type_text(&declared) {
                    Some(ty) => ours(is_owner(&ty)),
                    None => Whose::Unknown,
                },
                // The name of a class, or a variable from somewhere else,
                // such as an inherited field.
                None if name.starts_with(char::is_uppercase) => ours(is_owner(&name)),
                None => Whose::Unknown,
            }
        }
        // `Outer.Inner.member`
        FIELD_ACCESS => {
            let last = ast::tokens(&receiver)
                .filter(|token| token.kind() == IDENT)
                .last();
            match last {
                Some(last) if is_owner(last.text()) => Whose::Ours,
                _ => Whose::Unknown,
            }
        }
        _ => match scope::evident_type(&receiver) {
            Some(ty) => ours(is_owner(&ty)),
            None => Whose::Unknown,
        },
    }
}

/// The last identifier of a field access or method reference: the member
/// it names.
fn member_name(node: &SyntaxNode) -> Option<SyntaxToken> {
    ast::tokens(node)
        .filter(|token| token.kind() == IDENT)
        .last()
}

/// The uses of a field anywhere in the file: its simple name where that
/// means the field, and `x.name` where `x` may be an object of its class.
fn field_uses(root: &SyntaxNode, declarator: &SyntaxNode, owner: &SyntaxNode) -> Vec<SyntaxNode> {
    let Some(name) = ast::name(declarator) else {
        return Vec::new();
    };
    let name = name.text();
    root.descendants()
        .filter(|node| match node.kind() {
            NAME_EXPR => {
                ast::name(node).is_some_and(|token| token.text() == name)
                    && scope::resolve(node, name).is_some_and(|found| found.node == *declarator)
            }
            FIELD_ACCESS => {
                member_name(node).is_some_and(|token| token.text() == name)
                    && ast::receiver(node)
                        .is_some_and(|receiver| whose(&receiver, owner) != Whose::Theirs)
            }
            _ => false,
        })
        .collect()
}

// --- Unused local variables ---------------------------------------------------

/// A local variable that is never read is noise at best, and at worst the
/// sign of a value that was meant to be used and was not.
pub(crate) struct UnusedLocalVariable;

static LOCAL_META: RuleMeta = RuleMeta::new(
    "unused-local-variable",
    "local variables should be used",
)
.pmd("bestpractices", "UnusedLocalVariable")
.checkstyle_configured("UnusedLocalVariable")
.opt_in()
.options(&[
    OptionSpec {
        name: "ignored-names",
        default: OptionDefault::Regex("^(ignored|unused)"),
        help: "names that say a variable is not meant to be used, by a pattern found in them",
    },
    OptionSpec {
        name: "allow-unnamed-variables",
        default: OptionDefault::Bool(true),
        help: "whether a variable named `_` may go unused",
    },
    OptionSpec {
        name: "respect-suppress-warnings",
        default: OptionDefault::Bool(true),
        help: "whether `@SuppressWarnings(\"unused\")`, on the variable or around it, excuses it",
    },
    OptionSpec {
        name: "check-resources",
        default: OptionDefault::Bool(true),
        help: "whether the resources of a `try` are checked",
    },
    OptionSpec {
        name: "compound-assignment-is-use",
        default: OptionDefault::Bool(false),
        help: "whether `x += 1` uses `x`, as it does not by itself",
    },
]);

/// Whether `node` declares a local variable: a declarator of a local
/// declaration (in a `for` too), a resource with a type, or a pattern.
fn is_local_declaration(node: &SyntaxNode) -> bool {
    match node.kind() {
        VARIABLE_DECLARATOR => node
            .parent()
            .is_some_and(|parent| parent.kind() == LOCAL_VAR_DECL),
        RESOURCE => ast::declared_type(node).is_some(),
        TYPE_PATTERN => true,
        _ => false,
    }
}

impl Rule for UnusedLocalVariable {
    fn meta(&self) -> &'static RuleMeta {
        &LOCAL_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[VARIABLE_DECLARATOR, RESOURCE, TYPE_PATTERN]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_local_declaration(node) {
            return;
        }
        let Some(name) = ast::name(node) else {
            return;
        };
        let excused = if name.text() == "_" {
            // A pattern that names nothing has nothing to use.
            node.kind() == TYPE_PATTERN || ctx.options.bool("allow-unnamed-variables")
        } else {
            ctx.options.matches("ignored-names", name.text())
        };
        let compound = ctx.options.bool("compound-assignment-is-use");
        let used = |usage: &SyntaxNode| {
            reads(usage)
                || (compound
                    && usages::access(usage) == Access::ReadWrite
                    && around(usage).is_some_and(|expr| expr.kind() == ASSIGN_EXPR))
        };
        if excused
            || (node.kind() == RESOURCE && !ctx.options.bool("check-resources"))
            || (ctx.options.bool("respect-suppress-warnings") && is_marked_unused(node))
            || local_uses(node).iter().any(used)
        {
            return;
        }
        out.push(Diagnostic::new(
            &LOCAL_META,
            name.text_range(),
            format!("local variable `{}` is never read", name.text()),
        ));
    }
}

// --- Unused private fields ----------------------------------------------------

/// A private field that nothing in its file reads is dead weight, unless a
/// framework reads it by reflection, which an annotation usually shows.
pub(crate) struct UnusedPrivateField;

static FIELD_META: RuleMeta = RuleMeta::new(
    "unused-private-field",
    "private fields should be used",
)
.pmd("bestpractices", "UnusedPrivateField")
.opt_in()
.options(&[
    OptionSpec {
        name: "ignored-field-names",
        default: OptionDefault::List(&["serialVersionUID", "serialPersistentFields"]),
        help: "names of fields that are used without being read",
    },
    OptionSpec {
        name: "report-for-annotations",
        default: OptionDefault::List(&[]),
        help: "annotations, by qualified name, that do not excuse a field or the fields of a class",
    },
]);

impl Rule for UnusedPrivateField {
    fn meta(&self) -> &'static RuleMeta {
        &FIELD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !ast::has_modifier(node, PRIVATE_KW) {
            return;
        }
        let Some(owner) = ast::owner(node) else {
            return;
        };
        if is_marked_unused(node) {
            return;
        }
        // Any annotation, on the field or its class, may mean a framework
        // uses the field.
        let annotated = !ast::annotations(node).is_empty() || !ast::annotations(&owner).is_empty();
        if annotated {
            let reported = ctx.options.list("report-for-annotations");
            if !has_listed_annotation(node, reported) && !has_listed_annotation(&owner, reported) {
                return;
            }
        }
        let ignored = ctx.options.list("ignored-field-names");
        for declarator in node
            .children()
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
        {
            let Some(name) = ast::name(&declarator) else {
                continue;
            };
            if ignored.iter().any(|ignored| ignored == name.text())
                || field_uses(ctx.root, &declarator, &owner).iter().any(reads)
            {
                continue;
            }
            out.push(Diagnostic::new(
                &FIELD_META,
                name.text_range(),
                format!("private field `{}` is never read", name.text()),
            ));
        }
    }
}

// --- Unused private methods ---------------------------------------------------

/// A private method that nothing in its file calls cannot be called at
/// all, except by reflection.
pub(crate) struct UnusedPrivateMethod;

static METHOD_META: RuleMeta =
    RuleMeta::new("unused-private-method", "private methods should be called")
        .pmd("bestpractices", "UnusedPrivateMethod")
        .opt_in()
        .options(&[OptionSpec {
            name: "ignored-annotations",
            default: OptionDefault::List(&[
                "java.lang.Deprecated",
                "jakarta.annotation.PostConstruct",
                "jakarta.annotation.PreDestroy",
                "javax.annotation.PostConstruct",
                "javax.annotation.PreDestroy",
                "lombok.EqualsAndHashCode.Include",
            ]),
            help: "annotations, by qualified name, of methods that are called some other way",
        }]);

/// The methods serialization calls by name.
const SERIALIZATION_METHODS: [&str; 5] = [
    "readObject",
    "readObjectNoData",
    "readResolve",
    "writeObject",
    "writeReplace",
];

const NUMERIC: [&str; 7] = ["byte", "short", "char", "int", "long", "float", "double"];

/// The primitive a wrapper class wraps.
fn unboxed(ty: &str) -> Option<&'static str> {
    Some(match ty.strip_prefix("java.lang.").unwrap_or(ty) {
        "Byte" => "byte",
        "Short" => "short",
        "Character" => "char",
        "Integer" => "int",
        "Long" => "long",
        "Float" => "float",
        "Double" => "double",
        "Boolean" => "boolean",
        _ => return None,
    })
}

fn is_primitive(ty: &str) -> bool {
    ty == "boolean" || NUMERIC.contains(&ty)
}

/// Whether a primitive widens to another, as an argument does.
fn widens(from: &str, to: &str) -> bool {
    let rank = |ty: &str| NUMERIC.iter().position(|numeric| *numeric == ty);
    match (rank(from), rank(to)) {
        (Some(from_rank), Some(to_rank)) => from == to || (from_rank < to_rank && to != "char"),
        _ => from == to,
    }
}

/// Whether an argument evidently of type `arg` may be passed for a
/// parameter of type `param`. Only what cannot fit is ruled out: any class
/// may extend most others, but nothing extends `String` or `int`.
fn fits(arg: &str, param: &str, type_params: &[String]) -> bool {
    let arg = arg.strip_prefix("java.lang.").unwrap_or(arg);
    let param = param.strip_prefix("java.lang.").unwrap_or(param);
    if type_params.iter().any(|name| name == param) {
        return true;
    }
    const ANY: [&str; 3] = ["Object", "Serializable", "java.io.Serializable"];
    if is_primitive(param) {
        return match unboxed(arg) {
            Some(primitive) => widens(primitive, param),
            None => is_primitive(arg) && widens(arg, param),
        };
    }
    if param.ends_with("[]") {
        return arg.ends_with("[]") && {
            let (arg, param) = (arg.trim_end_matches("[]"), param.trim_end_matches("[]"));
            (!is_primitive(arg) && !is_primitive(param)) || arg == param
        };
    }
    if arg.ends_with("[]") {
        return ANY.contains(&param) || param == "Cloneable";
    }
    if ANY.contains(&param) {
        return true;
    }
    if is_primitive(arg) {
        return unboxed(param) == Some(arg)
            || param == "Comparable"
            || (param == "Number" && arg != "boolean" && arg != "char");
    }
    if unboxed(arg).is_some() {
        return arg == param
            || param == "Comparable"
            || (param == "Number" && arg != "Boolean" && arg != "Character");
    }
    if arg == "String" {
        return matches!(param, "String" | "CharSequence" | "Comparable");
    }
    // Some other class: it is not a `String` or a wrapper.
    param != "String" && unboxed(param).is_none()
        || classes::simple_name(arg) == classes::simple_name(param)
}

/// The type parameters in scope at a method: its own and those of the
/// classes around it.
fn type_params_at(method: &SyntaxNode) -> Vec<String> {
    method
        .ancestors()
        .filter_map(|node| child_node(&node, TYPE_PARAMS))
        .flat_map(|list| {
            list.children()
                .filter(|child| child.kind() == TYPE_PARAM)
                .map(|param| ast::name_text(&param))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Whether a call with these arguments can be a call of `method`.
fn accepts(method: &SyntaxNode, args: &[SyntaxNode]) -> bool {
    let params = ast::params(method);
    let varargs = params
        .last()
        .is_some_and(|last| ast::tokens(last).any(|token| token.kind() == ELLIPSIS));
    if varargs {
        if args.len() + 1 < params.len() {
            return false;
        }
    } else if args.len() != params.len() {
        return false;
    }
    let type_params = type_params_at(method);
    let fixed = if varargs {
        params.len() - 1
    } else {
        params.len()
    };
    params.iter().zip(args).take(fixed).all(|(param, arg)| {
        let declared = scope::Declared {
            node: param.clone(),
            ty: ast::declared_type(param),
            is_field: false,
        };
        match (
            scope::declared_type_text(&declared),
            scope::evident_type(arg),
        ) {
            (Some(param), Some(arg)) => fits(&arg, &param, &type_params),
            _ => true,
        }
    })
}

/// The innermost type around `site` that declares a method called `name`:
/// the one an unqualified call of that name goes to.
fn declaring_type(site: &SyntaxNode, name: &str) -> Option<SyntaxNode> {
    let mut current = ast::enclosing_type(site);
    while let Some(ty) = current {
        let declares = ast::members(&ty)
            .iter()
            .any(|member| member.kind() == METHOD_DECL && ast::name_text(member) == name);
        if declares {
            return Some(ty);
        }
        current = ast::enclosing_type(&ty);
    }
    None
}

/// Whether anything in the file, other than the method itself, calls or
/// refers to the private method `method` of `owner`.
fn is_method_used(root: &SyntaxNode, method: &SyntaxNode, owner: &SyntaxNode) -> bool {
    let name = ast::name_text(method);
    let inside = method.text_range();
    root.descendants().any(|node| match node.kind() {
        METHOD_CALL => {
            let Some((called, args)) = ast::call(&node) else {
                return false;
            };
            if called.text() != name || inside.contains_range(node.text_range()) {
                return false;
            }
            let ours = match ast::receiver(&node) {
                Some(receiver) => whose(&receiver, owner) != Whose::Theirs,
                None => declaring_type(&node, &name).as_ref() == Some(owner),
            };
            ours && accepts(method, &ast::arguments(&args))
        }
        METHOD_REF => {
            member_name(&node).is_some_and(|token| token.text() == name)
                && !inside.contains_range(node.text_range())
                && node
                    .children()
                    .next()
                    .is_none_or(|receiver| whose(&receiver, owner) != Whose::Theirs)
        }
        _ => false,
    })
}

/// Whether a JUnit `@MethodSource` in the file names the method `name` as
/// its source of arguments: by a string, or, with no string, by annotating
/// a test of the same name.
fn is_method_source(root: &SyntaxNode, name: &str) -> bool {
    root.descendants()
        .filter(|node| {
            node.kind() == ANNOTATION
                && classes::simple_name(&ast::annotation_name(node)) == "MethodSource"
        })
        .any(|annotation| {
            let mut named = annotation
                .descendants_with_tokens()
                .filter_map(|element| element.into_token())
                .filter(|token| token.kind() == STRING_LITERAL)
                .peekable();
            if named.peek().is_none() {
                return annotation
                    .parent()
                    .and_then(|modifiers| modifiers.parent())
                    .is_some_and(|test| ast::name_text(&test) == name);
            }
            named.any(|token| {
                let source = token.text().trim_matches('"');
                let source = source.split('(').next().unwrap_or(source);
                source == name || source.rsplit('#').next() == Some(name)
            })
        })
}

impl Rule for UnusedPrivateMethod {
    fn meta(&self) -> &'static RuleMeta {
        &METHOD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !ast::has_modifier(node, PRIVATE_KW) {
            return;
        }
        let (Some(name), Some(owner)) = (ast::name(node), ast::owner(node)) else {
            return;
        };
        if SERIALIZATION_METHODS.contains(&name.text())
            || is_marked_unused(node)
            || is_method_source(ctx.root, name.text())
            || has_listed_annotation(node, ctx.options.list("ignored-annotations"))
            || is_method_used(ctx.root, node, &owner)
        {
            return;
        }
        out.push(Diagnostic::new(
            &METHOD_META,
            name.text_range(),
            format!("private method `{}` is never called", name.text()),
        ));
    }
}

// --- Unused parameters --------------------------------------------------------

/// A parameter its method never reads makes every caller compute a value
/// for nothing. By default only private methods and constructors are
/// looked at: the parameters of the others may be there for callers or
/// for overriding methods.
pub(crate) struct UnusedFormalParameter;

static PARAM_META: RuleMeta = RuleMeta::new("unused-formal-parameter", "parameters should be used")
    .pmd("bestpractices", "UnusedFormalParameter")
    .opt_in()
    .options(&[OptionSpec {
        name: "check-all",
        default: OptionDefault::Bool(false),
        help: "look at methods and constructors that are not private too",
    }]);

/// Whether a method or constructor has a body to use its parameters in.
fn has_body(node: &SyntaxNode) -> bool {
    matches!(node.kind(), METHOD_DECL | CONSTRUCTOR_DECL) && ast::body(node).is_some()
}

/// `readObject(ObjectInputStream) throws InvalidObjectException`: the
/// method a class that is serialized through a proxy has only to refuse
/// being read directly, which it does without looking at the stream.
fn is_proxy_read_object(method: &SyntaxNode) -> bool {
    let thrown: Vec<String> = child_node(method, THROWS_CLAUSE)
        .map(|clause| {
            clause
                .children()
                .filter(|child| ast::is_type(child.kind()))
                .map(|ty| classes::simple_name(&scope::type_text(&ty)).to_string())
                .collect()
        })
        .unwrap_or_default();
    method.kind() == METHOD_DECL
        && ast::name_text(method) == "readObject"
        && thrown == ["InvalidObjectException"]
        && matches!(ast::params(method).as_slice(), [param]
        if ast::declared_type(param).is_some_and(|ty| {
            classes::simple_name(&scope::type_text(&ty)) == "ObjectInputStream"
        }))
}

impl Rule for UnusedFormalParameter {
    fn meta(&self) -> &'static RuleMeta {
        &PARAM_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL, CONSTRUCTOR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !has_body(node) || is_marked_unused(node) || is_proxy_read_object(node) {
            return;
        }
        // An enum's constructors are private without saying so.
        let private = ast::has_modifier(node, PRIVATE_KW)
            || (node.kind() == CONSTRUCTOR_DECL
                && ast::owner(node).is_some_and(|owner| owner.kind() == ENUM_DECL));
        if !private && (!ctx.options.bool("check-all") || ast::has_annotation(node, "Override")) {
            return;
        }
        let what = if node.kind() == METHOD_DECL {
            "method"
        } else {
            "constructor"
        };
        for param in ast::params(node) {
            let Some(name) = ast::name(&param) else {
                continue;
            };
            if is_meant_unused(name.text())
                || is_marked_unused(&param)
                || usages::uses(node, &param).iter().any(reads)
            {
                continue;
            }
            out.push(Diagnostic::new(
                &PARAM_META,
                name.text_range(),
                format!("{what} parameter `{}` is never read", name.text()),
            ));
        }
    }
}

// --- Local variables that could be final --------------------------------------

/// A local variable that is assigned once can say so with `final`, and a
/// reader then knows its value where it is declared.
pub(crate) struct LocalVariableCouldBeFinal;

static LOCAL_FINAL_META: RuleMeta = RuleMeta::new(
    "local-variable-could-be-final",
    "local variables that are assigned once should be `final`",
)
.pmd("codestyle", "LocalVariableCouldBeFinal")
.opt_in()
.options(&[OptionSpec {
    name: "ignore-for-each-decl",
    default: OptionDefault::Bool(false),
    help: "leave the variables of for-each loops alone",
}]);

/// Whether, between `inner` and its ancestor `outer`, there is a loop or
/// the body of a lambda or class: code that may run more than once, or
/// later. What a `for` does first runs once.
fn may_repeat(inner: &SyntaxNode, outer: &SyntaxNode) -> bool {
    let mut done = false;
    inner
        .ancestors()
        .skip(1)
        // Up to `outer`, and `outer` too if it is the `for` itself.
        .take_while(|node| {
            let take = !done && (node != outer || node.kind() == FOR_STMT);
            done |= node == outer;
            take
        })
        .any(|node| match node.kind() {
            FOR_STMT => ast::tokens(&node)
                .find(|token| token.kind() == SEMI)
                .is_none_or(|semi| semi.text_range().start() < inner.text_range().start()),
            FOREACH_STMT | WHILE_STMT | DO_STMT | LAMBDA_EXPR | CLASS_BODY => true,
            _ => false,
        })
}

/// Whether a `switch` group ends by leaving the `switch`, rather than by
/// falling into the next group.
fn leaves(group: &SyntaxNode) -> bool {
    group.kind() != SWITCH_GROUP
        || ast::statements(group).last().is_some_and(|last| {
            matches!(
                last.kind(),
                BREAK_STMT | RETURN_STMT | THROW_STMT | CONTINUE_STMT | YIELD_STMT
            )
        })
}

/// Whether two assignments are on branches of which only one runs: the two
/// sides of an `if` or of `? :`, or cases of a `switch` that do not fall
/// through from one to the other.
fn are_exclusive(a: &SyntaxNode, b: &SyntaxNode) -> bool {
    let Some(common) = a
        .ancestors()
        .find(|node| node.text_range().contains_range(b.text_range()) && node != a && node != b)
    else {
        return false;
    };
    let branch = |node: &SyntaxNode| {
        common
            .children()
            .position(|child| child.text_range().contains_range(node.text_range()))
    };
    match (common.kind(), branch(a), branch(b)) {
        (IF_STMT | CONDITIONAL_EXPR, Some(first), Some(second)) => {
            first != second && first.min(second) > 0
        }
        (SWITCH_BLOCK, Some(first), Some(second)) => {
            let (first, second) = (first.min(second), first.max(second));
            first != second
                && common
                    .children()
                    .skip(first)
                    .take(second - first)
                    .any(|group| leaves(&group))
        }
        _ => false,
    }
}

/// Whether a `continue` after the first assignment goes round a loop that
/// the variable is declared in. PMD then takes the next turn's assignment
/// for a second one, and so does this rule.
fn continues_after(within: &SyntaxNode, assignments: &[&SyntaxNode]) -> bool {
    let Some(first) = assignments
        .iter()
        .map(|usage| usage.text_range().start())
        .min()
    else {
        return false;
    };
    let in_loop = within
        .ancestors()
        .skip(1)
        .any(|node| matches!(node.kind(), FOR_STMT | FOREACH_STMT | WHILE_STMT | DO_STMT));
    in_loop
        && within.descendants().any(|node| {
            node.kind() == CONTINUE_STMT
                && node.text_range().start() > first
                && !assignments
                    .iter()
                    .all(|assignment| are_exclusive(assignment, &node))
                && (ast::tokens(&node).any(|token| token.kind() == IDENT)
                    || !may_repeat(&node, within))
        })
}

/// Whether the assignments to a variable declared without a value leave it
/// assigned exactly once on every path, as far as the shape of the code
/// shows: none in a loop, none that adds to it, and any two of them on
/// branches of which only one runs.
fn is_assigned_once(declaration: &SyntaxNode, assignments: &[&SyntaxNode]) -> bool {
    let Some(within) = usages::scope_of(declaration) else {
        return false;
    };
    !assignments.is_empty()
        && !continues_after(&within, assignments)
        && assignments
            .iter()
            .all(|usage| usages::access(usage) == Access::Write && !may_repeat(usage, &within))
        && assignments.iter().enumerate().all(|(index, first)| {
            assignments[index + 1..]
                .iter()
                .all(|second| are_exclusive(first, second))
        })
}

/// Whether a local variable that is not `final` could be: it is read, and
/// assigned once. A variable that is never read is another rule's business.
fn could_be_final(declarator: &SyntaxNode, has_value: bool) -> bool {
    let uses = local_uses(declarator);
    if !uses.iter().any(reads) {
        return false;
    }
    let assignments: Vec<&SyntaxNode> = uses.iter().filter(|usage| writes(usage)).collect();
    if has_value {
        assignments.is_empty()
    } else {
        is_assigned_once(declarator, &assignments)
    }
}

fn has_initializer(declarator: &SyntaxNode) -> bool {
    ast::tokens(declarator).any(|token| token.kind() == EQ)
}

impl Rule for LocalVariableCouldBeFinal {
    fn meta(&self) -> &'static RuleMeta {
        &LOCAL_FINAL_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[LOCAL_VAR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::has_modifier(node, FINAL_KW) {
            return;
        }
        let parent = node.parent().map(|parent| parent.kind());
        let in_for_each = parent == Some(FOREACH_STMT);
        if in_for_each && ctx.options.bool("ignore-for-each-decl") {
            return;
        }
        let declarators: Vec<SyntaxNode> = node
            .children()
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
            .collect();
        let finals: Vec<&SyntaxNode> = declarators
            .iter()
            .filter(|declarator| {
                could_be_final(declarator, in_for_each || has_initializer(declarator))
            })
            .collect();
        // The variables a `for` declares are final together or not at all.
        if parent == Some(FOR_STMT) && finals.len() != declarators.len() {
            return;
        }
        for declarator in finals {
            let Some(name) = ast::name(declarator) else {
                continue;
            };
            out.push(Diagnostic::new(
                &LOCAL_FINAL_META,
                name.text_range(),
                format!(
                    "local variable `{}` is assigned once and could be `final`",
                    name.text()
                ),
            ));
        }
    }
}

// --- Parameters that could be final -------------------------------------------

/// A parameter that is never assigned can be declared `final`, which rules
/// out assigning it by mistake. Parameters that are not used at all are
/// left to the rule about those.
pub(crate) struct MethodArgumentCouldBeFinal;

static ARGUMENT_FINAL_META: RuleMeta = RuleMeta::new(
    "method-argument-could-be-final",
    "parameters that are never assigned should be `final`",
)
.pmd("codestyle", "MethodArgumentCouldBeFinal")
.opt_in();

impl Rule for MethodArgumentCouldBeFinal {
    fn meta(&self) -> &'static RuleMeta {
        &ARGUMENT_FINAL_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL, CONSTRUCTOR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !has_body(node) {
            return;
        }
        for param in ast::params(node) {
            if ast::has_modifier(&param, FINAL_KW) {
                continue;
            }
            let Some(name) = ast::name(&param) else {
                continue;
            };
            let uses = usages::uses(node, &param);
            if uses.is_empty() || uses.iter().any(writes) {
                continue;
            }
            out.push(Diagnostic::new(
                &ARGUMENT_FINAL_META,
                name.text_range(),
                format!(
                    "parameter `{}` is never assigned and could be `final`",
                    name.text()
                ),
            ));
        }
    }
}

// --- Local variables that never change ------------------------------------------

/// A local variable whose value never changes can be declared `final`.
/// This is Checkstyle's rule, which differs from
/// `local-variable-could-be-final` in the details: it reports variables
/// that are never read too, leaves the variables a `for` declares alone,
/// and looks at parameters when asked.
pub(crate) struct FinalLocalVariable;

static FINAL_LOCAL_META: RuleMeta = RuleMeta::new(
    "final-local-variable",
    "local variables whose value never changes should be `final`",
)
.checkstyle("FinalLocalVariable")
.opt_in()
.options(&[
    OptionSpec {
        name: "validate-enhanced-for-loop-variable",
        default: OptionDefault::Bool(false),
        help: "check the variables of for-each loops too",
    },
    OptionSpec {
        name: "validate-unnamed-variables",
        default: OptionDefault::Bool(false),
        help: "check variables named `_` too",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&["variable"]),
        help: "what is checked: `variable` (local variables), `parameter` (parameters)",
    },
]);

/// The child of `parent` that `node` is in.
fn branch_of(parent: &SyntaxNode, node: &SyntaxNode) -> Option<(usize, SyntaxNode)> {
    parent
        .children()
        .enumerate()
        .find(|(_, child)| child.text_range().contains_range(node.text_range()))
}

impl FinalLocalVariable {
    /// Whether two assignments are on branches of which, as Checkstyle
    /// sees it, only one runs: the two sides of an `if` when both are in
    /// braces, and any two cases of a `switch`, whether or not one falls
    /// into the other. The two sides of `? :` are not.
    fn are_exclusive(a: &SyntaxNode, b: &SyntaxNode) -> bool {
        let Some(common) = a.ancestors().find(|node| {
            node.text_range().contains_range(b.text_range()) && node != a && node != b
        }) else {
            return false;
        };
        let (Some((first, first_branch)), Some((second, second_branch))) =
            (branch_of(&common, a), branch_of(&common, b))
        else {
            return false;
        };
        // In braces, or in those of an `else if` further down.
        let braced = |branch: SyntaxNode, node: &SyntaxNode| {
            let mut branch = branch;
            loop {
                match branch.kind() {
                    BLOCK => return true,
                    IF_STMT => match branch_of(&branch, node) {
                        Some((index, inner)) if index > 0 => branch = inner,
                        _ => return false,
                    },
                    _ => return false,
                }
            }
        };
        match common.kind() {
            IF_STMT => {
                first != second
                    && first.min(second) > 0
                    && braced(first_branch, a)
                    && braced(second_branch, b)
            }
            SWITCH_BLOCK => first != second,
            _ => false,
        }
    }

    /// Whether an assignment is in the braces of an `if` that end by
    /// throwing: Checkstyle then forgets it.
    fn is_thrown_away(assignment: &SyntaxNode) -> bool {
        assignment
            .ancestors()
            .find(|node| node.parent().is_some_and(|parent| parent.kind() == BLOCK))
            .and_then(|statement| statement.parent())
            .is_some_and(|block| {
                block.parent().is_some_and(|outer| outer.kind() == IF_STMT)
                    && ast::statements(&block)
                        .last()
                        .is_some_and(|last| last.kind() == THROW_STMT)
            })
    }

    /// Whether the assignments to a variable declared without a value
    /// leave it assigned at most once on every path.
    fn is_assigned_once(declaration: &SyntaxNode, assignments: &[&SyntaxNode]) -> bool {
        let Some(within) = usages::scope_of(declaration) else {
            return false;
        };
        let counted: Vec<&SyntaxNode> = assignments
            .iter()
            .copied()
            .filter(|assignment| !Self::is_thrown_away(assignment))
            .collect();
        assignments
            .iter()
            .all(|usage| usages::access(usage) == Access::Write && !may_repeat(usage, &within))
            && counted.iter().enumerate().all(|(index, first)| {
                counted[index + 1..]
                    .iter()
                    .all(|second| Self::are_exclusive(first, second))
            })
    }

    /// The parameter of a `catch` that could be final: not final yet, and
    /// of one type.
    fn catch_candidate(catch: &SyntaxNode) -> Option<SyntaxNode> {
        child_node(catch, PARAM).filter(|param| {
            !ast::has_modifier(param, FINAL_KW) && child_node(param, UNION_TYPE).is_none()
        })
    }

    /// The braces a `try` statement is in.
    fn block_around(catch: &SyntaxNode) -> Option<SyntaxNode> {
        catch
            .parent()?
            .ancestors()
            .skip(1)
            .find(|node| node.kind() == BLOCK)
    }

    /// Whether a later `catch` in the same braces has a parameter of the
    /// same name. Checkstyle keeps one variable per name there, so only
    /// the last of them is reported.
    fn is_overshadowed(catch: &SyntaxNode, name: &str) -> bool {
        let Some(block) = Self::block_around(catch) else {
            return false;
        };
        block.descendants().any(|later| {
            later.kind() == CATCH_CLAUSE
                && later.text_range().start() > catch.text_range().start()
                && Self::block_around(&later).as_ref() == Some(&block)
                && Self::catch_candidate(&later)
                    .and_then(|param| ast::name(&param))
                    .is_some_and(|other| other.text() == name)
        })
    }

    fn report(name: &SyntaxToken, out: &mut Vec<Diagnostic>) {
        out.push(Diagnostic::new(
            &FINAL_LOCAL_META,
            name.text_range(),
            format!(
                "`{}` never changes and should be declared `final`",
                name.text()
            ),
        ));
    }
}

impl Rule for FinalLocalVariable {
    fn meta(&self) -> &'static RuleMeta {
        &FINAL_LOCAL_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let wants = |token: &str| {
            ctx.options
                .list("tokens")
                .iter()
                .any(|wanted| wanted == token)
        };
        let named = |name: &SyntaxToken| {
            name.text() != "_" || ctx.options.bool("validate-unnamed-variables")
        };
        match node.kind() {
            LOCAL_VAR_DECL if wants("variable") && !ast::has_modifier(node, FINAL_KW) => {
                let in_for_each = match node.parent().map(|parent| parent.kind()) {
                    Some(FOR_STMT) => return,
                    Some(FOREACH_STMT) => {
                        if !ctx.options.bool("validate-enhanced-for-loop-variable") {
                            return;
                        }
                        true
                    }
                    _ => false,
                };
                for declarator in node
                    .children()
                    .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                {
                    let Some(name) = ast::name(&declarator).filter(named) else {
                        continue;
                    };
                    let uses = local_uses(&declarator);
                    let assignments: Vec<&SyntaxNode> =
                        uses.iter().filter(|usage| writes(usage)).collect();
                    let unchanged = if in_for_each || has_initializer(&declarator) {
                        assignments.is_empty()
                    } else {
                        Self::is_assigned_once(&declarator, &assignments)
                    };
                    if unchanged {
                        Self::report(&name, out);
                    }
                }
            }
            METHOD_DECL | CONSTRUCTOR_DECL if wants("parameter") && has_body(node) => {
                for param in ast::params(node) {
                    if ast::has_modifier(&param, FINAL_KW) {
                        continue;
                    }
                    let Some(name) = ast::name(&param).filter(named) else {
                        continue;
                    };
                    if !usages::uses(node, &param).iter().any(writes) {
                        Self::report(&name, out);
                    }
                }
            }
            // The parameter of a `catch`, unless it is of several types,
            // which makes it final already.
            CATCH_CLAUSE if wants("parameter") => {
                let Some(param) = Self::catch_candidate(node) else {
                    return;
                };
                if let Some(name) = ast::name(&param).filter(named)
                    && !usages::uses(node, &param).iter().any(writes)
                    && !Self::is_overshadowed(node, name.text())
                {
                    Self::report(&name, out);
                }
            }
            _ => {}
        }
    }
}

// --- Pattern variables, and parameters nothing reads --------------------------

/// A pattern variable is the value that was tested, under the type it was
/// found to have. Giving it another value leaves a name that says one
/// thing and holds another.
pub(crate) struct PatternVariableAssignment;

static PATTERN_ASSIGNMENT_META: RuleMeta = RuleMeta::new(
    "pattern-variable-assignment",
    "the variables of `instanceof` patterns should not be assigned to",
)
.checkstyle("PatternVariableAssignment")
.opt_in();

impl Rule for PatternVariableAssignment {
    fn meta(&self) -> &'static RuleMeta {
        &PATTERN_ASSIGNMENT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[TYPE_PATTERN]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // The patterns of `case` labels are let be, as Checkstyle has it.
        let tested = node.kind() == TYPE_PATTERN
            && node
                .ancestors()
                .find(|outer| !matches!(outer.kind(), TYPE_PATTERN | RECORD_PATTERN))
                .is_some_and(|outer| outer.kind() == INSTANCEOF_EXPR);
        if !tested {
            return;
        }
        for usage in pattern_uses(node) {
            // Only an assignment that is a statement of its own, to the
            // name as it stands.
            let assigned = usage.parent().is_some_and(|assignment| {
                assignment.kind() == ASSIGN_EXPR
                    && assignment.children().next().as_ref() == Some(&usage)
                    && assignment
                        .parent()
                        .is_some_and(|statement| statement.kind() == EXPR_STMT)
            });
            if assigned {
                out.push(Diagnostic::new(
                    &PATTERN_ASSIGNMENT_META,
                    usage.text_range(),
                    format!(
                        "the pattern variable `{}` is assigned to: use a variable of its own",
                        ast::name_text(node)
                    ),
                ));
            }
        }
    }
}

/// Whether nothing takes the value of a parameter in `within`: it is not
/// named there, or only to be given another value.
fn is_never_read(within: &SyntaxNode, param: &SyntaxNode) -> bool {
    usages::uses(within, param)
        .iter()
        .all(|usage| usages::access(usage) == Access::Write)
}

/// A `catch` that does nothing with the exception it caught can say so by
/// naming it `_` (Java 22), and the reader need not look for where it is
/// used.
pub(crate) struct UnusedCatchParameterShouldBeUnnamed;

static UNUSED_CATCH_META: RuleMeta = RuleMeta::new(
    "unused-catch-parameter-should-be-unnamed",
    "a `catch` parameter that is not used should be named `_`",
)
.checkstyle("UnusedCatchParameterShouldBeUnnamed")
.opt_in();

impl Rule for UnusedCatchParameterShouldBeUnnamed {
    fn meta(&self) -> &'static RuleMeta {
        &UNUSED_CATCH_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CATCH_CLAUSE]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(param) = child_node(node, PARAM) else {
            return;
        };
        let Some(name) = ast::name(&param) else {
            return;
        };
        if name.text() != "_" && is_never_read(node, &param) {
            // Reported where the parameter starts, as Checkstyle has it.
            let at = first_token(&param).map_or(name.text_range(), |token| token.text_range());
            out.push(Diagnostic::new(
                &UNUSED_CATCH_META,
                at,
                format!(
                    "the `catch` parameter `{}` is not used: name it `_`",
                    name.text()
                ),
            ));
        }
    }
}

/// A lambda has to take every parameter of the method it stands for, used
/// or not. Naming the ones it does not use `_` (Java 22) says which they
/// are.
pub(crate) struct UnusedLambdaParameterShouldBeUnnamed;

static UNUSED_LAMBDA_META: RuleMeta = RuleMeta::new(
    "unused-lambda-parameter-should-be-unnamed",
    "a lambda parameter that is not used should be named `_`",
)
.checkstyle("UnusedLambdaParameterShouldBeUnnamed")
.opt_in();

impl Rule for UnusedLambdaParameterShouldBeUnnamed {
    fn meta(&self) -> &'static RuleMeta {
        &UNUSED_LAMBDA_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[LAMBDA_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let params: Vec<SyntaxNode> = match child_node(node, LAMBDA_PARAMS) {
            Some(list) => list
                .children()
                .filter(|child| child.kind() == PARAM)
                .collect(),
            None => node
                .children()
                .filter(|child| child.kind() == PARAM)
                .collect(),
        };
        for param in params {
            let Some(name) = ast::name(&param) else {
                continue;
            };
            if name.text() != "_" && is_never_read(node, &param) {
                out.push(Diagnostic::new(
                    &UNUSED_LAMBDA_META,
                    name.text_range(),
                    format!(
                        "the lambda parameter `{}` is not used: name it `_`",
                        name.text()
                    ),
                ));
            }
        }
    }
}
