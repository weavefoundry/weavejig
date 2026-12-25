//! Rules about loops, switches and the shape of statements.

use weavejig_syntax::{
    NodeOrToken, SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, child_node,
    child_token, first_token,
};

use super::jdk_usage::names_class;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta, ast, classes, scope, usages};

// --- Shapes -----------------------------------------------------------------

/// The parts of a `for (init; condition; update) body` statement.
pub(super) struct ForParts {
    init: Vec<SyntaxNode>,
    pub(super) condition: Option<SyntaxNode>,
    update: Vec<SyntaxNode>,
    body: Option<SyntaxNode>,
}

pub(super) fn for_parts(node: &SyntaxNode) -> ForParts {
    let mut parts = ForParts {
        init: Vec::new(),
        condition: None,
        update: Vec::new(),
        body: None,
    };
    let mut section = 0;
    for element in node.children_with_tokens() {
        match element {
            NodeOrToken::Token(token) => match token.kind() {
                SEMI if section < 2 => section += 1,
                R_PAREN => section = 3,
                _ => {}
            },
            NodeOrToken::Node(child) => match section {
                0 => parts.init.push(child),
                1 => parts.condition = Some(child),
                2 => parts.update.push(child),
                _ => parts.body = Some(child),
            },
        }
    }
    parts
}

fn is_loop(kind: SyntaxKind) -> bool {
    matches!(kind, FOR_STMT | FOREACH_STMT | WHILE_STMT | DO_STMT)
}

/// The body of a loop: the statement that is repeated.
fn loop_body(node: &SyntaxNode) -> Option<SyntaxNode> {
    match node.kind() {
        DO_STMT => node.children().next(),
        FOR_STMT | FOREACH_STMT | WHILE_STMT => {
            let close = child_token(node, R_PAREN)?;
            node.children()
                .find(|child| child.text_range().start() >= close.text_range().end())
        }
        _ => None,
    }
}

/// The condition of a `while` or `do` loop.
pub(super) fn loop_condition(node: &SyntaxNode) -> Option<SyntaxNode> {
    match node.kind() {
        WHILE_STMT => node.children().next(),
        DO_STMT => node.children().nth(1),
        _ => None,
    }
}

/// The range of the first token of a node: where a diagnostic about a
/// whole statement is reported.
fn head(node: &SyntaxNode) -> TextRange {
    first_token(node).map_or(node.text_range(), |token| token.text_range())
}

/// The token that names the variable an expression is: `i` for `i` and
/// `(i)`.
fn variable(expr: &SyntaxNode) -> Option<SyntaxToken> {
    let expr = ast::unparenthesized(expr);
    (expr.kind() == NAME_EXPR)
        .then(|| ast::name(&expr))
        .flatten()
}

fn is_variable(expr: &SyntaxNode, name: &str) -> bool {
    variable(expr).is_some_and(|token| token.text() == name)
}

/// Whether an expression is the integer literal `value`.
fn is_int(expr: &SyntaxNode, value: &str) -> bool {
    ast::literal(&ast::unparenthesized(expr))
        .is_some_and(|token| token.kind() == INT_LITERAL && token.text() == value)
}

/// The two operands of a binary expression.
fn operands(expr: &SyntaxNode) -> Option<(SyntaxNode, SyntaxNode)> {
    let mut children = expr.children();
    Some((children.next()?, children.next()?))
}

/// Whether an expression adds one to the variable `name`: `i++`, `++i` or
/// `i += 1`.
fn increments(expr: &SyntaxNode, name: &str) -> bool {
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        PREFIX_EXPR | POSTFIX_EXPR => {
            ast::operator(&expr) == "++"
                && expr
                    .children()
                    .next()
                    .is_some_and(|operand| is_variable(&operand, name))
        }
        ASSIGN_EXPR => {
            ast::operator(&expr) == "+="
                && operands(&expr).is_some_and(|(target, value)| {
                    is_variable(&target, name) && is_int(&value, "1")
                })
        }
        _ => false,
    }
}

// --- ForLoopVariableCount ---------------------------------------------------

/// A `for` loop that steps several variables at once is hard to read: which
/// of them decides when the loop ends? One control variable is the form
/// every reader knows.
pub(crate) struct ForLoopVariableCount;

static FOR_LOOP_VARIABLE_COUNT_META: RuleMeta = RuleMeta::new(
    "for-loop-variable-count",
    "a `for` loop should not declare more than one control variable",
)
.pmd("bestpractices", "ForLoopVariableCount")
.opt_in()
.options(&[OptionSpec {
    name: "maximum-variables",
    default: OptionDefault::Int(1),
    help: "the most variables a `for` loop may declare",
}]);

impl Rule for ForLoopVariableCount {
    fn meta(&self) -> &'static RuleMeta {
        &FOR_LOOP_VARIABLE_COUNT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FOR_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let declared = for_parts(node)
            .init
            .iter()
            .filter(|init| init.kind() == LOCAL_VAR_DECL)
            .map(|decl| {
                decl.children()
                    .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                    .count()
            })
            .sum::<usize>();
        let maximum = ctx.options.int("maximum-variables");
        if declared as i64 > maximum {
            out.push(Diagnostic::new(
                &FOR_LOOP_VARIABLE_COUNT_META,
                head(node),
                format!(
                    "this `for` loop declares {declared} variables; at most {maximum} is allowed"
                ),
            ));
        }
    }
}

// --- ForLoopCanBeForeach ----------------------------------------------------

/// A loop that counts through every index of an array or list only to read
/// the element there says less plainly what `for (T element : elements)`
/// says, and leaves room for an off-by-one.
pub(crate) struct ForLoopCanBeForeach;

static FOR_LOOP_CAN_BE_FOREACH_META: RuleMeta = RuleMeta::new(
    "for-loop-can-be-foreach",
    "a `for` loop that only reads each element should be a for-each loop",
)
.pmd("bestpractices", "ForLoopCanBeForeach")
.opt_in();

/// What an indexed loop goes through, read off its condition.
struct Indexed {
    /// The array or list, as compact text: `a`, `this.names`.
    collection: String,
    is_array: bool,
}

/// Whether an expression is a variable or a field: `a`, `this.a`, `a.b`.
fn is_plain_path(expr: &SyntaxNode) -> bool {
    match expr.kind() {
        NAME_EXPR | THIS_EXPR => expr.children().next().is_none(),
        FIELD_ACCESS => ast::receiver(expr).is_some_and(|receiver| is_plain_path(&receiver)),
        _ => false,
    }
}

/// The lists of `java.util`, and Guava's: the types whose `get(i)` a
/// for-each loop can stand in for. Other types with `size()` and
/// `get(int)` need not be iterable.
const LISTS: [&str; 9] = [
    "com.google.common.collect.ImmutableList",
    "java.util.List",
    "java.util.ArrayList",
    "java.util.LinkedList",
    "java.util.Vector",
    "java.util.Stack",
    "java.util.AbstractList",
    "java.util.AbstractSequentialList",
    "java.util.concurrent.CopyOnWriteArrayList",
];

/// Whether a variable or field is declared, in this file, as a list.
fn is_list(expr: &SyntaxNode) -> bool {
    let Some(ty) = scope::evident_type(expr) else {
        return false;
    };
    let root = expr.ancestors().last().unwrap_or_else(|| expr.clone());
    LISTS.iter().any(|list| names_class(&root, &ty, list))
}

/// `x.length` or `x.size()`, for a variable or field `x`.
fn size_of(expr: &SyntaxNode) -> Option<Indexed> {
    let expr = ast::unparenthesized(expr);
    let receiver = ast::receiver(&expr)?;
    if !is_plain_path(&receiver) || receiver.kind() == THIS_EXPR {
        return None;
    }
    let is_array = match expr.kind() {
        FIELD_ACCESS => {
            let field = ast::tokens(&expr)
                .filter(|token| token.kind() == IDENT)
                .last()?;
            if field.text() != "length" {
                return None;
            }
            true
        }
        METHOD_CALL => {
            let (name, arguments) = ast::call(&expr)?;
            if name.text() != "size"
                || !ast::arguments(&arguments).is_empty()
                || !is_list(&receiver)
            {
                return None;
            }
            false
        }
        _ => return None,
    };
    Some(Indexed {
        collection: ast::compact(&receiver),
        is_array,
    })
}

/// The collection an index loop runs to the end of: `i < x.length`,
/// `i < x.size()`, or `i <= x.length - 1`.
fn bound(condition: &SyntaxNode, index: &str) -> Option<Indexed> {
    let condition = ast::unparenthesized(condition);
    if condition.kind() != BINARY_EXPR {
        return None;
    }
    let (left, right) = operands(&condition)?;
    if !is_variable(&left, index) {
        return None;
    }
    match ast::operator(&condition).as_str() {
        "<" => size_of(&right),
        "<=" => {
            let right = ast::unparenthesized(&right);
            if right.kind() != BINARY_EXPR || ast::operator(&right) != "-" {
                return None;
            }
            let (size, one) = operands(&right)?;
            is_int(&one, "1").then(|| size_of(&size)).flatten()
        }
        _ => None,
    }
}

/// Whether every use of the index in the body reads the element at it.
fn only_reads_elements(body: &SyntaxNode, declarator: &SyntaxNode, indexed: &Indexed) -> bool {
    usages::uses(body, declarator).iter().all(|usage| {
        let Some(parent) = usage.parent() else {
            return false;
        };
        if indexed.is_array {
            // `x[i]`, read.
            parent.kind() == ARRAY_ACCESS
                && parent.children().nth(1).as_ref() == Some(usage)
                && parent
                    .children()
                    .next()
                    .is_some_and(|array| ast::compact(&array) == indexed.collection)
                && usages::access(&parent) == usages::Access::Read
        } else {
            // `x.get(i)`.
            parent.kind() == ARG_LIST
                && ast::arguments(&parent).len() == 1
                && parent.parent().is_some_and(|call| {
                    ast::call(&call).is_some_and(|(name, _)| name.text() == "get")
                        && ast::receiver(&call)
                            .is_some_and(|list| ast::compact(&list) == indexed.collection)
                })
        }
    })
}

/// `for (Iterator<T> it = x.iterator(); it.hasNext(); )` whose body takes
/// the next element once and does nothing else with the iterator.
fn is_iterator_loop(parts: &ForParts, declarator: &SyntaxNode, name: &str) -> bool {
    let Some(init) = declarator.children().last() else {
        return false;
    };
    let calls = |expr: &SyntaxNode, method: &str| {
        ast::call(expr).is_some_and(|(called, arguments)| {
            called.text() == method && ast::arguments(&arguments).is_empty()
        })
    };
    if !calls(&init, "iterator") {
        return false;
    }
    let Some(condition) = &parts.condition else {
        return false;
    };
    if !calls(condition, "hasNext")
        || !ast::receiver(condition).is_some_and(|receiver| is_variable(&receiver, name))
    {
        return false;
    }
    let Some(body) = &parts.body else {
        return false;
    };
    let uses = usages::uses(body, declarator);
    uses.len() == 1
        && uses[0].parent().is_some_and(|call| {
            calls(&call, "next") && ast::receiver(&call).as_ref() == Some(&uses[0])
        })
}

impl Rule for ForLoopCanBeForeach {
    fn meta(&self) -> &'static RuleMeta {
        &FOR_LOOP_CAN_BE_FOREACH_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FOR_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let parts = for_parts(node);
        let [init] = parts.init.as_slice() else {
            return;
        };
        if init.kind() != LOCAL_VAR_DECL {
            return;
        }
        let declarators: Vec<SyntaxNode> = init
            .children()
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
            .collect();
        let [declarator] = declarators.as_slice() else {
            return;
        };
        let name = ast::name_text(declarator);
        let replaceable = if is_iterator_loop(&parts, declarator, &name) {
            true
        } else {
            let starts_at_zero = declarator
                .children()
                .last()
                .is_some_and(|start| is_int(&start, "0"));
            let steps_by_one =
                matches!(parts.update.as_slice(), [update] if increments(update, &name));
            starts_at_zero
                && steps_by_one
                && parts
                    .condition
                    .as_ref()
                    .and_then(|condition| bound(condition, &name))
                    .is_some_and(|indexed| {
                        parts
                            .body
                            .as_ref()
                            .is_some_and(|body| only_reads_elements(body, declarator, &indexed))
                    })
        };
        if replaceable {
            out.push(Diagnostic::new(
                &FOR_LOOP_CAN_BE_FOREACH_META,
                head(node),
                "this loop only reads each element in turn; a for-each loop says so directly",
            ));
        }
    }
}

// --- AvoidBranchingStatementAsLastInLoop ------------------------------------

/// A loop whose body always ends in `break`, `continue` or `return` either
/// runs once, which an `if` would say better, or ends each turn with a jump
/// that changes nothing. Both are more often slips than intent.
pub(crate) struct AvoidBranchingStatementAsLastInLoop;

static AVOID_BRANCHING_META: RuleMeta = RuleMeta::new(
    "avoid-branching-statement-as-last-in-loop",
    "a loop body should not end in `break`, `continue` or `return`",
)
.pmd("errorprone", "AvoidBranchingStatementAsLastInLoop")
.opt_in()
.options(&[
    OptionSpec {
        name: "check-break-loop-types",
        default: OptionDefault::List(&["for", "do", "while"]),
        help: "the loops in which a last `break` is reported: `for`, `do`, `while`",
    },
    OptionSpec {
        name: "check-continue-loop-types",
        default: OptionDefault::List(&["for", "do", "while"]),
        help: "the loops in which a last `continue` is reported: `for`, `do`, `while`",
    },
    OptionSpec {
        name: "check-return-loop-types",
        default: OptionDefault::List(&["for", "do", "while"]),
        help: "the loops in which a last `return` is reported: `for`, `do`, `while`",
    },
]);

/// The last statement of a loop body or block.
fn last_statement(body: &SyntaxNode) -> Option<SyntaxNode> {
    if body.kind() == BLOCK {
        ast::statements(body).into_iter().last()
    } else {
        Some(body.clone())
    }
}

impl Rule for AvoidBranchingStatementAsLastInLoop {
    fn meta(&self) -> &'static RuleMeta {
        &AVOID_BRANCHING_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FOR_STMT, FOREACH_STMT, WHILE_STMT, DO_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let loop_type = match node.kind() {
            FOR_STMT | FOREACH_STMT => "for",
            WHILE_STMT => "while",
            DO_STMT => "do",
            _ => return,
        };
        let Some(mut last) = loop_body(node).and_then(|body| last_statement(&body)) else {
            return;
        };
        // A `finally` that ends the body ends it with its own last statement.
        if last.kind() == TRY_STMT
            && let Some(ending) = child_node(&last, FINALLY_CLAUSE)
                .and_then(|finally| child_node(&finally, BLOCK))
                .and_then(|block| last_statement(&block))
        {
            last = ending;
        }
        let (option, word) = match last.kind() {
            BREAK_STMT => ("check-break-loop-types", "break"),
            CONTINUE_STMT => ("check-continue-loop-types", "continue"),
            RETURN_STMT => ("check-return-loop-types", "return"),
            _ => return,
        };
        if ctx
            .options
            .list(option)
            .iter()
            .any(|listed| listed.eq_ignore_ascii_case(loop_type))
        {
            out.push(Diagnostic::new(
                &AVOID_BRANCHING_META,
                last.text_range(),
                format!("`{word}` is the last statement of the loop body"),
            ));
        }
    }
}

// --- Switches ---------------------------------------------------------------

/// The number of labels of a switch: one for each value of each `case`,
/// and one for `default`.
fn label_count(switch: &SyntaxNode) -> usize {
    let Some(block) = child_node(switch, SWITCH_BLOCK) else {
        return 0;
    };
    block
        .children()
        .filter(|branch| matches!(branch.kind(), SWITCH_GROUP | SWITCH_RULE))
        .flat_map(|branch| {
            branch
                .children()
                .filter(|child| child.kind() == CASE_LABEL)
                .collect::<Vec<_>>()
        })
        .map(|label| {
            1 + ast::tokens(&label)
                .filter(|token| token.kind() == COMMA)
                .count()
        })
        .sum()
}

/// Whether a switch names every constant of an enum declared in this file,
/// and has no `default`: such a switch is a table of the enum, however
/// small.
fn covers_enum(switch: &SyntaxNode) -> bool {
    let Some(block) = child_node(switch, SWITCH_BLOCK) else {
        return false;
    };
    let mut constants = Vec::new();
    for label in block
        .children()
        .flat_map(|branch| branch.children().collect::<Vec<_>>())
        .filter(|child| child.kind() == CASE_LABEL)
    {
        if child_token(&label, DEFAULT_KW).is_some() {
            return false;
        }
        for value in label.children() {
            match variable(&value) {
                Some(name) => constants.push(name.text().to_string()),
                None => return false,
            }
        }
    }
    constants.sort();
    let Some(root) = switch.ancestors().last() else {
        return false;
    };
    // Where the file says what is switched on, the enum is that type.
    let selector = switch
        .children()
        .next()
        .filter(|selector| ast::unparenthesized(selector).kind() == NAME_EXPR);
    let enum_name = match &selector {
        Some(selector) => match scope::evident_type(selector) {
            Some(ty) => Some(classes::simple_name(&ty).to_string()),
            None => return false,
        },
        None => None,
    };
    let declared = |declaration: &SyntaxNode| {
        let mut declared: Vec<String> = ast::members(declaration)
            .iter()
            .filter(|member| member.kind() == ENUM_CONSTANT)
            .map(ast::name_text)
            .collect();
        declared.sort();
        declared
    };
    let enums = root.descendants().filter(|node| node.kind() == ENUM_DECL);
    match enum_name {
        Some(name) => enums
            .filter(|node| ast::name_text(node) == name)
            .any(|declaration| declared(&declaration) == constants),
        // Not knowing the enum, every enum here that has these constants
        // has to have no others.
        None => {
            let candidates: Vec<Vec<String>> = enums
                .map(|declaration| declared(&declaration))
                .filter(|names| constants.iter().all(|constant| names.contains(constant)))
                .collect();
            !candidates.is_empty() && candidates.iter().all(|names| *names == constants)
        }
    }
}

/// Whether a switch without `default` has a pattern for a label, as in
/// `case Circle c ->`: the compiler makes such a switch cover every case,
/// of a sealed type most often, and PMD lets it be however small.
fn is_exhaustive_pattern_switch(switch: &SyntaxNode) -> bool {
    let Some(block) = child_node(switch, SWITCH_BLOCK) else {
        return false;
    };
    let labels: Vec<SyntaxNode> = block
        .children()
        .flat_map(|branch| branch.children().collect::<Vec<_>>())
        .filter(|child| child.kind() == CASE_LABEL)
        .collect();
    labels
        .iter()
        .all(|label| child_token(label, DEFAULT_KW).is_none())
        && labels.iter().any(|label| {
            label
                .descendants()
                .any(|node| matches!(node.kind(), TYPE_PATTERN | RECORD_PATTERN))
        })
}

/// A `switch` with one or two branches is an `if` with more ceremony.
///
/// A `switch` that covers every constant of an enum is let be, as PMD lets
/// it be, but only where the enum is declared in the same file: PMD, which
/// can look an enum up on its class path, skips more of them.
pub(crate) struct TooFewBranchesForSwitch;

static TOO_FEW_BRANCHES_META: RuleMeta = RuleMeta::new(
    "too-few-branches-for-switch",
    "a `switch` with very few branches should be an `if`",
)
.pmd("performance", "TooFewBranchesForSwitch")
.opt_in()
.options(&[OptionSpec {
    name: "minimum-number-case-for-a-switch",
    default: OptionDefault::Int(3),
    help: "the fewest labels a `switch` should have",
}]);

impl Rule for TooFewBranchesForSwitch {
    fn meta(&self) -> &'static RuleMeta {
        &TOO_FEW_BRANCHES_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[SWITCH_STMT, SWITCH_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let labels = label_count(node);
        let minimum = ctx.options.int("minimum-number-case-for-a-switch");
        if labels > 0
            && (labels as i64) < minimum
            && !covers_enum(node)
            && !is_exhaustive_pattern_switch(node)
        {
            out.push(Diagnostic::new(
                &TOO_FEW_BRANCHES_META,
                head(node),
                format!("this `switch` has {labels} labels, fewer than {minimum}; an `if` would be plainer"),
            ));
        }
    }
}

/// A `switch` whose branches each hold many statements is doing the work of
/// several methods. Each branch reads better as a call.
pub(crate) struct SwitchDensity;

static SWITCH_DENSITY_META: RuleMeta = RuleMeta::new(
    "switch-density",
    "the branches of a `switch` should not hold many statements each",
)
.pmd("design", "SwitchDensity")
.opt_in()
.options(&[OptionSpec {
    name: "minimum",
    default: OptionDefault::Int(10),
    help: "the number of statements per label from which a `switch` is reported",
}]);

fn is_statement(node: &SyntaxNode) -> bool {
    match node.kind() {
        BLOCK | IF_STMT | FOR_STMT | FOREACH_STMT | WHILE_STMT | DO_STMT | TRY_STMT
        | SWITCH_STMT | SYNCHRONIZED_STMT | RETURN_STMT | THROW_STMT | BREAK_STMT
        | CONTINUE_STMT | YIELD_STMT | ASSERT_STMT | LABELED_STMT | EMPTY_STMT => true,
        // The expression of `case 1 -> expression;` is not a statement.
        EXPR_STMT => node
            .parent()
            .is_none_or(|parent| parent.kind() != SWITCH_RULE),
        LOCAL_VAR_DECL => node
            .parent()
            .is_some_and(|parent| matches!(parent.kind(), BLOCK | SWITCH_GROUP | FOR_STMT)),
        CLASS_DECL | INTERFACE_DECL | ENUM_DECL | RECORD_DECL => node
            .parent()
            .is_some_and(|parent| matches!(parent.kind(), BLOCK | SWITCH_GROUP)),
        _ => false,
    }
}

impl Rule for SwitchDensity {
    fn meta(&self) -> &'static RuleMeta {
        &SWITCH_DENSITY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[SWITCH_STMT, SWITCH_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let labels = label_count(node);
        if labels == 0 {
            return;
        }
        let statements = node.descendants().skip(1).filter(is_statement).count();
        let minimum = ctx.options.int("minimum");
        if statements as i64 >= minimum * labels as i64 {
            out.push(Diagnostic::new(
                &SWITCH_DENSITY_META,
                head(node),
                format!(
                    "this `switch` has {statements} statements under {labels} labels; move the branches into methods"
                ),
            ));
        }
    }
}

// --- AvoidArrayLoops --------------------------------------------------------

/// Copying an array element by element in a loop is what `System.arraycopy`
/// and `Arrays.copyOf` do, faster and in one line.
pub(crate) struct AvoidArrayLoops;

static AVOID_ARRAY_LOOPS_META: RuleMeta = RuleMeta::new(
    "avoid-array-loops",
    "arrays should be copied with `System.arraycopy` or `Arrays.copyOf`, not in a loop",
)
.pmd("performance", "AvoidArrayLoops")
.opt_in();

/// `name[index]`, for a plain variable `name`: the index.
fn element_of_variable(expr: &SyntaxNode) -> Option<SyntaxNode> {
    let expr = ast::unparenthesized(expr);
    if expr.kind() != ARRAY_ACCESS {
        return None;
    }
    let mut children = expr.children();
    let array = children.next()?;
    let index = children.next()?;
    (array.kind() == NAME_EXPR).then_some(index)
}

/// The variables an index is worked out from, sorted. The array in
/// `array.length` is not one of them.
fn variables_in(expr: &SyntaxNode) -> Vec<String> {
    let mut names: Vec<String> = expr
        .descendants()
        .filter(|node| {
            node.kind() == NAME_EXPR
                && node
                    .parent()
                    .is_none_or(|parent| parent.kind() != FIELD_ACCESS)
        })
        .map(|node| ast::name_text(&node))
        .collect();
    names.sort();
    names.dedup();
    names
}

fn steps(expr: &SyntaxNode) -> bool {
    matches!(expr.kind(), PREFIX_EXPR | POSTFIX_EXPR)
        && matches!(ast::operator(expr).as_str(), "++" | "--")
}

/// Whether an assignment copies one array element to another: `b[i] = a[i]`
/// where both indexes are worked out from the same variables.
fn copies_element(assignment: &SyntaxNode, is_for: bool) -> bool {
    if assignment.kind() != ASSIGN_EXPR || ast::operator(assignment) != "=" {
        return false;
    }
    let Some((target, value)) = operands(assignment) else {
        return false;
    };
    let (Some(to), Some(from)) = (element_of_variable(&target), element_of_variable(&value)) else {
        return false;
    };
    let stepped = |index: &SyntaxNode| index.descendants().any(|node| steps(&node));
    if is_for {
        // A counting loop steps its index in its header only.
        if stepped(&to) || stepped(&from) {
            return false;
        }
    } else if steps(&ast::unparenthesized(&to)) && steps(&ast::unparenthesized(&from)) {
        // `b[j++] = a[i++]` walks both arrays in step.
        return true;
    }
    variables_in(&to) == variables_in(&from)
}

impl Rule for AvoidArrayLoops {
    fn meta(&self) -> &'static RuleMeta {
        &AVOID_ARRAY_LOOPS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FOR_STMT, WHILE_STMT, DO_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let is_for = match node.kind() {
            FOR_STMT => true,
            WHILE_STMT | DO_STMT => false,
            _ => return,
        };
        // A counting loop: one that steps something by one each turn.
        if is_for && !for_parts(node).update.iter().any(steps) {
            return;
        }
        let Some(body) = loop_body(node).filter(|body| body.kind() == BLOCK) else {
            return;
        };
        // A loop that may stop early does not copy a whole range.
        if body.descendants().any(|inner| {
            matches!(
                inner.kind(),
                BREAK_STMT | CONTINUE_STMT | RETURN_STMT | THROW_STMT
            )
        }) {
            return;
        }
        let copies = body
            .descendants()
            .filter(|inner| {
                inner.kind() == ASSIGN_EXPR
                    && ast::operator(inner) == "="
                    && operands(inner).is_some_and(|(target, value)| {
                        element_of_variable(&target).is_some()
                            && element_of_variable(&value).is_some()
                    })
            })
            .collect::<Vec<_>>();
        if let [copy] = copies.as_slice()
            && copies_element(copy, is_for)
        {
            out.push(Diagnostic::new(
                &AVOID_ARRAY_LOOPS_META,
                head(node),
                "this loop copies an array one element at a time; use `System.arraycopy` or `Arrays.copyOf`",
            ));
        }
    }
}

// --- LabeledStatement -------------------------------------------------------

/// A label that `break` or `continue` jumps to is a `goto` in all but name:
/// the reader has to find where the jump lands. Jumping out of nested loops
/// is the one use most readers accept, and a method with a `return` does
/// even that more plainly.
pub(crate) struct LabeledStatement;

static LABELED_STATEMENT_META: RuleMeta = RuleMeta::new(
    "labeled-statement",
    "statements should not be labeled for `break` or `continue` to jump to",
)
.pmd("bestpractices", "LabeledStatement")
.opt_in()
.options(&[OptionSpec {
    name: "allow-loops",
    default: OptionDefault::Bool(true),
    help: "allow labels on loops",
}]);

impl Rule for LabeledStatement {
    fn meta(&self) -> &'static RuleMeta {
        &LABELED_STATEMENT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[LABELED_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(label) = ast::name(node) else {
            return;
        };
        let Some(statement) = node.children().next() else {
            return;
        };
        if ctx.options.bool("allow-loops") && is_loop(statement.kind()) {
            return;
        }
        // A label nothing jumps to is another matter: it is unused.
        let used = statement.descendants().any(|inner| {
            matches!(inner.kind(), BREAK_STMT | CONTINUE_STMT)
                && ast::tokens(&inner)
                    .any(|token| token.kind() == IDENT && token.text() == label.text())
        });
        if used {
            out.push(Diagnostic::new(
                &LABELED_STATEMENT_META,
                label.text_range(),
                format!(
                    "the label `{}` makes the flow of control hard to follow",
                    label.text()
                ),
            ));
        }
    }
}

// --- NonCaseLabelInSwitch -----------------------------------------------------

/// Inside a `switch`, a label that is not a `case` looks like one: a
/// misspelled `defualt:` compiles, as the name of the statement after it.
pub(crate) struct NonCaseLabelInSwitch;

static NON_CASE_LABEL_META: RuleMeta = RuleMeta::new(
    "non-case-label-in-switch",
    "a `switch` should not contain labels that are not cases",
)
.pmd("errorprone", "NonCaseLabelInSwitch")
.opt_in();

impl Rule for NonCaseLabelInSwitch {
    fn meta(&self) -> &'static RuleMeta {
        &NON_CASE_LABEL_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[LABELED_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let in_switch = node
            .ancestors()
            .any(|outer| matches!(outer.kind(), SWITCH_STMT | SWITCH_EXPR));
        if in_switch && let Some(label) = ast::name(node) {
            out.push(Diagnostic::new(
                &NON_CASE_LABEL_META,
                label.text_range(),
                format!(
                    "`{}` is a statement label, not a case of the `switch`",
                    label.text()
                ),
            ));
        }
    }
}

// --- UnusedLabel ------------------------------------------------------------

/// A label that nothing jumps to is left over from code that has changed,
/// and makes the reader look for the jump.
pub(crate) struct UnusedLabel;

static UNUSED_LABEL_META: RuleMeta = RuleMeta::new(
    "unused-label",
    "a label should have a `break` or `continue` that jumps to it",
)
.pmd("bestpractices", "UnusedLabel")
.opt_in()
.fixable();

/// Whether `jump` is a `break` or `continue` to the label `name` of the
/// statement `labeled`, which it is in.
fn jumps_to(jump: &SyntaxNode, name: &str, labeled: &SyntaxNode) -> bool {
    matches!(jump.kind(), BREAK_STMT | CONTINUE_STMT)
        && ast::tokens(jump).any(|token| token.kind() == IDENT && token.text() == name)
        && jump
            .ancestors()
            .find(|around| {
                // A jump cannot leave a lambda or a class.
                matches!(around.kind(), LAMBDA_EXPR | CLASS_BODY)
                    || (around.kind() == LABELED_STMT && ast::name_text(around) == name)
            })
            .as_ref()
            == Some(labeled)
}

impl Rule for UnusedLabel {
    fn meta(&self) -> &'static RuleMeta {
        &UNUSED_LABEL_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[LABELED_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let (Some(label), Some(statement)) = (ast::name(node), node.children().next()) else {
            return;
        };
        if node
            .descendants()
            .any(|inner| jumps_to(&inner, label.text(), node))
        {
            return;
        }
        let diagnostic = Diagnostic::new(
            &UNUSED_LABEL_META,
            label.text_range(),
            format!("nothing jumps to the label `{}`", label.text()),
        );
        let between = TextRange::new(node.text_range().start(), statement.text_range().start());
        let has_comment = node
            .children_with_tokens()
            .take_while(|element| element.as_node().is_none())
            .any(|element| element.kind().is_comment());
        out.push(if has_comment {
            diagnostic
        } else {
            diagnostic.with_fix("remove the label", vec![Edit::delete(between)])
        });
    }
}

// --- UnnecessaryBlock -------------------------------------------------------

/// A block inside a block does one thing: it ends the scope of what is
/// declared in it. A block that declares nothing, or that is all its
/// enclosing block holds, only adds braces and indentation.
pub(crate) struct UnnecessaryBlock;

static UNNECESSARY_BLOCK_META: RuleMeta = RuleMeta::new(
    "unnecessary-block",
    "a nested block should be needed for the scope of what it declares",
)
.pmd("codestyle", "UnnecessaryBlock")
.opt_in();

impl Rule for UnnecessaryBlock {
    fn meta(&self) -> &'static RuleMeta {
        &UNNECESSARY_BLOCK_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[BLOCK]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(parent) = node.parent().filter(|parent| parent.kind() == BLOCK) else {
            return;
        };
        let declares = node
            .children()
            .any(|child| child.kind() == LOCAL_VAR_DECL || child.kind().is_type_decl());
        let alone = parent.children().count() == 1;
        if !declares || alone {
            out.push(Diagnostic::new(
                &UNNECESSARY_BLOCK_META,
                head(node),
                if alone {
                    "this block is all its enclosing block holds; one pair of braces is enough"
                } else {
                    "this block declares nothing, so it limits no scope; remove its braces"
                },
            ));
        }
    }
}

// --- WhileLoopWithLiteralBoolean --------------------------------------------

/// `do { } while (true)` hides at its end that it loops forever; `while
/// (true) { }` says so at the start. A loop on `false` never runs, or runs
/// once, and is not a loop at all.
pub(crate) struct WhileLoopWithLiteralBoolean;

static WHILE_LOOP_LITERAL_META: RuleMeta = RuleMeta::new(
    "while-loop-with-literal-boolean",
    "a loop on a constant condition should be `while (true)` or not a loop",
)
.pmd("bestpractices", "WhileLoopWithLiteralBoolean")
.opt_in();

/// The boolean literal an expression is, parentheses aside.
fn boolean_literal(expr: &SyntaxNode) -> Option<bool> {
    match ast::literal(&ast::unparenthesized(expr))?.kind() {
        TRUE_KW => Some(true),
        FALSE_KW => Some(false),
        _ => None,
    }
}

impl Rule for WhileLoopWithLiteralBoolean {
    fn meta(&self) -> &'static RuleMeta {
        &WHILE_LOOP_LITERAL_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[DO_STMT, WHILE_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let is_do = match node.kind() {
            DO_STMT => true,
            WHILE_STMT => false,
            _ => return,
        };
        let Some(condition) = loop_condition(node) else {
            return;
        };
        // In `while`, only `true` is the idiom; in `do`, neither literal is.
        let simplifiable = |literal: bool| is_do || !literal;
        let range = if let Some(literal) = boolean_literal(&condition) {
            simplifiable(literal).then(|| condition.text_range())
        } else {
            let inner = ast::unparenthesized(&condition);
            (inner.kind() == BINARY_EXPR
                && matches!(ast::operator(&inner).as_str(), "|" | "||" | "&" | "&&")
                && inner
                    .children()
                    .any(|operand| boolean_literal(&operand).is_some_and(simplifiable)))
            .then(|| head(node))
        };
        if let Some(range) = range {
            out.push(Diagnostic::new(
                &WHILE_LOOP_LITERAL_META,
                range,
                if is_do {
                    "a `do` loop on a constant condition should be `while (true)` or a plain block"
                } else {
                    "this loop's condition has a constant `false` in it; simplify the condition or remove the loop"
                },
            ));
        }
    }
}

// --- OnlyOneReturn ----------------------------------------------------------

/// A method that leaves in one place can be read to the end without
/// tracking which of several exits was taken. This is the "single exit"
/// style: every `return` but the last one of a method is reported.
pub(crate) struct OnlyOneReturn;

static ONLY_ONE_RETURN_META: RuleMeta = RuleMeta::new(
    "only-one-return",
    "a method should have one `return`, at its end",
)
.pmd("codestyle", "OnlyOneReturn")
.opt_in()
.options(&[
    OptionSpec {
        name: "ignored-method-names",
        default: OptionDefault::List(&["compareTo", "equals"]),
        help: "methods that may return in several places",
    },
    OptionSpec {
        name: "allow-guard-ifs",
        default: OptionDefault::Bool(false),
        help: "allow `if (…) return …;` and `if (…) throw …;` at the start of a method",
    },
]);

/// Whether a statement is `if (condition) return …;` or `if (condition)
/// throw …;`, with or without braces and with no `else`.
fn is_guard(statement: &SyntaxNode) -> bool {
    if statement.kind() != IF_STMT || child_token(statement, ELSE_KW).is_some() {
        return false;
    }
    let Some(then) = statement.children().nth(1) else {
        return false;
    };
    let exit = if then.kind() == BLOCK {
        let mut inner = then.children();
        match (inner.next(), inner.next()) {
            (Some(only), None) => only,
            _ => return false,
        }
    } else {
        then
    };
    matches!(exit.kind(), RETURN_STMT | THROW_STMT)
}

impl Rule for OnlyOneReturn {
    fn meta(&self) -> &'static RuleMeta {
        &ONLY_ONE_RETURN_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let name = ast::name_text(node);
        if ctx.options.list("ignored-method-names").contains(&name) {
            return;
        }
        let Some(body) = ast::body(node) else {
            return;
        };
        let guards: Vec<SyntaxNode> = if ctx.options.bool("allow-guard-ifs") {
            body.children().take_while(is_guard).collect()
        } else {
            Vec::new()
        };
        // The returns of this method: not those of lambdas and classes
        // inside it.
        let mut returns: Vec<SyntaxNode> = body
            .descendants()
            .filter(|inner| inner.kind() == RETURN_STMT)
            .filter(|inner| {
                inner
                    .ancestors()
                    .skip(1)
                    .find(|ancestor| {
                        matches!(ancestor.kind(), LAMBDA_EXPR | METHOD_DECL | CLASS_BODY)
                    })
                    .as_ref()
                    == Some(node)
            })
            .filter(|inner| {
                !guards
                    .iter()
                    .any(|guard| guard.text_range().contains_range(inner.text_range()))
            })
            .collect();
        returns.pop();
        for early in returns {
            out.push(Diagnostic::new(
                &ONLY_ONE_RETURN_META,
                early.text_range(),
                format!(
                    "`{name}` returns here and again further down; a method should have one exit"
                ),
            ));
        }
    }
}

// --- AvoidInstantiatingObjectsInLoops ---------------------------------------

/// An object made on every turn of a loop is work for the allocator and the
/// collector each time. Often the object could be made once, before the
/// loop, and reused. Objects that are kept (put in an array or a
/// collection), thrown or returned, or made just before the loop is left,
/// are not reported.
pub(crate) struct AvoidInstantiatingObjectsInLoops;

static AVOID_INSTANTIATING_META: RuleMeta = RuleMeta::new(
    "avoid-instantiating-objects-in-loops",
    "objects should not be created on every turn of a loop",
)
.pmd("performance", "AvoidInstantiatingObjectsInLoops")
.opt_in();

/// The collection types that the JDK and Guava have: an object passed to
/// one of them is being kept.
const COLLECTIONS: [&str; 52] = [
    "java.util.Collection",
    "java.util.List",
    "java.util.Set",
    "java.util.SortedSet",
    "java.util.NavigableSet",
    "java.util.SequencedCollection",
    "java.util.SequencedSet",
    "java.util.Queue",
    "java.util.Deque",
    "java.util.ArrayList",
    "java.util.LinkedList",
    "java.util.Vector",
    "java.util.Stack",
    "java.util.HashSet",
    "java.util.LinkedHashSet",
    "java.util.TreeSet",
    "java.util.EnumSet",
    "java.util.ArrayDeque",
    "java.util.PriorityQueue",
    "java.util.AbstractCollection",
    "java.util.AbstractList",
    "java.util.AbstractSequentialList",
    "java.util.AbstractSet",
    "java.util.AbstractQueue",
    "java.util.concurrent.BlockingQueue",
    "java.util.concurrent.BlockingDeque",
    "java.util.concurrent.TransferQueue",
    "java.util.concurrent.CopyOnWriteArrayList",
    "java.util.concurrent.CopyOnWriteArraySet",
    "java.util.concurrent.ConcurrentLinkedQueue",
    "java.util.concurrent.ConcurrentLinkedDeque",
    "java.util.concurrent.ConcurrentSkipListSet",
    "java.util.concurrent.LinkedBlockingQueue",
    "java.util.concurrent.LinkedBlockingDeque",
    "java.util.concurrent.ArrayBlockingQueue",
    "java.util.concurrent.PriorityBlockingQueue",
    "java.util.concurrent.DelayQueue",
    "java.util.concurrent.SynchronousQueue",
    "java.util.concurrent.LinkedTransferQueue",
    "com.google.common.collect.ImmutableCollection",
    "com.google.common.collect.ImmutableList",
    "com.google.common.collect.ImmutableSet",
    "com.google.common.collect.ImmutableSortedSet",
    "com.google.common.collect.ImmutableMultiset",
    "com.google.common.collect.ImmutableSortedMultiset",
    "com.google.common.collect.Multiset",
    "com.google.common.collect.SortedMultiset",
    "com.google.common.collect.HashMultiset",
    "com.google.common.collect.LinkedHashMultiset",
    "com.google.common.collect.TreeMultiset",
    "com.google.common.collect.ConcurrentHashMultiset",
    "com.google.common.collect.EvictingQueue",
];

/// The type an expression has as far as this file says: of a variable or
/// field, or of a call to a method of the class around.
fn evident_type(expr: &SyntaxNode) -> Option<String> {
    let expr = ast::unparenthesized(expr);
    if let Some((name, _)) = ast::call(&expr)
        && ast::receiver(&expr).is_none_or(|receiver| receiver.kind() == THIS_EXPR)
    {
        return expr
            .ancestors()
            .filter(|ancestor| child_node(ancestor, CLASS_BODY).is_some())
            .flat_map(|owner| ast::members(&owner))
            .find(|member| member.kind() == METHOD_DECL && ast::name_text(member) == name.text())
            .and_then(|method| ast::declared_type(&method))
            .map(|ty| scope::type_text(&ty));
    }
    scope::evident_type(&expr)
}

fn is_collection(expr: &SyntaxNode) -> bool {
    let root = expr.ancestors().last().unwrap_or_else(|| expr.clone());
    // `ImmutableList.of(...)`: a static method of a collection class.
    let unparenthesized = ast::unparenthesized(expr);
    let static_receiver = (unparenthesized.kind() == NAME_EXPR
        && scope::resolve(&unparenthesized, &ast::name_text(&unparenthesized)).is_none())
    .then(|| ast::name_text(&unparenthesized));
    let Some(ty) = evident_type(expr).or(static_receiver) else {
        return false;
    };
    COLLECTIONS
        .iter()
        .any(|collection| names_class(&root, &ty, collection))
}

/// Whether `inner`, a child of the loop `looped`, is a part of it that runs
/// on every turn: not the initializer of a `for`, nor what a for-each loop
/// goes through.
fn is_repeated_part(looped: &SyntaxNode, inner: &SyntaxNode) -> bool {
    match looped.kind() {
        FOR_STMT => !for_parts(looped).init.contains(inner),
        FOREACH_STMT => loop_body(looped).as_ref() == Some(inner),
        WHILE_STMT | DO_STMT => true,
        _ => false,
    }
}

fn is_in_loop(node: &SyntaxNode) -> bool {
    let mut inner = node.clone();
    for ancestor in node.ancestors().skip(1) {
        if is_repeated_part(&ancestor, &inner) {
            return true;
        }
        inner = ancestor;
    }
    false
}

/// Whether a `break` leaves a loop, rather than a `switch`.
fn leaves_loop(statement: &SyntaxNode) -> bool {
    statement.kind() == BREAK_STMT
        && (ast::tokens(statement).any(|token| token.kind() == IDENT)
            || statement
                .ancestors()
                .find(|ancestor| {
                    is_loop(ancestor.kind()) || matches!(ancestor.kind(), SWITCH_STMT | SWITCH_EXPR)
                })
                .is_some_and(|ancestor| is_loop(ancestor.kind())))
}

impl Rule for AvoidInstantiatingObjectsInLoops {
    fn meta(&self) -> &'static RuleMeta {
        &AVOID_INSTANTIATING_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NEW_EXPR, ARRAY_CREATION_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let creates = match node.kind() {
            NEW_EXPR => true,
            ARRAY_CREATION_EXPR => child_token(node, NEW_KW).is_some(),
            _ => false,
        };
        if !creates || !is_in_loop(node) {
            return;
        }
        // Anything made inside the arguments of a call to a collection,
        // a lambda's body included, is taken to be kept by it.
        let mut below = node.clone();
        for ancestor in node.ancestors().skip(1) {
            if ancestor.kind() == METHOD_CALL
                && below.kind() == ARG_LIST
                && ast::receiver(&ancestor).is_some_and(|receiver| is_collection(&receiver))
            {
                return;
            }
            below = ancestor;
        }
        // Thrown or returned: the loop ends with it.
        let mut outer = node.clone();
        while let Some(parent) = outer.parent().filter(|parent| parent.kind() == PAREN_EXPR) {
            outer = parent;
        }
        if outer
            .parent()
            .is_some_and(|parent| matches!(parent.kind(), THROW_STMT | RETURN_STMT))
        {
            return;
        }
        let mut inner = node.clone();
        for ancestor in node.ancestors().skip(1) {
            match ancestor.kind() {
                // Kept: stored in an array, or handed to a collection.
                ASSIGN_EXPR => {
                    let mut sides = ancestor.children();
                    let target = sides.next();
                    if target.as_ref() != Some(&inner)
                        && target.is_some_and(|target| {
                            ast::unparenthesized(&target).kind() == ARRAY_ACCESS
                        })
                    {
                        return;
                    }
                }
                METHOD_CALL
                    if inner.kind() == ARG_LIST
                        && ast::receiver(&ancestor)
                            .is_some_and(|receiver| is_collection(&receiver)) =>
                {
                    return;
                }
                // The statement it is in: made just before the loop is left.
                BLOCK | SWITCH_GROUP => {
                    if inner.next_sibling().is_some_and(|next| leaves_loop(&next)) {
                        return;
                    }
                    break;
                }
                _ => {}
            }
            inner = ancestor;
        }
        out.push(Diagnostic::new(
            &AVOID_INSTANTIATING_META,
            head(node),
            "this object is created on every turn of the loop; create it once outside if it can be reused",
        ));
    }
}

// --- VariableCanBeInlined ---------------------------------------------------

/// A variable that is declared only to be returned or thrown on the next
/// line names nothing the method's own name does not. Returning the value
/// directly is shorter and reads the same.
pub(crate) struct VariableCanBeInlined;

static VARIABLE_CAN_BE_INLINED_META: RuleMeta = RuleMeta::new(
    "variable-can-be-inlined",
    "a variable should not be declared only to be returned or thrown at once",
)
.pmd("codestyle", "VariableCanBeInlined")
.opt_in();

impl Rule for VariableCanBeInlined {
    fn meta(&self) -> &'static RuleMeta {
        &VARIABLE_CAN_BE_INLINED_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[RETURN_STMT, THROW_STMT, YIELD_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(name) = node.children().next().and_then(|value| variable(&value)) else {
            return;
        };
        let Some(declaration) = node
            .prev_sibling()
            .filter(|previous| previous.kind() == LOCAL_VAR_DECL)
        else {
            return;
        };
        if !ast::annotations(&declaration).is_empty() {
            return;
        }
        let declarator = declaration.children().find(|child| {
            child.kind() == VARIABLE_DECLARATOR
                && ast::name(child).is_some_and(|declared| declared.text() == name.text())
        });
        if let Some(declared) = declarator
            .filter(|declarator| child_token(declarator, EQ).is_some())
            .and_then(|declarator| ast::name(&declarator))
        {
            let word = match node.kind() {
                RETURN_STMT => "returned",
                THROW_STMT => "thrown",
                _ => "yielded",
            };
            out.push(Diagnostic::new(
                &VARIABLE_CAN_BE_INLINED_META,
                declared.text_range(),
                format!(
                    "`{}` is only declared to be {word} on the next line; use the value directly",
                    declared.text()
                ),
            ));
        }
    }
}

// --- UseArraysAsList ---------------------------------------------------------

/// Copying an array into a list one element at a time does what
/// `Arrays.asList` does, more slowly.
pub(crate) struct UseArraysAsList;

static USE_ARRAYS_AS_LIST_META: RuleMeta = RuleMeta::new(
    "use-arrays-as-list",
    "use `Arrays.asList`, not a loop, to make a list of an array",
)
.pmd("performance", "UseArraysAsList")
.opt_in();

/// Whether an expression names a variable declared as an array.
fn is_array(expr: &SyntaxNode) -> bool {
    let expr = ast::unparenthesized(expr);
    expr.kind() == NAME_EXPR
        && scope::resolve(&expr, &ast::name_text(&expr)).is_some_and(|declared| {
            declared
                .ty
                .as_ref()
                .is_some_and(|ty| ty.kind() == ARRAY_TYPE)
                || ast::tokens(&declared.node)
                    .any(|token| matches!(token.kind(), L_BRACK | ELLIPSIS))
        })
}

/// Whether an expression is a variable declared as a list.
fn is_list_variable(expr: &SyntaxNode) -> bool {
    let root = expr.ancestors().last().unwrap_or_else(|| expr.clone());
    let expr = ast::unparenthesized(expr);
    expr.kind() == NAME_EXPR
        && scope::resolve(&expr, &ast::name_text(&expr))
            .and_then(|declared| declared.ty)
            .is_some_and(|ty| {
                let written = scope::type_text(&ty);
                [
                    "java.util.List",
                    "java.util.ArrayList",
                    "java.util.LinkedList",
                    "java.util.Collection",
                ]
                .iter()
                .any(|list| names_class(&root, &written, list))
            })
}

impl Rule for UseArraysAsList {
    fn meta(&self) -> &'static RuleMeta {
        &USE_ARRAYS_AS_LIST_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // What each element is called in the body: `x` for
        // `for (T x : array)`, `array[i]` for a counting loop.
        let element: Box<dyn Fn(&SyntaxNode) -> bool> = match node.kind() {
            FOREACH_STMT => {
                let Some(name) = child_node(node, LOCAL_VAR_DECL)
                    .and_then(|decl| child_node(&decl, VARIABLE_DECLARATOR))
                    .map(|declarator| ast::name_text(&declarator))
                else {
                    return;
                };
                let Some(iterated) = node.children().find(|child| {
                    child.kind() != LOCAL_VAR_DECL
                        && ast::unparenthesized(child).kind() == NAME_EXPR
                }) else {
                    return;
                };
                if !is_array(&iterated) {
                    return;
                }
                Box::new(move |arg: &SyntaxNode| is_variable(arg, &name))
            }
            FOR_STMT => {
                let parts = for_parts(node);
                let Some(index) = parts
                    .init
                    .first()
                    .and_then(|decl| child_node(decl, VARIABLE_DECLARATOR))
                    .map(|declarator| ast::name_text(&declarator))
                else {
                    return;
                };
                let Some(array) = parts.condition.as_ref().and_then(|condition| {
                    let (left, right) = operands(condition)?;
                    let length = ast::unparenthesized(&right);
                    (ast::operator(condition) == "<"
                        && is_variable(&left, &index)
                        && length.kind() == FIELD_ACCESS
                        && ast::name_text(&length) == "length")
                        .then(|| ast::receiver(&length))
                        .flatten()
                }) else {
                    return;
                };
                if !is_array(&array) {
                    return;
                }
                let array = ast::compact(&array);
                Box::new(move |arg: &SyntaxNode| {
                    let arg = ast::unparenthesized(arg);
                    arg.kind() == ARRAY_ACCESS && ast::compact(&arg) == format!("{array}[{index}]")
                })
            }
            _ => return,
        };
        let Some(body) = loop_body(node) else {
            return;
        };
        // A loop that picks which elements to add is a filter, not a copy.
        if body.descendants().any(|inner| {
            matches!(
                inner.kind(),
                IF_STMT | CONTINUE_STMT | BREAK_STMT | RETURN_STMT | SWITCH_STMT
            )
        }) {
            return;
        }
        let statements = if body.kind() == BLOCK {
            ast::statements(&body)
        } else {
            vec![body]
        };
        for statement in statements {
            let Some(call) = statement
                .children()
                .next()
                .filter(|_| statement.kind() == EXPR_STMT)
            else {
                continue;
            };
            let Some((name, args)) = ast::call(&call) else {
                continue;
            };
            let args = ast::arguments(&args);
            if name.text() == "add"
                && args.len() == 1
                && element(&args[0])
                && ast::receiver(&call).is_some_and(|receiver| is_list_variable(&receiver))
            {
                out.push(Diagnostic::new(
                    &USE_ARRAYS_AS_LIST_META,
                    head(&call),
                    "use `Arrays.asList` to make a list of an array",
                ));
            }
        }
    }
}
