use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, child_node, child_token, first_token,
    last_token,
};

use crate::{Context, Diagnostic, Edit, Rule, RuleMeta, ast};

/// Parentheses that change nothing are noise: around a name or a literal,
/// around the whole of a condition, an argument or a returned value, and
/// around an operand that would bind the same way without them, as in
/// `(a > b) && c`.
///
/// This follows Checkstyle in what it leaves alone. Parentheses around
/// arithmetic are never reported, even where precedence makes them
/// unnecessary: `(a * b) + c` says what was meant. Nor are those around a
/// comparison that is compared again, a conditional expression that is an
/// operand, or a negated operand of `+` and `-`.
pub(crate) struct UnnecessaryParentheses;

static META: RuleMeta = RuleMeta::new(
    "unnecessary-parentheses",
    "parentheses that change nothing should be removed",
)
.checkstyle("UnnecessaryParentheses")
.opt_in()
.fixable();

fn is_expression(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        LITERAL
            | NAME_EXPR
            | FIELD_ACCESS
            | METHOD_CALL
            | ARRAY_ACCESS
            | THIS_EXPR
            | SUPER_EXPR
            | PAREN_EXPR
            | PREFIX_EXPR
            | POSTFIX_EXPR
            | BINARY_EXPR
            | INSTANCEOF_EXPR
            | ASSIGN_EXPR
            | CONDITIONAL_EXPR
            | CAST_EXPR
            | LAMBDA_EXPR
            | METHOD_REF
            | NEW_EXPR
            | ARRAY_CREATION_EXPR
            | CLASS_LITERAL
            | SWITCH_EXPR
    )
}

/// How tightly an expression holds together, as far as this rule goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    /// A name, or a call of a method by its name alone.
    Name,
    /// A literal other than a character.
    Literal,
    /// A field access, a call on something, an array element, a cast.
    Primary,
    /// `!a`, `-a`, `a++`.
    Unary,
    /// `<`, `>`, `<=`, `>=`, `==`, `!=`, `instanceof`.
    Comparison,
    And,
    Or,
    Other,
}

fn shape(expr: &SyntaxNode) -> Shape {
    match expr.kind() {
        NAME_EXPR => Shape::Name,
        METHOD_CALL if ast::receiver(expr).is_none() => Shape::Name,
        LITERAL if !ast::is_literal(expr, CHAR_LITERAL) => Shape::Literal,
        FIELD_ACCESS | METHOD_CALL | ARRAY_ACCESS | CAST_EXPR | THIS_EXPR | CLASS_LITERAL => {
            Shape::Primary
        }
        PREFIX_EXPR | POSTFIX_EXPR => Shape::Unary,
        INSTANCEOF_EXPR => Shape::Comparison,
        BINARY_EXPR => match ast::operator(expr).as_str() {
            "<" | ">" | "<=" | ">=" | "==" | "!=" => Shape::Comparison,
            "&&" => Shape::And,
            "||" => Shape::Or,
            _ => Shape::Other,
        },
        _ => Shape::Other,
    }
}

/// Whether a parenthesized expression is all there is where an expression
/// goes: a condition, an argument, an initializer, the right-hand side of
/// an assignment, the body of a lambda.
fn fills_slot(paren: &SyntaxNode, parent: &SyntaxNode) -> bool {
    match parent.kind() {
        ASSIGN_EXPR | ARRAY_ACCESS => parent.children().last().as_ref() == Some(paren),
        LAMBDA_EXPR | SWITCH_EXPR => true,
        kind => !is_expression(kind),
    }
}

/// What the rule says about parentheses with `inner` in them, under
/// `parent`.
fn finding(paren: &SyntaxNode, inner: &SyntaxNode, parent: &SyntaxNode) -> Option<&'static str> {
    let shape = shape(inner);
    match shape {
        Shape::Name => return Some("parentheses around a name"),
        Shape::Literal => return Some("parentheses around a literal"),
        _ => {}
    }
    // Parentheses directly inside parentheses are the outer ones' finding.
    if parent.kind() == PAREN_EXPR {
        return None;
    }
    if fills_slot(paren, parent) {
        return Some("parentheses around a whole expression");
    }
    let first = parent.children().next().as_ref() == Some(paren);
    let primary = shape == Shape::Primary;
    match parent.kind() {
        BINARY_EXPR => {}
        // What a member or an element is taken from: `(a.b()).c()` is
        // `a.b().c()`. A cast there needs its parentheses.
        FIELD_ACCESS | METHOD_CALL | ARRAY_ACCESS => {
            return (first && primary && inner.kind() != CAST_EXPR)
                .then_some("parentheses around an expression that a member is taken from");
        }
        // The operand of `!`, `-` or a cast, and what `instanceof` tests.
        PREFIX_EXPR | POSTFIX_EXPR | CAST_EXPR | INSTANCEOF_EXPR => {
            return primary.then_some("parentheses around an operand that needs none");
        }
        // The branches of a conditional expression, but not its condition.
        CONDITIONAL_EXPR => {
            return (primary && !first).then_some("parentheses around an operand that needs none");
        }
        _ => return None,
    }
    let operator = ast::operator(parent);
    let logical = matches!(operator.as_str(), "&&" | "||");
    let bitwise = matches!(operator.as_str(), "&" | "|" | "^");
    let comparing = matches!(operator.as_str(), "<" | ">" | "<=" | ">=" | "==" | "!=");
    let unnecessary = match shape {
        Shape::Primary => true,
        Shape::Unary => logical || bitwise || comparing,
        Shape::Comparison => logical || bitwise,
        Shape::And => logical,
        Shape::Or => operator == "||",
        _ => false,
    };
    unnecessary.then_some("parentheses around an operand that binds tighter without them")
}

/// The edits that remove a pair of parentheses. An opening one that
/// separates two words, as in `return(a)`, leaves a space.
fn removal(ctx: &Context<'_>, open: &SyntaxToken, close: &SyntaxToken) -> Vec<Edit> {
    let start = usize::from(open.text_range().start());
    let word = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    let before = ctx.text[..start].chars().next_back().is_some_and(word);
    let after = ctx.text[start + 1..].chars().next().is_some_and(word);
    vec![
        Edit::replace(open.text_range(), if before && after { " " } else { "" }),
        Edit::delete(close.text_range()),
    ]
}

impl Rule for UnnecessaryParentheses {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        match node.kind() {
            PAREN_EXPR => {
                let (Some(inner), Some(parent)) = (node.children().next(), node.parent()) else {
                    return;
                };
                let Some(message) = finding(node, &inner, &parent) else {
                    return;
                };
                if let (Some(open), Some(close)) = (first_token(node), last_token(node)) {
                    out.push(
                        Diagnostic::new(&META, open.text_range(), message)
                            .with_fix("remove the parentheses", removal(ctx, &open, &close)),
                    );
                }
            }
            // `(x) -> ...`: one parameter, without a type.
            LAMBDA_EXPR => {
                let Some(params) = child_node(node, LAMBDA_PARAMS) else {
                    return;
                };
                let mut all = params.children();
                let single = match (all.next(), all.next()) {
                    (Some(param), None) => param,
                    _ => return,
                };
                if single.kind() != PARAM
                    || ast::declared_type(&single).is_some()
                    || ast::modifiers(&single).is_some()
                {
                    return;
                }
                if let (Some(open), Some(close)) =
                    (child_token(&params, L_PAREN), child_token(&params, R_PAREN))
                {
                    out.push(
                        Diagnostic::new(
                            &META,
                            open.text_range(),
                            "parentheses around a single lambda parameter",
                        )
                        .with_fix("remove the parentheses", removal(ctx, &open, &close)),
                    );
                }
            }
            _ => {}
        }
    }
}
