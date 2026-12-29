//! Expressions and patterns.

use super::types::{self, la_annotations, la_matching_paren, la_type};
use super::{annotation, check_varargs, modifiers, param, stmts, unnamed_class_body};
use crate::SyntaxKind::*;
use crate::parser::{CompletedMarker, Marker, Parser};

pub(super) fn expr(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    if !p.enter() {
        return None;
    }
    let result = assignment(p);
    p.leave();
    result
}

/// An expression that can stand as a statement: an assignment, a call, `++`,
/// `--` or an object creation.
pub(super) fn statement_expr(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let start = p.pos();
    let first = p.current();
    let result = expr(p);
    let is_statement = match result.map(CompletedMarker::kind) {
        Some(ASSIGN_EXPR | METHOD_CALL | NEW_EXPR | POSTFIX_EXPR) => true,
        Some(PREFIX_EXPR) => matches!(first, PLUS_PLUS | MINUS_MINUS),
        Some(_) => false,
        // Reported already.
        None => true,
    };
    if !is_statement && !p.has_error_since(start) {
        p.error_at_token(start, "not a statement");
    }
    result
}

fn assignment(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let start = p.pos();
    let lhs = conditional(p)?;
    if p.current().is_assignment_op() {
        // `List<List<A> a = b`
        if lhs.kind() == BINARY_EXPR && (start..p.pos()).any(|i| p.kind_at(i) == LT) {
            p.error("a comparison cannot be assigned to");
        }
        let m = lhs.precede(p);
        p.bump();
        expr(p);
        return Some(m.complete(p, ASSIGN_EXPR));
    }
    Some(lhs)
}

/// A conditional expression: everything except assignment. Annotation element
/// values and `case` constants use this level.
pub(super) fn conditional(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let condition = binary(p, 0)?;
    if !p.at(QUESTION) {
        return Some(condition);
    }
    let m = condition.precede(p);
    p.bump();
    expr(p);
    p.expect(COLON);
    if p.enter() {
        conditional(p);
        p.leave();
    }
    Some(m.complete(p, CONDITIONAL_EXPR))
}

/// Binding power and token count of the binary operator at the current
/// position. Shifts are two or three adjacent `>` tokens.
fn binary_op(p: &Parser<'_>) -> Option<(u8, usize)> {
    let op = match p.current() {
        PIPE_PIPE => (1, 1),
        AMP_AMP => (2, 1),
        PIPE => (3, 1),
        CARET => (4, 1),
        AMP => (5, 1),
        EQ_EQ | BANG_EQ => (6, 1),
        GT if p.nth(1) == GT && p.joint_at(p.pos()) => {
            if p.nth(2) == GT && p.joint_at(p.pos() + 1) {
                (8, 3)
            } else {
                (8, 2)
            }
        }
        LT | GT | LT_EQ | GT_EQ | INSTANCEOF_KW => (7, 1),
        LT_LT => (8, 1),
        PLUS | MINUS => (9, 1),
        STAR | SLASH | PERCENT => (10, 1),
        _ => return None,
    };
    Some(op)
}

fn binary(p: &mut Parser<'_>, min_power: u8) -> Option<CompletedMarker> {
    let mut lhs = unary(p)?;
    while let Some((power, tokens)) = binary_op(p) {
        if power <= min_power {
            break;
        }
        let m = lhs.precede(p);
        if p.at(INSTANCEOF_KW) {
            p.bump();
            let at_pattern = matches!(p.current(), FINAL_KW | AT)
                || la_type(p, p.pos()).is_some_and(|end| matches!(p.kind_at(end), IDENT | L_PAREN));
            if at_pattern {
                pattern(p);
            } else {
                if p.at_word("_") {
                    p.error(super::UNNAMED_NOT_ALLOWED);
                }
                types::type_(p);
            }
            lhs = m.complete(p, INSTANCEOF_EXPR);
        } else {
            for _ in 0..tokens {
                p.bump();
            }
            binary(p, power);
            lhs = m.complete(p, BINARY_EXPR);
        }
    }
    Some(lhs)
}

/// A type pattern (`String s`) or record pattern (`Point(int x, var y)`).
pub(super) fn pattern(p: &mut Parser<'_>) {
    pattern_of(p, false);
}

/// Only a component of a record pattern can be declared with `var`.
fn pattern_of(p: &mut Parser<'_>, component: bool) {
    if !p.enter() {
        return;
    }
    let m = p.start();
    modifiers(p, false);
    if component {
        types::type_or_var(p);
    } else {
        types::type_(p);
    }
    if p.eat(L_PAREN) {
        if !p.at(R_PAREN) {
            loop {
                if p.at_word("_") && matches!(p.nth(1), COMMA | R_PAREN) {
                    let unnamed = p.start();
                    p.bump();
                    unnamed.complete(p, UNNAMED_PATTERN);
                } else {
                    pattern_of(p, true);
                }
                if !p.eat(COMMA) {
                    break;
                }
            }
        }
        p.expect(R_PAREN);
        m.complete(p, RECORD_PATTERN);
    } else {
        p.expect(IDENT);
        m.complete(p, TYPE_PATTERN);
    }
    p.leave();
}

fn unary(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    if !p.enter() {
        return None;
    }
    let result = match p.current() {
        PLUS | MINUS | PLUS_PLUS | MINUS_MINUS | BANG | TILDE => {
            let m = p.start();
            p.negated = p.at(MINUS) && p.nth(1) == INT_LITERAL;
            p.bump();
            unary(p);
            Some(m.complete(p, PREFIX_EXPR))
        }
        L_PAREN if !p.no_lambda && at_paren_lambda(p) => Some(lambda(p)),
        L_PAREN if at_cast(p) => {
            let m = p.start();
            p.bump();
            if let Some(first) = types::type_(p)
                && p.at(AMP)
            {
                let intersection = first.precede(p);
                while p.eat(AMP) {
                    types::type_(p);
                }
                intersection.complete(p, INTERSECTION_TYPE);
            }
            p.expect(R_PAREN);
            unary(p);
            Some(m.complete(p, CAST_EXPR))
        }
        _ => postfix(p),
    };
    p.leave();
    result
}

/// At `(`: is this the parameter list of a lambda?
fn at_paren_lambda(p: &Parser<'_>) -> bool {
    la_matching_paren(p, p.pos()).is_some_and(|close| p.kind_at(close + 1) == ARROW)
}

/// At `(`: is this a cast? True when the parentheses hold a type and what
/// follows can only be the operand of a cast.
fn at_cast(p: &Parser<'_>) -> bool {
    let start = p.pos() + 1;
    let Some(mut end) = la_type(p, start) else {
        return false;
    };
    while p.kind_at(end) == AMP {
        match la_type(p, end + 1) {
            Some(next) => end = next,
            None => return false,
        }
    }
    if p.kind_at(end) != R_PAREN {
        return false;
    }
    // `(int)` cannot be a parenthesised expression, so whatever follows is
    // the operand, including `+x` and `-x`.
    let base = la_annotations(p, start);
    if p.kind_at(base).is_primitive_type() && end == base + 1 {
        return true;
    }
    // After `(Name)`, `+` and `-` are binary operators.
    match p.kind_at(end + 1) {
        // `(Supplier<Foo>) @A Foo::new`, as javac has it.
        AT => p.kind_at(end - 1) == GT,
        IDENT | L_PAREN | BANG | TILDE | THIS_KW | SUPER_KW | NEW_KW | SWITCH_KW | VOID_KW => true,
        kind => kind.is_literal() || kind.is_primitive_type(),
    }
}

fn lambda(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    if p.at(IDENT) {
        let param = p.start();
        p.bump();
        param.complete(p, PARAM);
    } else {
        let params = p.start();
        p.bump(); // `(`
        if p.at(IDENT) && matches!(p.nth(1), COMMA | R_PAREN) {
            loop {
                let param = p.start();
                p.expect(IDENT);
                param.complete(p, PARAM);
                if !p.eat(COMMA) {
                    break;
                }
            }
        } else if !p.at(R_PAREN) {
            // The type comes after annotations and `final`, in any order.
            let type_at = |p: &Parser<'_>| {
                let mut at = la_annotations(p, p.pos());
                while p.kind_at(at) == FINAL_KW {
                    at = la_annotations(p, at + 1);
                }
                at
            };
            let first = p.is_word_at(type_at(p), "var");
            loop {
                let last = p.pos();
                let ty = type_at(p);
                if p.is_word_at(ty, "var") != first && (first || p.kind_at(ty + 1) == IDENT) {
                    p.error("`var` must be used for all of the parameters or none");
                }
                param(p, true);
                if !p.eat(COMMA) {
                    break;
                }
                check_varargs(p, last);
            }
        }
        p.expect(R_PAREN);
        params.complete(p, LAMBDA_PARAMS);
    }
    p.expect(ARROW);
    if p.at(L_BRACE) {
        stmts::block(p);
    } else {
        p.in_brackets(expr);
    }
    m.complete(p, LAMBDA_EXPR)
}

fn postfix(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let mut lhs = primary(p)?;
    loop {
        lhs = match p.current() {
            DOT => {
                let before = lhs.kind();
                // What `.class` and `.this` can only come after the name of.
                let is_value = matches!(
                    before,
                    METHOD_CALL
                        | ARRAY_ACCESS
                        | THIS_EXPR
                        | SUPER_EXPR
                        | PAREN_EXPR
                        | NEW_EXPR
                        | LITERAL
                );
                let m = lhs.precede(p);
                p.bump();
                if is_value && matches!(p.current(), CLASS_KW | THIS_KW) {
                    p.error("only the name of a type can be in front of this");
                }
                if before == SUPER_EXPR && p.at(SUPER_KW) {
                    p.error("expected an identifier");
                }
                match p.current() {
                    IDENT => {
                        p.bump();
                        if p.at(L_PAREN) {
                            arg_list(p);
                            m.complete(p, METHOD_CALL)
                        } else {
                            m.complete(p, FIELD_ACCESS)
                        }
                    }
                    LT => {
                        types::type_args(p);
                        if !p.eat(SUPER_KW) {
                            p.expect(IDENT);
                        }
                        if p.at(L_PAREN) {
                            arg_list(p);
                        } else {
                            p.error("expected `(`");
                        }
                        m.complete(p, METHOD_CALL)
                    }
                    NEW_KW => {
                        // An inner class is named by itself.
                        new_expr(p, m, true)
                    }
                    THIS_KW => {
                        p.bump();
                        if p.at(L_PAREN) {
                            p.error("only a call of `super` can have a qualifier");
                        }
                        m.complete(p, THIS_EXPR)
                    }
                    SUPER_KW => super_expr(p, m),
                    CLASS_KW => {
                        if p.kind_at(p.pos() - 2) == GT {
                            p.error("a class literal cannot have type arguments");
                        }
                        p.bump();
                        m.complete(p, CLASS_LITERAL)
                    }
                    _ => {
                        p.error("expected an identifier");
                        m.complete(p, FIELD_ACCESS)
                    }
                }
            }
            L_BRACK => {
                let m = lhs.precede(p);
                p.bump();
                expr(p);
                p.expect(R_BRACK);
                m.complete(p, ARRAY_ACCESS)
            }
            COLON_COLON => {
                let m = lhs.precede(p);
                p.bump();
                if p.at(LT) {
                    types::type_args(p);
                }
                if !p.eat(NEW_KW) {
                    p.expect(IDENT);
                }
                m.complete(p, METHOD_REF)
            }
            PLUS_PLUS | MINUS_MINUS => {
                let mut expr = lhs;
                while matches!(p.current(), PLUS_PLUS | MINUS_MINUS) {
                    let m = expr.precede(p);
                    p.bump();
                    expr = m.complete(p, POSTFIX_EXPR);
                }
                return Some(expr);
            }
            // Explicit constructor invocation: `this(...)`, `outer.super(...)`.
            L_PAREN if matches!(lhs.kind(), THIS_EXPR | SUPER_EXPR) => {
                let m = lhs.precede(p);
                arg_list(p);
                m.complete(p, METHOD_CALL)
            }
            _ => break,
        };
    }
    Some(lhs)
}

/// At an integer literal: reports one that does not fit its type. The one that
/// only fits when it is negative has to be the operand of a `-`.
fn check_range(p: &mut Parser<'_>) {
    let text = p.text_at(p.pos());
    let negated = std::mem::take(&mut p.negated);
    let long = text.ends_with(['l', 'L']);
    let digits = text.trim_end_matches(['l', 'L']).replace('_', "");
    let bits = if long { 64 } else { 32 };
    let prefixed = |prefix: [&str; 2]| prefix.iter().find_map(|p| digits.strip_prefix(p));
    let (value, limit) = if let Some(hex) = prefixed(["0x", "0X"]) {
        (u128::from_str_radix(hex, 16), 1 << bits)
    } else if let Some(binary) = prefixed(["0b", "0B"]) {
        (u128::from_str_radix(binary, 2), 1 << bits)
    } else if digits.len() > 1 && digits.starts_with('0') {
        (u128::from_str_radix(&digits, 8), 1 << bits)
    } else {
        (digits.parse(), (1 << (bits - 1)) + u128::from(negated))
    };
    // What is not a number at all was reported by the lexer.
    let fits = match value {
        Ok(value) => value < limit,
        Err(error) => *error.kind() != std::num::IntErrorKind::PosOverflow,
    };
    if !fits {
        p.error("integer number too large");
    }
}

fn primary(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let kind = p.current();
    if kind.is_literal() {
        if kind == INT_LITERAL {
            check_range(p);
        }
        let m = p.start();
        p.bump();
        return Some(m.complete(p, LITERAL));
    }
    if kind.is_primitive_type() || kind == VOID_KW {
        // `int.class`, `int[]::new`
        let ty = types::type_or_void(p);
        if p.at(DOT) {
            if p.nth(1) != CLASS_KW {
                p.error("expected `.class`");
            }
        } else if !p.at(COLON_COLON) {
            p.expect(DOT);
        }
        return ty;
    }
    match kind {
        // `@A Foo::new`: only the type of a method reference can be
        // annotated.
        AT if la_annotations(p, p.pos()) > p.pos() => {
            let ty = types::type_(p);
            if !p.at(COLON_COLON) {
                p.expect(COLON_COLON);
            }
            ty
        }
        IDENT => {
            if !p.no_lambda && p.nth(1) == ARROW {
                return Some(lambda(p));
            }
            if matches!(p.nth(1), LT | L_BRACK | DOT) && at_type_primary(p) {
                return types::type_(p);
            }
            let m = p.start();
            p.expect_name();
            if p.at(L_PAREN) {
                arg_list(p);
                Some(m.complete(p, METHOD_CALL))
            } else {
                Some(m.complete(p, NAME_EXPR))
            }
        }
        THIS_KW => {
            let m = p.start();
            p.bump();
            Some(m.complete(p, THIS_EXPR))
        }
        SUPER_KW => {
            let m = p.start();
            Some(super_expr(p, m))
        }
        // `<T>this(...)`
        LT => {
            let m = p.start();
            types::type_args(p);
            if !p.eat(THIS_KW) {
                p.expect(SUPER_KW);
            }
            if p.at(L_PAREN) {
                arg_list(p);
            } else {
                p.expect(L_PAREN);
            }
            Some(m.complete(p, METHOD_CALL))
        }
        L_PAREN => {
            let m = p.start();
            p.bump();
            p.in_brackets(expr);
            p.expect(R_PAREN);
            Some(m.complete(p, PAREN_EXPR))
        }
        NEW_KW => {
            let m = p.start();
            Some(new_expr(p, m, false))
        }
        SWITCH_KW => {
            let m = p.start();
            p.in_brackets(|p| stmts::switch_rest(p, true));
            Some(m.complete(p, SWITCH_EXPR))
        }
        _ => {
            p.error("expected an expression");
            None
        }
    }
}

/// At `super`, which only stands before a member or arguments. `m` already
/// holds the qualifier, if any.
fn super_expr(p: &mut Parser<'_>, m: Marker) -> CompletedMarker {
    p.bump();
    if !matches!(p.current(), DOT | COLON_COLON | L_PAREN) {
        p.expect(DOT);
    }
    m.complete(p, SUPER_EXPR)
}

/// At an identifier: does a generic or array type start here, as the
/// qualifier of a method reference (`List<String>::new`, `int[]::clone`) or
/// class literal (`String[].class`)?
fn at_type_primary(p: &Parser<'_>) -> bool {
    let start = p.pos();
    let Some(end) = la_type(p, start) else {
        return false;
    };
    (start..end).any(|i| matches!(p.kind_at(i), LT | L_BRACK))
        && (p.kind_at(end) == COLON_COLON
            || (p.kind_at(end) == DOT && p.kind_at(end + 1) == CLASS_KW))
}

/// An object or array creation, starting at `new`. `m` already holds the
/// qualifier of an inner class creation (`outer.new Inner()`), if any.
/// `new` and what it creates. An inner class, which is `qualified` with the
/// object it is part of, goes by its simple name.
fn new_expr(p: &mut Parser<'_>, m: Marker, qualified: bool) -> CompletedMarker {
    p.bump(); // `new`
    if p.at(LT) {
        types::type_args(p);
    }
    let ty = p.pos();
    types::created_type(p);
    let is_primitive = p.kind_at(p.pos() - 1).is_primitive_type();
    if is_primitive && !types::at_bracket(p) {
        p.error("expected `[`");
    }
    if qualified && (is_primitive || types::at_bracket(p) || p.kind_at(ty + 1) == DOT) {
        p.error_at_token(ty, "expected the simple name of an inner class");
    }
    if types::at_bracket(p) {
        if p.kind_at(p.pos() - 1) == GT && p.kind_at(p.pos() - 2) == LT {
            p.error_at_token(ty, "an array cannot be created with `<>`");
        }
        let (mut sized, mut unsized_dims) = (false, false);
        while types::at_bracket(p) {
            if types::at_dim(p) {
                types::dim(p);
                unsized_dims = true;
            } else {
                if unsized_dims {
                    p.error("expected `]`");
                }
                sized = true;
                let dim = p.start();
                while p.at(AT) {
                    annotation(p);
                }
                p.bump();
                p.in_brackets(expr);
                p.expect(R_BRACK);
                dim.complete(p, DIM_EXPR);
            }
        }
        if p.at(L_BRACE) {
            if sized {
                p.error("an array cannot have both a size and an initializer");
            }
            array_init(p);
        } else if !sized {
            p.error("array dimension missing");
        }
        return m.complete(p, ARRAY_CREATION_EXPR);
    }
    if p.at(L_PAREN) {
        arg_list(p);
    } else {
        p.error("expected `(` or `[`");
    }
    if p.at(L_BRACE) {
        unnamed_class_body(p);
    }
    m.complete(p, NEW_EXPR)
}

/// `(a, b)`. The caller must be at `(`.
pub(super) fn arg_list(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    if !p.at(R_PAREN) {
        loop {
            p.in_brackets(expr);
            if !p.eat(COMMA) {
                break;
            }
        }
    }
    p.expect(R_PAREN);
    m.complete(p, ARG_LIST);
}

/// `{a, b}` as an array initializer or annotation element value. The caller
/// must be at `{`.
pub(super) fn array_init(p: &mut Parser<'_>) {
    if !p.enter() {
        return;
    }
    let m = p.start();
    p.bump();
    // `{,}` is an initializer too: no elements, and the comma that may
    // follow the last of them.
    if p.at(COMMA) && p.nth(1) == R_BRACE {
        p.bump();
    }
    while !p.at(R_BRACE) && !p.at_end() {
        match p.current() {
            L_BRACE => array_init(p),
            AT => annotation(p),
            _ => {
                p.in_brackets(expr);
            }
        }
        if !p.eat(COMMA) {
            break;
        }
    }
    p.expect(R_BRACE);
    m.complete(p, ARRAY_INIT);
    p.leave();
}
