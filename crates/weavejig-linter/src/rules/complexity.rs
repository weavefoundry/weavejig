//! The measures the metrics rules report: how many paths, branches and
//! statements a piece of code has.
//!
//! Checkstyle and PMD each define these measures in their documentation,
//! and not quite alike. A measure is written once here, with the points
//! on which the two differ as parameters, and `metrics.rs` has the rules.

use weavejig_syntax::{
    NodeOrToken, SyntaxKind, SyntaxKind::*, SyntaxNode, child_node, child_token,
};

use crate::ast;

/// Calls `visit` on each descendant of `node`, in the order of the text.
/// Where it answers `false`, what is inside that node is passed over.
pub(crate) fn walk(node: &SyntaxNode, visit: &mut dyn FnMut(&SyntaxNode) -> bool) {
    for child in node.children() {
        if visit(&child) {
            walk(&child, visit);
        }
    }
}

/// Whether a node is a type declared inside code: a local class, or the
/// body of an anonymous class.
pub(crate) fn is_nested_type(node: &SyntaxNode) -> bool {
    node.kind().is_type_decl() || node.kind() == CLASS_BODY
}

/// The condition of an `if`, a loop or a conditional expression.
pub(crate) fn condition(node: &SyntaxNode) -> Option<SyntaxNode> {
    match node.kind() {
        IF_STMT | WHILE_STMT | CONDITIONAL_EXPR => node.children().next(),
        DO_STMT => node.children().nth(1),
        FOR_STMT => for_parts(node).1,
        _ => None,
    }
}

/// The parts of a `for` statement: the nodes that initialise, the
/// condition, and the nodes that update. The body is the last child.
pub(crate) fn for_parts(
    node: &SyntaxNode,
) -> (Vec<SyntaxNode>, Option<SyntaxNode>, Vec<SyntaxNode>) {
    let (mut init, mut test, mut update) = (Vec::new(), None, Vec::new());
    let mut semis = 0;
    let mut closed = false;
    for element in node.children_with_tokens() {
        match element {
            NodeOrToken::Token(token) => match token.kind() {
                SEMI => semis += 1,
                R_PAREN => closed = true,
                _ => {}
            },
            NodeOrToken::Node(child) => {
                if closed {
                    break;
                }
                match semis {
                    0 => init.push(child),
                    1 => test = Some(child),
                    _ => update.push(child),
                }
            }
        }
    }
    (init, test, update)
}

/// The statement a loop repeats: its last child, unless that is its
/// condition.
pub(crate) fn loop_body(node: &SyntaxNode) -> Option<SyntaxNode> {
    match node.kind() {
        DO_STMT => node.children().next(),
        WHILE_STMT => node.children().nth(1),
        FOR_STMT | FOREACH_STMT => node
            .children()
            .last()
            .filter(|last| is_statement(last.kind())),
        _ => None,
    }
}

pub(crate) fn is_statement(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        BLOCK
            | LOCAL_VAR_DECL
            | EXPR_STMT
            | IF_STMT
            | FOR_STMT
            | FOREACH_STMT
            | WHILE_STMT
            | DO_STMT
            | TRY_STMT
            | SWITCH_STMT
            | SYNCHRONIZED_STMT
            | RETURN_STMT
            | THROW_STMT
            | BREAK_STMT
            | CONTINUE_STMT
            | YIELD_STMT
            | ASSERT_STMT
            | LABELED_STMT
            | EMPTY_STMT
    )
}

/// The branches of an `if`: what it does when the condition holds, and
/// what it does otherwise.
pub(crate) fn if_branches(node: &SyntaxNode) -> (Option<SyntaxNode>, Option<SyntaxNode>) {
    let mut children = node.children().skip(1);
    let then = children.next();
    let otherwise = ast::tokens(node)
        .any(|token| token.kind() == ELSE_KW)
        .then(|| children.next())
        .flatten();
    (then, otherwise)
}

/// Whether an expression is `&&` or `||`.
pub(crate) fn is_short_circuit(node: &SyntaxNode) -> bool {
    node.kind() == BINARY_EXPR && matches!(ast::operator(node).as_str(), "&&" | "||")
}

/// How many `&&` and `||` an expression has, not counting those inside a
/// lambda or a class body in it.
pub(crate) fn short_circuits(expr: &SyntaxNode) -> u64 {
    let mut count = u64::from(is_short_circuit(expr));
    walk(expr, &mut |node| {
        if matches!(node.kind(), LAMBDA_EXPR | CLASS_BODY) {
            return false;
        }
        count += u64::from(is_short_circuit(node));
        true
    });
    count
}

/// The extra paths a condition has, as PMD counts them: one for each `&&`
/// and `||` in it, and two more where the condition is itself a
/// conditional expression.
pub(crate) fn boolean_paths(expr: &SyntaxNode) -> u64 {
    let whole = ast::unparenthesized(expr);
    short_circuits(expr)
        + if whole.kind() == CONDITIONAL_EXPR {
            2
        } else {
            0
        }
}

/// How many constants a case label lists: two for `case A, B`, none for
/// `default` or for a pattern.
pub(crate) fn case_constants(label: &SyntaxNode) -> u64 {
    label
        .children()
        .filter(|child| !matches!(child.kind(), TYPE_PATTERN | RECORD_PATTERN | GUARD))
        .count() as u64
}

/// Whether a case label is, or includes, `default`.
pub(crate) fn is_default_label(label: &SyntaxNode) -> bool {
    ast::tokens(label).any(|token| token.kind() == DEFAULT_KW)
}

/// The block of a method, constructor or initializer.
pub(crate) fn operation_body(node: &SyntaxNode) -> Option<SyntaxNode> {
    child_node(node, BLOCK)
}

// --- Cyclomatic complexity --------------------------------------------------

/// The points on which the two tools count cyclomatic complexity
/// differently.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Cyclo {
    /// PMD counts `&&` and `||` only in the condition of a branch;
    /// Checkstyle counts them wherever they stand.
    pub(crate) operators_everywhere: bool,
    /// Whether `&&` and `||` count at all.
    pub(crate) operators: bool,
    /// Whether `assert` counts, as a branch that may throw.
    pub(crate) asserts: bool,
    /// Checkstyle's `switchBlockAsSingleDecisionPoint`: a `switch` counts
    /// once, however many cases it has.
    pub(crate) switch_as_one: bool,
    /// Whether `throw` counts: PMD takes it for a branch.
    pub(crate) throws: bool,
    /// Whether lambdas in the code are part of it. Classes in it never are.
    pub(crate) lambdas: bool,
}

/// The cyclomatic complexity of the code in `body`: one, and one more for
/// each point where it can go two ways.
pub(crate) fn cyclomatic(body: Option<&SyntaxNode>, how: Cyclo) -> u64 {
    let Some(body) = body else {
        return 1;
    };
    let mut total = 1;
    let operators = |expr: Option<SyntaxNode>| -> u64 {
        if how.operators && !how.operators_everywhere {
            expr.map_or(0, |expr| boolean_paths(&expr))
        } else {
            0
        }
    };
    walk(body, &mut |node| {
        match node.kind() {
            kind if is_nested_type(node) && kind != CLASS_BODY => return false,
            CLASS_BODY => return false,
            LAMBDA_EXPR if !how.lambdas => return false,
            IF_STMT | WHILE_STMT | DO_STMT | FOR_STMT | CONDITIONAL_EXPR => {
                total += 1 + operators(condition(node));
            }
            FOREACH_STMT | CATCH_CLAUSE => total += 1,
            THROW_STMT if how.throws => total += 1,
            SWITCH_STMT | SWITCH_EXPR if how.switch_as_one => total += 1,
            CASE_LABEL if !how.switch_as_one => {
                total += if how.operators_everywhere {
                    u64::from(!is_default_label(node))
                } else {
                    case_constants(node)
                };
            }
            GUARD if how.operators_everywhere => total += 1,
            ASSERT_STMT if how.asserts => {
                total += 2 + operators(node.children().next());
            }
            BINARY_EXPR if how.operators && how.operators_everywhere && is_short_circuit(node) => {
                total += 1;
            }
            _ => {}
        }
        true
    });
    total
}

/// Cyclomatic complexity as Checkstyle counts it: one, and one for each
/// token in the code that `counts` accepts by name. Lambdas are part of
/// the code, and so is a class in it, but for its methods.
pub(crate) fn cyclomatic_tokens(
    body: Option<&SyntaxNode>,
    switch_as_one: bool,
    counts: &dyn Fn(&str) -> bool,
) -> u64 {
    let mut total = 1;
    let Some(body) = body else {
        return total;
    };
    walk(body, &mut |node| {
        let name = match node.kind() {
            // The methods of a class in the code are measured on their
            // own; what else the class has counts here.
            METHOD_DECL | CONSTRUCTOR_DECL | INITIALIZER_BLOCK => return false,
            WHILE_STMT => "while",
            DO_STMT => "do",
            FOR_STMT | FOREACH_STMT => "for",
            IF_STMT => "if",
            CATCH_CLAUSE => "catch",
            CONDITIONAL_EXPR => "conditional",
            GUARD => "when",
            // Counted as one decision, a `switch` and all in it count once.
            SWITCH_STMT | SWITCH_EXPR if switch_as_one => {
                total += u64::from(counts("switch"));
                return false;
            }
            CASE_LABEL if !switch_as_one && !is_default_label(node) => "case",
            BINARY_EXPR => match ast::operator(node).as_str() {
                "&&" => "and",
                "||" => "or",
                _ => return true,
            },
            _ => return true,
        };
        total += u64::from(counts(name));
        true
    });
    total
}

// --- NPath --------------------------------------------------------------------

/// Whose NPath: the two tools follow the same paper and differ in the
/// details.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NPath {
    Checkstyle,
    Pmd,
}

/// The number of acyclic paths through `body`. Statements one after the
/// other multiply; the branches of a statement add up.
pub(crate) fn npath(body: &SyntaxNode, how: NPath) -> u128 {
    match how {
        NPath::Pmd => pmd_paths(body),
        NPath::Checkstyle => checkstyle_paths(body),
    }
}

fn product(values: impl Iterator<Item = u128>) -> u128 {
    values.fold(1, u128::saturating_mul)
}

// PMD's NPath follows the code as it would run. A statement has paths
// that reach the statement after it and paths that leave: by `return` or
// `throw`, or by a jump that a loop or `switch` further out will take up.
// One statement after another multiplies only the paths that reach it.
// A condition has paths on which it holds and paths on which it does not,
// since `a && b` fails in two ways.

/// How a path leaves a statement other than by its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JumpKind {
    Break,
    Continue,
    Yield,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Jump {
    kind: JumpKind,
    label: Option<String>,
    count: u128,
}

/// The paths through a statement.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Paths {
    /// Those that go on to the next statement.
    normal: u128,
    /// Those that end the method.
    exits: u128,
    /// Those that jump, until something takes them up.
    jumps: Vec<Jump>,
}

impl Paths {
    fn normal(count: u128) -> Paths {
        Paths {
            normal: count,
            ..Paths::default()
        }
    }

    fn exits(count: u128) -> Paths {
        Paths {
            exits: count,
            ..Paths::default()
        }
    }

    fn jump(kind: JumpKind, label: Option<String>, count: u128) -> Paths {
        Paths {
            jumps: vec![Jump { kind, label, count }],
            ..Paths::default()
        }
    }

    fn total(&self) -> u128 {
        self.jumps
            .iter()
            .fold(self.normal.saturating_add(self.exits), |sum, jump| {
                sum.saturating_add(jump.count)
            })
    }

    fn times(mut self, factor: u128) -> Paths {
        self.normal = self.normal.saturating_mul(factor);
        self.exits = self.exits.saturating_mul(factor);
        for jump in &mut self.jumps {
            jump.count = jump.count.saturating_mul(factor);
        }
        self
    }

    fn plus(mut self, other: Paths) -> Paths {
        self.normal = self.normal.saturating_add(other.normal);
        self.exits = self.exits.saturating_add(other.exits);
        self.jumps.extend(other.jumps);
        self
    }

    /// This statement, and then `next` on the paths that reach it.
    fn then(self, next: Paths) -> Paths {
        let reached = self.normal;
        Paths {
            normal: 0,
            exits: self.exits,
            jumps: self.jumps,
        }
        .plus(next.times(reached))
    }

    /// Takes the jumps that `takes` accepts out, and returns how many
    /// paths they were.
    fn take(&mut self, takes: impl Fn(&Jump) -> bool) -> u128 {
        let mut taken: u128 = 0;
        self.jumps.retain(|jump| {
            if takes(jump) {
                taken = taken.saturating_add(jump.count);
                false
            } else {
                true
            }
        });
        taken
    }
}

/// NPath of a method body as PMD counts it.
fn pmd_paths(body: &SyntaxNode) -> u128 {
    pmd_statement(body, None).total()
}

fn label_of(node: &SyntaxNode) -> Option<String> {
    ast::tokens(node)
        .find(|token| token.kind() == IDENT)
        .map(|token| token.text().to_string())
}

/// The paths through a list of statements, one after the other.
fn pmd_sequence(statements: impl Iterator<Item = SyntaxNode>) -> Paths {
    statements.fold(Paths::normal(1), |so_far, statement| {
        if so_far.normal == 0 {
            so_far
        } else {
            so_far.then(pmd_statement(&statement, None))
        }
    })
}

/// The paths through a loop body, with the jumps the loop takes up counted
/// as reaching the end of the body.
fn pmd_loop_body(node: &SyntaxNode, label: Option<&str>) -> Paths {
    let mut body = loop_body(node).map_or(Paths::normal(1), |body| pmd_statement(&body, None));
    let taken = body.take(|jump| {
        jump.kind != JumpKind::Yield && (jump.label.is_none() || jump.label.as_deref() == label)
    });
    body.normal = body.normal.saturating_add(taken);
    body
}

/// The paths through a statement. `label` is the label of the statement,
/// if it has one.
fn pmd_statement(node: &SyntaxNode, label: Option<&str>) -> Paths {
    match node.kind() {
        BLOCK => pmd_sequence(node.children()),
        LOCAL_VAR_DECL => Paths::normal(product(
            node.children()
                .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                .filter_map(|declarator| declarator.children().last())
                .map(|init| pmd_statement_value(&init)),
        )),
        EXPR_STMT | ASSERT_STMT => Paths::normal(product(node.children().map(|e| pmd_value(&e)))),
        IF_STMT => {
            let (holds, fails) = condition(node).map_or((1, 1), |test| pmd_condition(&test));
            let (then, otherwise) = if_branches(node);
            let branch = |branch: Option<SyntaxNode>| {
                branch.map_or(Paths::normal(1), |branch| pmd_statement(&branch, None))
            };
            branch(then)
                .times(holds)
                .plus(branch(otherwise).times(fails))
        }
        WHILE_STMT => {
            let (holds, fails) = pmd_loop_condition(condition(node));
            let mut body = pmd_loop_body(node, label).times(holds);
            body.normal = body.normal.saturating_add(fails);
            body
        }
        DO_STMT => {
            // The body runs first; going round again counts as a path of
            // its own, which what follows the loop does not multiply.
            let (holds, fails) = condition(node).map_or((1, 1), |test| pmd_condition(&test));
            let mut body = pmd_loop_body(node, label);
            let reached = body.normal;
            body.normal = reached.saturating_mul(fails);
            body.exits = body.exits.saturating_add(reached.saturating_mul(holds));
            body
        }
        FOR_STMT => {
            let (init, test, update) = for_parts(node);
            let value = |parts: Vec<SyntaxNode>| {
                product(parts.iter().map(|part| match part.kind() {
                    LOCAL_VAR_DECL => pmd_statement(part, None).normal,
                    _ => pmd_value(part),
                }))
            };
            let (holds, fails) = pmd_loop_condition(test);
            let mut body = pmd_loop_body(node, label);
            body.normal = body.normal.saturating_mul(value(update));
            let mut body = body.times(holds);
            body.normal = body.normal.saturating_add(fails);
            body.times(value(init))
        }
        FOREACH_STMT => {
            // PMD counts the paths of what is iterated over twice.
            let iterated = node
                .children()
                .find(|child| child.kind() != LOCAL_VAR_DECL)
                .filter(|child| {
                    !is_statement(child.kind()) || loop_body(node).as_ref() != Some(child)
                })
                .map_or(1, |expr| pmd_value(&expr));
            let mut body = pmd_loop_body(node, label);
            body.normal = body.normal.saturating_add(1);
            body.times(iterated.saturating_mul(iterated))
        }
        SWITCH_STMT => pmd_switch(node),
        TRY_STMT => {
            // The blocks of a `try` count as if they ran one after another.
            let resources = child_node(node, RESOURCE_LIST).map_or(1, |list| pmd_value(&list));
            let blocks = node.children().filter_map(|child| match child.kind() {
                BLOCK => Some(child),
                CATCH_CLAUSE | FINALLY_CLAUSE => child_node(&child, BLOCK),
                _ => None,
            });
            pmd_sequence(blocks).times(resources)
        }
        SYNCHRONIZED_STMT => {
            let lock = node
                .children()
                .find(|child| child.kind() != BLOCK)
                .map_or(1, |lock| pmd_value(&lock));
            child_node(node, BLOCK)
                .map_or(Paths::normal(1), |block| pmd_statement(&block, None))
                .times(lock)
        }
        LABELED_STMT => {
            let name = label_of(node);
            let Some(inner) = node.children().last() else {
                return Paths::normal(1);
            };
            let mut paths = pmd_statement(&inner, name.as_deref());
            let taken = paths.take(|jump| jump.label.is_some() && jump.label == name);
            // A `break` out of a labeled block is not counted at all; out of
            // any other statement, it goes on after it.
            if inner.kind() != BLOCK {
                paths.normal = paths.normal.saturating_add(taken);
            }
            paths
        }
        RETURN_STMT | THROW_STMT => Paths::exits(
            node.children()
                .next()
                .map_or(1, |expr| pmd_statement_value(&expr)),
        ),
        CLASS_DECL | INTERFACE_DECL | ENUM_DECL | RECORD_DECL => pmd_local_class(node),
        BREAK_STMT => Paths::jump(JumpKind::Break, label_of(node), 1),
        CONTINUE_STMT => Paths::jump(JumpKind::Continue, label_of(node), 1),
        YIELD_STMT => Paths::jump(
            JumpKind::Yield,
            None,
            node.children().next().map_or(1, |expr| pmd_value(&expr)),
        ),
        _ => Paths::normal(1),
    }
}

/// The paths through a `switch`: one for each constant a case lists and
/// one for `default`, each followed through the cases it falls into.
fn pmd_switch(node: &SyntaxNode) -> Paths {
    let selector = node.children().next().map_or(1, |expr| pmd_value(&expr));
    let groups: Vec<SyntaxNode> = child_node(node, SWITCH_BLOCK)
        .map(|block| block.children().collect())
        .unwrap_or_default();
    let mut all = Paths::default();
    let mut has_default = false;
    for (index, group) in groups.iter().enumerate() {
        let labels = group.children().filter(|child| child.kind() == CASE_LABEL);
        let mut entries: u128 = 0;
        for label in labels {
            if is_default_label(&label) {
                has_default = true;
                entries += 1;
            } else {
                entries += u128::from(case_constants(&label));
            }
        }
        if entries == 0 {
            continue;
        }
        let from_here = match group.kind() {
            SWITCH_RULE => group
                .children()
                .find(|child| child.kind() != CASE_LABEL)
                .map_or(Paths::normal(1), |body| match body.kind() {
                    EXPR_STMT => Paths::normal(product(body.children().map(|e| pmd_value(&e)))),
                    _ => pmd_statement(&body, None),
                }),
            _ => pmd_sequence(
                groups[index..]
                    .iter()
                    .flat_map(|group| group.children())
                    .filter(|child| child.kind() != CASE_LABEL),
            ),
        };
        all = all.plus(from_here.times(entries));
    }
    // Where no case need match, passing the `switch` by is one more path.
    if !has_default && !is_exhaustive(node, &groups) {
        all.normal = all.normal.saturating_add(1);
    }
    let taken = all.take(|jump| {
        jump.kind == JumpKind::Yield || (jump.kind == JumpKind::Break && jump.label.is_none())
    });
    all.normal = all.normal.saturating_add(taken);
    all.times(selector)
}

/// Whether a `switch` without `default` is sure to match all the same: a
/// `switch` expression, one over patterns, or one that lists every
/// constant of an enum the file declares.
fn is_exhaustive(node: &SyntaxNode, groups: &[SyntaxNode]) -> bool {
    if node.kind() == SWITCH_EXPR {
        return true;
    }
    let labels: Vec<SyntaxNode> = groups
        .iter()
        .flat_map(|group| group.children())
        .filter(|child| child.kind() == CASE_LABEL)
        .collect();
    if labels.iter().any(|label| {
        label
            .children()
            .any(|child| matches!(child.kind(), TYPE_PATTERN | RECORD_PATTERN))
    }) {
        return true;
    }
    let listed: Vec<String> = labels
        .iter()
        .flat_map(|label| label.children())
        .filter(|constant| constant.kind() == NAME_EXPR)
        .map(|constant| ast::name_text(&constant))
        .collect();
    let Some(selector) = node.children().next() else {
        return false;
    };
    let Some(ty) = crate::scope::evident_type(&selector) else {
        return false;
    };
    let simple = ty.rsplit('.').next().unwrap_or(&ty).to_string();
    let Some(root) = node.ancestors().last() else {
        return false;
    };
    ast::names(&root)
        .types(&simple)
        .iter()
        .find(|decl| decl.kind() == ENUM_DECL)
        .is_some_and(|decl| {
            ast::members(decl)
                .iter()
                .filter(|member| member.kind() == ENUM_CONSTANT)
                .all(|constant| listed.contains(&ast::name_text(constant)))
        })
}

/// The paths through a class declared among statements. PMD goes through
/// the bodies of its methods as if they were statements in a row.
fn pmd_local_class(class: &SyntaxNode) -> Paths {
    let mut bodies = Vec::new();
    walk(class, &mut |node| match node.kind() {
        METHOD_DECL | CONSTRUCTOR_DECL | INITIALIZER_BLOCK => {
            bodies.extend(child_node(node, BLOCK));
            false
        }
        _ => true,
    });
    pmd_sequence(bodies.into_iter())
}

/// The paths of the expression a declaration, `return` or `throw` has:
/// only there does PMD look into a `switch` expression.
fn pmd_statement_value(expr: &SyntaxNode) -> u128 {
    let inner = ast::unparenthesized(expr);
    if inner.kind() == SWITCH_EXPR {
        return pmd_switch(&inner).total();
    }
    pmd_value(expr)
}

/// The paths through an expression taken for its value.
fn pmd_value(expr: &SyntaxNode) -> u128 {
    match expr.kind() {
        LAMBDA_EXPR | CLASS_BODY | SWITCH_EXPR => 1,
        BINARY_EXPR if is_short_circuit(expr) => {
            let mut operands = expr.children();
            let (Some(left), Some(right)) = (operands.next(), operands.next()) else {
                return 1;
            };
            let (holds, fails) = pmd_condition(&left);
            let goes_on = if ast::operator(expr) == "&&" {
                holds
            } else {
                fails
            };
            pmd_value(&left).saturating_add(goes_on.saturating_mul(pmd_value(&right)))
        }
        CONDITIONAL_EXPR => {
            let mut parts = expr.children();
            let (Some(test), Some(then), Some(otherwise)) =
                (parts.next(), parts.next(), parts.next())
            else {
                return 1;
            };
            let (holds, fails) = pmd_condition(&test);
            holds
                .saturating_mul(pmd_value(&then))
                .saturating_add(fails.saturating_mul(pmd_value(&otherwise)))
        }
        _ => product(expr.children().map(|child| pmd_value(&child))),
    }
}

/// The paths through an expression taken as a condition: those on which
/// it holds, and those on which it does not.
fn pmd_condition(expr: &SyntaxNode) -> (u128, u128) {
    let expr = ast::unparenthesized(expr);
    let mut operands = expr.children();
    match expr.kind() {
        BINARY_EXPR if is_short_circuit(&expr) => {
            let (Some(left), Some(right)) = (operands.next(), operands.next()) else {
                return (1, 1);
            };
            let (left, right) = (pmd_condition(&left), pmd_condition(&right));
            if ast::operator(&expr) == "&&" {
                (
                    left.0.saturating_mul(right.0),
                    left.1.saturating_add(left.0.saturating_mul(right.1)),
                )
            } else {
                (
                    left.0.saturating_add(left.1.saturating_mul(right.0)),
                    left.1.saturating_mul(right.1),
                )
            }
        }
        PREFIX_EXPR if ast::operator(&expr) == "!" => {
            let (holds, fails) = operands
                .next()
                .map_or((1, 1), |inner| pmd_condition(&inner));
            (fails, holds)
        }
        CONDITIONAL_EXPR => {
            let (Some(test), Some(then), Some(otherwise)) =
                (operands.next(), operands.next(), operands.next())
            else {
                return (1, 1);
            };
            let (test, then, otherwise) = (
                pmd_condition(&test),
                pmd_condition(&then),
                pmd_condition(&otherwise),
            );
            let both = |a: u128, b: u128, c: u128, d: u128| {
                a.saturating_mul(b).saturating_add(c.saturating_mul(d))
            };
            (
                both(test.0, then.0, test.1, otherwise.0),
                both(test.0, then.1, test.1, otherwise.1),
            )
        }
        _ => {
            let value = pmd_value(&expr);
            (value, value)
        }
    }
}

/// The condition of a loop: `while (true)`, like a `for` without a
/// condition, never fails.
fn pmd_loop_condition(test: Option<SyntaxNode>) -> (u128, u128) {
    match test {
        None => (1, 0),
        Some(test) if ast::is_literal(&ast::unparenthesized(&test), TRUE_KW) => (1, 0),
        Some(test) => pmd_condition(&test),
    }
}

// Checkstyle's NPath multiplies the statements that branch, wherever they
// stand in a method, and gives each of them a value by the formulas of
// its documentation. Three things about it are not obvious. A block with
// nothing that branches counts as one path inside a statement, but a
// method with nothing that branches has none, and is never reported. An
// expression's `&&`, `||` and conditional expressions add to the value of
// the `return` or the condition they are in, and only multiply where they
// stand in a plain statement. And when a method of a class within the
// method ends, what was counted so far is dropped.

/// The value of an expression where Checkstyle adds it to a statement's:
/// one for each `&&` and `||` under it, two for each conditional
/// expression.
fn checkstyle_expression(expr: &SyntaxNode) -> u128 {
    let weigh = |node: &SyntaxNode| match node.kind() {
        CONDITIONAL_EXPR => 2,
        _ => u128::from(is_short_circuit(node)),
    };
    expr.descendants().map(|node| weigh(&node)).sum::<u128>()
}

fn multiply(so_far: &mut u128, value: u128) {
    *so_far = if *so_far == 0 {
        value
    } else {
        so_far.saturating_mul(value)
    };
}

/// The product of what branches under `nodes`; zero where nothing does.
/// `in_expression` says that the nodes are inside a `return` or a
/// condition, whose value already counts their operators.
fn checkstyle_range(nodes: impl Iterator<Item = SyntaxNode>, in_expression: bool) -> u128 {
    let mut range = 0;
    for node in nodes {
        checkstyle_visit(&node, in_expression, &mut range);
    }
    range
}

fn checkstyle_paths(body: &SyntaxNode) -> u128 {
    checkstyle_range(body.children(), false)
}

fn checkstyle_visit(node: &SyntaxNode, in_expression: bool, range: &mut u128) {
    let one = |value: u128| value.max(1);
    let value = match node.kind() {
        // A method of a class in the code is measured on its own, and
        // what the enclosing method had counted is lost.
        METHOD_DECL | CONSTRUCTOR_DECL | INITIALIZER_BLOCK => {
            *range = 0;
            return;
        }
        IF_STMT => {
            let test = condition(node);
            let (then, otherwise) = if_branches(node);
            let has_else = otherwise.is_some();
            let inside = checkstyle_range(test.iter().cloned(), true);
            let mut then_range = inside;
            if let Some(then) = then {
                checkstyle_visit(&then, in_expression, &mut then_range);
            }
            let else_range = if has_else {
                one(checkstyle_range(otherwise.into_iter(), in_expression))
            } else {
                1
            };
            one(then_range)
                .saturating_add(else_range)
                .saturating_add(test.map_or(0, |test| checkstyle_expression(&test)))
        }
        WHILE_STMT | DO_STMT | FOR_STMT | FOREACH_STMT => {
            let body = loop_body(node);
            let mut inside = 0;
            let mut expression: u128 = 0;
            for part in node.children().filter(|child| Some(child) != body.as_ref()) {
                expression = expression.saturating_add(checkstyle_expression(&part));
                checkstyle_visit(&part, true, &mut inside);
            }
            if let Some(body) = body {
                checkstyle_visit(&body, in_expression, &mut inside);
            }
            one(inside).saturating_add(1).saturating_add(expression)
        }
        SWITCH_STMT | SWITCH_EXPR => {
            let selector = node
                .children()
                .next()
                .filter(|child| child.kind() != SWITCH_BLOCK)
                .map_or(0, |selector| checkstyle_expression(&selector));
            let mut sum: u128 = 0;
            for group in child_node(node, SWITCH_BLOCK)
                .into_iter()
                .flat_map(|block| block.children())
            {
                for label in group.children().filter(|child| child.kind() == CASE_LABEL) {
                    if !is_default_label(&label) {
                        // A rule counts each constant it lists; a group of
                        // statements counts each `case`.
                        sum += if group.kind() == SWITCH_RULE {
                            (label.children().filter(|c| c.kind() != GUARD).count() as u128).max(1)
                        } else {
                            1
                        };
                    }
                    if let Some(guard) = child_node(&label, GUARD) {
                        sum = sum
                            .saturating_add(1)
                            .saturating_add(checkstyle_expression(&guard));
                    }
                }
                let inside = checkstyle_range(
                    group.children().filter(|child| child.kind() != CASE_LABEL),
                    in_expression,
                );
                sum = sum.saturating_add(one(inside) - 1);
            }
            one(sum).saturating_add(1).saturating_add(selector)
        }
        TRY_STMT => {
            let mut inside: u128 = 0;
            for child in node.children() {
                match child.kind() {
                    CATCH_CLAUSE => {
                        let caught =
                            checkstyle_range(child_node(&child, BLOCK).into_iter(), in_expression);
                        inside = inside.saturating_add(caught).saturating_add(1);
                    }
                    _ => checkstyle_visit(&child, in_expression, &mut inside),
                }
            }
            // A `try` does not multiply what comes before it, as other
            // statements do: Checkstyle adds one to it first.
            let value = inside.saturating_add(1);
            *range = if *range == 0 {
                value
            } else {
                range.saturating_add(1).saturating_mul(value)
            };
            return;
        }
        RETURN_STMT if !in_expression => {
            let inside = checkstyle_range(node.children(), true);
            inside.saturating_add(one(checkstyle_expression(node)))
        }
        CONDITIONAL_EXPR if !in_expression => {
            let value = checkstyle_expression(node);
            for child in node.children() {
                checkstyle_visit(&child, true, range);
            }
            value
        }
        _ => {
            for child in node.children() {
                checkstyle_visit(&child, in_expression, range);
            }
            return;
        }
    };
    multiply(range, value);
}

// --- Cognitive complexity -------------------------------------------------------

/// The method whose cognitive complexity is measured, for telling a call
/// to itself.
pub(crate) struct Operation {
    method: SyntaxNode,
    name: String,
    arity: usize,
    /// Whether the class declares another method of the same name and
    /// arity: then a call cannot be told to be to this one without types.
    overloaded: bool,
}

impl Operation {
    pub(crate) fn of(method: &SyntaxNode) -> Operation {
        let name = ast::name_text(method);
        let arity = ast::params(method).len();
        let overloaded = method.parent().is_some_and(|body| {
            body.children()
                .filter(|other| other.kind() == method.kind())
                .filter(|other| ast::name_text(other) == name && ast::params(other).len() == arity)
                .count()
                > 1
        });
        Operation {
            method: method.clone(),
            name,
            arity,
            overloaded,
        }
    }

    /// The class the method is declared in, if it is named.
    fn class(&self) -> Option<SyntaxNode> {
        self.method
            .parent()?
            .parent()
            .filter(|ty| ty.kind().is_type_decl())
    }

    /// Whether a method call is to this method itself: by its name and
    /// number of arguments, on no object, on `this`, or on what looks to be
    /// another object of the same class.
    fn is_called_by(&self, call: &SyntaxNode) -> bool {
        !self.overloaded
            && ast::call(call).is_some_and(|(name, args)| {
                name.text() == self.name && ast::arguments(&args).len() == self.arity
            })
            && ast::receiver(call).is_none_or(|receiver| self.is_own_type(&receiver))
    }

    /// Whether an expression looks to be of the class the method is in,
    /// going by how the names in it are declared.
    fn is_own_type(&self, expr: &SyntaxNode) -> bool {
        let Some(class) = self.class() else {
            return expr.kind() == THIS_EXPR && expr.children().next().is_none();
        };
        let own = ast::name_text(&class);
        let is_own = |ty: Option<SyntaxNode>| {
            ty.and_then(|ty| simple_type_name(&ty))
                .is_some_and(|name| name == own)
        };
        match expr.kind() {
            THIS_EXPR => expr.children().next().is_none(),
            PAREN_EXPR => expr
                .children()
                .next()
                .is_some_and(|inner| self.is_own_type(&inner)),
            CAST_EXPR => is_own(ast::declared_type(expr)),
            NAME_EXPR => {
                let name = ast::name_text(expr);
                let declared = |node: &SyntaxNode| {
                    matches!(node.kind(), VARIABLE_DECLARATOR | PARAM)
                        && ast::name_text(node) == name
                };
                let local = self.method.descendants().find(|node| declared(node));
                let field = || {
                    ast::members(&class)
                        .into_iter()
                        .filter(|member| member.kind() == FIELD_DECL)
                        .flat_map(|field| field.children().collect::<Vec<_>>())
                        .find(|node| declared(node))
                };
                local.or_else(field).is_some_and(|node| {
                    let owner = if node.kind() == PARAM {
                        Some(node.clone())
                    } else {
                        node.parent()
                    };
                    is_own(owner.and_then(|owner| ast::declared_type(&owner)))
                })
            }
            METHOD_CALL => {
                let Some((name, args)) = ast::call(expr) else {
                    return false;
                };
                let arity = ast::arguments(&args).len();
                ast::receiver(expr).is_none_or(|receiver| self.is_own_type(&receiver))
                    && ast::members(&class).iter().any(|member| {
                        member.kind() == METHOD_DECL
                            && ast::name_text(member) == name.text()
                            && ast::params(member).len() == arity
                            && is_own(ast::declared_type(member))
                    })
            }
            _ => false,
        }
    }
}

/// The simple name a type is written with: `Node` for `Tree.Node<E>`.
fn simple_type_name(ty: &SyntaxNode) -> Option<String> {
    if ty.kind() != NAMED_TYPE {
        return None;
    }
    ty.children_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| token.kind() == IDENT)
        .last()
        .map(|token| token.text().to_string())
}

/// How hard a method's body is to understand, in the way PMD measures it:
/// one for each break in the straight flow of the code (a branch, a loop,
/// a `catch`, a sequence of `&&` or of `||`, a jump to a label, a call to
/// itself), plus one for each level at which a branch or loop is nested.
pub(crate) fn cognitive(body: &SyntaxNode, operation: &Operation) -> u64 {
    let mut total = 0;
    cognitive_children(body, 0, operation, &mut total);
    total
}

fn cognitive_children(node: &SyntaxNode, nesting: u64, operation: &Operation, total: &mut u64) {
    for child in node.children() {
        cognitive_node(&child, nesting, operation, total);
    }
}

fn cognitive_node(node: &SyntaxNode, nesting: u64, operation: &Operation, total: &mut u64) {
    match node.kind() {
        IF_STMT => cognitive_if(node, nesting, false, operation, total),
        FOR_STMT | FOREACH_STMT | WHILE_STMT | DO_STMT | SWITCH_STMT | SWITCH_EXPR
        | CATCH_CLAUSE | CONDITIONAL_EXPR => {
            *total += 1 + nesting;
            cognitive_children(node, nesting + 1, operation, total);
        }
        // The methods of a class declared inside count towards the method
        // they are in, nested one level deeper, as lambdas do.
        LAMBDA_EXPR => cognitive_children(node, nesting + 1, operation, total),
        METHOD_DECL | CONSTRUCTOR_DECL => {
            let inner = Operation::of(node);
            cognitive_children(node, nesting + 1, &inner, total);
        }
        BREAK_STMT | CONTINUE_STMT => {
            if child_token(node, IDENT).is_some() {
                *total += 1;
            }
        }
        BINARY_EXPR if is_short_circuit(node) => {
            let operator = ast::operator(node);
            let continues = node
                .ancestors()
                .skip(1)
                .find(|ancestor| ancestor.kind() != PAREN_EXPR)
                .is_some_and(|parent| {
                    parent.kind() == BINARY_EXPR && ast::operator(&parent) == operator
                });
            if !continues {
                *total += 1;
            }
            cognitive_children(node, nesting, operation, total);
        }
        METHOD_CALL => {
            if operation.is_called_by(node) {
                *total += 1;
            }
            cognitive_children(node, nesting, operation, total);
        }
        _ => cognitive_children(node, nesting, operation, total),
    }
}

/// An `if`: an `else if` adds one, and is not nested deeper than the
/// `if` it continues; a plain `else` adds one. PMD nests what follows each
/// `else` one level deeper than the `if` it ends, so in a long chain of
/// `else if`, the later branches are nested deeper.
fn cognitive_if(
    node: &SyntaxNode,
    nesting: u64,
    is_else_if: bool,
    operation: &Operation,
    total: &mut u64,
) {
    let inside = if is_else_if {
        *total += 1;
        nesting
    } else {
        *total += 1 + nesting;
        nesting + 1
    };
    let (then, otherwise) = if_branches(node);
    if let Some(test) = node.children().next() {
        cognitive_node(&test, inside, operation, total);
    }
    if let Some(then) = then {
        cognitive_node(&then, inside, operation, total);
    }
    match otherwise {
        Some(other) if other.kind() == IF_STMT => {
            cognitive_if(&other, nesting + 1, true, operation, total)
        }
        Some(other) => {
            *total += 1;
            cognitive_node(&other, nesting + 1, operation, total);
        }
        None => {}
    }
}

// --- Non-commenting source statements -------------------------------------------

/// How statements are counted.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Ncss {
    /// Whether to count as Checkstyle does, rather than PMD. PMD counts
    /// `assert` and each resource of a `try`, and nothing in a `switch`
    /// expression; Checkstyle counts a `switch` expression and its labels,
    /// as it does a `switch` statement, and a record's compact
    /// constructor.
    pub(crate) checkstyle: bool,
    /// What to add for each named type: PMD's count of the file's
    /// `package` and `import` declarations, when asked for.
    pub(crate) per_type: u64,
}

/// How many statements and declarations a method, constructor or
/// initializer has, counting the declaration itself.
pub(crate) fn ncss_operation(node: &SyntaxNode, how: Ncss) -> u64 {
    1 + ncss_inside(node, how)
}

/// How many statements and declarations a type has, counting its own
/// declaration, unless it is the body of an anonymous class.
pub(crate) fn ncss_type(node: &SyntaxNode, how: Ncss) -> u64 {
    let own = match node.kind() {
        CLASS_BODY => 0,
        // Checkstyle counts neither an annotation type nor anything in it,
        // and an enum only for what is in it.
        ANNOTATION_TYPE_DECL if how.checkstyle => return 0,
        ENUM_DECL if how.checkstyle => 0,
        _ => 1 + how.per_type,
    };
    let body = if node.kind() == CLASS_BODY {
        Some(node.clone())
    } else {
        child_node(node, CLASS_BODY)
    };
    own + body.map_or(0, |body| {
        body.children()
            .map(|member| match member.kind() {
                FIELD_DECL => 1 + ncss_inside(&member, how),
                METHOD_DECL | INITIALIZER_BLOCK => ncss_operation(&member, how),
                CONSTRUCTOR_DECL => {
                    // PMD does not count a record's compact constructor.
                    if !how.checkstyle && child_node(&member, PARAM_LIST).is_none() {
                        0
                    } else {
                        ncss_operation(&member, how)
                    }
                }
                kind if kind.is_type_decl() => ncss_type(&member, how),
                ENUM_CONSTANT => {
                    child_node(&member, CLASS_BODY).map_or(0, |body| ncss_type(&body, how))
                }
                _ => 0,
            })
            .sum()
    })
}

/// The statements and declarations inside a node.
fn ncss_inside(node: &SyntaxNode, how: Ncss) -> u64 {
    node.children().map(|child| ncss_node(&child, how)).sum()
}

fn ncss_node(node: &SyntaxNode, how: Ncss) -> u64 {
    let parent = node.parent().map(|parent| parent.kind());
    let own = match node.kind() {
        kind if kind.is_type_decl() => return ncss_type(node, how),
        CLASS_BODY => return ncss_type(node, how),
        // The variables a `for` declares are part of it.
        LOCAL_VAR_DECL => u64::from(!matches!(parent, Some(FOR_STMT | FOREACH_STMT))),
        IF_STMT | FOR_STMT | FOREACH_STMT | WHILE_STMT | DO_STMT | SWITCH_STMT
        | SYNCHRONIZED_STMT | RETURN_STMT | THROW_STMT | BREAK_STMT | CONTINUE_STMT
        | LABELED_STMT | CATCH_CLAUSE | FINALLY_CLAUSE => 1,
        // The expression a `switch` rule gives is not a statement.
        EXPR_STMT => u64::from(parent != Some(SWITCH_RULE)),
        ASSERT_STMT | RESOURCE => u64::from(!how.checkstyle),
        SWITCH_EXPR | YIELD_STMT => 0,
        CASE_LABEL => 1,
        _ => 0,
    };
    let own = own
        + match node.kind() {
            SWITCH_EXPR => u64::from(how.checkstyle),
            IF_STMT => u64::from(if_branches(node).1.is_some()),
            _ => 0,
        };
    // PMD does not look inside an expression statement or a `return`: a
    // class or lambda there is not counted.
    if !how.checkstyle && matches!(node.kind(), EXPR_STMT | RETURN_STMT) {
        return own;
    }
    own + ncss_inside(node, how)
}
