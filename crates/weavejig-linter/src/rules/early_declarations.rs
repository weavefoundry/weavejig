//! Local variables that are declared long before they are needed, as PMD
//! sees it. The rule of Checkstyle is in `usage_distance.rs`.

use std::collections::HashMap;

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, TextRange, TextSize};

use super::risky_calls::is_pure_call;
use crate::options::{OptionDefault, OptionSpec};
use crate::types::Types;
use crate::usages::Access;
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, flow, usages};

// --- What happens where ------------------------------------------------------

/// What the statements of a file do, by where they are in it, so that a
/// question about a range of statements takes no walk through them.
struct Events {
    names: usages::Names,
    /// The places where the code of each method, constructor, initializer
    /// or lambda returns or throws, and where it does something that others
    /// may notice, by the body of it. What is done to make an exception
    /// does not count.
    exits: HashMap<SyntaxNode, Vec<SyntaxNode>>,
    effects: HashMap<SyntaxNode, Vec<SyntaxNode>>,
    /// The statements next to each other, where one of them declares a
    /// variable, by the block they are in.
    lists: HashMap<SyntaxNode, Vec<SyntaxNode>>,
}

/// The body of the method or lambda that a node is part of the code of.
fn code_around(node: &SyntaxNode) -> Option<SyntaxNode> {
    node.ancestors()
        .find(|ancestor| matches!(ancestor.kind(), LAMBDA_EXPR | CLASS_BODY))
}

/// Whether evaluating an expression, not counting its parts, may do more
/// than to give a value.
fn has_effect(types: &Types, expr: &SyntaxNode) -> bool {
    match expr.kind() {
        NEW_EXPR | ASSIGN_EXPR => true,
        PREFIX_EXPR | POSTFIX_EXPR => matches!(ast::operator(expr).as_str(), "++" | "--"),
        METHOD_CALL => !is_pure_call(types, expr),
        _ => false,
    }
}

impl Events {
    fn of(root: &SyntaxNode, types: &Types) -> Events {
        let mut found = Events {
            names: usages::Names::of(root),
            exits: HashMap::new(),
            effects: HashMap::new(),
            lists: HashMap::new(),
        };
        let mut thrown = TextRange::empty(root.text_range().start());
        for node in root.descendants() {
            if node.kind() == THROW_STMT {
                thrown = node.text_range();
            }
            let events = match node.kind() {
                LOCAL_VAR_DECL => {
                    if let Some(list) = node.parent() {
                        let statements = || list.children().collect();
                        found.lists.entry(list.clone()).or_insert_with(statements);
                    }
                    continue;
                }
                RETURN_STMT | THROW_STMT => &mut found.exits,
                _ if !thrown.contains_range(node.text_range()) && has_effect(types, &node) => {
                    &mut found.effects
                }
                _ => continue,
            };
            if let Some(code) = code_around(&node) {
                events.entry(code).or_default().push(node);
            }
        }
        found
    }

    /// Where a variable is used first, if it is ever read.
    fn first_use(&self, variable: &SyntaxNode) -> Option<SyntaxNode> {
        let first = self.names.uses(variable).next()?;
        let is_read = self
            .names
            .uses(variable)
            .any(|usage| usages::access(usage) == Access::Read);
        is_read.then(|| first.clone())
    }
}

/// The place among `statements` of the one that has the code at `offset`.
fn index_at(statements: &[SyntaxNode], offset: TextSize) -> usize {
    statements.partition_point(|statement| statement.text_range().end() <= offset)
}

/// The events that are not before `start`.
fn from(events: Option<&Vec<SyntaxNode>>, start: TextSize) -> &[SyntaxNode] {
    events.map_or(&[], |events| {
        let next = events.partition_point(|event| event.text_range().start() < start);
        &events[next..]
    })
}

/// The local variables that are declared by statements of their own.
fn local_variables(root: &SyntaxNode) -> impl Iterator<Item = (SyntaxNode, SyntaxNode)> {
    root.descendants()
        .filter(|node| {
            node.kind() == LOCAL_VAR_DECL
                && node
                    .parent()
                    .is_some_and(|parent| matches!(parent.kind(), BLOCK | SWITCH_GROUP))
        })
        .flat_map(|statement| {
            let variables: Vec<_> = statement
                .children()
                .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                .map(|variable| (statement.clone(), variable))
                .collect();
            variables
        })
}

/// The local variable that an assignment, or an increment, is for.
fn assigned_local(types: &Types, effect: &SyntaxNode) -> Option<SyntaxNode> {
    let target = effect.children().next().filter(|target| {
        matches!(effect.kind(), ASSIGN_EXPR | PREFIX_EXPR | POSTFIX_EXPR)
            && target.kind() == NAME_EXPR
    })?;
    let declared = types.variable(&target, &ast::name_text(&target))?.node?;
    let is_local = declared
        .parent()
        .is_some_and(|parent| parent.kind() == LOCAL_VAR_DECL);
    is_local.then_some(declared)
}

/// Whether a value may be another one, or have another effect, when it is
/// asked for later. What it does to local variables does not count.
fn is_bound_to_its_place(types: &Types, value: &SyntaxNode) -> bool {
    value
        .descendants()
        .any(|part| has_effect(types, &part) && assigned_local(types, &part).is_none())
}

// --- PrematureDeclaration ----------------------------------------------------

/// A variable that is declared before a statement that may return is
/// computed for nothing when that happens.
pub(crate) struct PrematureDeclaration;

static PREMATURE_META: RuleMeta = RuleMeta::new(
    "premature-declaration",
    "variables should not be declared before a statement that may return without using them",
)
.pmd("codestyle", "PrematureDeclaration")
.opt_in();

/// Whether an effect may change a value that is made of `variables`.
fn may_change(types: &Types, effect: &SyntaxNode, variables: &[SyntaxNode]) -> bool {
    assigned_local(types, effect).is_none_or(|variable| variables.contains(&variable))
}

/// The variables that a value reads and the file declares.
fn variables_of(types: &Types, value: &SyntaxNode) -> Vec<SyntaxNode> {
    value
        .descendants()
        .filter(|part| part.kind() == NAME_EXPR)
        .filter_map(|name| types.variable(&name, &ast::name_text(&name))?.node)
        .collect()
}

/// Whether a value is made of variables, which may change.
fn reads_variables(types: &Types, value: &SyntaxNode) -> bool {
    value.descendants().any(|part| match part.kind() {
        FIELD_ACCESS => true,
        // An operand is a variable, whatever its name looks like.
        NAME_EXPR => {
            let is_operand = part
                .parent()
                .is_some_and(|parent| parent.kind() == BINARY_EXPR);
            is_operand || types.class_named(&part).is_none()
        }
        _ => false,
    })
}

/// The line of the statement that may leave the method before a variable
/// is used, if the declaration could be moved behind it.
fn exit_before_use(
    ctx: &Context<'_>,
    events: &Events,
    statement: &SyntaxNode,
    variable: &SyntaxNode,
) -> Option<u32> {
    let after = statement.text_range().end();
    let code = code_around(statement)?;
    let exit = from(events.exits.get(&code), after).first()?;
    let exit = exit.text_range().start();
    let statements = events.lists.get(&statement.parent()?)?;
    let passed = statements.get(index_at(statements, exit))?;
    let first_use = events.first_use(variable)?;
    if first_use.text_range().start() < passed.text_range().end() {
        return None;
    }
    let types = ctx.types();
    if let Some(value) = flow::initializer(variable) {
        let changes = || {
            let variables = variables_of(types, &value);
            from(events.effects.get(&code), after)
                .iter()
                .take_while(|effect| effect.text_range().start() < passed.text_range().end())
                .any(|effect| may_change(types, effect, &variables))
        };
        if is_bound_to_its_place(types, &value) || reads_variables(types, &value) && changes() {
            return None;
        }
    }
    Some(ctx.first_line(passed))
}

impl Rule for PrematureDeclaration {
    fn meta(&self) -> &'static RuleMeta {
        &PREMATURE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let events = Events::of(ctx.root, ctx.types());
        for (statement, variable) in local_variables(ctx.root) {
            let Some(line) = exit_before_use(ctx, &events, &statement, &variable) else {
                continue;
            };
            let Some(name) = ast::name(&variable) else {
                continue;
            };
            out.push(Diagnostic::new(
                &PREMATURE_META,
                name.text_range(),
                format!(
                    "`{}` is not needed if the method ends on line {line}: declare it after that",
                    name.text()
                ),
            ));
        }
    }
}

// --- VariableDeclarationUsageDistance ------------------------------------------

/// A variable is easier to follow when it is declared where it is used
/// first.
pub(crate) struct VariableDeclarationUsageDistancePmd;

static DISTANCE_META: RuleMeta = RuleMeta::new(
    "variable-declaration-usage-distance-pmd",
    "local variables should be declared close to where they are first used, as PMD counts",
)
.pmd("codestyle", "VariableDeclarationUsageDistance")
.opt_in()
.options(&[OptionSpec {
    name: "max-distance",
    default: OptionDefault::Int(7),
    help: "the greatest distance that is not reported, in statements",
}]);

/// The number of statements from the one that declares a variable to its
/// first use. The declarations that come right after it do not count.
fn distance(events: &Events, statement: &SyntaxNode, variable: &SyntaxNode) -> Option<usize> {
    let statements = events.lists.get(&statement.parent()?)?;
    let first_use = events.first_use(variable)?.text_range().start();
    let declared = index_at(statements, statement.text_range().start());
    let used = index_at(statements, first_use);
    let first_other = statements
        .get(declared..used)?
        .iter()
        .position(|statement| statement.kind() != LOCAL_VAR_DECL)?;
    Some(used - declared - first_other + 1)
}

impl Rule for VariableDeclarationUsageDistancePmd {
    fn meta(&self) -> &'static RuleMeta {
        &DISTANCE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let max = ctx.options.int("max-distance");
        let events = Events::of(ctx.root, ctx.types());
        for (statement, variable) in local_variables(ctx.root) {
            if ast::has_modifier(&statement, FINAL_KW) {
                continue;
            }
            let distance = distance(&events, &statement, &variable).unwrap_or(0);
            if i64::try_from(distance).is_ok_and(|distance| distance <= max)
                || flow::initializer(&variable)
                    .is_some_and(|value| is_bound_to_its_place(ctx.types(), &value))
            {
                continue;
            }
            let Some(name) = ast::name(&variable) else {
                continue;
            };
            out.push(Diagnostic::new(
                &DISTANCE_META,
                name.text_range(),
                format!(
                    "`{}` is first used {distance} statements after its declaration",
                    name.text()
                ),
            ));
        }
    }
}
