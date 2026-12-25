use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, scope};

/// Parentheses that could be removed without changing what the expression
/// means are noise, with two exceptions that are left alone unless asked
/// for: parentheses that make precedence explicit, as in `(a + b) & c`, and
/// parentheses that balance a necessary pair on the other side of `==`.
///
/// PMD also reports pairs whose removal would change the code, as in
/// `(new int[1])[0]` or `(Integer) (-a)`; this rule does not.
///
/// `unnecessary-parentheses` is Checkstyle's version, which goes by where
/// the parentheses stand rather than by what removing them would do.
pub(crate) struct UselessParentheses;

static META: RuleMeta = RuleMeta::new(
    "useless-parentheses",
    "parentheses that change nothing and clarify nothing should be removed",
)
.pmd("codestyle", "UselessParentheses")
.opt_in()
.options(&[
    OptionSpec {
        name: "ignore-clarifying",
        default: OptionDefault::Bool(true),
        help: "allow parentheses that separate operators of different precedence",
    },
    OptionSpec {
        name: "ignore-balancing",
        default: OptionDefault::Bool(true),
        help: "allow parentheses that balance a necessary pair on the other side of `==` or `!=`",
    },
]);

/// How tightly an operator expression binds: higher binds tighter. `None`
/// for what is not an operator expression.
fn precedence(expr: &SyntaxNode) -> Option<u8> {
    Some(match expr.kind() {
        LAMBDA_EXPR | ASSIGN_EXPR => 1,
        CONDITIONAL_EXPR => 2,
        BINARY_EXPR => match ast::operator(expr).as_str() {
            "||" => 3,
            "&&" => 4,
            "|" => 5,
            "^" => 6,
            "&" => 7,
            "==" | "!=" => 8,
            "<" | ">" | "<=" | ">=" => 9,
            "<<" | ">>" | ">>>" => 10,
            "+" | "-" => 11,
            _ => 12,
        },
        INSTANCEOF_EXPR => 9,
        PREFIX_EXPR | POSTFIX_EXPR | CAST_EXPR => 13,
        _ => return None,
    })
}

/// What removing a pair of parentheses would do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    /// The expression would mean something else, or not parse.
    Necessary,
    /// Nothing, and the reader would not miss them either.
    Useless,
    /// Nothing, but they set apart operators of different precedence.
    Clarifying,
    /// Nothing, but they mirror a necessary pair across `==`.
    Balancing,
}

/// Whether an expression is evidently a string: a literal, a `String`
/// variable, or a concatenation with one.
fn is_string(expr: &SyntaxNode) -> bool {
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        BINARY_EXPR => {
            ast::operator(&expr) == "+" && expr.children().any(|operand| is_string(&operand))
        }
        _ => scope::evident_type(&expr)
            .is_some_and(|ty| matches!(ty.as_str(), "String" | "java.lang.String")),
    }
}

fn verdict(paren: &SyntaxNode, inner: &SyntaxNode, parent: &SyntaxNode) -> Verdict {
    let is_first = parent.children().next().as_ref() == Some(paren);
    let Some(inner_precedence) = precedence(inner) else {
        // A name, a literal, a call and the like bind tighter than anything
        // around them. `new int[n]` alone cannot be indexed as it stands.
        return match (inner.kind(), parent.kind()) {
            (ARRAY_CREATION_EXPR, ARRAY_ACCESS) if is_first => Verdict::Necessary,
            (SWITCH_EXPR, _) => Verdict::Necessary,
            _ => Verdict::Useless,
        };
    };
    if inner.kind() == LAMBDA_EXPR {
        // A lambda reaches to the end of the expression it stands in, so
        // it needs the pair wherever something follows it or it is an
        // operand; on its own, as a value, it does not.
        return match parent.kind() {
            METHOD_CALL | FIELD_ACCESS | METHOD_REF | ARRAY_ACCESS | CAST_EXPR
            | CONDITIONAL_EXPR | BINARY_EXPR | INSTANCEOF_EXPR | PREFIX_EXPR | POSTFIX_EXPR => {
                Verdict::Necessary
            }
            _ => Verdict::Useless,
        };
    }
    let is_unary = inner_precedence == 13;
    match parent.kind() {
        // What something is called on, read from or indexed.
        METHOD_CALL | FIELD_ACCESS | METHOD_REF => Verdict::Necessary,
        ARRAY_ACCESS => Verdict::Necessary,
        DIM_EXPR => Verdict::Necessary,
        POSTFIX_EXPR => Verdict::Necessary,
        // `-(-a)` and `!((Boolean) o)`: one unary operator applies to
        // another just as well without them.
        PREFIX_EXPR if is_unary => Verdict::Useless,
        PREFIX_EXPR => Verdict::Necessary,
        CAST_EXPR if is_unary => {
            // `(Integer) (-a)`: without the parentheses, a subtraction from
            // something called `Integer`, as far as the grammar knows. Only
            // a cast to a primitive type may be followed by `+` or `-`.
            let signed = inner.kind() == PREFIX_EXPR
                && matches!(ast::operator(inner).as_str(), "+" | "-" | "++" | "--");
            let primitive =
                ast::declared_type(parent).is_some_and(|ty| ty.kind() == PRIMITIVE_TYPE);
            if signed && !primitive {
                Verdict::Necessary
            } else {
                Verdict::Useless
            }
        }
        CAST_EXPR => Verdict::Necessary,
        // `x = (-a)` sets the operator apart from the assignment.
        ASSIGN_EXPR if is_unary => Verdict::Clarifying,
        BINARY_EXPR | INSTANCEOF_EXPR | CONDITIONAL_EXPR | ARRAY_INIT if is_unary => {
            Verdict::Clarifying
        }
        BINARY_EXPR | INSTANCEOF_EXPR => {
            let Some(outer) = precedence(parent) else {
                return Verdict::Necessary;
            };
            if inner_precedence > outer {
                return Verdict::Clarifying;
            }
            if inner_precedence < outer || parent.kind() == INSTANCEOF_EXPR {
                return Verdict::Necessary;
            }
            if is_first {
                // `(a == b) != (c == d)`: the left pair is for show.
                let balances = outer == 8
                    && parent
                        .children()
                        .nth(1)
                        .is_some_and(|right| right.kind() == PAREN_EXPR);
                return if balances {
                    Verdict::Balancing
                } else {
                    Verdict::Useless
                };
            }
            // On the right, only where the operator is the same one and
            // regrouping it changes nothing.
            let operator = ast::operator(parent);
            let inner_operator = ast::operator(inner);
            let associative = inner.kind() == BINARY_EXPR
                && match operator.as_str() {
                    // `a + (b - c)` is `a + b - c`.
                    "+" => matches!(inner_operator.as_str(), "+" | "-"),
                    "*" | "&" | "|" | "^" | "&&" | "||" => inner_operator == operator,
                    _ => false,
                };
            if !associative {
                return Verdict::Necessary;
            }
            // `"a" + (b + c)` adds first; without the parentheses it would
            // join `b` to the string.
            if operator == "+"
                && parent
                    .children()
                    .next()
                    .is_some_and(|left| is_string(&left))
                && !is_string(inner)
            {
                return Verdict::Necessary;
            }
            Verdict::Useless
        }
        CONDITIONAL_EXPR => {
            if inner_precedence <= 1 || (is_first && inner_precedence == 2) {
                Verdict::Necessary
            } else {
                Verdict::Clarifying
            }
        }
        ARRAY_INIT => Verdict::Clarifying,
        // `x = (c ? a : b)` sets the choice apart from the assignment.
        ASSIGN_EXPR if inner.kind() == CONDITIONAL_EXPR => Verdict::Clarifying,
        _ => Verdict::Useless,
    }
}

impl Rule for UselessParentheses {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[PAREN_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(parent) = node.parent() else {
            return;
        };
        // Pairs inside pairs are looked at as one, from the outermost.
        if parent.kind() == PAREN_EXPR {
            return;
        }
        let inner = ast::unparenthesized(node);
        let doubled = node
            .children()
            .next()
            .is_some_and(|child| child.kind() == PAREN_EXPR);
        let verdict = if doubled {
            Verdict::Useless
        } else {
            verdict(node, &inner, &parent)
        };
        let reported = match verdict {
            Verdict::Necessary => false,
            Verdict::Useless => true,
            Verdict::Clarifying => !ctx.options.bool("ignore-clarifying"),
            Verdict::Balancing => !ctx.options.bool("ignore-balancing"),
        };
        if reported {
            out.push(Diagnostic::new(
                &META,
                node.text_range(),
                "these parentheses can be removed",
            ));
        }
    }
}
