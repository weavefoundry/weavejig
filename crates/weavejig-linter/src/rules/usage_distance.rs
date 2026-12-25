use std::collections::HashMap;

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, TextRange, TextSize, child_node, first_token};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// A local variable is easier to follow when it is declared where it is
/// used first. The distance between the two is counted in statements.
pub(crate) struct VariableDeclarationUsageDistance;

static META: RuleMeta = RuleMeta::new(
    "variable-declaration-usage-distance",
    "local variables should be declared close to where they are first used",
)
.checkstyle("VariableDeclarationUsageDistance")
.opt_in()
.options(&[
    OptionSpec {
        name: "allowed-distance",
        default: OptionDefault::Int(3),
        help: "the greatest distance that is not reported, in statements",
    },
    OptionSpec {
        name: "ignore-variable-pattern",
        default: OptionDefault::Regex("^$"),
        help: "variables with a matching name are not checked",
    },
    OptionSpec {
        name: "validate-between-scopes",
        default: OptionDefault::Bool(false),
        help: "also count the statements of the block a variable is first used in, where that is inside another",
    },
    OptionSpec {
        name: "ignore-final",
        default: OptionDefault::Bool(true),
        help: "do not check `final` variables",
    },
]);

/// Where each name occurs in a file, in order: whatever it names there, as
/// Checkstyle does not tell a method or a field from a variable of the same
/// name.
struct Names(HashMap<String, Vec<TextSize>>);

impl Names {
    fn of(root: &SyntaxNode) -> Names {
        let mut names: HashMap<String, Vec<TextSize>> = HashMap::new();
        for token in root
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .filter(|token| token.kind() == IDENT)
        {
            let at = token.text_range().start();
            match names.get_mut(token.text()) {
                Some(offsets) => offsets.push(at),
                None => {
                    names.insert(token.text().to_string(), vec![at]);
                }
            }
        }
        Names(names)
    }

    /// The first place `name` occurs in `range`.
    fn first_in(&self, name: &str, range: TextRange) -> Option<TextSize> {
        let offsets = self.0.get(name)?;
        let next = offsets.partition_point(|offset| *offset < range.start());
        offsets.get(next).copied().filter(|at| *at < range.end())
    }

    fn is_in(&self, name: &str, node: &SyntaxNode) -> bool {
        self.first_in(name, node.text_range()).is_some()
    }
}

/// What a statement is to the distance across it.
#[derive(Debug, Clone, PartialEq)]
enum Step {
    /// A variable is declared, which does not count.
    Declaration,
    /// A method is called on this.
    CallOn(String),
    Other,
}

/// A statement, or one of the variables of a declaration.
struct Item {
    node: SyntaxNode,
    range: TextRange,
    step: Step,
}

/// What a receiver is called when calls on it are compared. Of a call, an
/// array element and an object that is created, Checkstyle sees that it is
/// one, but not of what.
fn receiver_name(receiver: &SyntaxNode) -> String {
    match receiver.kind() {
        METHOD_CALL | PAREN_EXPR | CAST_EXPR => "(".to_string(),
        ARRAY_ACCESS => "[".to_string(),
        NEW_EXPR => ast::declared_type(receiver).map_or("new".to_string(), |ty| {
            format!("new {}", ast::name_text(&ty))
        }),
        _ => ast::compact(receiver),
    }
}

fn step(statement: &SyntaxNode) -> Step {
    let call = statement
        .children()
        .next()
        .filter(|expr| statement.kind() == EXPR_STMT && expr.kind() == METHOD_CALL);
    match call.and_then(|call| ast::receiver(&call)) {
        Some(receiver) => Step::CallOn(receiver_name(&receiver)),
        None => Step::Other,
    }
}

fn items(statements: impl Iterator<Item = SyntaxNode>) -> Vec<Item> {
    let mut items = Vec::new();
    for statement in statements {
        if statement.kind() == LOCAL_VAR_DECL {
            let mut start = statement.text_range().start();
            for variable in statement.children() {
                if variable.kind() == VARIABLE_DECLARATOR {
                    let range = TextRange::new(start, variable.text_range().end());
                    start = range.end();
                    items.push(Item {
                        node: variable,
                        range,
                        step: Step::Declaration,
                    });
                }
            }
        } else {
            items.push(Item {
                range: statement.text_range(),
                step: step(&statement),
                node: statement,
            });
        }
    }
    items
}

/// The distance from a declaration on, as it is counted.
#[derive(Default)]
struct Distance {
    counted: i64,
    /// Whether every statement so far calls a method on the same thing,
    /// and on what. Such a run, which often sets something up, is let be
    /// up to a use at its end.
    run: Run,
}

#[derive(Default)]
enum Run {
    #[default]
    NotStarted,
    On(String),
    Broken,
}

impl Run {
    /// Whether a call of a method on `name` would go on with the run.
    fn takes(&self, name: &str) -> bool {
        match self {
            Run::NotStarted => true,
            Run::On(started) => started == name,
            Run::Broken => false,
        }
    }
}

impl Distance {
    fn pass(&mut self, item: &Item) {
        match &item.step {
            Step::Declaration => return,
            Step::CallOn(name) if self.run.takes(name) => {
                if matches!(self.run, Run::NotStarted) {
                    self.run = Run::On(name.clone());
                }
            }
            _ => self.run = Run::Broken,
        }
        // A lone `;` ends a run, but does not count.
        if item.node.kind() != EMPTY_STMT {
            self.counted += 1;
        }
    }

    /// The distance to a use in `item`.
    fn to(&self, item: &Item) -> i64 {
        let ends_run = match &item.step {
            Step::Declaration => !matches!(self.run, Run::Broken),
            Step::CallOn(name) => self.run.takes(name),
            Step::Other => false,
        };
        if ends_run { 0 } else { self.counted + 1 }
    }
}

/// Where the statements go on that lead to a use inside a statement.
enum Inside {
    /// In these.
    Statements(Vec<SyntaxNode>),
    /// Nowhere: the use is in the head of the statement, or in several of
    /// its branches, so the variable cannot be declared any further in.
    Here,
    /// The use is in the statement itself.
    Statement,
}

/// The statements of a branch.
fn statements_of(branch: SyntaxNode) -> Inside {
    match branch.kind() {
        BLOCK => Inside::Statements(branch.children().collect()),
        _ => Inside::Statements(vec![branch]),
    }
}

/// Goes into the only one of `branches` that uses `name`.
fn only_branch(
    head_uses: bool,
    branches: impl Iterator<Item = SyntaxNode>,
    uses: impl Fn(&SyntaxNode) -> bool,
) -> Inside {
    let mut using = branches.filter(|branch| uses(branch));
    match (using.next(), using.next()) {
        (Some(branch), None) if !head_uses => statements_of(branch),
        _ => Inside::Here,
    }
}

fn inside(statement: &SyntaxNode, uses: impl Fn(&SyntaxNode) -> bool) -> Inside {
    let children = || statement.children();
    match statement.kind() {
        BLOCK => Inside::Statements(children().collect()),
        LABELED_STMT => Inside::Statements(children().collect()),
        IF_STMT => {
            let head_uses = children().next().is_some_and(|condition| uses(&condition));
            only_branch(head_uses, children().skip(1), uses)
        }
        WHILE_STMT | FOR_STMT | FOREACH_STMT | DO_STMT => {
            let body = match statement.kind() {
                DO_STMT => children().next(),
                _ => children().last(),
            };
            let head_uses = children().any(|child| Some(&child) != body.as_ref() && uses(&child));
            let body = body.filter(|body| body.kind() != EXPR_STMT);
            only_branch(head_uses, body.into_iter(), uses)
        }
        TRY_STMT => {
            let head_uses = child_node(statement, RESOURCE_LIST).is_some_and(|list| uses(&list));
            let blocks = children().filter_map(|child| match child.kind() {
                BLOCK => Some(child),
                CATCH_CLAUSE | FINALLY_CLAUSE => child_node(&child, BLOCK),
                _ => None,
            });
            only_branch(head_uses, blocks, uses)
        }
        SWITCH_STMT => {
            let head_uses = children().next().is_some_and(|selector| uses(&selector));
            let entries: Vec<SyntaxNode> = child_node(statement, SWITCH_BLOCK)
                .into_iter()
                .flat_map(|block| block.children())
                .filter(|entry| uses(entry))
                .collect();
            match entries.as_slice() {
                [entry] if !head_uses && entry.kind() == SWITCH_GROUP => {
                    Inside::Statements(ast::statements(entry))
                }
                [entry] if !head_uses => {
                    only_branch(false, child_node(entry, BLOCK).into_iter(), uses)
                }
                _ => Inside::Here,
            }
        }
        RETURN_STMT => {
            // `return () -> { ... };`
            let body = children()
                .next()
                .filter(|value| value.kind() == LAMBDA_EXPR)
                .and_then(|lambda| child_node(&lambda, BLOCK));
            body.map_or(Inside::Statement, statements_of)
        }
        _ => Inside::Statement,
    }
}

/// The distance to the first use of `name` in `items`, which follow its
/// declaration, or `None` where Checkstyle does not count one.
fn distance(items: &[Item], name: &str, names: &Names, between_scopes: bool) -> Option<i64> {
    let mut distance = Distance::default();
    let mut nested;
    let mut items = items;
    loop {
        let end = items.last()?.range.end();
        let using = names.first_in(name, TextRange::new(items.first()?.range.start(), end))?;
        let at = items.partition_point(|item| item.range.end() <= using);
        let (before, rest) = items.split_at(at);
        let (item, after) = rest.split_first()?;
        for passed in before {
            distance.pass(passed);
        }
        if !between_scopes {
            // A use in a block of its own is not looked at.
            let mut statement = item.node.clone();
            while let Some(labeled) = statement
                .children()
                .next()
                .filter(|_| statement.kind() == LABELED_STMT)
            {
                statement = labeled;
            }
            let in_block = matches!(statement.kind(), BLOCK | SYNCHRONIZED_STMT);
            return (!in_block).then(|| distance.to(item));
        }
        let used_after = after.last().is_some_and(|last| {
            let rest = TextRange::new(item.range.end(), last.range.end());
            names.first_in(name, rest).is_some()
        });
        if used_after {
            return Some(distance.to(item));
        }
        let uses = |node: &SyntaxNode| names.is_in(name, node);
        if item.node.kind() == SYNCHRONIZED_STMT {
            // The lock counts as a statement.
            if item.node.children().next().is_some_and(|lock| uses(&lock)) {
                return Some(distance.counted + 1);
            }
            distance.counted += 1;
            distance.run = Run::Broken;
        }
        let statements = match inside(&item.node, uses) {
            Inside::Statements(statements) => statements,
            Inside::Here => return Some(distance.counted),
            Inside::Statement if item.node.kind() == SYNCHRONIZED_STMT => {
                child_node(&item.node, BLOCK)?.children().collect()
            }
            Inside::Statement => return Some(distance.to(item)),
        };
        nested = self::items(statements.into_iter());
        items = &nested;
    }
}

impl Rule for VariableDeclarationUsageDistance {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let names = Names::of(ctx.root);
        for scope in ctx.root.descendants() {
            if matches!(scope.kind(), BLOCK | SWITCH_GROUP) {
                check_scope(
                    &items(ast::statements(&scope).into_iter()),
                    &names,
                    ctx,
                    out,
                );
            }
        }
    }
}

fn check_scope(items: &[Item], names: &Names, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
    let allowed = ctx.options.int("allowed-distance");
    for (index, item) in items.iter().enumerate() {
        if item.node.kind() != VARIABLE_DECLARATOR {
            continue;
        }
        let (Some(name), Some(declaration)) = (ast::name(&item.node), item.node.parent()) else {
            continue;
        };
        if ctx.options.matches("ignore-variable-pattern", name.text())
            || (ctx.options.bool("ignore-final") && ast::has_modifier(&declaration, FINAL_KW))
        {
            continue;
        }
        let distance = distance(
            &items[index + 1..],
            name.text(),
            names,
            ctx.options.bool("validate-between-scopes"),
        );
        let Some(distance) = distance.filter(|distance| *distance > allowed) else {
            continue;
        };
        let at = first_token(&declaration).map_or(name.text_range(), |first| first.text_range());
        out.push(Diagnostic::new(
            &META,
            at,
            format!(
                "`{}` is first used {distance} statements after its declaration: move the declaration closer",
                name.text()
            ),
        ));
    }
}
