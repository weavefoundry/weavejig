//! `if` statements that only choose between two `return`s of a boolean.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode};

use crate::{Context, Diagnostic, Rule, RuleMeta, ast, scope};

/// `if (c) { return true; } return rest;` says `return c || rest;` in three
/// lines. Wherever one branch of an `if` returns `true` or `false` and the
/// other returns too, the two can be joined with `&&` or `||`.
///
/// `simplify-boolean-return` is Checkstyle's version, which reports only an
/// `if` whose both branches return a literal. This one follows PMD: one
/// literal is enough, the other branch may be the statement after the `if`,
/// and the `if` is reported only where the joined expression needs no new
/// parentheses.
pub(crate) struct SimplifyBooleanReturns;

static META: RuleMeta = RuleMeta::new(
    "simplify-boolean-returns",
    "an `if` that chooses between boolean returns should be one `return`",
)
.pmd("design", "SimplifyBooleanReturns")
.opt_in();

/// How tightly an expression binds: higher binds tighter.
fn precedence(expr: &SyntaxNode) -> u8 {
    match expr.kind() {
        // Parentheses are not looked through: what is in them was put
        // there for a reason. A `switch` cannot be an operand as it stands.
        PAREN_EXPR | SWITCH_EXPR => 0,
        ASSIGN_EXPR | LAMBDA_EXPR => 1,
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
        PREFIX_EXPR | CAST_EXPR => 13,
        _ => 14,
    }
}

const OR: u8 = 3;
const AND: u8 = 4;

/// The expression a branch returns, if the branch is a `return` of a value
/// or a block with nothing else in it.
fn returned(branch: &SyntaxNode) -> Option<SyntaxNode> {
    let statement = match branch.kind() {
        BLOCK => {
            let mut statements = branch.children();
            let only = statements.next()?;
            if statements.next().is_some() {
                return None;
            }
            only
        }
        _ => branch.clone(),
    };
    (statement.kind() == RETURN_STMT)
        .then(|| statement.children().next())
        .flatten()
}

/// `true` or `false`, in parentheses or not.
fn boolean_literal(expr: &SyntaxNode) -> Option<bool> {
    let token = ast::literal(&ast::unparenthesized(expr))?;
    match token.kind() {
        TRUE_KW => Some(true),
        FALSE_KW => Some(false),
        _ => None,
    }
}

/// Whether `!expr` can be written without adding parentheses: the operand
/// is a name, a call or the like, or a comparison whose operator flips.
fn is_negatable(condition: &SyntaxNode) -> bool {
    let condition = ast::unparenthesized(condition);
    match condition.kind() {
        BINARY_EXPR => (8..=9).contains(&precedence(&condition)),
        INSTANCEOF_EXPR => false,
        _ => precedence(&condition) >= 13,
    }
}

/// Whether an expression is evidently a `boolean`, and not a `Boolean` or
/// something whose type the file does not show.
fn is_boolean(expr: &SyntaxNode) -> bool {
    match expr.kind() {
        LITERAL => boolean_literal(expr).is_some(),
        INSTANCEOF_EXPR => true,
        PREFIX_EXPR => ast::operator(expr) == "!",
        BINARY_EXPR => (3..=9).contains(&precedence(expr)),
        NAME_EXPR | FIELD_ACCESS => scope::evident_type(expr).is_some_and(|ty| ty == "boolean"),
        METHOD_CALL => returns_boolean(expr),
        _ => false,
    }
}

/// Methods of `String` and of every object that return `boolean`.
const STRING_PREDICATES: [&str; 9] = [
    "equals",
    "equalsIgnoreCase",
    "isEmpty",
    "isBlank",
    "startsWith",
    "endsWith",
    "contains",
    "matches",
    "contentEquals",
];

/// Whether a call is to a method that the file shows to return `boolean`:
/// one of the classes around the call, called by its bare name or on
/// `this`, or a method of a `String`.
fn returns_boolean(call: &SyntaxNode) -> bool {
    let Some((name, _)) = ast::call(call) else {
        return false;
    };
    // Whatever it is called on, `equals` answers yes or no.
    if name.text() == "equals" {
        return true;
    }
    match ast::receiver(call) {
        None => {}
        Some(receiver) if receiver.kind() == THIS_EXPR => {}
        Some(receiver) => {
            if STRING_PREDICATES.contains(&name.text())
                && scope::evident_type(&receiver)
                    .is_some_and(|ty| matches!(ty.as_str(), "String" | "java.lang.String"))
            {
                return true;
            }
            // On another object: a method of this file, most likely, if
            // every method of that name here returns `boolean`.
            let root = call.ancestors().last().unwrap_or_else(|| call.clone());
            let mut methods = root
                .descendants()
                .filter(|node| node.kind() == METHOD_DECL && ast::name_text(node) == name.text())
                .peekable();
            return methods.peek().is_some()
                && methods.all(|method| {
                    ast::declared_type(&method).is_some_and(|ty| ast::compact(&ty) == "boolean")
                });
        }
    }
    let mut found = false;
    for owner in call.ancestors().filter(|node| {
        node.kind().is_type_decl() || matches!(node.kind(), NEW_EXPR | ENUM_CONSTANT)
    }) {
        for method in ast::members(&owner)
            .iter()
            .filter(|member| member.kind() == METHOD_DECL && ast::name_text(member) == name.text())
        {
            if !ast::declared_type(method).is_some_and(|ty| ast::compact(&ty) == "boolean") {
                return false;
            }
            found = true;
        }
        if found {
            return true;
        }
    }
    false
}

impl Rule for SimplifyBooleanReturns {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[IF_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let mut parts = node.children();
        let (Some(condition), Some(then_branch)) = (parts.next(), parts.next()) else {
            return;
        };
        // The other branch: the `else`, or the statement after the `if`.
        let else_branch = match parts.next() {
            Some(branch) => Some(branch),
            None => node
                .parent()
                .filter(|parent| matches!(parent.kind(), BLOCK | SWITCH_GROUP | SWITCH_RULE))
                .and_then(|_| node.next_sibling())
                .filter(|next| next.kind() == RETURN_STMT),
        };
        let (Some(then_value), Some(else_value)) = (
            returned(&then_branch),
            else_branch.as_ref().and_then(returned),
        ) else {
            return;
        };
        let condition = ast::unparenthesized(&condition);
        let replacement = match (boolean_literal(&then_value), boolean_literal(&else_value)) {
            (Some(true), Some(true)) => "true",
            (Some(false), Some(false)) => "false",
            (Some(true), Some(false)) => "the condition",
            (Some(false), Some(true)) => "the condition, negated",
            (Some(true), None) => {
                if precedence(&condition) <= OR || precedence(&else_value) <= OR {
                    return;
                }
                "the condition `||` what follows"
            }
            (Some(false), None) => {
                if !is_negatable(&condition) || precedence(&else_value) <= AND {
                    return;
                }
                "the negated condition `&&` what follows"
            }
            (None, Some(false)) => {
                if precedence(&condition) <= AND
                    || precedence(&then_value) <= AND
                    || !is_boolean(&then_value)
                {
                    return;
                }
                "the condition `&&` what it guards"
            }
            (None, Some(true)) => {
                if !is_negatable(&condition)
                    || precedence(&then_value) <= OR
                    || !is_boolean(&then_value)
                {
                    return;
                }
                "the negated condition `||` what it guards"
            }
            (None, None) => return,
        };
        let Some(keyword) = ast::tokens(node).find(|token| token.kind() == IF_KW) else {
            return;
        };
        out.push(Diagnostic::new(
            &META,
            keyword.text_range(),
            format!("this `if` and its returns can be one `return` of {replacement}"),
        ));
    }
}
