//! Rules about `switch` as Java has it since version 14: rules with `->`,
//! patterns, guards, and a `case` for `null`.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node, child_token};

use super::fall_through::ends_group;
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// The labels of a `switch`, without those of one inside it.
fn labels(switch: &SyntaxNode) -> Vec<SyntaxNode> {
    child_node(switch, SWITCH_BLOCK)
        .into_iter()
        .flat_map(|block| block.children())
        .flat_map(|entry| entry.children())
        .filter(|child| child.kind() == CASE_LABEL)
        .collect()
}

fn is_pattern(node: &SyntaxNode) -> bool {
    matches!(node.kind(), TYPE_PATTERN | RECORD_PATTERN)
}

// --- `->` instead of `:` --------------------------------------------------------

/// A `switch` with `case X:` in which no group runs on into the next can be
/// written with `case X ->`, which needs no `break` and cannot fall
/// through.
pub(crate) struct UseEnhancedSwitch;

static ENHANCED_META: RuleMeta = RuleMeta::new(
    "use-enhanced-switch",
    "a `switch` that never falls through should be written with `->`",
)
.checkstyle("UseEnhancedSwitch")
.opt_in();

impl Rule for UseEnhancedSwitch {
    fn meta(&self) -> &'static RuleMeta {
        &ENHANCED_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[SWITCH_STMT, SWITCH_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let groups: Vec<SyntaxNode> = child_node(node, SWITCH_BLOCK)
            .into_iter()
            .flat_map(|block| block.children())
            .collect();
        let Some((_, before_last)) = groups.split_last() else {
            return;
        };
        let never_falls_through = groups.iter().all(|group| group.kind() == SWITCH_GROUP)
            && before_last.iter().all(|group| {
                ast::statements(group)
                    .pop()
                    .is_some_and(|last| ends_group(&last, group))
            });
        if let Some(keyword) = child_token(node, SWITCH_KW).filter(|_| never_falls_through) {
            out.push(Diagnostic::new(
                &ENHANCED_META,
                keyword.text_range(),
                "no `case` of this `switch` falls through: write it with `->`",
            ));
        }
    }
}

// --- Guards ------------------------------------------------------------------------

/// `case Circle c -> { if (c.r() > 0) draw(c); }` does nothing for the
/// circles its `if` turns away; `case Circle c when c.r() > 0` says so
/// where the case is chosen.
pub(crate) struct WhenShouldBeUsed;

static WHEN_META: RuleMeta = RuleMeta::new(
    "when-should-be-used",
    "a `case` that is one `if` should have its condition after `when`",
)
.checkstyle("WhenShouldBeUsed")
.opt_in();

impl Rule for WhenShouldBeUsed {
    fn meta(&self) -> &'static RuleMeta {
        &WHEN_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[SWITCH_RULE]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(label) = child_node(node, CASE_LABEL) else {
            return;
        };
        let Some(body) = child_node(node, BLOCK) else {
            return;
        };
        let mut statements = body.children().filter(|child| child.kind() != EMPTY_STMT);
        let only_an_if = statements
            .next()
            .is_some_and(|first| first.kind() == IF_STMT && child_token(&first, ELSE_KW).is_none())
            && statements.next().is_none();
        if !only_an_if || !label.children().any(|child| is_pattern(&child)) {
            return;
        }
        if let Some(keyword) = child_token(&label, CASE_KW) {
            out.push(Diagnostic::new(
                &WHEN_META,
                keyword.text_range(),
                "this `case` is a single `if`: put its condition after `when`",
            ));
        }
    }
}

// --- `case null` -------------------------------------------------------------------

/// A `switch` throws for `null` unless it has a case for it (Java 21). What
/// is switched on may be `null` where the labels are patterns or strings;
/// that an enum is switched on cannot be seen without types.
pub(crate) struct MissingNullCaseInSwitch;

static NULL_CASE_META: RuleMeta = RuleMeta::new(
    "missing-null-case-in-switch",
    "a `switch` over strings or patterns should have a `case null`",
)
.checkstyle("MissingNullCaseInSwitch")
.opt_in();

impl Rule for MissingNullCaseInSwitch {
    fn meta(&self) -> &'static RuleMeta {
        &NULL_CASE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[SWITCH_STMT, SWITCH_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let mut takes_references = false;
        for label in labels(node) {
            for child in label.children().filter(|child| child.kind() != GUARD) {
                if ast::is_literal(&child, NULL_KW) {
                    return;
                }
                takes_references |= is_pattern(&child)
                    || child
                        .descendants()
                        .any(|part| ast::is_literal(&part, STRING_LITERAL));
            }
        }
        if let Some(keyword) = child_token(node, SWITCH_KW).filter(|_| takes_references) {
            out.push(Diagnostic::new(
                &NULL_CASE_META,
                keyword.text_range(),
                "this `switch` throws for `null`: add a `case null`",
            ));
        }
    }
}
