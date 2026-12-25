//! Enums: how to compare them and how to switch over them.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node, child_token};

use crate::types::{Type, Types};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// An enum has one object for each constant, so `==` is as good as
/// `equals`. Better, even: it does not mind `null`, and does not compile
/// where the two can never be equal.
pub(crate) struct EnumComparison;

static COMPARISON_META: RuleMeta = RuleMeta::new(
    "enum-comparison",
    "compare enum constants with `==`, not `equals`",
)
.pmd("bestpractices", "EnumComparison")
.opt_in();

impl Rule for EnumComparison {
    fn meta(&self) -> &'static RuleMeta {
        &COMPARISON_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, args)) = ast::call(node) else {
            return;
        };
        let args = ast::arguments(&args);
        let ([argument], "equals") = (args.as_slice(), name.text()) else {
            return;
        };
        let types = ctx.types();
        let is_enum = |ty: &Type| types.is_a(ty, "java.lang.Enum");
        let of_receiver = match ast::receiver(node) {
            Some(receiver) => is_enum(&types.of(&receiver)),
            // The class around, the first that has an `equals`: any does.
            None => {
                ast::enclosing_type(node).is_some_and(|class| is_enum(&types.declared_by(&class)))
            }
        };
        if of_receiver || is_enum(&types.of(argument)) {
            out.push(Diagnostic::new(
                &COMPARISON_META,
                node.text_range(),
                "enum constants can be compared with `==`",
            ));
        }
    }
}

/// A `switch` that has every constant of an enum, or every class of a sealed
/// type, has no use for `default`. Without it, the compiler can tell which
/// switches a new constant is missing from.
pub(crate) struct ExhaustiveSwitchHasDefault;

static HAS_DEFAULT_META: RuleMeta = RuleMeta::new(
    "exhaustive-switch-has-default",
    "a `switch` that covers every case should have no `default`",
)
.pmd("bestpractices", "ExhaustiveSwitchHasDefault")
.opt_in();

/// The labels of a switch, without those of switches inside it.
fn labels(switch: &SyntaxNode) -> Vec<SyntaxNode> {
    child_node(switch, SWITCH_BLOCK)
        .iter()
        .flat_map(SyntaxNode::children)
        .flat_map(|branch| branch.children().collect::<Vec<_>>())
        .filter(|child| child.kind() == CASE_LABEL)
        .collect()
}

/// The direct subclasses of a sealed class, which have to be in the file to
/// be known.
fn permitted(types: &Types, sealed: &SyntaxNode) -> Vec<Type> {
    if let Some(clause) = child_node(sealed, PERMITS_CLAUSE) {
        let named = clause.children().filter(|ty| ast::is_type(ty.kind()));
        return named.map(|ty| types.written(&ty)).collect();
    }
    let this = types.declared_by(sealed);
    let is_direct = |class: &SyntaxNode| {
        types
            .supertypes(&types.declared_by(class))
            .iter()
            .any(|ty| ty.class_name() == this.class_name())
    };
    sealed
        .ancestors()
        .last()
        .iter()
        .flat_map(SyntaxNode::descendants)
        .filter(|node| node.kind().is_type_decl() && is_direct(node))
        .map(|class| types.declared_by(&class))
        .collect()
}

/// Whether the patterns of types `covered` match every instance of `ty`,
/// which is sealed.
fn covers(types: &Types, covered: &[Type], ty: &Type, depth: usize) -> bool {
    if covered
        .iter()
        .any(|pattern| types.is_subtype(ty, pattern) == Some(true))
    {
        return depth > 0;
    }
    let Some(class) = types.declaration(ty) else {
        return false;
    };
    // A sealed class that is not abstract has instances of its own.
    let can_be_split = ast::sealed_modifier(class).is_some()
        && (class.kind() == INTERFACE_DECL || ast::has_modifier(class, ABSTRACT_KW));
    can_be_split
        && depth < 10
        && permitted(types, class)
            .iter()
            .all(|subclass| covers(types, covered, subclass, depth + 1))
}

/// Whether a statement gives a value to a `final` variable of its method or
/// class. The compiler sees that it always does only if there is a
/// `default`.
fn assigns_final(types: &Types, statement: &SyntaxNode) -> bool {
    let assignments = statement
        .descendants()
        .filter(|node| node.kind() == ASSIGN_EXPR);
    assignments
        .filter_map(|assignment| types.referenced(&assignment.children().next()?)?.node)
        .filter(|variable| !statement.text_range().contains_range(variable.text_range()))
        .filter_map(|variable| variable.parent())
        .any(|declaration| ast::has_modifier(&declaration, FINAL_KW))
}

impl Rule for ExhaustiveSwitchHasDefault {
    fn meta(&self) -> &'static RuleMeta {
        &HAS_DEFAULT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[SWITCH_STMT, SWITCH_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let labels = labels(node);
        let is_default = |label: &SyntaxNode| child_token(label, DEFAULT_KW).is_some();
        if !labels.iter().any(is_default) {
            return;
        }
        let values: Vec<SyntaxNode> = labels
            .iter()
            .filter(|label| child_node(label, GUARD).is_none())
            .flat_map(SyntaxNode::children)
            .collect();
        // What `default` does for `null` is something else.
        if values.iter().any(Types::is_null) {
            return;
        }
        let Some(selector) = node.children().next() else {
            return;
        };
        let types = ctx.types();
        if node.kind() == SWITCH_STMT && assigns_final(types, node) {
            return;
        }
        let ty = types.of(&selector);
        let is_exhaustive = match types.enum_constants(&ty) {
            Some(constants) => {
                let named: Vec<String> = values
                    .iter()
                    .filter_map(|value| {
                        let name = ast::tokens(value).filter(|token| token.kind() == IDENT);
                        Some(name.last()?.text().to_string())
                    })
                    .collect();
                constants.iter().all(|constant| named.contains(constant))
            }
            None => {
                let covered: Vec<Type> = values
                    .iter()
                    .filter(|value| value.kind() == TYPE_PATTERN)
                    .map(|pattern| types.variable_type(pattern))
                    .collect();
                covers(types, &covered, &ty, 0)
            }
        };
        if is_exhaustive && let Some(keyword) = child_token(node, SWITCH_KW) {
            out.push(Diagnostic::new(
                &HAS_DEFAULT_META,
                keyword.text_range(),
                "this `switch` covers every case; without the `default`, a new one would be missed at compile time",
            ));
        }
    }
}
