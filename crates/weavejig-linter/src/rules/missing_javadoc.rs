//! Declarations that should have a Javadoc comment and have none.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, first_token, last_token};

use crate::ast::{self, Exclude, Scope};
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

const SCOPE_HELP: &str = "how visible a declaration must be to need a comment: `public`, `protected`, `package`, `private` or `anoninner`, each including the ones before it";
const EXCLUDE_SCOPE_HELP: &str = "a visibility that needs no comment; empty for none";

fn scope_option(ctx: &Context<'_>) -> Scope {
    Scope::named(ctx.options.str("scope")).unwrap_or(Scope::Public)
}

fn exclude_scope_option(ctx: &Context<'_>) -> Option<Scope> {
    Scope::named(ctx.options.str("exclude-scope"))
}

fn missing(meta: &'static RuleMeta, node: &SyntaxNode, name: &str) -> Option<Diagnostic> {
    let first = first_token(node)?;
    Some(Diagnostic::new(
        meta,
        first.text_range(),
        format!("`{name}` has no Javadoc comment"),
    ))
}

// --- Methods ------------------------------------------------------------------

/// Methods and constructors that other code can call should say what they
/// do. By default this is about public ones, in types that are public all
/// the way out.
pub(crate) struct MissingJavadocMethod;

static METHOD_META: RuleMeta = RuleMeta::new(
    "missing-javadoc-method",
    "methods and constructors should have a Javadoc comment",
)
.checkstyle("MissingJavadocMethod")
.opt_in()
.options(&[
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "method",
            "constructor",
            "annotation-field",
            "compact-constructor",
        ]),
        help: "what is checked: `method`, `constructor`, `annotation-field`, `compact-constructor`",
    },
    OptionSpec {
        name: "scope",
        default: OptionDefault::Str("public"),
        help: SCOPE_HELP,
    },
    OptionSpec {
        name: "exclude-scope",
        default: OptionDefault::Str(""),
        help: EXCLUDE_SCOPE_HELP,
    },
    OptionSpec {
        name: "min-line-count",
        default: OptionDefault::Int(-1),
        help: "methods with no more lines than this in their body need no comment",
    },
    OptionSpec {
        name: "allowed-annotations",
        default: OptionDefault::List(&["Override"]),
        help: "annotations whose methods need no comment",
    },
    OptionSpec {
        name: "allow-missing-property-javadoc",
        default: OptionDefault::Bool(false),
        help: "whether getters and setters need no comment",
    },
    OptionSpec {
        name: "ignore-method-names-regex",
        default: OptionDefault::Regex("^$"),
        help: "names of methods that need no comment",
    },
]);

/// How many lines a method's body has, as the `min-line-count` option
/// counts them: the lines between the braces. A body whose braces are on
/// one line counts as one line, and so does a method without a body.
fn body_lines(ctx: &Context<'_>, method: &SyntaxNode) -> i64 {
    let braces = ast::body(method).and_then(|body| {
        let open = i64::from(ctx.line_of(&first_token(&body)?));
        let close = i64::from(ctx.line_of(&last_token(&body)?));
        Some((open, close))
    });
    match braces {
        Some((open, close)) if open != close => close - open - 1,
        _ => 1,
    }
}

/// Whether `method` is a setter: `void setName(T x) { field = x; }`.
fn is_setter(method: &SyntaxNode) -> bool {
    let name = ast::name_text(method);
    let named = name
        .strip_prefix("set")
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_uppercase()));
    let returns_void = ast::declared_type(method).is_some_and(|ty| ast::compact(&ty) == "void");
    if !named || !returns_void || ast::params(method).len() != 1 {
        return false;
    }
    let Some(body) = ast::body(method) else {
        return false;
    };
    let statements = ast::statements(&body);
    matches!(statements.as_slice(), [statement]
        if statement.kind() == EXPR_STMT
            && statement.children().next().is_some_and(|expr| expr.kind() == ASSIGN_EXPR))
}

/// Whether `method` is a getter: `T getName() { return field; }`, or
/// `isName`.
fn is_getter(method: &SyntaxNode) -> bool {
    let name = ast::name_text(method);
    let named = ["get", "is"].iter().any(|prefix| {
        name.strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_uppercase()))
    });
    let returns_value = ast::declared_type(method).is_some_and(|ty| ast::compact(&ty) != "void");
    if !named || !returns_value || !ast::params(method).is_empty() {
        return false;
    }
    let Some(body) = ast::body(method) else {
        return false;
    };
    matches!(ast::statements(&body).as_slice(), [statement] if statement.kind() == RETURN_STMT)
}

impl Rule for MissingJavadocMethod {
    fn meta(&self) -> &'static RuleMeta {
        &METHOD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL, CONSTRUCTOR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::javadoc(node).is_some() || !ast::in_tokens(ctx.options.list("tokens"), node) {
            return;
        }
        // A method is excluded when it, or a type around it, is declared
        // exactly as `exclude-scope` says.
        let exclude = exclude_scope_option(ctx).map(Exclude::Exactly);
        if !ast::in_scope(node, scope_option(ctx), exclude)
            || ast::has_annotation_written(node, ctx.options.list("allowed-annotations"))
        {
            return;
        }
        // The elements of an annotation type are not methods with a length.
        let element = ast::owner(node).is_some_and(|owner| owner.kind() == ANNOTATION_TYPE_DECL);
        if !element && body_lines(ctx, node) <= ctx.options.int("min-line-count") {
            return;
        }
        let name = ast::name_text(node);
        if ctx.options.matches("ignore-method-names-regex", &name) {
            return;
        }
        if ctx.options.bool("allow-missing-property-javadoc")
            && node.kind() == METHOD_DECL
            && (is_setter(node) || is_getter(node))
        {
            return;
        }
        out.extend(missing(&METHOD_META, node, &name));
    }
}

// --- Types --------------------------------------------------------------------

/// Classes, interfaces, enums, records and annotation types that other
/// code can see should say what they are for.
pub(crate) struct MissingJavadocType;

static TYPE_META: RuleMeta = RuleMeta::new(
    "missing-javadoc-type",
    "types should have a Javadoc comment",
)
.checkstyle("MissingJavadocType")
.opt_in()
.options(&[
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&["class", "interface", "enum", "annotation", "record"]),
        help: "the kinds of type that are checked",
    },
    OptionSpec {
        name: "scope",
        default: OptionDefault::Str("public"),
        help: SCOPE_HELP,
    },
    OptionSpec {
        name: "exclude-scope",
        default: OptionDefault::Str(""),
        help: EXCLUDE_SCOPE_HELP,
    },
    OptionSpec {
        name: "skip-annotations",
        default: OptionDefault::List(&["Generated"]),
        help: "annotations whose types need no comment",
    },
]);

impl Rule for MissingJavadocType {
    fn meta(&self) -> &'static RuleMeta {
        &TYPE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        crate::ast::TYPE_DECLS
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !node.kind().is_type_decl()
            || ast::javadoc(node).is_some()
            || !ast::in_tokens(ctx.options.list("tokens"), node)
        {
            return;
        }
        // A type is excluded when it and the types around it are all at
        // least as visible as `exclude-scope` says.
        let exclude = exclude_scope_option(ctx).map(Exclude::Within);
        if !ast::in_scope(node, scope_option(ctx), exclude)
            || ast::has_annotation_written(node, ctx.options.list("skip-annotations"))
        {
            return;
        }
        out.extend(missing(&TYPE_META, node, &ast::name_text(node)));
    }
}

// --- Fields -------------------------------------------------------------------

/// Fields and enum constants should say what they hold. Fields of classes
/// declared inside a method are left alone, and so is `serialVersionUID`.
pub(crate) struct JavadocVariable;

static VARIABLE_META: RuleMeta = RuleMeta::new(
    "javadoc-variable",
    "fields and enum constants should have a Javadoc comment",
)
.checkstyle("JavadocVariable")
.opt_in()
.options(&[
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&["enum-constant", "variable"]),
        help: "what is checked besides fields: `enum-constant`",
    },
    OptionSpec {
        name: "access-modifiers",
        default: OptionDefault::List(&["public", "protected", "package", "private"]),
        help: "which fields need a comment, by how they are declared",
    },
    OptionSpec {
        name: "ignore-name-pattern",
        default: OptionDefault::Regex("^$"),
        help: "names of fields that need no comment",
    },
]);

impl Rule for JavadocVariable {
    fn meta(&self) -> &'static RuleMeta {
        &VARIABLE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL, ENUM_CONSTANT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::javadoc(node).is_some()
            || ast::is_local(node)
            // Fields are checked whatever `tokens` says, as Checkstyle
            // has it.
            || (node.kind() == ENUM_CONSTANT && !ast::in_tokens(ctx.options.list("tokens"), node))
        {
            return;
        }
        let access = ast::declared_scope(node).name();
        if !ctx
            .options
            .list("access-modifiers")
            .iter()
            .any(|allowed| allowed.trim() == access)
        {
            return;
        }
        let names: Vec<String> = match node.kind() {
            ENUM_CONSTANT => vec![ast::name_text(node)],
            _ => node
                .children()
                .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                .map(|declarator| ast::name_text(&declarator))
                .collect(),
        };
        for name in names {
            if name == "serialVersionUID" || ctx.options.matches("ignore-name-pattern", &name) {
                continue;
            }
            out.extend(missing(&VARIABLE_META, node, &name));
        }
    }
}
