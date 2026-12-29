//! Rules about operators, conditions and assignments: expressions that say
//! something other than they seem to, or say it the long way round.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange, child_node, child_token};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, scope, usages};

// --- Shared: the shape of conditions ------------------------------------------

/// The condition of an `if`, `while` or `do` statement, or of `? :`.
fn condition(node: &SyntaxNode) -> Option<SyntaxNode> {
    match node.kind() {
        DO_STMT => node.children().last(),
        _ => node.children().next(),
    }
}

/// The `else` branch of an `if` statement.
fn else_branch(if_stmt: &SyntaxNode) -> Option<SyntaxNode> {
    child_token(if_stmt, ELSE_KW)?;
    if_stmt.children().nth(2)
}

/// `if (…)`, without the branches: where a diagnostic about the condition of
/// an `if` goes.
fn if_head(if_stmt: &SyntaxNode) -> TextRange {
    let end = child_token(if_stmt, R_PAREN)
        .map_or(if_stmt.text_range().end(), |paren| paren.text_range().end());
    TextRange::new(if_stmt.text_range().start(), end)
}

/// The two operands of a binary expression with the operator `operator`.
fn binary(expr: &SyntaxNode, operator: &str) -> Option<(SyntaxNode, SyntaxNode)> {
    if expr.kind() != BINARY_EXPR || ast::operator(expr) != operator {
        return None;
    }
    let mut operands = expr.children();
    Some((operands.next()?, operands.next()?))
}

/// The operands of a chain of `operator`, such as `a && b && c`, in order
/// and without parentheses.
fn chain(expr: &SyntaxNode, operator: &str, out: &mut Vec<SyntaxNode>) {
    let expr = ast::unparenthesized(expr);
    match binary(&expr, operator) {
        Some((left, right)) => {
            chain(&left, operator, out);
            chain(&right, operator, out);
        }
        None => out.push(expr),
    }
}

fn is_null(expr: &SyntaxNode) -> bool {
    ast::is_literal(&ast::unparenthesized(expr), NULL_KW)
}

fn is_boolean_literal(expr: &SyntaxNode) -> bool {
    let expr = ast::unparenthesized(expr);
    ast::is_literal(&expr, TRUE_KW) || ast::is_literal(&expr, FALSE_KW)
}

/// What `expr` compares with `null`, if it is `x == null` or `null == x`
/// (or the same with `operator` being `!=`).
fn null_checked(expr: &SyntaxNode, operator: &str) -> Option<SyntaxNode> {
    let (left, right) = binary(&ast::unparenthesized(expr), operator)?;
    match (is_null(&left), is_null(&right)) {
        (false, true) => Some(ast::unparenthesized(&left)),
        (true, false) => Some(ast::unparenthesized(&right)),
        _ => None,
    }
}

/// Whether `expr` is the simple name `name`.
fn is_name(expr: &SyntaxNode, name: &str) -> bool {
    let expr = ast::unparenthesized(expr);
    expr.kind() == NAME_EXPR && ast::name_text(&expr) == name
}

/// Whether `expr` uses the variable `name` in a way that fails if it is
/// null: calls a method on it, or reads a field or an element of it.
fn dereferences(expr: &SyntaxNode, name: &str) -> bool {
    expr.descendants().any(|node| {
        matches!(node.kind(), METHOD_CALL | FIELD_ACCESS | ARRAY_ACCESS)
            && match node.kind() {
                ARRAY_ACCESS => node.children().next(),
                _ => ast::receiver(&node),
            }
            .is_some_and(|receiver| is_name(&receiver, name))
    })
}

// --- Literals in if conditions --------------------------------------------------

/// A literal in a condition, as in `if (retries == 3)`, is a decision
/// without a name. A constant gives the value a meaning and one place to
/// change it.
pub(crate) struct AvoidLiteralsInIfCondition;

static LITERALS_IN_IF_META: RuleMeta = RuleMeta::new(
    "avoid-literals-in-if-condition",
    "`if` conditions should compare with named constants, not literals",
)
.pmd("errorprone", "AvoidLiteralsInIfCondition")
.opt_in()
.options(&[
    OptionSpec {
        name: "ignore-magic-numbers",
        default: OptionDefault::List(&["-1", "0"]),
        help: "the numbers that may be written into a condition, as they are written",
    },
    OptionSpec {
        name: "ignore-expressions",
        default: OptionDefault::Bool(true),
        help: "look only at literals that are an operand of the condition itself, not at ones deeper in it",
    },
]);

impl AvoidLiteralsInIfCondition {
    /// Reports `expr` if it is a literal that is not ignored. A `-` before
    /// a number is part of the number.
    fn check_literal(expr: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(token) = ast::literal(expr) else {
            return;
        };
        let text = match token.kind() {
            INT_LITERAL | FLOAT_LITERAL => {
                let negated = expr
                    .ancestors()
                    .skip(1)
                    .find(|ancestor| ancestor.kind() != PAREN_EXPR)
                    .is_some_and(|parent| {
                        parent.kind() == PREFIX_EXPR && ast::operator(&parent) == "-"
                    });
                let text = if negated {
                    format!("-{}", token.text())
                } else {
                    token.text().to_string()
                };
                if ctx
                    .options
                    .list("ignore-magic-numbers")
                    .iter()
                    .any(|ignored| ignored.trim() == text)
                {
                    return;
                }
                text
            }
            CHAR_LITERAL | STRING_LITERAL | TEXT_BLOCK => token.text().to_string(),
            _ => return,
        };
        let shown = if text.contains('\n') {
            "a literal".to_string()
        } else {
            format!("the literal `{text}`")
        };
        out.push(Diagnostic::new(
            &LITERALS_IN_IF_META,
            token.text_range(),
            format!("{shown} decides this `if`; give it a name"),
        ));
    }
}

impl Rule for AvoidLiteralsInIfCondition {
    fn meta(&self) -> &'static RuleMeta {
        &LITERALS_IN_IF_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[IF_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(condition) = condition(node) else {
            return;
        };
        if ctx.options.bool("ignore-expressions") {
            // The operands of the condition itself: of its comparison, or
            // what its method is called on. Arguments are a level deeper.
            for operand in ast::unparenthesized(&condition).children() {
                Self::check_literal(&ast::unparenthesized(&operand), ctx, out);
            }
        } else {
            for literal in condition
                .descendants()
                .filter(|inner| inner.kind() == LITERAL)
            {
                Self::check_literal(&literal, ctx, out);
            }
        }
    }
}

// --- Reassigning parameters ---------------------------------------------------

/// A parameter is read as what the caller passed. Assigning to it makes
/// the rest of the method mean something else by the same name; a local
/// variable with a name of its own says what the new value is.
pub(crate) struct AvoidReassigningParameters;

static REASSIGN_PARAM_META: RuleMeta = RuleMeta::new(
    "avoid-reassigning-parameters",
    "parameters of methods and constructors should not be assigned to",
)
.pmd("bestpractices", "AvoidReassigningParameters")
.opt_in();

/// The expression that writes to the variable used at `usage`: the
/// assignment, increment or decrement around it.
fn write_of(usage: &SyntaxNode) -> SyntaxNode {
    usage
        .ancestors()
        .skip(1)
        .find(|node| node.kind() != PAREN_EXPR)
        .unwrap_or_else(|| usage.clone())
}

impl Rule for AvoidReassigningParameters {
    fn meta(&self) -> &'static RuleMeta {
        &REASSIGN_PARAM_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL, CONSTRUCTOR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(body) = ast::body(node) else {
            return;
        };
        for param in ast::params(node) {
            // Only the first assignment is reported.
            let first = usages::uses(&body, &param)
                .into_iter()
                .find(|usage| usages::access(usage).writes());
            if let Some(usage) = first {
                out.push(Diagnostic::new(
                    &REASSIGN_PARAM_META,
                    usage.text_range(),
                    format!(
                        "the parameter `{}` is assigned to; use a local variable instead",
                        ast::name_text(&param)
                    ),
                ));
            }
        }
    }
}

// --- Reassigning caught exceptions --------------------------------------------

/// The parameter of a `catch` is read as the exception that was thrown.
/// Give another exception a variable of its own.
pub(crate) struct AvoidReassigningCatchVariables;

static REASSIGN_CATCH_META: RuleMeta = RuleMeta::new(
    "avoid-reassigning-catch-variables",
    "caught exceptions should not be assigned to",
)
.pmd("bestpractices", "AvoidReassigningCatchVariables")
.opt_in();

impl Rule for AvoidReassigningCatchVariables {
    fn meta(&self) -> &'static RuleMeta {
        &REASSIGN_CATCH_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CATCH_CLAUSE]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let (Some(param), Some(body)) = (child_node(node, PARAM), ast::body(node)) else {
            return;
        };
        for usage in usages::uses(&body, &param) {
            if usages::access(&usage).writes() {
                out.push(Diagnostic::new(
                    &REASSIGN_CATCH_META,
                    usage.text_range(),
                    format!(
                        "the caught exception `{}` is assigned to; use another variable instead",
                        ast::name_text(&param)
                    ),
                ));
            }
        }
    }
}

// --- Assigning null -----------------------------------------------------------

/// Assigning `null` to a variable that already has a value is rarely
/// needed: a variable that goes out of scope frees what it held, and one
/// that stays in scope now has to be checked before every use.
pub(crate) struct NullAssignment;

static NULL_ASSIGNMENT_META: RuleMeta = RuleMeta::new(
    "null-assignment",
    "variables should not be assigned `null` after their declaration",
)
.pmd("errorprone", "NullAssignment")
.opt_in();

/// The `null` literals an assignment may assign: the value itself, or a
/// branch of `? :`.
fn assigned_nulls(value: &SyntaxNode, out: &mut Vec<SyntaxNode>) {
    let value = ast::unparenthesized(value);
    match value.kind() {
        LITERAL if ast::is_literal(&value, NULL_KW) => out.push(value),
        CONDITIONAL_EXPR => {
            for branch in value.children().skip(1) {
                assigned_nulls(&branch, out);
            }
        }
        _ => {}
    }
}

/// Whether `declarator` is declared `final`.
fn is_final(declaration: &SyntaxNode) -> bool {
    match declaration.kind() {
        VARIABLE_DECLARATOR => declaration
            .parent()
            .is_some_and(|decl| ast::has_modifier(&decl, FINAL_KW)),
        _ => ast::has_modifier(declaration, FINAL_KW),
    }
}

/// Whether `earlier` and `later` are in branches of which only one runs:
/// the two branches of an `if` or of `? :`, or two rules of a `switch`.
fn exclusive(earlier: &SyntaxNode, later: &SyntaxNode) -> bool {
    let Some(common) = earlier
        .ancestors()
        .find(|ancestor| ancestor.text_range().contains_range(later.text_range()))
    else {
        return false;
    };
    let branch_of = |node: &SyntaxNode| {
        common
            .children()
            .position(|child| child.text_range().contains_range(node.text_range()))
    };
    match common.kind() {
        IF_STMT | CONDITIONAL_EXPR => {
            matches!((branch_of(earlier), branch_of(later)), (Some(1), Some(2)))
        }
        SWITCH_BLOCK => {
            let rule = |node: &SyntaxNode| {
                common
                    .children()
                    .find(|child| child.text_range().contains_range(node.text_range()))
                    .is_some_and(|child| child.kind() == SWITCH_RULE)
            };
            branch_of(earlier) != branch_of(later) && rule(earlier) && rule(later)
        }
        _ => false,
    }
}

/// Whether the assignment `assign` to the local variable `declaration` is
/// the first thing the variable is given: it is declared without a value,
/// and nothing before the assignment may have given it one.
fn initializes(assign: &SyntaxNode, declaration: &SyntaxNode) -> bool {
    if declaration.kind() != VARIABLE_DECLARATOR
        || child_token(declaration, EQ).is_some()
        || declaration
            .parent()
            .is_none_or(|decl| decl.kind() != LOCAL_VAR_DECL)
    {
        return false;
    }
    let Some(within) = usages::scope_of(declaration) else {
        return false;
    };
    !usages::uses(&within, declaration).iter().any(|usage| {
        usage.text_range().start() < assign.text_range().start()
            && usages::access(usage).writes()
            && !exclusive(usage, assign)
    })
}

impl Rule for NullAssignment {
    fn meta(&self) -> &'static RuleMeta {
        &NULL_ASSIGNMENT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[ASSIGN_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::operator(node) != "=" {
            return;
        }
        let mut sides = node.children();
        let (Some(target), Some(value)) = (sides.next(), sides.next()) else {
            return;
        };
        let mut nulls = Vec::new();
        assigned_nulls(&value, &mut nulls);
        if nulls.is_empty() {
            return;
        }
        let target = ast::unparenthesized(&target);
        let declared = match target.kind() {
            NAME_EXPR => ast::name(&target).and_then(|name| scope::resolve(&target, name.text())),
            FIELD_ACCESS => ast::tokens(&target)
                .filter(|token| token.kind() == IDENT)
                .last()
                .filter(|name| usages::is_this_access(&target, name.text()))
                .and_then(|name| scope::field(&ast::enclosing_type(&target)?, name.text())),
            _ => None,
        };
        // A final variable is assigned once, and has to be; a variable
        // declared without a value has to get its first one somewhere.
        if declared.is_some_and(|declared| {
            is_final(&declared.node) || (!declared.is_field && initializes(node, &declared.node))
        }) {
            return;
        }
        for null in nulls {
            out.push(Diagnostic::new(
                &NULL_ASSIGNMENT_META,
                null.text_range(),
                "`null` is assigned to a variable outside its declaration",
            ));
        }
    }
}

// --- Confusing ternaries --------------------------------------------------------

/// `if (x != y) a(); else b();` makes the reader hold a negation in mind
/// through both branches. `if (x == y) b(); else a();` says the same with
/// the positive case first.
pub(crate) struct ConfusingTernary;

static CONFUSING_TERNARY_META: RuleMeta = RuleMeta::new(
    "confusing-ternary",
    "a condition with an `else` should not be a negation",
)
.pmd("codestyle", "ConfusingTernary")
.opt_in()
.options(&[
    OptionSpec {
        name: "ignore-else-if",
        default: OptionDefault::Bool(false),
        help: "allow a negated condition in a chain of `else if`",
    },
    OptionSpec {
        name: "null-check-branch",
        default: OptionDefault::Str("any"),
        help: "which branch a null check should lead to: `any` allows `x == null` and `x != null`, `then` wants `x == null`, `else` wants `x != null`",
    },
]);

/// How a condition reads.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Polarity {
    Negative,
    Positive,
}

impl ConfusingTernary {
    /// Whether a condition is a negation: `!x`, `x != y`, or several of these
    /// joined by `&&` or `||`. Null checks are judged by `null_branch`.
    fn polarity(expr: &SyntaxNode, null_branch: &str) -> Polarity {
        let expr = ast::unparenthesized(expr);
        let negative = match expr.kind() {
            PREFIX_EXPR => ast::operator(&expr) == "!",
            BINARY_EXPR => {
                let operator = ast::operator(&expr);
                let mut operands = expr.children();
                let (Some(left), Some(right)) = (operands.next(), operands.next()) else {
                    return Polarity::Positive;
                };
                match operator.as_str() {
                    "!=" | "==" if is_null(&left) || is_null(&right) => match null_branch {
                        "then" => operator == "!=",
                        "else" => operator == "==",
                        _ => false,
                    },
                    "!=" => true,
                    "&&" | "||" => {
                        Self::polarity(&left, null_branch) == Polarity::Negative
                            && Self::polarity(&right, null_branch) == Polarity::Negative
                    }
                    _ => false,
                }
            }
            _ => false,
        };
        if negative {
            Polarity::Negative
        } else {
            Polarity::Positive
        }
    }
}

impl Rule for ConfusingTernary {
    fn meta(&self) -> &'static RuleMeta {
        &CONFUSING_TERNARY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let range = match node.kind() {
            IF_STMT => {
                let Some(otherwise) = else_branch(node) else {
                    return;
                };
                // An `if` in a chain of `else if` is one case among several,
                // not one of two.
                let chained = otherwise.kind() == IF_STMT
                    || node.parent().is_some_and(|parent| {
                        parent.kind() == IF_STMT && else_branch(&parent).as_ref() == Some(node)
                    });
                if ctx.options.bool("ignore-else-if") && chained {
                    return;
                }
                if_head(node)
            }
            CONDITIONAL_EXPR => node.text_range(),
            _ => return,
        };
        let null_branch = ctx.options.str("null-check-branch").to_ascii_lowercase();
        let negative = condition(node).is_some_and(|condition| {
            Self::polarity(&condition, &null_branch) == Polarity::Negative
        });
        if negative {
            out.push(Diagnostic::new(
                &CONFUSING_TERNARY_META,
                range,
                "this condition is a negation and has an `else`; test the positive case and swap the branches",
            ));
        }
    }
}

// --- Reassigning loop variables -------------------------------------------------

/// A loop is read by its header: where it starts, when it stops, how it
/// steps. A body that also assigns to the loop variable makes the header a
/// lie, and the loop skip or repeat elements in ways that are easy to miss.
pub(crate) struct AvoidReassigningLoopVariables;

static REASSIGN_LOOP_META: RuleMeta = RuleMeta::new(
    "avoid-reassigning-loop-variables",
    "loop variables should not be assigned to in the loop body",
)
.pmd("bestpractices", "AvoidReassigningLoopVariables")
.opt_in()
.options(&[
    OptionSpec {
        name: "foreach-reassign",
        default: OptionDefault::Str("deny"),
        help: "what a for-each loop may do to its variable: `deny` any assignment, `allow` all, or `firstOnly` to allow one as the first statement of the body",
    },
    OptionSpec {
        name: "for-reassign",
        default: OptionDefault::Str("deny"),
        help: "what a `for` loop may do to its variable outside its update: `deny` any assignment, `allow` all, or `skip` to allow `++`, `--`, `+=` and `-=` under a condition",
    },
]);

/// The parts of a `for` statement in which its variables should be left
/// alone: the condition and the body.
fn for_condition_and_body(for_stmt: &SyntaxNode) -> Vec<SyntaxNode> {
    let semis: Vec<_> = ast::tokens(for_stmt)
        .filter(|token| token.kind() == SEMI)
        .collect();
    let (Some(first), Some(second)) = (semis.first(), semis.get(1)) else {
        return Vec::new();
    };
    let close = child_token(for_stmt, R_PAREN);
    for_stmt
        .children()
        .filter(|child| {
            let start = child.text_range().start();
            (start > first.text_range().start() && start < second.text_range().start())
                || close
                    .as_ref()
                    .is_some_and(|close| start > close.text_range().start())
        })
        .collect()
}

/// The update expressions of a `for` statement.
fn for_updates(for_stmt: &SyntaxNode) -> Vec<SyntaxNode> {
    let second = ast::tokens(for_stmt)
        .filter(|token| token.kind() == SEMI)
        .nth(1);
    let (Some(second), Some(close)) = (second, child_token(for_stmt, R_PAREN)) else {
        return Vec::new();
    };
    for_stmt
        .children()
        .filter(|child| {
            let start = child.text_range().start();
            start > second.text_range().start() && start < close.text_range().start()
        })
        .collect()
}

/// The variables a `for` or for-each statement declares in its header.
fn loop_variables(loop_stmt: &SyntaxNode) -> Vec<SyntaxNode> {
    loop_stmt
        .children()
        .find(|child| child.kind() == LOCAL_VAR_DECL)
        .map(|decl| {
            decl.children()
                .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                .collect()
        })
        .unwrap_or_default()
}

/// Whether `write` (an assignment, `++` or `--`) only runs under some
/// condition of the loop body `body`: it is in what an `if` does when its
/// condition holds, in a `switch`, or in a loop of its own.
fn is_guarded(write: &SyntaxNode, body: &SyntaxNode) -> bool {
    let mut below = write.clone();
    for ancestor in write.ancestors().skip(1) {
        let guarded = match ancestor.kind() {
            IF_STMT => ancestor.children().nth(1).as_ref() == Some(&below),
            SWITCH_STMT | SWITCH_EXPR | WHILE_STMT | DO_STMT | FOR_STMT | FOREACH_STMT => true,
            _ => false,
        };
        if guarded {
            return true;
        }
        if &ancestor == body {
            return false;
        }
        below = ancestor;
    }
    false
}

impl Rule for AvoidReassigningLoopVariables {
    fn meta(&self) -> &'static RuleMeta {
        &REASSIGN_LOOP_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let (mode, parts) = match node.kind() {
            FOR_STMT => {
                let mode = ctx.options.str("for-reassign").to_ascii_lowercase();
                let mut parts = for_condition_and_body(node);
                // With `skip`, only the body is looked at.
                if mode == "skip" && parts.len() > 1 {
                    parts.remove(0);
                }
                (mode, parts)
            }
            FOREACH_STMT => (
                ctx.options
                    .str("foreach-reassign")
                    .to_ascii_lowercase()
                    .replace('-', ""),
                node.children().last().into_iter().collect(),
            ),
            _ => return,
        };
        if mode == "allow" {
            return;
        }
        let body = node.children().last();
        for variable in loop_variables(node) {
            for part in &parts {
                for usage in usages::uses(part, &variable) {
                    if !usages::access(&usage).writes() {
                        continue;
                    }
                    let write = write_of(&usage);
                    let allowed = match mode.as_str() {
                        // The first statement of the body may tidy the value up.
                        "firstonly" => body.as_ref().is_some_and(|body| {
                            body.children()
                                .next()
                                .filter(|first| first.kind() == EXPR_STMT)
                                .and_then(|first| first.children().next())
                                .is_some_and(|first| first == write)
                        }),
                        // A step taken under a condition skips elements on
                        // purpose; a plain assignment is allowed where it
                        // always runs, as PMD allows it.
                        "skip" => {
                            let guarded =
                                body.as_ref().is_some_and(|body| is_guarded(&write, body));
                            match ast::operator(&write).as_str() {
                                "++" | "--" | "+=" | "-=" => guarded,
                                "=" => !guarded,
                                _ => false,
                            }
                        }
                        _ => false,
                    };
                    if !allowed {
                        out.push(Diagnostic::new(
                            &REASSIGN_LOOP_META,
                            write.text_range(),
                            format!(
                                "the loop variable `{}` is assigned to inside the loop",
                                ast::name_text(&variable)
                            ),
                        ));
                    }
                }
            }
        }
    }
}

// --- Adding empty strings -------------------------------------------------------

/// `"" + x` turns `x` into a string by way of a concatenation. `String.valueOf(x)`
/// says what is meant, and does not build a string to throw away.
pub(crate) struct AddEmptyString;

static ADD_EMPTY_STRING_META: RuleMeta = RuleMeta::new(
    "add-empty-string",
    "values should not be turned into strings by adding `\"\"`",
)
.pmd("performance", "AddEmptyString")
.opt_in();

/// Whether `expr` is the literal `""`, or a text block without content.
fn is_empty_string(expr: &SyntaxNode) -> bool {
    let Some(token) = ast::literal(expr) else {
        return false;
    };
    match token.kind() {
        STRING_LITERAL => token.text() == "\"\"",
        TEXT_BLOCK => token
            .text()
            .strip_prefix("\"\"\"")
            .and_then(|rest| rest.strip_suffix("\"\"\""))
            .and_then(|rest| rest.split_once('\n'))
            .is_some_and(|(_, content)| content.trim_matches([' ', '\t', '\r']).is_empty()),
        _ => false,
    }
}

impl Rule for AddEmptyString {
    fn meta(&self) -> &'static RuleMeta {
        &ADD_EMPTY_STRING_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[BINARY_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::operator(node) != "+" {
            return;
        }
        for operand in node.children() {
            let operand = ast::unparenthesized(&operand);
            if is_empty_string(&operand) {
                out.push(Diagnostic::new(
                    &ADD_EMPTY_STRING_META,
                    operand.text_range(),
                    "an empty string is added to make a string; use `String.valueOf` or a `toString` method",
                ));
            }
        }
    }
}

// --- Collapsible if statements --------------------------------------------------

/// An `if` whose whole body is another `if` tests two conditions for one
/// block of code. Joined with `&&` they are one condition and one level of
/// nesting less.
pub(crate) struct CollapsibleIfStatements;

static COLLAPSIBLE_IF_META: RuleMeta = RuleMeta::new(
    "collapsible-if-statements",
    "an `if` that is all another `if` contains should be joined to it with `&&`",
)
.pmd("design", "CollapsibleIfStatements")
.opt_in();

impl Rule for CollapsibleIfStatements {
    fn meta(&self) -> &'static RuleMeta {
        &COLLAPSIBLE_IF_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[IF_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if child_token(node, ELSE_KW).is_some() {
            return;
        }
        let Some(parent) = node.parent() else {
            return;
        };
        // The branch of the outer `if` that this one is all of: itself, or
        // the block it is alone in.
        let (branch, outer) = match parent.kind() {
            IF_STMT => (node.clone(), parent),
            BLOCK if parent.children().count() == 1 => match parent.parent() {
                Some(outer) if outer.kind() == IF_STMT => (parent, outer),
                _ => return,
            },
            _ => return,
        };
        if child_token(&outer, ELSE_KW).is_some() || outer.children().nth(1) != Some(branch) {
            return;
        }
        out.push(Diagnostic::new(
            &COLLAPSIBLE_IF_META,
            if_head(node),
            "this `if` is all the `if` around it contains; join the two conditions with `&&`",
        ));
    }
}

// --- equals(null) -----------------------------------------------------------------

/// `x.equals(null)` is false for every `x` that is not null, and throws for
/// the one that is. `x == null` is the test that was meant.
pub(crate) struct EqualsNull;

static EQUALS_NULL_META: RuleMeta = RuleMeta::new(
    "equals-null",
    "`null` should be tested for with `==`, not `equals`",
)
.pmd("errorprone", "EqualsNull")
.opt_in();

impl Rule for EqualsNull {
    fn meta(&self) -> &'static RuleMeta {
        &EQUALS_NULL_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, args)) = ast::call(node) else {
            return;
        };
        if name.text() == "equals"
            && matches!(ast::arguments(&args).as_slice(), [only] if is_null(only))
        {
            out.push(Diagnostic::new(
                &EQUALS_NULL_META,
                node.text_range(),
                "`equals(null)` is never true; compare with `== null`",
            ));
        }
    }
}

// --- Multiple unary operators -----------------------------------------------------

/// `!!done`, `- -x` and `~-x` are either typing mistakes or puzzles. An
/// expression with one unary operator, or none, says the same.
pub(crate) struct AvoidMultipleUnaryOperators;

static MULTIPLE_UNARY_META: RuleMeta = RuleMeta::new(
    "avoid-multiple-unary-operators",
    "unary operators should not be applied one on top of another",
)
.pmd("errorprone", "AvoidMultipleUnaryOperators")
.opt_in();

fn is_unary(kind: SyntaxKind) -> bool {
    matches!(kind, PREFIX_EXPR | POSTFIX_EXPR)
}

impl Rule for AvoidMultipleUnaryOperators {
    fn meta(&self) -> &'static RuleMeta {
        &MULTIPLE_UNARY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[PREFIX_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let stacked = node
            .children()
            .next()
            .is_some_and(|operand| is_unary(ast::unparenthesized(&operand).kind()));
        // Only the outermost of a stack is reported.
        let inner = node
            .ancestors()
            .skip(1)
            .find(|ancestor| ancestor.kind() != PAREN_EXPR)
            .is_some_and(|ancestor| ancestor.kind() == PREFIX_EXPR);
        if stacked && !inner {
            out.push(Diagnostic::new(
                &MULTIPLE_UNARY_META,
                node.text_range(),
                "several unary operators are applied to one operand; simplify the expression",
            ));
        }
    }
}

// --- Jumbled incrementer ----------------------------------------------------------

/// An inner `for` loop that steps the variable of the loop around it is
/// almost always a typo for its own variable: `i++` where `j++` was meant.
pub(crate) struct JumbledIncrementer;

static JUMBLED_META: RuleMeta = RuleMeta::new(
    "jumbled-incrementer",
    "the update of a `for` loop should not change the variable of an outer loop",
)
.pmd("errorprone", "JumbledIncrementer")
.opt_in();

impl Rule for JumbledIncrementer {
    fn meta(&self) -> &'static RuleMeta {
        &JUMBLED_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FOR_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let updates = for_updates(node);
        // A loop that starts from an expression, `for (i++; …)`, goes on
        // with a variable from outside on purpose.
        let first_semi = ast::tokens(node).find(|token| token.kind() == SEMI);
        let starts_from_expression = node.children().next().is_some_and(|first| {
            first.kind() != LOCAL_VAR_DECL
                && first_semi
                    .as_ref()
                    .is_some_and(|semi| first.text_range().start() < semi.text_range().start())
        });
        if updates.is_empty() || starts_from_expression {
            return;
        }
        let outer_variables: Vec<SyntaxNode> = node
            .ancestors()
            .skip(1)
            .take_while(|ancestor| {
                !matches!(
                    ancestor.kind(),
                    LAMBDA_EXPR | METHOD_DECL | CONSTRUCTOR_DECL | CLASS_BODY
                )
            })
            .filter(|ancestor| ancestor.kind() == FOR_STMT)
            .flat_map(|outer| loop_variables(&outer))
            .collect();
        let jumbled = outer_variables.iter().find(|variable| {
            updates.iter().any(|update| {
                usages::uses(update, variable)
                    .iter()
                    .any(|usage| usages::access(usage).writes())
            })
        });
        if let Some(variable) = jumbled {
            let end = child_token(node, R_PAREN)
                .map_or(node.text_range().end(), |paren| paren.text_range().end());
            out.push(Diagnostic::new(
                &JUMBLED_META,
                TextRange::new(node.text_range().start(), end),
                format!(
                    "this loop's update changes `{}`, the variable of a loop around it",
                    ast::name_text(variable)
                ),
            ));
        }
    }
}

// --- Unnecessary return -----------------------------------------------------------

/// A `return;` that nothing follows does what reaching the end of the
/// method does anyway.
pub(crate) struct UnnecessaryReturn;

static UNNECESSARY_RETURN_META: RuleMeta = RuleMeta::new(
    "unnecessary-return",
    "a `return` at the end of a method that returns nothing should be left out",
)
.pmd("codestyle", "UnnecessaryReturn")
.opt_in();

/// Whether nothing runs after `statement` in its method or lambda: it is
/// the last statement, or the last of a branch of the last statement.
fn ends_body(statement: &SyntaxNode) -> bool {
    let mut current = statement.clone();
    while let Some(parent) = current.parent() {
        match parent.kind() {
            BLOCK => {
                if parent.children().last().as_ref() != Some(&current) {
                    return false;
                }
                if parent.parent().is_some_and(|owner| {
                    matches!(owner.kind(), METHOD_DECL | CONSTRUCTOR_DECL | LAMBDA_EXPR)
                }) {
                    return true;
                }
            }
            // Control goes on after a group of `case x:` unless it is the
            // last: it falls into the next.
            SWITCH_GROUP => {
                let last_group = parent
                    .parent()
                    .and_then(|block| block.children().last())
                    .is_some_and(|last| last == parent);
                if parent.children().last().as_ref() != Some(&current) || !last_group {
                    return false;
                }
            }
            IF_STMT | TRY_STMT | CATCH_CLAUSE | FINALLY_CLAUSE | SYNCHRONIZED_STMT
            | LABELED_STMT | SWITCH_STMT | SWITCH_BLOCK | SWITCH_RULE => {}
            _ => return false,
        }
        current = parent;
    }
    false
}

impl Rule for UnnecessaryReturn {
    fn meta(&self) -> &'static RuleMeta {
        &UNNECESSARY_RETURN_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[RETURN_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if node.children().next().is_none() && ends_body(node) {
            out.push(Diagnostic::new(
                &UNNECESSARY_RETURN_META,
                node.text_range(),
                "nothing follows this `return`; leave it out",
            ));
        }
    }
}

// --- Logic inversion --------------------------------------------------------------

/// `!(a == b)` is `a != b` with a detour. Every comparison has an opposite
/// operator.
pub(crate) struct LogicInversion;

static LOGIC_INVERSION_META: RuleMeta = RuleMeta::new(
    "logic-inversion",
    "a negated comparison should use the opposite operator",
)
.pmd("design", "LogicInversion")
.opt_in();

impl Rule for LogicInversion {
    fn meta(&self) -> &'static RuleMeta {
        &LOGIC_INVERSION_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[PREFIX_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::operator(node) != "!" {
            return;
        }
        let Some(operand) = node
            .children()
            .next()
            .map(|operand| ast::unparenthesized(&operand))
        else {
            return;
        };
        if operand.kind() != BINARY_EXPR {
            return;
        }
        let opposite = match ast::operator(&operand).as_str() {
            "==" => "!=",
            "!=" => "==",
            "<" => ">=",
            ">" => "<=",
            "<=" => ">",
            ">=" => "<",
            _ => return,
        };
        out.push(Diagnostic::new(
            &LOGIC_INVERSION_META,
            node.text_range(),
            format!("use `{opposite}` instead of negating the comparison"),
        ));
    }
}

// --- Simplified ternary -----------------------------------------------------------

/// `c ? true : x` is `c || x`, and `c ? x : false` is `c && x`. A `? :` with
/// a boolean literal for a branch is a logical operator spelt out, and one
/// with a literal for its condition, as in `true ? a : b`, is one branch.
pub(crate) struct SimplifiedTernary;

static SIMPLIFIED_TERNARY_META: RuleMeta = RuleMeta::new(
    "simplified-ternary",
    "`? :` with a boolean literal for a branch should be `&&` or `||`",
)
.pmd("design", "SimplifiedTernary")
.opt_in();

impl Rule for SimplifiedTernary {
    fn meta(&self) -> &'static RuleMeta {
        &SIMPLIFIED_TERNARY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CONDITIONAL_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let mut children = node.children();
        let literal_condition = children.next().is_some_and(|condition| {
            ast::is_literal(&condition, TRUE_KW) || ast::is_literal(&condition, FALSE_KW)
        });
        let branches: Vec<SyntaxNode> = children.collect();
        // With `null` for the other branch the result has three values,
        // which `&&` and `||` cannot give.
        if (literal_condition || branches.iter().any(is_boolean_literal))
            && !branches.iter().any(is_null)
        {
            out.push(Diagnostic::new(
                &SIMPLIFIED_TERNARY_META,
                node.text_range(),
                if literal_condition {
                    "the condition of this `? :` is a boolean literal; keep only the branch it picks"
                } else {
                    "a branch of this `? :` is a boolean literal; write it with `&&` or `||`"
                },
            ));
        }
    }
}

// --- Null check next to instanceof ------------------------------------------------

/// `x != null && x instanceof T` checks for null twice: `instanceof` is
/// false for `null` already.
pub(crate) struct SimplifyConditional;

static SIMPLIFY_CONDITIONAL_META: RuleMeta = RuleMeta::new(
    "simplify-conditional",
    "a null check next to an `instanceof` of the same value should be left out",
)
.pmd("design", "SimplifyConditional")
.opt_in();

/// What `expr` tests with `instanceof`, as text. With `negated`, `expr` has
/// to be `!(x instanceof T)`.
fn instanceof_operand(expr: &SyntaxNode, negated: bool) -> Option<String> {
    let mut expr = ast::unparenthesized(expr);
    if negated {
        if expr.kind() != PREFIX_EXPR || ast::operator(&expr) != "!" {
            return None;
        }
        expr = ast::unparenthesized(&expr.children().next()?);
    }
    (expr.kind() == INSTANCEOF_EXPR)
        .then(|| expr.children().next())
        .flatten()
        .map(|operand| ast::compact(&ast::unparenthesized(&operand)))
}

impl Rule for SimplifyConditional {
    fn meta(&self) -> &'static RuleMeta {
        &SIMPLIFY_CONDITIONAL_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[BINARY_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let operator = ast::operator(node);
        // `x != null && x instanceof T`, or `x == null || !(x instanceof T)`.
        let (null_operator, negated) = match operator.as_str() {
            "&&" => ("!=", false),
            "||" => ("==", true),
            _ => return,
        };
        // A chain is looked at once, from its top.
        let in_chain = node
            .ancestors()
            .skip(1)
            .find(|ancestor| ancestor.kind() != PAREN_EXPR)
            .is_some_and(|ancestor| binary(&ancestor, &operator).is_some());
        if in_chain {
            return;
        }
        let mut operands = Vec::new();
        chain(node, &operator, &mut operands);
        let tested: Vec<String> = operands
            .iter()
            .filter_map(|operand| instanceof_operand(operand, negated))
            .collect();
        for operand in &operands {
            let redundant = null_checked(operand, null_operator)
                .is_some_and(|checked| tested.contains(&ast::compact(&checked)));
            if redundant {
                out.push(Diagnostic::new(
                    &SIMPLIFY_CONDITIONAL_META,
                    operand.text_range(),
                    "`instanceof` is false for `null`; this null check adds nothing",
                ));
                return;
            }
        }
    }
}

// --- Unconditional if -------------------------------------------------------------

/// `if (true)` always runs and `if (false)` never does. Either the `if` or
/// its body should go.
pub(crate) struct UnconditionalIfStatement;

static UNCONDITIONAL_IF_META: RuleMeta = RuleMeta::new(
    "unconditional-if-statement",
    "`if` conditions should not be `true` or `false`",
)
.pmd("errorprone", "UnconditionalIfStatement")
.opt_in();

impl Rule for UnconditionalIfStatement {
    fn meta(&self) -> &'static RuleMeta {
        &UNCONDITIONAL_IF_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[IF_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(mut condition) = condition(node).map(|condition| ast::unparenthesized(&condition))
        else {
            return;
        };
        while condition.kind() == PREFIX_EXPR && ast::operator(&condition) == "!" {
            match condition.children().next() {
                Some(operand) => condition = ast::unparenthesized(&operand),
                None => return,
            }
        }
        if is_boolean_literal(&condition) {
            out.push(Diagnostic::new(
                &UNCONDITIONAL_IF_META,
                if_head(node),
                "this condition is always the same; remove the `if` or its body",
            ));
        }
    }
}

// --- Broken and misplaced null checks ---------------------------------------------

/// `s != null || s.isEmpty()` calls a method on `s` exactly when `s` is
/// null. The check has `||` where `&&` was meant, or the other way round.
pub(crate) struct BrokenNullCheck;

static BROKEN_NULL_CHECK_META: RuleMeta = RuleMeta::new(
    "broken-null-check",
    "a null check should not lead to a use of the value when it is null",
)
.pmd("errorprone", "BrokenNullCheck")
.opt_in();

/// The name of the variable `expr` checks for null with `operator`.
fn null_checked_name(expr: &SyntaxNode, operator: &str) -> Option<String> {
    null_checked(expr, operator)
        .filter(|checked| checked.kind() == NAME_EXPR)
        .map(|checked| ast::name_text(&checked))
}

/// Whether a `&&` or `||` expression is the top of its chain.
fn is_chain_top(node: &SyntaxNode, operator: &str) -> bool {
    !node
        .ancestors()
        .skip(1)
        .find(|ancestor| ancestor.kind() != PAREN_EXPR)
        .is_some_and(|ancestor| binary(&ancestor, operator).is_some())
}

impl Rule for BrokenNullCheck {
    fn meta(&self) -> &'static RuleMeta {
        &BROKEN_NULL_CHECK_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[BINARY_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let operator = ast::operator(node);
        // `x != null || x.m()` and `x == null && x.m()` both reach `x.m()`
        // with `x` null.
        let null_operator = match operator.as_str() {
            "||" => "!=",
            "&&" => "==",
            _ => return,
        };
        if !is_chain_top(node, &operator) {
            return;
        }
        let mut operands = Vec::new();
        chain(node, &operator, &mut operands);
        for (index, operand) in operands.iter().enumerate() {
            let Some(name) = null_checked_name(operand, null_operator) else {
                continue;
            };
            if operands[index + 1..]
                .iter()
                .any(|later| dereferences(later, &name))
            {
                out.push(Diagnostic::new(
                    &BROKEN_NULL_CHECK_META,
                    node.text_range(),
                    format!(
                        "`{name}` is used here exactly when it is null; `{operator}` should be `{}`",
                        if operator == "||" { "&&" } else { "||" }
                    ),
                ));
                return;
            }
        }
    }
}

/// `a.equals(b) && a != null` checks `a` for null after using it. If `a`
/// can be null the check comes too late; if it cannot, the check is noise.
pub(crate) struct MisplacedNullCheck;

static MISPLACED_NULL_CHECK_META: RuleMeta = RuleMeta::new(
    "misplaced-null-check",
    "a value should be checked for null before it is used, not after",
)
.pmd("errorprone", "MisplacedNullCheck")
.opt_in();

impl Rule for MisplacedNullCheck {
    fn meta(&self) -> &'static RuleMeta {
        &MISPLACED_NULL_CHECK_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[BINARY_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let operator = ast::operator(node);
        let null_operator = match operator.as_str() {
            "&&" => "!=",
            "||" => "==",
            _ => return,
        };
        if !is_chain_top(node, &operator) {
            return;
        }
        let mut operands = Vec::new();
        chain(node, &operator, &mut operands);
        for (index, operand) in operands.iter().enumerate() {
            let Some(name) = null_checked_name(operand, null_operator) else {
                continue;
            };
            if operands[..index]
                .iter()
                .any(|earlier| dereferences(earlier, &name))
            {
                out.push(Diagnostic::new(
                    &MISPLACED_NULL_CHECK_META,
                    operand.text_range(),
                    format!("`{name}` is checked for null after it has been used; check it first"),
                ));
                return;
            }
        }
    }
}

// --- Idempotent operations --------------------------------------------------------

/// `x = x` does nothing. It is usually a constructor or setter that meant
/// `this.x = x` and has a parameter of another name.
pub(crate) struct IdempotentOperations;

static IDEMPOTENT_META: RuleMeta = RuleMeta::new(
    "idempotent-operations",
    "a variable should not be assigned to itself",
)
.pmd("errorprone", "IdempotentOperations")
.opt_in();

/// What a name or field access refers to, so that two ways of writing the
/// same variable compare equal.
#[derive(PartialEq, Eq)]
enum Target {
    Declared(SyntaxNode),
    Written(String),
}

fn target(expr: &SyntaxNode) -> Option<Target> {
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        NAME_EXPR => {
            let name = ast::name(&expr)?;
            Some(match scope::resolve(&expr, name.text()) {
                Some(declared) => Target::Declared(declared.node),
                None => Target::Written(format!("this.{}", name.text())),
            })
        }
        FIELD_ACCESS => {
            let name = ast::tokens(&expr)
                .filter(|token| token.kind() == IDENT)
                .last()?;
            if usages::is_this_access(&expr, name.text()) {
                let field =
                    ast::enclosing_type(&expr).and_then(|owner| scope::field(&owner, name.text()));
                return Some(match field {
                    Some(declared) => Target::Declared(declared.node),
                    None => Target::Written(ast::compact(&expr)),
                });
            }
            Some(Target::Written(ast::compact(&expr)))
        }
        _ => None,
    }
}

impl Rule for IdempotentOperations {
    fn meta(&self) -> &'static RuleMeta {
        &IDEMPOTENT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[ASSIGN_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::operator(node) != "=" {
            return;
        }
        let mut sides = node.children();
        let (Some(left), Some(right)) = (sides.next(), sides.next()) else {
            return;
        };
        if let (Some(left), Some(right)) = (target(&left), target(&right))
            && left == right
        {
            out.push(Diagnostic::new(
                &IDEMPOTENT_META,
                node.text_range(),
                "this assigns a variable to itself, which does nothing",
            ));
        }
    }
}

// --- Returning null for a collection ----------------------------------------------

/// A method that returns `null` for "no elements" makes every caller check
/// for it, and the one that forgets fails far from the cause. An empty
/// collection or array needs no check.
///
/// PMD does not count a method declared as `int values()[]` as returning
/// an array; this rule does.
pub(crate) struct ReturnEmptyCollectionRatherThanNull;

static RETURN_EMPTY_META: RuleMeta = RuleMeta::new(
    "return-empty-collection-rather-than-null",
    "methods that return a collection or an array should not return `null`",
)
.pmd("errorprone", "ReturnEmptyCollectionRatherThanNull")
.opt_in();

/// The collection and map types of the JDK.
const COLLECTIONS: &[&str] = &[
    "java.util.AbstractCollection",
    "java.util.AbstractList",
    "java.util.AbstractMap",
    "java.util.AbstractQueue",
    "java.util.AbstractSequentialList",
    "java.util.AbstractSet",
    "java.util.ArrayDeque",
    "java.util.ArrayList",
    "java.util.Collection",
    "java.util.Deque",
    "java.util.EnumMap",
    "java.util.EnumSet",
    "java.util.HashMap",
    "java.util.HashSet",
    "java.util.Hashtable",
    "java.util.IdentityHashMap",
    "java.util.LinkedHashMap",
    "java.util.LinkedHashSet",
    "java.util.LinkedList",
    "java.util.List",
    "java.util.Map",
    "java.util.NavigableMap",
    "java.util.NavigableSet",
    "java.util.PriorityQueue",
    "java.util.Properties",
    "java.util.Queue",
    "java.util.SequencedCollection",
    "java.util.SequencedMap",
    "java.util.SequencedSet",
    "java.util.Set",
    "java.util.SortedMap",
    "java.util.SortedSet",
    "java.util.Stack",
    "java.util.TreeMap",
    "java.util.TreeSet",
    "java.util.Vector",
    "java.util.WeakHashMap",
    "java.util.concurrent.ArrayBlockingQueue",
    "java.util.concurrent.BlockingDeque",
    "java.util.concurrent.BlockingQueue",
    "java.util.concurrent.ConcurrentHashMap",
    "java.util.concurrent.ConcurrentLinkedDeque",
    "java.util.concurrent.ConcurrentLinkedQueue",
    "java.util.concurrent.ConcurrentMap",
    "java.util.concurrent.ConcurrentNavigableMap",
    "java.util.concurrent.ConcurrentSkipListMap",
    "java.util.concurrent.ConcurrentSkipListSet",
    "java.util.concurrent.CopyOnWriteArrayList",
    "java.util.concurrent.CopyOnWriteArraySet",
    "java.util.concurrent.DelayQueue",
    "java.util.concurrent.LinkedBlockingDeque",
    "java.util.concurrent.LinkedBlockingQueue",
    "java.util.concurrent.LinkedTransferQueue",
    "java.util.concurrent.PriorityBlockingQueue",
    "java.util.concurrent.SynchronousQueue",
    "java.util.concurrent.TransferQueue",
];

/// Whether an expression may be `null` as written: the literal, or `? :`
/// with it for a branch.
fn may_be_null(value: &SyntaxNode) -> bool {
    let mut nulls = Vec::new();
    assigned_nulls(value, &mut nulls);
    !nulls.is_empty()
}

/// The value an assignment `variable = value` gives, if `usage` is its
/// target.
fn assigned_value(usage: &SyntaxNode) -> Option<SyntaxNode> {
    let assign = write_of(usage);
    (assign.kind() == ASSIGN_EXPR && ast::operator(&assign) == "=")
        .then(|| assign.children().nth(1))
        .flatten()
}

/// Whether `statement` gives the local variable `variable` a value on
/// every way through it.
fn definitely_assigns(statement: &SyntaxNode, variable: &SyntaxNode) -> bool {
    match statement.kind() {
        EXPR_STMT => statement.children().next().is_some_and(|expr| {
            expr.kind() == ASSIGN_EXPR
                && ast::operator(&expr) == "="
                && expr.children().next().is_some_and(|target| {
                    let target = ast::unparenthesized(&target);
                    target.kind() == NAME_EXPR
                        && scope::resolve(&target, &ast::name_text(&target))
                            .is_some_and(|declared| declared.node == *variable)
                })
        }),
        BLOCK => statement
            .children()
            .any(|inner| definitely_assigns(&inner, variable)),
        IF_STMT => {
            let mut branches = statement.children().skip(1);
            match (branches.next(), else_branch(statement)) {
                (Some(then), Some(otherwise)) => {
                    definitely_assigns(&then, variable) && definitely_assigns(&otherwise, variable)
                }
                _ => false,
            }
        }
        SYNCHRONIZED_STMT | LABELED_STMT => statement
            .children()
            .last()
            .is_some_and(|body| definitely_assigns(&body, variable)),
        _ => false,
    }
}

/// Whether the local variable returned by `returned` (a name in a `return`
/// statement) may still hold a `null` it was given: by its declaration or
/// by an assignment that nothing certain to run afterwards overwrites.
fn may_hold_null(returned: &SyntaxNode, statement: &SyntaxNode) -> bool {
    let Some(declared) = scope::resolve(returned, &ast::name_text(returned)) else {
        return false;
    };
    let variable = declared.node;
    if declared.is_field
        || variable.kind() != VARIABLE_DECLARATOR
        || variable
            .parent()
            .is_none_or(|decl| decl.kind() != LOCAL_VAR_DECL)
    {
        return false;
    }
    let Some(within) = usages::scope_of(&variable) else {
        return false;
    };
    // Where the variable is given `null`: each such place, by its end.
    let mut nulls = Vec::new();
    if child_token(&variable, EQ).is_some()
        && variable
            .children()
            .last()
            .is_some_and(|value| may_be_null(&value))
    {
        nulls.push(variable.text_range().end());
    }
    for usage in usages::uses(&within, &variable) {
        if usage.text_range().start() < statement.text_range().start()
            && assigned_value(&usage).is_some_and(|value| may_be_null(&value))
        {
            nulls.push(write_of(&usage).text_range().end());
        }
    }
    // What is certain to run between there and the `return`: the statements
    // before it in the blocks around it.
    let between: Vec<SyntaxNode> = statement
        .ancestors()
        .take_while(|ancestor| *ancestor != within)
        .flat_map(|inner| {
            let start = inner.text_range().start();
            inner
                .parent()
                .into_iter()
                .flat_map(|parent| parent.children().collect::<Vec<_>>())
                .filter(move |sibling| sibling.text_range().end() <= start)
        })
        .collect();
    nulls.into_iter().any(|null_end| {
        !between.iter().any(|sibling| {
            sibling.text_range().start() >= null_end && definitely_assigns(sibling, &variable)
        })
    })
}

impl Rule for ReturnEmptyCollectionRatherThanNull {
    fn meta(&self) -> &'static RuleMeta {
        &RETURN_EMPTY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[RETURN_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(value) = node
            .children()
            .next()
            .map(|value| ast::unparenthesized(&value))
        else {
            return;
        };
        if !may_be_null(&value) && !(value.kind() == NAME_EXPR && may_hold_null(&value, node)) {
            return;
        }
        // The method the `return` returns from, if it is not a lambda.
        let Some(method) = node
            .ancestors()
            .find(|ancestor| matches!(ancestor.kind(), METHOD_DECL | LAMBDA_EXPR | CLASS_BODY))
            .filter(|owner| owner.kind() == METHOD_DECL)
        else {
            return;
        };
        let Some(ty) = ast::declared_type(&method) else {
            return;
        };
        // `int values()[]`, which PMD does not take for an array.
        let has_dims = child_token(&method, L_BRACK).is_some();
        // A type variable stands for its bound: `<T extends List<E>> T`.
        let written = (ty.kind() == NAMED_TYPE).then(|| {
            let written = scope::type_text(&ty);
            scope::bound_of(&method, &written).unwrap_or(written)
        });
        let collection = ty.kind() == ARRAY_TYPE
            || has_dims
            || written.is_some_and(|written| {
                COLLECTIONS
                    .iter()
                    .any(|qualified| classes::refers_to(ctx.root, &written, qualified))
            });
        if collection {
            out.push(Diagnostic::new(
                &RETURN_EMPTY_META,
                node.text_range(),
                "`null` is returned where a collection or an array is expected; return an empty one",
            ));
        }
    }
}
