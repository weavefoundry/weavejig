//! Rules about what statements do to variables, and what they may throw
//! and catch.

use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, child_node, child_token, first_token,
};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// The variable an expression changes, if it is an assignment or a `++` or
/// `--` on a plain name, and where.
fn changed(node: &SyntaxNode) -> Option<SyntaxToken> {
    let target = match node.kind() {
        ASSIGN_EXPR | POSTFIX_EXPR => node.children().next()?,
        PREFIX_EXPR => {
            ast::tokens(node).find(|token| matches!(token.kind(), PLUS_PLUS | MINUS_MINUS))?;
            node.children().next()?
        }
        _ => return None,
    };
    if node.kind() == POSTFIX_EXPR
        && !ast::tokens(node).any(|token| matches!(token.kind(), PLUS_PLUS | MINUS_MINUS))
    {
        return None;
    }
    (target.kind() == NAME_EXPR)
        .then(|| child_token(&target, IDENT))
        .flatten()
}

/// The parameters of a method, constructor or lambda, by name.
fn parameter_names(node: &SyntaxNode) -> Vec<String> {
    let mut params = ast::params(node);
    // A lambda's lone parameter, without parentheses.
    params.extend(node.children().filter(|child| child.kind() == PARAM));
    params.iter().map(ast::name_text).collect()
}

/// A parameter is what the caller passed. Code that assigns to one makes
/// the reader keep track of which value the name stands for now; a local
/// variable for the new value is clearer.
///
/// Inside a lambda, its own parameters are the ones that count.
pub(crate) struct ParameterAssignment;

static PARAMETER_ASSIGNMENT_META: RuleMeta = RuleMeta::new(
    "parameter-assignment",
    "parameters should not be assigned to",
)
.checkstyle("ParameterAssignment")
.opt_in();

impl Rule for ParameterAssignment {
    fn meta(&self) -> &'static RuleMeta {
        &PARAMETER_ASSIGNMENT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[ASSIGN_EXPR, POSTFIX_EXPR, PREFIX_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(name) = changed(node) else {
            return;
        };
        let Some(owner) = node.ancestors().find(|ancestor| {
            matches!(
                ancestor.kind(),
                METHOD_DECL | CONSTRUCTOR_DECL | LAMBDA_EXPR
            )
        }) else {
            return;
        };
        if parameter_names(&owner)
            .iter()
            .any(|param| param == name.text())
        {
            out.push(Diagnostic::new(
                &PARAMETER_ASSIGNMENT_META,
                node.text_range(),
                format!("parameter `{}` should not be assigned to", name.text()),
            ));
        }
    }
}

/// The variable a `for` loop counts with is changed in one place: the
/// loop's own update. A body that changes it as well makes the loop hard
/// to follow. The variable of a `for (… : …)` loop is the element, and
/// assigning to it is as confusing; `skip-enhanced-for-loop-variable` lets
/// that be.
pub(crate) struct ModifiedControlVariable;

static MODIFIED_CONTROL_VARIABLE_META: RuleMeta = RuleMeta::new(
    "modified-control-variable",
    "the control variable of a `for` loop should not be changed in its body",
)
.checkstyle("ModifiedControlVariable")
.opt_in()
.options(&[OptionSpec {
    name: "skip-enhanced-for-loop-variable",
    default: OptionDefault::Bool(false),
    help: "whether the variable of a `for (… : …)` loop may be assigned to",
}]);

impl Rule for ModifiedControlVariable {
    fn meta(&self) -> &'static RuleMeta {
        &MODIFIED_CONTROL_VARIABLE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let declared = || -> Vec<String> {
            child_node(node, LOCAL_VAR_DECL)
                .map(|decl| {
                    decl.children()
                        .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                        .map(|declarator| ast::name_text(&declarator))
                        .collect()
                })
                .unwrap_or_default()
        };
        let control: Vec<String> = match node.kind() {
            FOREACH_STMT if !ctx.options.bool("skip-enhanced-for-loop-variable") => declared(),
            // The variables the loop declares and its update counts up or
            // down.
            FOR_STMT => {
                let declared = declared();
                if declared.is_empty() {
                    return;
                }
                let mut stepped = Vec::new();
                let update = node
                    .children_with_tokens()
                    .skip_while(|element| element.kind() != SEMI)
                    .skip(1)
                    .skip_while(|element| element.kind() != SEMI)
                    .take_while(|element| element.kind() != R_PAREN)
                    .filter_map(|element| element.into_node());
                for expr in update {
                    for step in expr.descendants() {
                        if matches!(step.kind(), POSTFIX_EXPR | PREFIX_EXPR)
                            && let Some(name) = changed(&step)
                        {
                            stepped.push(name.text().to_string());
                        }
                    }
                }
                declared
                    .into_iter()
                    .filter(|name| stepped.contains(name))
                    .collect()
            }
            _ => return,
        };
        if control.is_empty() {
            return;
        }
        // The body is the statement after the closing parenthesis.
        let Some(body) = node.children().last() else {
            return;
        };
        if child_token(node, R_PAREN)
            .is_none_or(|close| body.text_range().start() < close.text_range().end())
        {
            return;
        }
        for change in body.descendants() {
            if let Some(name) = changed(&change)
                && control.iter().any(|variable| variable == name.text())
            {
                out.push(Diagnostic::new(
                    &MODIFIED_CONTROL_VARIABLE_META,
                    change.text_range(),
                    format!(
                        "control variable `{}` should not be changed in the loop's body",
                        name.text()
                    ),
                ));
            }
        }
    }
}

/// The names in a list of class names, each also by its last part: one who
/// forbids `java.lang.Error` means `Error`.
fn class_names(ctx: &Context<'_>, option: &str) -> Vec<String> {
    let mut names = Vec::new();
    for name in ctx.options.list(option) {
        let name = name.trim();
        names.push(name.to_string());
        if let Some((_, last)) = name.rsplit_once('.') {
            names.push(last.to_string());
        }
    }
    names
}

/// The name of a type as written, without type arguments.
fn written_name(ty: &SyntaxNode) -> String {
    ty.children_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| matches!(token.kind(), IDENT | DOT))
        .map(|token| token.text().to_string())
        .collect()
}

/// A method that declares `throws Throwable`, `Error` or
/// `RuntimeException` tells its callers nothing about what can go wrong,
/// and makes them catch what they cannot handle.
///
/// Methods that override another have no choice in what they declare, and
/// are skipped when marked `@Override` unless `ignore-overridden-methods`
/// is off. So is `finalize`, which `Object` declares that way.
pub(crate) struct IllegalThrows;

static ILLEGAL_THROWS_META: RuleMeta = RuleMeta::new(
    "illegal-throws",
    "methods should not declare that they throw the broadest exception types",
)
.checkstyle("IllegalThrows")
.opt_in()
.options(&[
    OptionSpec {
        name: "illegal-class-names",
        default: OptionDefault::List(&[
            "Error",
            "RuntimeException",
            "Throwable",
            "java.lang.Error",
            "java.lang.RuntimeException",
            "java.lang.Throwable",
        ]),
        help: "the exception types that may not be declared",
    },
    OptionSpec {
        name: "ignored-method-names",
        default: OptionDefault::List(&["finalize"]),
        help: "the methods that may declare them",
    },
    OptionSpec {
        name: "ignore-overridden-methods",
        default: OptionDefault::Bool(true),
        help: "whether methods marked `@Override` may declare them",
    },
]);

impl Rule for IllegalThrows {
    fn meta(&self) -> &'static RuleMeta {
        &ILLEGAL_THROWS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[THROWS_CLAUSE]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(method) = node.parent() else {
            return;
        };
        let name = ast::name_text(&method);
        if ctx
            .options
            .list("ignored-method-names")
            .iter()
            .any(|ignored| ignored.trim() == name)
        {
            return;
        }
        if ctx.options.bool("ignore-overridden-methods") && ast::has_annotation(&method, "Override")
        {
            return;
        }
        let illegal = class_names(ctx, "illegal-class-names");
        for ty in node.children().filter(|child| child.kind() == NAMED_TYPE) {
            let written = written_name(&ty);
            if illegal.contains(&written) {
                out.push(Diagnostic::new(
                    &ILLEGAL_THROWS_META,
                    ty.text_range(),
                    format!("`{written}` should not be declared as thrown"),
                ));
            }
        }
    }
}

/// Catching `Exception`, `RuntimeException`, `Error` or `Throwable` takes
/// in failures the code was never written for, and so hides them. Catch
/// the exceptions that are expected.
pub(crate) struct IllegalCatch;

static ILLEGAL_CATCH_META: RuleMeta = RuleMeta::new(
    "illegal-catch",
    "the broadest exception types should not be caught",
)
.checkstyle("IllegalCatch")
.opt_in()
.options(&[OptionSpec {
    name: "illegal-class-names",
    default: OptionDefault::List(&[
        "Error",
        "Exception",
        "RuntimeException",
        "Throwable",
        "java.lang.Error",
        "java.lang.Exception",
        "java.lang.RuntimeException",
        "java.lang.Throwable",
    ]),
    help: "the exception types that may not be caught",
}]);

impl Rule for IllegalCatch {
    fn meta(&self) -> &'static RuleMeta {
        &ILLEGAL_CATCH_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CATCH_CLAUSE]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let (Some(keyword), Some(param)) = (child_token(node, CATCH_KW), child_node(node, PARAM))
        else {
            return;
        };
        let illegal = class_names(ctx, "illegal-class-names");
        let types: Vec<SyntaxNode> = match ast::declared_type(&param) {
            Some(ty) if ty.kind() == UNION_TYPE => ty.children().collect(),
            Some(ty) => vec![ty],
            None => return,
        };
        for ty in types {
            let written = written_name(&ty);
            if illegal.contains(&written) {
                out.push(Diagnostic::new(
                    &ILLEGAL_CATCH_META,
                    keyword.text_range(),
                    format!("`{written}` should not be caught"),
                ));
            }
        }
    }
}

/// Words and signs of the language a project does without: labels, as it
/// is, which `tokens` can change to any keyword, or to `label`,
/// `post-increment`, `post-decrement`, `increment`, `decrement` or
/// `conditional` (the `?` of `a ? b : c`).
pub(crate) struct IllegalToken;

static ILLEGAL_TOKEN_META: RuleMeta = RuleMeta::new(
    "illegal-token",
    "the configured words and signs of the language should not be used",
)
.checkstyle("IllegalToken")
.opt_in()
.options(&[OptionSpec {
    name: "tokens",
    default: OptionDefault::List(&["label"]),
    help: "what may not be used: keywords, `label`, `post-increment`, `post-decrement`, `increment`, `decrement`, `conditional`",
}]);

impl Rule for IllegalToken {
    fn meta(&self) -> &'static RuleMeta {
        &ILLEGAL_TOKEN_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let parent = token.parent().map(|parent| parent.kind());
        let name = match token.kind() {
            COLON if parent == Some(LABELED_STMT) => "label",
            PLUS_PLUS if parent == Some(POSTFIX_EXPR) => "post-increment",
            MINUS_MINUS if parent == Some(POSTFIX_EXPR) => "post-decrement",
            PLUS_PLUS => "increment",
            MINUS_MINUS => "decrement",
            QUESTION if parent == Some(CONDITIONAL_EXPR) => "conditional",
            kind if kind.is_keyword() => token.text(),
            _ => return,
        };
        if !ctx
            .options
            .list("tokens")
            .iter()
            .any(|illegal| illegal == name)
        {
            return;
        }
        let shown = match name {
            "label" => token
                .parent()
                .and_then(|label| child_token(&label, IDENT))
                .map_or_else(|| ":".to_string(), |label| format!("{}:", label.text())),
            _ => token.text().to_string(),
        };
        out.push(Diagnostic::new(
            &ILLEGAL_TOKEN_META,
            token.text_range(),
            format!("`{shown}` should not be used"),
        ));
    }
}

/// An exception is a record of what went wrong where it was thrown, and
/// may be read on another thread or long after. Its fields are `final`, so
/// that the record cannot change.
///
/// A class is an exception to this rule if its name matches `format` and
/// the name of the class it extends matches `extended-class-name-format`.
pub(crate) struct MutableException;

static MUTABLE_EXCEPTION_META: RuleMeta = RuleMeta::new(
    "mutable-exception",
    "the fields of exception classes should be `final`",
)
.checkstyle("MutableException")
.opt_in()
.options(&[
    OptionSpec {
        name: "format",
        default: OptionDefault::Regex(r"^.*Exception$|^.*Error$|^.*Throwable$"),
        help: "the names of exception classes",
    },
    OptionSpec {
        name: "extended-class-name-format",
        default: OptionDefault::Regex(r"^.*Exception$|^.*Error$|^.*Throwable$"),
        help: "the names of the classes they extend",
    },
]);

impl Rule for MutableException {
    fn meta(&self) -> &'static RuleMeta {
        &MUTABLE_EXCEPTION_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::has_modifier(node, FINAL_KW) {
            return;
        }
        // The class around the field, through the other kinds of types and
        // the anonymous classes it may be in.
        let Some(class) = node
            .ancestors()
            .find(|ancestor| ancestor.kind() == CLASS_DECL)
        else {
            return;
        };
        let extended = child_node(&class, EXTENDS_CLAUSE)
            .and_then(|clause| child_node(&clause, NAMED_TYPE))
            .and_then(|ty| {
                ast::tokens(&ty)
                    .filter(|token| token.kind() == IDENT)
                    .last()
            });
        let Some(extended) = extended else {
            return;
        };
        if !ctx.options.matches("format", &ast::name_text(&class))
            || !ctx
                .options
                .matches("extended-class-name-format", extended.text())
        {
            return;
        }
        for declarator in node
            .children()
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
        {
            let Some(name) = ast::name(&declarator) else {
                continue;
            };
            // Where the declaration starts, which is the same for each of
            // its variables.
            let start = first_token(node).map_or(name.text_range(), |token| token.text_range());
            out.push(Diagnostic::new(
                &MUTABLE_EXCEPTION_META,
                start,
                format!(
                    "field `{}` of an exception class should be `final`",
                    name.text()
                ),
            ));
        }
    }
}
