use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, child_node, child_token, first_token,
    last_token,
};

use crate::options::{OptionDefault, OptionSpec};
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
.fixable()
.options(&[OptionSpec {
    name: "tokens",
    default: OptionDefault::List(&[
        "expr",
        "ident",
        "num-double",
        "num-float",
        "num-int",
        "num-long",
        "string-literal",
        "literal-null",
        "literal-false",
        "literal-true",
        "assign",
        "band-assign",
        "bor-assign",
        "bsr-assign",
        "bxor-assign",
        "div-assign",
        "minus-assign",
        "mod-assign",
        "plus-assign",
        "sl-assign",
        "sr-assign",
        "star-assign",
        "lambda",
        "text-block-literal-begin",
        "land",
        "lor",
        "literal-instanceof",
        "gt",
        "lt",
        "ge",
        "le",
        "equal",
        "not-equal",
        "unary-minus",
        "unary-plus",
        "inc",
        "dec",
        "lnot",
        "bnot",
        "post-inc",
        "post-dec",
        "dot",
        "index-op",
        "typecast",
    ]),
    help: "what parentheses are looked for around, by Checkstyle's names for tokens in lower case: `expr` (a whole expression), `ident`, the literals, the assignment operators (their right-hand sides), `lambda`, and the operators whose expressions need none as operands; `dot`, `index-op` and `typecast` are a member, an element and a cast; `bor`, `band`, `bxor` and `question` are four more",
}]);

/// Checkstyle's names, in lower case, for what the parentheses of a
/// finding are around: it is reported when the option `tokens` has one of
/// them. A name on the right of an assignment is found as a name and as
/// the right of an assignment both.
fn tokens(
    paren: &SyntaxNode,
    inner: &SyntaxNode,
    parent: &SyntaxNode,
) -> (Option<&'static str>, Option<&'static str>) {
    // What is in the parentheses.
    let what = ast::unparenthesized(inner);
    let operator = ast::operator(&what);
    let own = match (what.kind(), operator.as_str()) {
        (NAME_EXPR, _) => Some("ident"),
        (METHOD_CALL, _) if ast::receiver(&what).is_none() => Some("ident"),
        (LITERAL, _) => ast::literal(&what).and_then(|literal| {
            let text = literal.text();
            // As Checkstyle names them: a number with a point is a float
            // unless it says `d`.
            Some(match literal.kind() {
                INT_LITERAL if text.ends_with(['l', 'L']) => "num-long",
                INT_LITERAL => "num-int",
                FLOAT_LITERAL if text.ends_with(['d', 'D']) => "num-double",
                FLOAT_LITERAL => "num-float",
                STRING_LITERAL => "string-literal",
                TEXT_BLOCK => "text-block-literal-begin",
                NULL_KW => "literal-null",
                TRUE_KW => "literal-true",
                FALSE_KW => "literal-false",
                _ => return None,
            })
        }),
        (FIELD_ACCESS | METHOD_CALL | CLASS_LITERAL, _) => Some("dot"),
        // `Outer.this`.
        (THIS_EXPR, _) if what.children().next().is_some() => Some("dot"),
        (ARRAY_ACCESS, _) => Some("index-op"),
        (CAST_EXPR, _) => Some("typecast"),
        (INSTANCEOF_EXPR, _) => Some("literal-instanceof"),
        (BINARY_EXPR, "&&") => Some("land"),
        (BINARY_EXPR, "||") => Some("lor"),
        (BINARY_EXPR, ">") => Some("gt"),
        (BINARY_EXPR, "<") => Some("lt"),
        (BINARY_EXPR, ">=") => Some("ge"),
        (BINARY_EXPR, "<=") => Some("le"),
        (BINARY_EXPR, "==") => Some("equal"),
        (BINARY_EXPR, "!=") => Some("not-equal"),
        (BINARY_EXPR, "&") => Some("band"),
        (BINARY_EXPR, "|") => Some("bor"),
        (BINARY_EXPR, "^") => Some("bxor"),
        (PREFIX_EXPR, "-") => Some("unary-minus"),
        (PREFIX_EXPR, "+") => Some("unary-plus"),
        (PREFIX_EXPR, "++") => Some("inc"),
        (PREFIX_EXPR, "--") => Some("dec"),
        (PREFIX_EXPR, "!") => Some("lnot"),
        (PREFIX_EXPR, "~") => Some("bnot"),
        (POSTFIX_EXPR, "++") => Some("post-inc"),
        (POSTFIX_EXPR, "--") => Some("post-dec"),
        _ => None,
    };
    // Where they are: around the whole of something.
    let slot = (parent.kind() != PAREN_EXPR && fills_slot(paren, parent)).then(|| {
        match (parent.kind(), ast::operator(parent).as_str()) {
            (ASSIGN_EXPR, "=") => "assign",
            (ASSIGN_EXPR, "&=") => "band-assign",
            (ASSIGN_EXPR, "|=") => "bor-assign",
            (ASSIGN_EXPR, ">>>=") => "bsr-assign",
            (ASSIGN_EXPR, "^=") => "bxor-assign",
            (ASSIGN_EXPR, "/=") => "div-assign",
            (ASSIGN_EXPR, "-=") => "minus-assign",
            (ASSIGN_EXPR, "%=") => "mod-assign",
            (ASSIGN_EXPR, "+=") => "plus-assign",
            (ASSIGN_EXPR, "<<=") => "sl-assign",
            (ASSIGN_EXPR, ">>=") => "sr-assign",
            (ASSIGN_EXPR, "*=") => "star-assign",
            _ => "expr",
        }
    });
    // An operator in the parentheses counts where they are an operand.
    // So does a cast: one that is a whole expression is found as that
    // alone.
    let named = match shape(&what) {
        Shape::Name | Shape::Literal => true,
        Shape::Primary => what.kind() != CAST_EXPR,
        _ => false,
    };
    let own = match (named, slot) {
        // A name in more parentheses is found at the innermost.
        (true, _) if inner.kind() == PAREN_EXPR => None,
        (true, _) | (false, None) => own,
        (false, Some(_)) => None,
    };
    (own, slot)
}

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
    /// `&`, `^` or `|`: reported only where the option `tokens` asks.
    Bitwise,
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
            "&" | "^" | "|" => Shape::Bitwise,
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
    let shape = match shape(inner) {
        Shape::Name => return Some("parentheses around a name"),
        Shape::Literal => return Some("parentheses around a literal"),
        // More parentheses inside: an operator in them is found here, a
        // name or a literal there.
        _ if inner.kind() == PAREN_EXPR => {
            let what = ast::unparenthesized(inner);
            match shape(&what) {
                Shape::Name | Shape::Literal => Shape::Other,
                // A cast is found at the outermost pair, a member or an
                // element at the innermost.
                Shape::Primary if what.kind() != CAST_EXPR => Shape::Other,
                shape => shape,
            }
        }
        shape => shape,
    };
    // Parentheses directly inside parentheses are the outer ones' finding,
    // but for a member or an element, which is found in its own pair.
    if parent.kind() == PAREN_EXPR {
        return (shape == Shape::Primary && inner.kind() != CAST_EXPR)
            .then_some("parentheses around a member or an element");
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
            return (first && primary && ast::unparenthesized(inner).kind() != CAST_EXPR)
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
        // By precedence: `&` binds tightest, then `^`, then `|`.
        Shape::Bitwise => {
            let rank = |operator: &str| match operator {
                "&" => 4,
                "^" => 3,
                "|" => 2,
                "&&" => 1,
                "||" => 0,
                _ => 9,
            };
            rank(&ast::operator(&ast::unparenthesized(inner))) >= rank(&operator)
        }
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
                let wanted = ctx.options.list("tokens");
                let wants = |token: &str| wanted.iter().any(|wanted| wanted == token);
                let (own, slot) = tokens(node, &inner, &parent);
                let (own, mut slot) = (
                    own.filter(|own| wants(own)),
                    slot.filter(|slot| wants(slot)),
                );
                // A name or a literal in two pairs of parentheses is
                // reported once, at the inner pair, when names are looked
                // for.
                if slot == Some("expr") && inner.kind() == PAREN_EXPR {
                    let innermost = ast::unparenthesized(&inner);
                    let inner_pair = innermost.parent().unwrap_or(inner.clone());
                    // A call is not a name here: see below.
                    let named = matches!(shape(&innermost), Shape::Name | Shape::Literal)
                        && innermost.kind() != METHOD_CALL;
                    if named
                        && tokens(&inner_pair, &innermost, &inner)
                            .0
                            .is_some_and(&wants)
                    {
                        slot = None;
                    }
                }
                let found = finding(node, &inner, &parent);
                let message = match found {
                    Some(message) if own.is_some() || slot.is_some() => message,
                    // Any operand of a conditional expression that is not a
                    // literal, when asked.
                    _ if parent.kind() == CONDITIONAL_EXPR
                        && wants("question")
                        && inner.kind() != LITERAL =>
                    {
                        "parentheses around an operand of a conditional expression"
                    }
                    _ => return,
                };
                // As Checkstyle has it, the right-hand side of an assignment
                // is reported for what it is and for where it is, and so is
                // a member, an element, a cast or a call by its name alone
                // that is a whole expression.
                let twice = found.is_some()
                    && match (own, slot) {
                        (Some(own), Some(slot)) => {
                            slot != "expr"
                                || matches!(own, "dot" | "index-op" | "typecast")
                                || inner.kind() == METHOD_CALL
                        }
                        _ => false,
                    };
                if twice && let Some(open) = first_token(node) {
                    out.push(Diagnostic::new(
                        &META,
                        open.text_range(),
                        "parentheses around a whole expression",
                    ));
                }
                if let (Some(open), Some(close)) = (first_token(node), last_token(node)) {
                    // A name or a literal found as one is reported where
                    // it is, which may be lines below its parenthesis.
                    let at = (own.is_some()
                        && matches!(shape(&inner), Shape::Name | Shape::Literal))
                    .then(|| first_token(&inner))
                    .flatten()
                    .unwrap_or_else(|| open.clone());
                    out.push(
                        Diagnostic::new(&META, at.text_range(), message)
                            .with_fix("remove the parentheses", removal(ctx, &open, &close)),
                    );
                }
            }
            // `(x) -> ...`: one parameter, without a type.
            LAMBDA_EXPR => {
                if !ctx
                    .options
                    .list("tokens")
                    .iter()
                    .any(|wanted| wanted == "lambda")
                {
                    return;
                }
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
