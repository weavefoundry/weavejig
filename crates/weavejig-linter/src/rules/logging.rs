//! Rules about loggers: how they are declared, and what is passed to them.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node, first_token};

use super::strings::{self, expr_type};
use crate::options::{OptionDefault, OptionSpec};
use crate::usages::{self, Access};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, scope};

// --- Shared: classes and log levels -------------------------------------------

const COMMONS_LOG: &str = "org.apache.commons.logging.Log";
const JUL_LEVEL: &str = "java.util.logging.Level";
const JUL_LOGGER: &str = "java.util.logging.Logger";
const LOG4J_LOGGER: &str = "org.apache.log4j.Logger";
const LOG4J2_LOGGER: &str = "org.apache.logging.log4j.Logger";
const SLF4J_LOGGER: &str = "org.slf4j.Logger";

/// Whether a type written as `written` is the class `qualified`. Most types
/// have another simple name, which settles it without looking at imports.
fn names(ctx: &Context<'_>, written: &str, qualified: &str) -> bool {
    classes::simple_name(written) == classes::simple_name(qualified)
        && classes::refers_to(ctx.root, written, qualified)
}

/// The simple name of the `java.util.logging.Level` constant an expression
/// names: `FINE` for `Level.FINE`, or for `FINE` where that is imported.
fn level_constant(ctx: &Context<'_>, expr: &SyntaxNode) -> Option<String> {
    let expr = ast::unparenthesized(expr);
    let name = ast::tokens(&expr)
        .filter(|token| token.kind() == IDENT)
        .last()?
        .text()
        .to_string();
    let is_level = match expr.kind() {
        FIELD_ACCESS => names(ctx, &ast::compact(&ast::receiver(&expr)?), JUL_LEVEL),
        NAME_EXPR => {
            scope::resolve(&expr, &name).is_none()
                && ast::names(ctx.root).imports.iter().any(|import| {
                    import.is_static
                        && import.qualifier() == JUL_LEVEL
                        && import.simple_name().is_none_or(|simple| simple == name)
                })
        }
        _ => false,
    };
    is_level.then_some(name)
}

/// The class a logger is of, as written where it is declared: `log`,
/// `this.log`, and `Main.log` for a class of this file.
fn receiver_type(ctx: &Context<'_>, receiver: &SyntaxNode) -> Option<String> {
    if let Some(ty) = expr_type(receiver) {
        return Some(ty);
    }
    let receiver = ast::unparenthesized(receiver);
    match receiver.kind() {
        FIELD_ACCESS => {
            let class = ctx.type_named(classes::simple_name(&ast::compact(&ast::receiver(
                &receiver,
            )?)))?;
            let name = ast::tokens(&receiver)
                .filter(|token| token.kind() == IDENT)
                .last()?;
            scope::declared_type_text(&scope::field(class, name.text())?)
        }
        // `LogFactory.getLog(…)`, used in place.
        METHOD_CALL => {
            let (name, _) = ast::call(&receiver)?;
            let factory = ast::compact(&ast::receiver(&receiver)?);
            FACTORIES
                .iter()
                .find(|(class, method, _)| name.text() == *method && names(ctx, &factory, class))
                .map(|(_, _, logger)| (*logger).to_string())
        }
        _ => None,
    }
}

/// The static methods that make loggers: their class, name, and the class
/// of the logger they return.
const FACTORIES: [(&str, &str, &str); 3] = [
    (
        "org.apache.commons.logging.LogFactory",
        "getLog",
        COMMONS_LOG,
    ),
    (
        "org.apache.logging.log4j.LogManager",
        "getLogger",
        LOG4J2_LOGGER,
    ),
    ("org.slf4j.LoggerFactory", "getLogger", SLF4J_LOGGER),
];

// --- Guarding log statements ----------------------------------------------------

/// The arguments of a log call are computed before the logger looks at its
/// level. Where that takes a concatenation or a call, it is wasted whenever
/// the level is off, unless the call is guarded or the logger is given the
/// parts to put together itself.
pub(crate) struct GuardLogStatement;

static GUARD_META: RuleMeta = RuleMeta::new(
    "guard-log-statement",
    "log messages should only be built when their level is on",
)
.pmd("bestpractices", "GuardLogStatement")
.opt_in()
.options(&[
    OptionSpec {
        name: "log-levels",
        default: OptionDefault::List(&[
            "trace", "debug", "info", "warn", "error", "log", "finest", "finer", "fine", "info",
            "warning", "severe",
        ]),
        help: "the methods that log, by name",
    },
    OptionSpec {
        name: "guards-methods",
        default: OptionDefault::List(&[
            "isTraceEnabled",
            "isDebugEnabled",
            "isInfoEnabled",
            "isWarnEnabled",
            "isErrorEnabled",
            "isLoggable",
        ]),
        help: "the methods that tell whether a level is on, each for the level at the same place in `log-levels`; the last one is for the levels after it too",
    },
]);

/// Whether `expr` costs nothing to evaluate: a constant, or something that
/// is there already.
fn is_cheap(expr: &SyntaxNode) -> bool {
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        LITERAL | NAME_EXPR | THIS_EXPR | LAMBDA_EXPR | METHOD_REF => true,
        FIELD_ACCESS => ast::receiver(&expr)
            .is_some_and(|receiver| matches!(receiver.kind(), NAME_EXPR | THIS_EXPR)),
        ARRAY_ACCESS => expr.children().all(|part| is_cheap(&part)),
        _ => strings::is_constant(&expr, 0) || constant_text(&expr, 0).is_some(),
    }
}

/// A log call's level, as the methods that guard it name it.
struct Level<'a> {
    /// `debug` for `isDebugEnabled()`.
    guards: Vec<&'a str>,
    /// `fine` for `isLoggable(Level.FINE)`.
    name: String,
}

impl Level<'_> {
    /// The level a call logs at; `None` for a call that does not log.
    fn of<'a>(ctx: &Context<'a>, call: &SyntaxNode) -> Option<(Level<'a>, Vec<SyntaxNode>)> {
        let (method, list) = ast::call(call)?;
        let (levels, guards) = (
            ctx.options.list("log-levels"),
            ctx.options.list("guards-methods"),
        );
        if !levels.iter().any(|level| level == method.text()) {
            return None;
        }
        let mut args = ast::arguments(&list);
        let mut name = method.text().to_string();
        if name == "log" {
            // `log(Level.FINE, message)`
            name = level_constant(ctx, args.first()?)?.to_ascii_lowercase();
            args.remove(0);
        }
        let guards: Vec<&str> = levels
            .iter()
            .enumerate()
            .filter(|(_, level)| **level == name)
            .filter_map(|(at, _)| guards.get(at).or(guards.last()))
            .map(String::as_str)
            .collect();
        (!guards.is_empty()).then_some((Level { guards, name }, args))
    }

    /// Whether `expr` is a call that asks if the level is on.
    fn is_asked_by(&self, ctx: &Context<'_>, expr: &SyntaxNode) -> bool {
        let Some((method, list)) = ast::call(expr) else {
            return false;
        };
        self.guards.iter().any(|guard| {
            // `isDebug()` asks what `isDebugEnabled()` does.
            method.text().len() > 2
                && guard.starts_with(method.text())
                && (*guard != "isLoggable"
                    || list
                        .children()
                        .next()
                        .and_then(|level| level_constant(ctx, &level))
                        .is_some_and(|level| level.eq_ignore_ascii_case(&self.name)))
        })
    }

    /// Whether a statement leaves the code after it only where the level
    /// is on: `if (!log.isDebugEnabled()) return;`.
    fn is_required_by(&self, ctx: &Context<'_>, statement: &SyntaxNode) -> bool {
        if statement.kind() != IF_STMT {
            return false;
        }
        let parts: Vec<SyntaxNode> = statement.children().collect();
        let [condition, branch] = parts.as_slice() else {
            return false;
        };
        let condition = ast::unparenthesized(condition);
        condition.kind() == PREFIX_EXPR
            && ast::operator(&condition) == "!"
            && condition
                .children()
                .next()
                .is_some_and(|asked| self.is_asked_by(ctx, &ast::unparenthesized(&asked)))
            && jumps(branch)
    }

    fn is_guarded(&self, ctx: &Context<'_>, statement: &SyntaxNode) -> bool {
        statement.ancestors().any(|node| {
            let asked = node.kind() == IF_STMT
                && node.children().next().is_some_and(|condition| {
                    condition
                        .descendants()
                        .any(|expr| self.is_asked_by(ctx, &expr))
                });
            asked
                || node
                    .parent()
                    .is_some_and(|parent| matches!(parent.kind(), BLOCK | SWITCH_GROUP))
                    && std::iter::successors(node.prev_sibling(), SyntaxNode::prev_sibling)
                        .any(|earlier| self.is_required_by(ctx, &earlier))
        })
    }
}

/// Whether a statement ends by jumping somewhere else.
fn jumps(statement: &SyntaxNode) -> bool {
    match statement.kind() {
        BLOCK => statement.children().last().is_some_and(|last| jumps(&last)),
        kind => matches!(
            kind,
            RETURN_STMT | THROW_STMT | BREAK_STMT | CONTINUE_STMT | YIELD_STMT
        ),
    }
}

impl Rule for GuardLogStatement {
    fn meta(&self) -> &'static RuleMeta {
        &GUARD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[EXPR_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if node
            .parent()
            .is_some_and(|parent| parent.kind() == SWITCH_RULE)
        {
            return;
        }
        let Some((level, args)) = node
            .children()
            .next()
            .and_then(|call| Level::of(ctx, &call))
        else {
            return;
        };
        if args.iter().all(is_cheap) || level.is_guarded(ctx, node) {
            return;
        }
        out.push(Diagnostic::new(
            &GUARD_META,
            node.text_range(),
            format!(
                "the arguments of this call are computed even when the level `{}` is off",
                level.name
            ),
        ));
    }
}

// --- How loggers are declared ---------------------------------------------------

/// A logger belongs to its class: `private static final`, under the name
/// every class gives it, and made for that class, so that what it writes
/// says where it comes from. One that is handed to the constructor belongs
/// to the object.
pub(crate) struct ProperLogger;

static PROPER_META: RuleMeta = RuleMeta::new(
    "proper-logger",
    "loggers should be `private static final` and made for the class they are in",
)
.pmd("errorprone", "ProperLogger")
.opt_in()
.options(&[
    OptionSpec {
        name: "logger-class",
        default: OptionDefault::Str(COMMONS_LOG),
        help: "the class of the loggers to check, by qualified name",
    },
    OptionSpec {
        name: "static-logger-name",
        default: OptionDefault::Str("LOG"),
        help: "what a static logger should be called",
    },
    OptionSpec {
        name: "logger-name",
        default: OptionDefault::Str("log"),
        help: "what a logger that is given to the constructor should be called",
    },
]);

/// Whether a constructor of `owner` assigns one of its parameters to the
/// field `name`.
fn is_given_to_constructor(owner: &SyntaxNode, name: &str) -> bool {
    ast::members(owner)
        .iter()
        .filter(|member| member.kind() == CONSTRUCTOR_DECL)
        .any(|constructor| {
            let params: Vec<String> = ast::params(constructor)
                .iter()
                .map(ast::name_text)
                .collect();
            constructor
                .descendants()
                .filter(|node| node.kind() == ASSIGN_EXPR && ast::operator(node) == "=")
                .any(|assign| {
                    let sides: Vec<SyntaxNode> = assign.children().collect();
                    let [target, value] = sides.as_slice() else {
                        return false;
                    };
                    let value = ast::unparenthesized(value);
                    let assigned = ast::tokens(target)
                        .filter(|token| token.kind() == IDENT)
                        .last();
                    assigned.is_some_and(|token| token.text() == name)
                        && value.kind() == NAME_EXPR
                        && params.contains(&ast::name_text(&value))
                })
        })
}

/// Whether a logger is made with the class literal of another class than
/// `owner`: `LogFactory.getLog(Other.class)`.
fn is_made_for_another(initializer: &SyntaxNode, owner: &SyntaxNode) -> bool {
    owner.kind().is_type_decl()
        && initializer
            .descendants()
            .filter(|node| {
                node.kind() == CLASS_LITERAL
                    && node.parent().is_some_and(|list| list.kind() == ARG_LIST)
            })
            .filter_map(|literal| {
                let written = ast::compact(&literal);
                let class = classes::simple_name(written.strip_suffix(".class")?).to_string();
                // `int.class` and `X[].class` are no class to log for.
                let is_class = class.starts_with(char::is_uppercase) && !class.ends_with(']');
                is_class.then_some(class)
            })
            .any(|class| class != ast::name_text(owner))
}

impl Rule for ProperLogger {
    fn meta(&self) -> &'static RuleMeta {
        &PROPER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let (Some(ty), Some(owner)) = (ast::declared_type(node), ast::owner(node)) else {
            return;
        };
        if !names(ctx, &scope::type_text(&ty), ctx.options.str("logger-class")) {
            return;
        }
        let private_final =
            ast::has_modifier(node, PRIVATE_KW) && ast::has_modifier(node, FINAL_KW);
        let is_static = ast::has_modifier(node, STATIC_KW);
        for declarator in node
            .children()
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
        {
            let Some(name) = ast::name(&declarator) else {
                continue;
            };
            let initializer = strings::initializer(&declarator);
            let (expected, is_made) = if is_static {
                (ctx.options.str("static-logger-name"), true)
            } else {
                let given = || is_given_to_constructor(&owner, name.text());
                (
                    ctx.options.str("logger-name"),
                    initializer.is_some() || given(),
                )
            };
            let message = if !private_final {
                "a logger should be `private static final`".to_string()
            } else if name.text() != expected {
                format!("this logger should be called `{expected}`")
            } else if !is_made {
                "a logger that is not static should be a parameter of the constructor".to_string()
            } else if initializer.is_some_and(|value| is_made_for_another(&value, &owner)) {
                format!(
                    "this logger is made for another class than `{}`",
                    ast::name_text(&owner)
                )
            } else {
                continue;
            };
            out.push(Diagnostic::new(&PROPER_META, name.text_range(), message));
        }
    }
}

/// One logger is enough for a class: what separates its messages is their
/// level. A second one is usually left over from a copy.
pub(crate) struct MoreThanOneLogger;

static MORE_META: RuleMeta =
    RuleMeta::new("more-than-one-logger", "a class should have one logger")
        .pmd("errorprone", "MoreThanOneLogger")
        .opt_in();

impl Rule for MoreThanOneLogger {
    fn meta(&self) -> &'static RuleMeta {
        &MORE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL, INTERFACE_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let loggers = ast::members(node)
            .iter()
            .filter(|member| member.kind() == FIELD_DECL)
            .filter_map(ast::declared_type)
            .filter(|ty| {
                let written = scope::type_text(ty);
                [SLF4J_LOGGER, LOG4J2_LOGGER, LOG4J_LOGGER, JUL_LOGGER]
                    .iter()
                    .any(|logger| names(ctx, &written, logger))
            })
            .count();
        if let Some(name) = ast::name(node)
            && loggers > 1
        {
            let start = first_token(node).map_or(name.text_range(), |token| token.text_range());
            out.push(Diagnostic::new(
                &MORE_META,
                start.cover(name.text_range()),
                format!("`{}` has {loggers} loggers; one is enough", name.text()),
            ));
        }
    }
}

// --- Placeholders and arguments ---------------------------------------------------

/// A placeholder without an argument is printed as it is, and an argument
/// without a placeholder is not printed at all. Only an exception at the
/// end needs none: the logger prints its stack trace.
pub(crate) struct InvalidLogMessageFormat;

static FORMAT_META: RuleMeta = RuleMeta::new(
    "invalid-log-message-format",
    "log messages should have as many placeholders as arguments",
)
.pmd("errorprone", "InvalidLogMessageFormat")
.opt_in();

/// The text of a string constant: a literal, a `final` variable that is
/// given one, or several of them put together. Escapes stay as they are
/// written.
fn constant_text(expr: &SyntaxNode, depth: usize) -> Option<String> {
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        LITERAL => {
            let token = ast::literal(&expr)?;
            (token.kind() != NULL_KW).then(|| token.text().trim_matches('"').to_string())
        }
        BINARY_EXPR if ast::operator(&expr) == "+" => expr
            .children()
            .map(|part| constant_text(&part, depth))
            .collect(),
        NAME_EXPR | FIELD_ACCESS if depth < 4 => {
            let declarator = strings::variable(&expr)
                .or_else(|| own_constant(&expr))?
                .node;
            let is_final = declarator.kind() == VARIABLE_DECLARATOR
                && ast::has_modifier(&declarator.parent()?, FINAL_KW);
            constant_text(&strings::initializer(&declarator)?, depth + 1).filter(|_| is_final)
        }
        _ => None,
    }
}

/// The text of a log message, as far as the file shows it: a constant, or
/// a local variable that is only ever given one.
fn message_text(expr: &SyntaxNode) -> Option<String> {
    constant_text(expr, 0).or_else(|| {
        let declared = strings::variable(expr)?;
        constant_text(&only_value(&declared.node)?, 0)
    })
}

/// The field `X` that `Main.X` names, where the class around is `Main`.
fn own_constant(expr: &SyntaxNode) -> Option<scope::Declared> {
    let class = ast::compact(&ast::receiver(expr)?);
    let name = ast::tokens(expr)
        .filter(|token| token.kind() == IDENT)
        .last()?;
    let owner = expr
        .ancestors()
        .find(|node| node.kind().is_type_decl() && ast::name_text(node) == class)?;
    scope::field(&owner, name.text())
}

/// The one value a local variable ever has, whether given to it where it
/// is declared or later.
fn only_value(declarator: &SyntaxNode) -> Option<SyntaxNode> {
    if declarator.parent()?.kind() != LOCAL_VAR_DECL {
        return None;
    }
    let mut values: Vec<SyntaxNode> = strings::initializer(declarator).into_iter().collect();
    for usage in usages::uses(&usages::scope_of(declarator)?, declarator) {
        match usages::access(&usage) {
            Access::Read => {}
            Access::Write => values.push(usage.parent()?.children().nth(1)?),
            Access::ReadWrite => return None,
        }
    }
    match values.as_slice() {
        [only] => Some(only.clone()),
        _ => None,
    }
}

/// How many arguments a message asks for: one for each `{}`, and for each
/// `%s` and the like, which a formatter logger has.
fn placeholders(message: &str) -> usize {
    let mut count = message.matches("{}").count();
    let mut rest = message;
    while let Some(at) = rest.find('%') {
        rest = &rest[at + 1..];
        if let Some(after) = rest.strip_prefix('%') {
            rest = after;
            continue;
        }
        let conversion =
            rest.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == '$');
        // `%n` is a line break.
        if conversion.starts_with(|c: char| c.is_ascii_alphabetic() && c != 'n') {
            count += 1;
        }
    }
    count
}

/// Methods that evidently return no exception, whatever they are called on.
const PLAIN_METHODS: [&str; 7] = [
    "getClass",
    "getMessage",
    "getName",
    "hashCode",
    "isEmpty",
    "length",
    "size",
];

/// Whether an argument may be an exception. The class of most arguments is
/// in some other file, so this is only `false` where the file, or the name
/// of the class, says that it is something else.
fn may_be_exception(ctx: &Context<'_>, arg: &SyntaxNode) -> bool {
    let arg = ast::unparenthesized(arg);
    if let Some(ty) = expr_type(&arg).or_else(|| scope::evident_type(&arg)) {
        return is_exception_name(ctx, &scope::bound_of(&arg, &ty).unwrap_or(ty), 0);
    }
    match arg.kind() {
        LITERAL | LAMBDA_EXPR | METHOD_REF | CLASS_LITERAL | BINARY_EXPR => false,
        METHOD_CALL => {
            ast::call(&arg).is_none_or(|(name, _)| !PLAIN_METHODS.contains(&name.text()))
        }
        _ => true,
    }
}

fn is_exception_name(ctx: &Context<'_>, written: &str, depth: usize) -> bool {
    // The parameter of a `catch` of several exceptions: `A|B`.
    let simple = classes::simple_name(written);
    if ["Exception", "Error", "Throwable"]
        .iter()
        .any(|suffix| simple.ends_with(suffix))
    {
        return true;
    }
    depth < 4
        && ctx
            .type_named(simple)
            .and_then(classes::superclass)
            .is_some_and(|parent| is_exception_name(ctx, &parent, depth + 1))
}

/// Whether an argument is a parameter of a `catch` clause, and so an
/// exception whatever its class is called.
fn is_caught(arg: &SyntaxNode) -> bool {
    let arg = ast::unparenthesized(arg);
    arg.kind() == NAME_EXPR
        && scope::resolve(&arg, &ast::name_text(&arg)).is_some_and(|declared| {
            declared
                .node
                .parent()
                .is_some_and(|parent| parent.kind() == CATCH_CLAUSE)
        })
}

impl Rule for InvalidLogMessageFormat {
    fn meta(&self) -> &'static RuleMeta {
        &FORMAT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, list)) = ast::call(node) else {
            return;
        };
        if !matches!(
            name.text(),
            "trace" | "debug" | "info" | "warn" | "error" | "fatal"
        ) {
            return;
        }
        let is_logger = ast::receiver(node)
            .and_then(|receiver| receiver_type(ctx, &receiver))
            .is_some_and(|ty| {
                names(ctx, &ty, LOG4J2_LOGGER)
                    || (name.text() != "fatal" && names(ctx, &ty, SLF4J_LOGGER))
            });
        if !is_logger {
            return;
        }
        let mut args = ast::arguments(&list);
        // The message, which a marker may come before.
        if args.len() > 1
            && message_text(&args[0]).is_none()
            && expr_type(&args[0]).as_deref() != Some("String")
        {
            args.remove(0);
        }
        if args.is_empty() {
            return;
        }
        let Some(message) = message_text(&args.remove(0)) else {
            return;
        };
        let expected = placeholders(&message);
        let mut found = args.len();
        let mut last = args.last();
        if let [only] = args.as_slice() {
            // The arguments as an array.
            let only = ast::unparenthesized(only);
            if let Some(elements) = child_node(&only, ARRAY_INIT) {
                found = elements.children().count();
                last = None;
            } else if expr_type(&only).is_some_and(|ty| ty.ends_with("[]")) {
                return;
            }
        }
        // An exception at the end may have a placeholder, or go without.
        let extra = last.is_some_and(|last| is_caught(last) || may_be_exception(ctx, last));
        if found == expected || (extra && found == expected + 1) {
            return;
        }
        if extra && found > expected {
            found -= 1;
        }
        let plural =
            |count: usize, of: &str| format!("{count} {of}{}", if count == 1 { "" } else { "s" });
        out.push(Diagnostic::new(
            &FORMAT_META,
            node.text_range(),
            format!(
                "the message has {} for {}",
                plural(expected, "placeholder"),
                plural(found, "argument")
            ),
        ));
    }
}

// --- Logging exceptions ----------------------------------------------------------

/// Commons Logging takes any object as the message, so `log.error(e)`
/// compiles, and logs what `e.toString()` returns. The stack trace is only
/// written where the exception is the second argument.
pub(crate) struct UseCorrectExceptionLogging;

static EXCEPTION_META: RuleMeta = RuleMeta::new(
    "use-correct-exception-logging",
    "exceptions should be logged as the second argument, not as the message",
)
.pmd("errorprone", "UseCorrectExceptionLogging")
.opt_in();

impl Rule for UseCorrectExceptionLogging {
    fn meta(&self) -> &'static RuleMeta {
        &EXCEPTION_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, list)) = ast::call(node) else {
            return;
        };
        if !matches!(
            name.text(),
            "trace" | "debug" | "info" | "warn" | "error" | "fatal"
        ) {
            return;
        }
        let args = ast::arguments(&list);
        let [message] = args.as_slice() else {
            return;
        };
        // `log.error(e.getMessage())` says what it wants of the exception.
        if matches!(
            ast::unparenthesized(message).kind(),
            METHOD_CALL | LAMBDA_EXPR | METHOD_REF
        ) {
            return;
        }
        let Some(caught) = message.descendants().find(is_caught) else {
            return;
        };
        let is_logger = ast::receiver(node)
            .and_then(|receiver| receiver_type(ctx, &receiver))
            .is_some_and(|ty| names(ctx, &ty, COMMONS_LOG));
        if is_logger {
            out.push(Diagnostic::new(
                &EXCEPTION_META,
                node.text_range(),
                format!(
                    "pass `{}` as the second argument to log its stack trace",
                    ast::name_text(&caught)
                ),
            ));
        }
    }
}
