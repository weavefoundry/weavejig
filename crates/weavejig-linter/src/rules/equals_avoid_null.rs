use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, first_token};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta, ast, scope};

/// `name.equals("literal")` throws if `name` is null; `"literal".equals(name)`
/// is simply false. So a string literal goes on the left of `equals` and
/// `equalsIgnoreCase`.
///
/// Only variables and fields that this file declares as `String` are
/// reported: for anything else, `equals` may not be `String`'s.
pub(crate) struct EqualsAvoidNull;

static META: RuleMeta = RuleMeta::new(
    "equals-avoid-null",
    "string literals should be on the left side of `equals`",
)
.checkstyle("EqualsAvoidNull")
.opt_in()
.fixable()
.options(&[OptionSpec {
    name: "ignore-equals-ignore-case",
    default: OptionDefault::Bool(false),
    help: "whether `equalsIgnoreCase` is left alone",
}]);

/// Whether an argument is a string as far as its syntax says: a literal,
/// a concatenation, or the assignment of one.
fn is_string_expression(argument: &SyntaxNode) -> bool {
    let argument = ast::unparenthesized(argument);
    match argument.kind() {
        LITERAL => {
            ast::is_literal(&argument, STRING_LITERAL) || ast::is_literal(&argument, TEXT_BLOCK)
        }
        BINARY_EXPR => ast::operator(&argument) == "+",
        ASSIGN_EXPR => argument
            .children()
            .last()
            .is_some_and(|value| is_string_expression(&value)),
        _ => false,
    }
}

/// The type around `node` that `this` refers to there.
fn this_type(node: &SyntaxNode) -> Option<SyntaxNode> {
    ast::enclosing_type(node)
}

/// Whether the receiver of a call is something declared as `String` in
/// this file: `name`, `this.name`, or `Outer.name` for a class around.
fn is_string_variable(receiver: &SyntaxNode) -> bool {
    let declared = match receiver.kind() {
        NAME_EXPR => {
            let Some(name) = ast::tokens(receiver).next() else {
                return false;
            };
            scope::resolve(receiver, name.text())
        }
        FIELD_ACCESS => {
            let Some(name) = ast::tokens(receiver)
                .filter(|token| token.kind() == IDENT)
                .last()
            else {
                return false;
            };
            let Some(qualifier) = receiver.children().next() else {
                return false;
            };
            match qualifier.kind() {
                THIS_EXPR if ast::tokens(&qualifier).count() == 1 => {
                    this_type(receiver).and_then(|ty| scope::field(&ty, name.text()))
                }
                NAME_EXPR => {
                    let class = ast::compact(&qualifier);
                    receiver
                        .ancestors()
                        .filter(|ancestor| ancestor.kind().is_type_decl())
                        .find(|ty| ast::name_text(ty) == class)
                        .and_then(|ty| scope::field(&ty, name.text()))
                }
                _ => None,
            }
        }
        _ => None,
    };
    declared
        .and_then(|declared| declared.ty)
        .is_some_and(|ty| scope::is_type_named(&ty, "String"))
}

impl Rule for EqualsAvoidNull {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, list)) = ast::call(node) else {
            return;
        };
        let checked = match name.text() {
            "equals" => true,
            "equalsIgnoreCase" => !ctx.options.bool("ignore-equals-ignore-case"),
            _ => false,
        };
        if !checked {
            return;
        }
        let arguments = ast::arguments(&list);
        let [argument] = arguments.as_slice() else {
            return;
        };
        let Some(receiver) = ast::receiver(node) else {
            return;
        };
        if !is_string_expression(argument) || !is_string_variable(&receiver) {
            return;
        }
        let Some(paren) = first_token(&list) else {
            return;
        };
        let mut diagnostic = Diagnostic::new(
            &META,
            paren.text_range(),
            format!(
                "string literal should be on the left side of `{}`, which then cannot fail on null",
                name.text()
            ),
        );
        // Swapping the two is safe when the argument is a literal alone.
        if ast::unparenthesized(argument).kind() == LITERAL {
            let range = |node: &SyntaxNode| {
                let (first, last) = (first_token(node), weavejig_syntax::last_token(node));
                first.zip(last).map(|(first, last)| {
                    weavejig_syntax::TextRange::new(
                        first.text_range().start(),
                        last.text_range().end(),
                    )
                })
            };
            if let (Some(left), Some(right)) = (range(&receiver), range(argument)) {
                let text = |range: weavejig_syntax::TextRange| ctx.text[range].to_string();
                diagnostic = diagnostic.with_fix(
                    "swap the literal and the variable",
                    vec![
                        Edit::replace(left, text(right)),
                        Edit::replace(right, text(left)),
                    ],
                );
            }
        }
        out.push(diagnostic);
    }
}
