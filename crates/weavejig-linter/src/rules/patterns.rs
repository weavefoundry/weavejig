//! Rules about `instanceof` and the patterns after it.

use std::collections::{BTreeSet, HashMap};

use weavejig_syntax::{
    Direction, NodeOrToken, SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange,
    TextSize, child_node,
};

use crate::{Context, Diagnostic, Edit, Rule, RuleMeta, ast};

// --- `x != null && x instanceof T` ------------------------------------------------

/// `null` is an instance of nothing, so a test for it beside an
/// `instanceof` of the same variable adds nothing.
pub(crate) struct UnnecessaryNullCheckWithInstanceOf;

static NULL_CHECK_META: RuleMeta = RuleMeta::new(
    "unnecessary-null-check-with-instance-of",
    "`x != null && x instanceof T` does not need the test for `null`",
)
.checkstyle("UnnecessaryNullCheckWithInstanceOf")
.opt_in()
.fixable();

/// The name of the variable an expression is, if that is all it is.
fn variable(expr: &SyntaxNode) -> Option<SyntaxToken> {
    (expr.kind() == NAME_EXPR)
        .then(|| ast::name(expr))
        .flatten()
}

fn is_binary(expr: &SyntaxNode, operator: &str) -> bool {
    expr.kind() == BINARY_EXPR && ast::operator(expr) == operator
}

/// Whether `expr` is `name != null` or `null != name`.
fn is_null_check(expr: &SyntaxNode, name: &str) -> bool {
    if !is_binary(expr, "!=") {
        return false;
    }
    let is_name = |side: &SyntaxNode| variable(side).is_some_and(|token| token.text() == name);
    let is_null = |side: &SyntaxNode| ast::is_literal(side, NULL_KW);
    let sides: Vec<SyntaxNode> = expr.children().collect();
    matches!(sides.as_slice(), [left, right]
        if is_name(left) && is_null(right) || is_null(left) && is_name(right))
}

/// The first test of `name` for `null` among what `expr` joins with `&&`.
fn null_check(expr: &SyntaxNode, name: &str) -> Option<SyntaxNode> {
    let expr = ast::unparenthesized(expr);
    if is_binary(&expr, "&&") {
        return expr.children().find_map(|side| null_check(&side, name));
    }
    is_null_check(&expr, name).then_some(expr)
}

/// What a chain of `&&` joins, with the parentheses its operands have.
fn operands(chain: &SyntaxNode, into: &mut Vec<SyntaxNode>) {
    for side in chain.children() {
        if is_binary(&side, "&&") {
            operands(&side, into);
        } else {
            into.push(side);
        }
    }
}

/// What to delete to be rid of a test for `null` that is right before or
/// after the `instanceof`: the test and the `&&` between the two. With
/// anything else between them the test may be what keeps that from running
/// for `null`.
fn removable(check: &SyntaxNode, instance_of: &SyntaxNode) -> Option<TextRange> {
    let mut chain = check.ancestors().skip(1).find(|n| n.kind() != PAREN_EXPR)?;
    while let Some(parent) = chain.parent().filter(|parent| is_binary(parent, "&&")) {
        chain = parent;
    }
    let mut parts = Vec::new();
    operands(&chain, &mut parts);
    let position = |wanted: &SyntaxNode| {
        parts
            .iter()
            .position(|part| ast::unparenthesized(part) == *wanted)
    };
    let (check, test) = (position(check)?, position(instance_of)?);
    let (check_range, test_range) = (parts[check].text_range(), parts[test].text_range());
    if check + 1 == test {
        Some(TextRange::new(check_range.start(), test_range.start()))
    } else if test + 1 == check {
        Some(TextRange::new(test_range.end(), check_range.end()))
    } else {
        None
    }
}

impl Rule for UnnecessaryNullCheckWithInstanceOf {
    fn meta(&self) -> &'static RuleMeta {
        &NULL_CHECK_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[INSTANCEOF_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(name) = node.children().next().and_then(|expr| variable(&expr)) else {
            return;
        };
        // The whole of the condition the test is part of has to be an
        // `&&`: in `a || x != null && x instanceof T` Checkstyle does not
        // look.
        let mut whole = node.clone();
        while let Some(parent) = whole.parent().filter(|parent| {
            parent.kind() == PAREN_EXPR || is_binary(parent, "&&") || is_binary(parent, "||")
        }) {
            whole = parent;
        }
        let whole = ast::unparenthesized(&whole);
        if !is_binary(&whole, "&&") {
            return;
        }
        let Some(check) = null_check(&whole, name.text()) else {
            return;
        };
        let range = check.text_range();
        if out
            .iter()
            .any(|d| d.rule == NULL_CHECK_META.id && d.range == range)
        {
            return;
        }
        let mut diagnostic = Diagnostic::new(
            &NULL_CHECK_META,
            range,
            format!(
                "`{}` is not `null` if it is an instance of something: the test for `null` is not needed",
                name.text()
            ),
        );
        if let Some(gone) = removable(&check, node)
            && !ctx.text[gone].contains("//")
            && !ctx.text[gone].contains("/*")
        {
            diagnostic =
                diagnostic.with_fix("remove the test for `null`", vec![Edit::delete(gone)]);
        }
        out.push(diagnostic);
    }
}

// --- Type arguments of a record pattern ---------------------------------------------

/// `case Box<String>(var s)` can be written `case Box(var s)`: the compiler
/// works out the type arguments from what is matched.
pub(crate) struct UnnecessaryTypeArgumentsWithRecordPattern;

static TYPE_ARGUMENTS_META: RuleMeta = RuleMeta::new(
    "unnecessary-type-arguments-with-record-pattern",
    "a record pattern does not need type arguments",
)
.checkstyle("UnnecessaryTypeArgumentsWithRecordPattern")
.opt_in();

impl Rule for UnnecessaryTypeArgumentsWithRecordPattern {
    fn meta(&self) -> &'static RuleMeta {
        &TYPE_ARGUMENTS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[RECORD_PATTERN]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(ty) = child_node(node, NAMED_TYPE) else {
            return;
        };
        let Some(arguments) = child_node(&ty, TYPE_ARGS) else {
            return;
        };
        // Checkstyle leaves a record written with its package or its
        // outer class alone, and one that is given only wildcards.
        let qualified = ast::tokens(&ty).any(|token| token.kind() == DOT);
        if qualified || arguments.children().all(|arg| arg.kind() == WILDCARD_TYPE) {
            return;
        }
        out.push(Diagnostic::new(
            &TYPE_ARGUMENTS_META,
            arguments.text_range(),
            "the type arguments of this record pattern can be left out",
        ));
    }
}

// --- Assignments to pattern variables ---------------------------------------------------

/// A pattern variable is not `final` unless it says so, though nearly none
/// is ever assigned to.
pub(crate) struct FinalPatternVariable;

static FINAL_META: RuleMeta = RuleMeta::new(
    "final-pattern-variable",
    "pattern variables that are not assigned to should be `final`",
)
.checkstyle("FinalPatternVariable")
.opt_in()
.fixable();

/// Where each name is written to in a file, in order.
#[derive(Default)]
struct Writes {
    /// By `=` and the like. This is what Checkstyle looks at.
    assigned: HashMap<String, Vec<TextSize>>,
    /// By `++` and `--`, or in parentheses, which it overlooks.
    otherwise: HashMap<String, Vec<TextSize>>,
}

impl Writes {
    fn of(root: &SyntaxNode) -> Writes {
        let mut writes = Writes::default();
        for node in root.descendants() {
            let is_write = match node.kind() {
                ASSIGN_EXPR => true,
                PREFIX_EXPR | POSTFIX_EXPR => {
                    matches!(ast::operator(&node).as_str(), "++" | "--")
                }
                _ => false,
            };
            let Some(target) = node.children().next().filter(|_| is_write) else {
                continue;
            };
            let Some(name) = variable(&ast::unparenthesized(&target)) else {
                continue;
            };
            let seen = node.kind() == ASSIGN_EXPR && target.kind() == NAME_EXPR;
            let by_name = if seen {
                &mut writes.assigned
            } else {
                &mut writes.otherwise
            };
            by_name
                .entry(name.text().to_string())
                .or_default()
                .push(name.text_range().start());
        }
        // An assignment comes before the ones in its value, but `a` in
        // `(a) = 1` does not come in the order of the nodes.
        for offsets in writes.assigned.values_mut() {
            offsets.sort_unstable();
        }
        writes
    }

    /// Where `name` is assigned to in `range`.
    fn assigned_in(&self, name: &str, range: TextRange) -> &[TextSize] {
        let Some(offsets) = self.assigned.get(name) else {
            return &[];
        };
        let first = offsets.partition_point(|offset| *offset < range.start());
        let end = offsets.partition_point(|offset| *offset < range.end());
        &offsets[first..end]
    }

    /// Whether a name is written to at all, anywhere in the file.
    fn has(&self, name: &str) -> bool {
        self.assigned.contains_key(name) || self.otherwise.contains_key(name)
    }
}

/// Where Checkstyle finds the pattern variable `name` assigned to. It looks
/// only where the nearest `if` or `?:` around the pattern leads: in the
/// first branch of the `if` and the statements that follow it, as long as
/// they are an `if`, an expression or a `return`. For `FinalPatternVariable`
/// it does not go `past_expressions`, but past a lone `;`.
fn assignments<'a>(
    pattern: &SyntaxNode,
    name: &str,
    writes: &'a Writes,
    past_expressions: bool,
) -> Vec<&'a TextSize> {
    let mut found = Vec::new();
    if !writes.assigned.contains_key(name) {
        return found;
    }
    let mut inner = pattern.clone();
    let mut look_in = |node: &SyntaxNode| {
        found.extend(writes.assigned_in(name, node.text_range()));
    };
    for node in pattern.ancestors().skip(1) {
        match node.kind() {
            CONDITIONAL_EXPR => {
                look_in(&node);
                break;
            }
            IF_STMT => {
                let mut branches = node.children().skip(1);
                let then = branches.next();
                if branches.next().as_ref() == Some(&inner) {
                    look_in(&inner);
                    break;
                }
                if let Some(then) = then {
                    look_in(&then);
                }
                for next in node.siblings(Direction::Next).skip(1) {
                    match next.kind() {
                        EMPTY_STMT if !past_expressions => {}
                        IF_STMT => look_in(&next),
                        EXPR_STMT | RETURN_STMT => {
                            look_in(&next);
                            if !past_expressions {
                                break;
                            }
                        }
                        _ => break,
                    }
                }
                break;
            }
            _ => inner = node,
        }
    }
    found
}

/// Whether a pattern is, or is part of, the pattern of an `instanceof`.
fn is_of_instanceof(pattern: &SyntaxNode) -> bool {
    pattern
        .ancestors()
        .skip(1)
        .find(|node| node.kind() != RECORD_PATTERN)
        .is_some_and(|node| node.kind() == INSTANCEOF_EXPR)
}

/// The variables of the patterns after `instanceof` in a file. Those of
/// `case` labels are let be, as Checkstyle has it.
fn tested_variables(root: &SyntaxNode) -> impl Iterator<Item = (SyntaxNode, SyntaxToken)> {
    root.descendants()
        .filter(|node| node.kind() == TYPE_PATTERN && is_of_instanceof(node))
        .filter_map(|pattern| {
            let name = ast::name(&pattern)?;
            Some((pattern, name))
        })
}

impl Rule for FinalPatternVariable {
    fn meta(&self) -> &'static RuleMeta {
        &FINAL_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !ctx.text.contains("instanceof") {
            return;
        }
        let writes = Writes::of(ctx.root);
        for (pattern, name) in tested_variables(ctx.root) {
            if ast::has_modifier(&pattern, FINAL_KW)
                || !assignments(&pattern, name.text(), &writes, false).is_empty()
            {
                continue;
            }
            let mut diagnostic = Diagnostic::new(
                &FINAL_META,
                name.text_range(),
                format!(
                    "the pattern variable `{}` is not assigned to: declare it `final`",
                    name.text()
                ),
            );
            let ty = pattern
                .children_with_tokens()
                .filter_map(NodeOrToken::into_node)
                .find(|child| ast::is_type(child.kind()));
            if let Some(ty) = ty.filter(|_| !writes.has(name.text())) {
                diagnostic = diagnostic.with_fix(
                    "add `final`",
                    vec![Edit::insert(ty.text_range().start(), "final ")],
                );
            }
            out.push(diagnostic);
        }
    }
}

/// A pattern variable is the value that was tested, under the type it was
/// found to have. Giving it another value leaves a name that says one
/// thing and holds another.
pub(crate) struct PatternVariableAssignment;

static ASSIGNMENT_META: RuleMeta = RuleMeta::new(
    "pattern-variable-assignment",
    "the variables of `instanceof` patterns should not be assigned to",
)
.checkstyle("PatternVariableAssignment")
.opt_in();

impl Rule for PatternVariableAssignment {
    fn meta(&self) -> &'static RuleMeta {
        &ASSIGNMENT_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !ctx.text.contains("instanceof") {
            return;
        }
        let writes = Writes::of(ctx.root);
        // An `if` may be looked through for several variables of one name.
        let mut found = BTreeSet::new();
        for (pattern, name) in tested_variables(ctx.root) {
            for start in assignments(&pattern, name.text(), &writes, true) {
                found.insert((*start, name.text().to_string()));
            }
        }
        for (start, name) in found {
            out.push(Diagnostic::new(
                &ASSIGNMENT_META,
                TextRange::at(start, TextSize::of(name.as_str())),
                format!("the pattern variable `{name}` is assigned to: use a variable of its own"),
            ));
        }
    }
}
