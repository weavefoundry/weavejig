use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange, child_node, child_token, last_token,
};

use super::loops::{for_parts, loop_condition};
use crate::ast;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// A `case` whose statements run on into the next `case`, without a comment
/// saying that this is meant: `// fall through`, as the last comment before
/// the next `case`.
pub(crate) struct FallThrough;

static META: RuleMeta = RuleMeta::new(
    "fall-through",
    "a `case` should not fall through to the next without a comment saying so",
)
.checkstyle("FallThrough")
.pmd("errorprone", "ImplicitSwitchFallThrough")
.options(&[
    OptionSpec {
        name: "relief-pattern",
        default: OptionDefault::Regex("falls?[ -]?thr(u|ough)"),
        help: "what a comment must match to allow falling through",
    },
    OptionSpec {
        name: "check-last-case-group",
        default: OptionDefault::Bool(false),
        help: "also require the last group of a `switch` not to run off its end",
    },
]);

impl Rule for FallThrough {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[SWITCH_GROUP]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let next = node.next_sibling();
        if next.is_none() && !ctx.options.bool("check-last-case-group") {
            return;
        }
        let Some(last) = ast::statements(node).pop() else {
            return;
        };
        if ends_group(&last, node) || has_relief_comment(&last, ctx) {
            return;
        }
        // Reported where control arrives: the next label. The last group
        // has none after it, and is reported at its own.
        let at = child_node(next.as_ref().unwrap_or(node), CASE_LABEL).and_then(|label| {
            ast::tokens(&label).find(|token| matches!(token.kind(), CASE_KW | DEFAULT_KW))
        });
        let Some(at) = at else {
            return;
        };
        out.push(Diagnostic::new(
            &META,
            at.text_range(),
            "the previous `case` falls through to here",
        ));
    }
}

/// What a `break` and a `continue` do to the statement that is looked at.
#[derive(Debug, Clone, Copy)]
struct Exits {
    /// A `break` leaves it, which it does not inside a nested loop or
    /// `switch`.
    breaks: bool,
    /// A `continue` leaves it, which it does not inside a nested loop.
    continues: bool,
    /// Where the group is. One with a label from outside leaves the group
    /// wherever it is.
    group: TextRange,
}

impl Exits {
    fn leaves_group(self, jump: &SyntaxNode) -> bool {
        let Some(label) = child_token(jump, IDENT) else {
            return false;
        };
        jump.ancestors()
            .take_while(|node| self.group.contains_range(node.text_range()))
            .filter(|node| node.kind() == LABELED_STMT)
            .filter_map(|node| child_token(&node, IDENT))
            .all(|own| own.text() != label.text())
    }
}

/// Whether control cannot run past the end of a group of a `switch`, whose
/// last statement is `last`.
pub(super) fn ends_group(last: &SyntaxNode, group: &SyntaxNode) -> bool {
    let exits = Exits {
        breaks: true,
        continues: true,
        group: group.text_range(),
    };
    terminates(last, exits)
}

/// Whether control cannot run past the end of `statement`.
fn terminates(statement: &SyntaxNode, exits: Exits) -> bool {
    let recurse = |node: &SyntaxNode| terminates(node, exits);
    match statement.kind() {
        RETURN_STMT | THROW_STMT | YIELD_STMT => true,
        BREAK_STMT => exits.breaks || exits.leaves_group(statement),
        CONTINUE_STMT => exits.continues || exits.leaves_group(statement),
        BLOCK => statement
            .children()
            .last()
            .is_some_and(|last| recurse(&last)),
        LABELED_STMT | SYNCHRONIZED_STMT => statement
            .children()
            .last()
            .is_some_and(|last| recurse(&last)),
        IF_STMT => {
            // Children: the condition, the `then` branch and the `else` one.
            let branches: Vec<SyntaxNode> = statement.children().skip(1).collect();
            branches.len() == 2 && branches.iter().all(recurse)
        }
        WHILE_STMT | DO_STMT | FOR_STMT | FOREACH_STMT => {
            let body = match statement.kind() {
                DO_STMT => statement.children().next(),
                _ => statement.children().last(),
            };
            let in_loop = Exits {
                breaks: false,
                continues: false,
                ..exits
            };
            body.is_some_and(|body| {
                terminates(&body, in_loop)
                    || (is_endless(statement) && !ends_in_break(&body, in_loop))
            })
        }
        TRY_STMT => {
            let finally = child_node(statement, FINALLY_CLAUSE).and_then(|f| child_node(&f, BLOCK));
            if finally.is_some_and(|block| recurse(&block)) {
                return true;
            }
            let body = child_node(statement, BLOCK);
            let catches = statement
                .children()
                .filter(|child| child.kind() == CATCH_CLAUSE)
                .filter_map(|clause| child_node(&clause, BLOCK));
            body.is_some_and(|body| recurse(&body))
                && catches.into_iter().all(|block| recurse(&block))
        }
        SWITCH_STMT => {
            let Some(block) = child_node(statement, SWITCH_BLOCK) else {
                return false;
            };
            let mut entries = block.children().peekable();
            if entries.peek().is_none() {
                return false;
            }
            entries.all(|entry| {
                ast::statements(&entry).pop().is_some_and(|last| {
                    let exits = Exits {
                        breaks: false,
                        ..exits
                    };
                    terminates(&last, exits)
                })
            })
        }
        _ => false,
    }
}

/// Whether a loop goes on until something in it leaves it: its condition
/// is the word `true`, or it is a `for` without one.
fn is_endless(statement: &SyntaxNode) -> bool {
    let condition = match statement.kind() {
        FOR_STMT => match for_parts(statement).condition {
            Some(condition) => condition,
            None => return true,
        },
        WHILE_STMT | DO_STMT => match loop_condition(statement) {
            Some(condition) => condition,
            None => return false,
        },
        _ => return false,
    };
    ast::is_literal(&condition, TRUE_KW)
}

/// Whether the body of an endless loop ends in a `break` that ends the
/// loop: as its last statement, or in a branch of an `if` that is. A
/// `break` further up is not looked for, as Checkstyle does not either.
fn ends_in_break(body: &SyntaxNode, in_loop: Exits) -> bool {
    let breaking = Exits {
        breaks: true,
        ..in_loop
    };
    if body.kind() != BLOCK {
        return body.kind() != IF_STMT && terminates(body, breaking);
    }
    let Some(last) = body.children().last() else {
        return false;
    };
    if last.kind() != IF_STMT {
        return terminates(&last, breaking);
    }
    let branches: Vec<SyntaxNode> = last.children().skip(1).collect();
    branches.iter().any(|branch| terminates(branch, breaking))
        && !branches.iter().any(|branch| terminates(branch, in_loop))
}

/// Whether the last comment between the group's last statement and the next
/// label says that falling through is meant.
fn has_relief_comment(last: &SyntaxNode, ctx: &Context<'_>) -> bool {
    let mut relief = false;
    let mut token = last_token(last).and_then(|token| token.next_token());
    while let Some(current) = token.filter(|token| token.kind().is_trivia()) {
        if current.kind().is_comment() {
            relief = ctx.options.matches("relief-pattern", current.text());
        }
        token = current.next_token();
    }
    relief
}
