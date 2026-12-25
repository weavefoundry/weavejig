//! Rules about strings and string builders: text handled in ways that
//! cost more than they need to, or that do not mean what they seem to.
//!
//! Most of them turn on whether an expression is a `String` or a
//! `StringBuilder`. One file says that for its own variables and methods,
//! and `java.lang` is known well enough to follow a chain of calls on
//! them; what a method of some other class returns is not known, and the
//! rules say nothing about it.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node};

use crate::options::{OptionDefault, OptionSpec};
use crate::types::{Type, Types, Variable};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, flow, usages};

// --- What type an expression has ---------------------------------------------

fn is_string(types: &Types, expr: &SyntaxNode) -> bool {
    types.of(expr).is_string()
}

fn is_builder(ty: &Type) -> bool {
    ty.is_class("java.lang.StringBuilder") || ty.is_class("java.lang.StringBuffer")
}

/// The variable that a name, or `this.name`, refers to.
fn variable(types: &Types, expr: &SyntaxNode) -> Option<Variable> {
    let expr = ast::unparenthesized(expr);
    let is_own = expr.kind() == NAME_EXPR
        || ast::receiver(&expr).is_some_and(|receiver| {
            receiver.kind() == THIS_EXPR && receiver.children().next().is_none()
        });
    is_own.then(|| types.referenced(&expr)).flatten()
}

/// Whether an expression is of a class that is not known without the rest
/// of the program. Which overload of a method takes such an argument cannot
/// be told. (An expression whose type is not known at all is taken to fit.)
fn is_of_unknown_class(types: &Types, expr: &SyntaxNode) -> bool {
    let mut ty = types.of(expr);
    while let Type::Array(element) = ty {
        ty = *element;
    }
    !types.is_declared(&ty)
}

// --- Shapes -------------------------------------------------------------------

/// A method call taken apart: its receiver, its name, its arguments.
struct Call {
    receiver: Option<SyntaxNode>,
    name: String,
    args: Vec<SyntaxNode>,
}

fn call(expr: &SyntaxNode) -> Option<Call> {
    let (name, args) = ast::call(expr)?;
    Some(Call {
        receiver: ast::receiver(expr),
        name: name.text().to_string(),
        args: ast::arguments(&args),
    })
}

/// The arguments of a `new` expression.
fn new_arguments(new: &SyntaxNode) -> Vec<SyntaxNode> {
    child_node(new, ARG_LIST)
        .map(|list| ast::arguments(&list))
        .unwrap_or_default()
}

/// Whether an expression makes a string builder with `new`.
fn is_new_builder(types: &Types, expr: &SyntaxNode) -> bool {
    expr.kind() == NEW_EXPR && is_builder(&types.of(expr))
}

/// How many `char`s the string a literal stands for has; `None` for an
/// expression that is not a string literal.
fn string_literal_length(expr: &SyntaxNode) -> Option<usize> {
    let token = ast::literal(&ast::unparenthesized(expr))?;
    if token.kind() != STRING_LITERAL {
        return None;
    }
    let text = token.text();
    let content = text.get(1..text.len().checked_sub(1)?)?;
    let mut length = 0;
    let mut chars = content.chars().peekable();
    while let Some(c) = chars.next() {
        length += c.len_utf16();
        if c != BACKSLASH {
            continue;
        }
        match chars.next() {
            Some('u') => {
                while chars.peek() == Some(&'u') {
                    chars.next();
                }
                for _ in 0..4 {
                    chars.next_if(char::is_ascii_hexdigit);
                }
            }
            Some(first @ '0'..='7') => {
                // Up to three octal digits, if the first is at most `3`.
                for _ in 0..(if first <= '3' { 2 } else { 1 }) {
                    chars.next_if(|c| ('0'..='7').contains(c));
                }
            }
            _ => {}
        }
    }
    Some(length)
}

const BACKSLASH: char = 92 as char;

/// The operands of a chain of `+`, from the left.
fn concatenated(expr: &SyntaxNode) -> Vec<SyntaxNode> {
    let mut operands = Vec::new();
    let mut current = expr.clone();
    while current.kind() == BINARY_EXPR && ast::operator(&current) == "+" {
        let mut children = current.children();
        let (Some(left), Some(right)) = (children.next(), children.next()) else {
            break;
        };
        operands.push(right);
        current = left;
    }
    operands.push(current);
    operands.reverse();
    operands
}

// --- A single character appended as a string ---------------------------------

/// `sb.append("a")` goes through the general code for strings; `sb.append('a')`
/// stores one `char`.
pub(crate) struct AppendCharacterWithChar;

static APPEND_CHAR_META: RuleMeta = RuleMeta::new(
    "append-character-with-char",
    "a single character should be appended to a string builder as a `char`",
)
.pmd("performance", "AppendCharacterWithChar")
.opt_in();

impl Rule for AppendCharacterWithChar {
    fn meta(&self) -> &'static RuleMeta {
        &APPEND_CHAR_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(call) = call(node) else {
            return;
        };
        let [argument] = call.args.as_slice() else {
            return;
        };
        if call.name != "append" || string_literal_length(argument) != Some(1) {
            return;
        }
        if call
            .receiver
            .map(|receiver| ctx.types().of(&receiver))
            .is_some_and(|ty| is_builder(&ty))
        {
            out.push(Diagnostic::new(
                &APPEND_CHAR_META,
                argument.text_range(),
                "append the character as a `char`, in single quotes",
            ));
        }
    }
}

// --- Appends that could be one chain ------------------------------------------

/// `append` returns the builder so that calls can be chained. Two
/// statements that each append to the same builder load it twice, where
/// one chain would not.
pub(crate) struct ConsecutiveAppendsShouldReuse;

static REUSE_META: RuleMeta = RuleMeta::new(
    "consecutive-appends-should-reuse",
    "consecutive `append` calls on a string builder should be chained",
)
.pmd("performance", "ConsecutiveAppendsShouldReuse")
.opt_in();

/// The variable a chain of nothing but `append` calls starts from.
fn append_chain_variable(types: &Types, expr: &SyntaxNode) -> Option<Variable> {
    let mut current = ast::unparenthesized(expr);
    let mut appended = false;
    while let Some(call) = call(&current) {
        if call.name != "append" || call.args.iter().any(|arg| is_of_unknown_class(types, arg)) {
            return None;
        }
        appended = true;
        current = ast::unparenthesized(&call.receiver?);
    }
    appended.then(|| variable(types, &current)).flatten()
}

/// Whether an expression is a call of `append`, on whatever.
fn is_append_call(types: &Types, expr: &SyntaxNode) -> bool {
    call(&ast::unparenthesized(expr)).is_some_and(|call| {
        call.name == "append" && !call.args.iter().any(|arg| is_of_unknown_class(types, arg))
    })
}

/// The builder a statement appends to last: an `append` chain on it, or a
/// declaration or assignment of it whose value is the result of `append`.
fn appended_by(types: &Types, statement: &SyntaxNode) -> Option<Variable> {
    match statement.kind() {
        EXPR_STMT => {
            let expr = statement.children().next()?;
            if expr.kind() == ASSIGN_EXPR && ast::operator(&expr) == "=" {
                let mut sides = expr.children();
                let (target, value) = (sides.next()?, sides.next()?);
                return is_append_call(types, &value)
                    .then(|| variable(types, &target))
                    .flatten();
            }
            append_chain_variable(types, &expr)
        }
        LOCAL_VAR_DECL => {
            let mut declarators = statement
                .children()
                .filter(|child| child.kind() == VARIABLE_DECLARATOR);
            let declarator = declarators.next()?;
            if declarators.next().is_some()
                || !is_append_call(types, &flow::initializer(&declarator)?)
            {
                return None;
            }
            Some(Variable {
                ty: types.variable_type(&declarator),
                node: Some(declarator),
                is_field: false,
            })
        }
        _ => None,
    }
}

impl Rule for ConsecutiveAppendsShouldReuse {
    fn meta(&self) -> &'static RuleMeta {
        &REUSE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[EXPR_STMT, LOCAL_VAR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // Statements of one block; the branches of an `if` without braces
        // are siblings too, but do not follow one another.
        if !node
            .parent()
            .is_some_and(|parent| matches!(parent.kind(), BLOCK | SWITCH_GROUP | SWITCH_RULE))
        {
            return;
        }
        let Some(next) = node.next_sibling().filter(|next| next.kind() == EXPR_STMT) else {
            return;
        };
        let types = ctx.types();
        let Some(first) = appended_by(types, node) else {
            return;
        };
        let again = next
            .children()
            .next()
            .and_then(|expr| append_chain_variable(types, &expr));
        if again.is_some_and(|again| again.node == first.node) && is_builder(&first.ty) {
            out.push(Diagnostic::new(
                &REUSE_META,
                node.text_range(),
                "chain the next `append` onto this one instead of naming the builder again",
            ));
        }
    }
}

// --- new String(...) ----------------------------------------------------------

/// Strings cannot change, so a copy of one is never needed: `new String("a")`
/// is `"a"` and an allocation.
pub(crate) struct StringInstantiation;

static INSTANTIATION_META: RuleMeta = RuleMeta::new(
    "string-instantiation",
    "`new String(...)` should not copy a string",
)
.pmd("performance", "StringInstantiation")
.opt_in();

impl Rule for StringInstantiation {
    fn meta(&self) -> &'static RuleMeta {
        &INSTANTIATION_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NEW_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let types = ctx.types();
        if !is_string(types, node) {
            return;
        }
        // Made from an array of bytes or chars, a string is not a copy;
        // nor is it known to be one where the argument's type is not.
        let copies = match new_arguments(node).as_slice() {
            [] => true,
            [argument] => !matches!(types.of(argument), Type::Unknown | Type::Array(_)),
            _ => false,
        };
        if copies {
            out.push(Diagnostic::new(
                &INSTANTIATION_META,
                node.text_range(),
                "use the string itself instead of a `new String` of it",
            ));
        }
    }
}

// --- += on strings -------------------------------------------------------------

/// Each `s += x` makes a new string and copies the old one into it. A
/// variable that is added to more than once, or in a loop, should be a
/// `StringBuilder`.
pub(crate) struct UseStringBufferForStringAppends;

static APPENDS_META: RuleMeta = RuleMeta::new(
    "use-string-buffer-for-string-appends",
    "a string built up with `+=` should be a `StringBuilder`",
)
.pmd("performance", "UseStringBufferForStringAppends")
.opt_in();

/// Whether `usage`, a use of the variable `declarator` declares, is the
/// target of an assignment that adds to the variable: `s += x`, or
/// `s = s + x`. Returns the assignment.
fn appending_assignment(
    types: &Types,
    usage: &SyntaxNode,
    declarator: &SyntaxNode,
) -> Option<SyntaxNode> {
    let assignment = usage
        .parent()
        .filter(|parent| parent.kind() == ASSIGN_EXPR)?;
    let mut sides = assignment.children();
    let (target, value) = (sides.next()?, sides.next()?);
    if target != *usage {
        return None;
    }
    let adds = match ast::operator(&assignment).as_str() {
        "+=" => true,
        "=" => {
            let value = ast::unparenthesized(&value);
            value.kind() == BINARY_EXPR
                && concatenated(&value)
                    .iter()
                    .filter_map(|operand| variable(types, operand)?.node)
                    .any(|found| found == *declarator)
        }
        _ => false,
    };
    adds.then_some(assignment)
}

/// Whether a node is in a loop of the method or lambda it is in.
fn in_loop(node: &SyntaxNode) -> bool {
    node.ancestors()
        .skip(1)
        .take_while(|ancestor| {
            !matches!(
                ancestor.kind(),
                METHOD_DECL | CONSTRUCTOR_DECL | INITIALIZER_BLOCK | LAMBDA_EXPR | CLASS_BODY
            )
        })
        .any(|ancestor| {
            matches!(
                ancestor.kind(),
                FOR_STMT | FOREACH_STMT | WHILE_STMT | DO_STMT
            )
        })
}

impl Rule for UseStringBufferForStringAppends {
    fn meta(&self) -> &'static RuleMeta {
        &APPENDS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[LOCAL_VAR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // Local variables only: a field or a parameter is what it is for
        // reasons outside the method.
        if node.kind() != LOCAL_VAR_DECL
            || !ast::declared_type(node).is_some_and(|ty| ctx.types().written(&ty).is_string())
        {
            return;
        }
        let Some(scope) = usages::scope_of(node) else {
            return;
        };
        for declarator in node
            .children()
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
        {
            // `String[] a` is declared with dimensions after the name.
            if ast::tokens(&declarator).any(|token| token.kind() == L_BRACK) {
                continue;
            }
            let appends: Vec<SyntaxNode> = usages::uses(&scope, &declarator)
                .iter()
                .filter_map(|usage| appending_assignment(ctx.types(), usage, &declarator))
                .collect();
            if appends.len() < 2 && !appends.iter().any(in_loop) {
                continue;
            }
            for assignment in appends {
                out.push(Diagnostic::new(
                    &APPENDS_META,
                    assignment.text_range(),
                    format!(
                        "`{}` is added to repeatedly; build it with a `StringBuilder`",
                        ast::name_text(&declarator)
                    ),
                ));
            }
        }
    }
}

// --- Strings compared with == ---------------------------------------------------

/// `==` on strings asks whether they are the same object, which two equal
/// strings need not be.
pub(crate) struct UseEqualsToCompareStrings;

static EQUALS_META: RuleMeta = RuleMeta::new(
    "use-equals-to-compare-strings",
    "strings should be compared with `equals`, not `==` or `!=`",
)
.pmd("errorprone", "UseEqualsToCompareStrings")
.opt_in();

impl Rule for UseEqualsToCompareStrings {
    fn meta(&self) -> &'static RuleMeta {
        &EQUALS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[BINARY_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let operator = ast::operator(node);
        if !matches!(operator.as_str(), "==" | "!=") {
            return;
        }
        let mut operands = node.children();
        let (Some(left), Some(right)) = (operands.next(), operands.next()) else {
            return;
        };
        if is_string(ctx.types(), &left) && is_string(ctx.types(), &right) {
            out.push(Diagnostic::new(
                &EQUALS_META,
                node.text_range(),
                format!("`{operator}` compares which objects these strings are; use `equals`"),
            ));
        }
    }
}

// --- indexOf("x") ----------------------------------------------------------------

/// Searching for a one-character string is searching for a character,
/// which `indexOf(char)` does without the setup of a string search.
pub(crate) struct UseIndexOfChar;

static INDEX_OF_META: RuleMeta = RuleMeta::new(
    "use-index-of-char",
    "`indexOf` should be given a `char` when looking for one character",
)
.pmd("performance", "UseIndexOfChar")
.opt_in();

impl Rule for UseIndexOfChar {
    fn meta(&self) -> &'static RuleMeta {
        &INDEX_OF_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(call) = call(node) else {
            return;
        };
        if !matches!(call.name.as_str(), "indexOf" | "lastIndexOf")
            || call.args.first().and_then(string_literal_length) != Some(1)
        {
            return;
        }
        if call
            .receiver
            .is_some_and(|receiver| is_string(ctx.types(), &receiver))
        {
            out.push(Diagnostic::new(
                &INDEX_OF_META,
                node.text_range(),
                format!("pass the character to `{}` as a `char`", call.name),
            ));
        }
    }
}

// --- SimpleDateFormat without a locale -------------------------------------------

/// A `SimpleDateFormat` made without a locale writes month and day names
/// in the language of the machine it runs on.
pub(crate) struct SimpleDateFormatNeedsLocale;

static DATE_FORMAT_META: RuleMeta = RuleMeta::new(
    "simple-date-format-needs-locale",
    "a `SimpleDateFormat` should be made with a locale",
)
.pmd("errorprone", "SimpleDateFormatNeedsLocale")
.opt_in();

impl Rule for SimpleDateFormatNeedsLocale {
    fn meta(&self) -> &'static RuleMeta {
        &DATE_FORMAT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NEW_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if new_arguments(node).len() == 1
            && ctx.types().of(node).is_class("java.text.SimpleDateFormat")
        {
            out.push(Diagnostic::new(
                &DATE_FORMAT_META,
                node.text_range(),
                "pass a `Locale` as well as the pattern",
            ));
        }
    }
}

// --- toString() for the length ----------------------------------------------------

/// A builder knows its length; `sb.toString().length()` copies everything
/// in it to find out.
pub(crate) struct UseStringBufferLength;

static LENGTH_META: RuleMeta = RuleMeta::new(
    "use-string-buffer-length",
    "the length of a string builder should be asked of the builder, not of its `toString()`",
)
.pmd("performance", "UseStringBufferLength")
.opt_in();

/// The type of `x` in `x.toString()`, if `expr` is that.
fn to_string_receiver_type(types: &Types, expr: &SyntaxNode) -> Option<Type> {
    let call = call(&ast::unparenthesized(expr))?;
    if call.name != "toString" || !call.args.is_empty() {
        return None;
    }
    Some(types.of(&call.receiver?))
}

impl Rule for UseStringBufferLength {
    fn meta(&self) -> &'static RuleMeta {
        &LENGTH_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(call) = call(node) else {
            return;
        };
        let Some(converted) = call
            .receiver
            .and_then(|receiver| to_string_receiver_type(ctx.types(), &receiver))
        else {
            return;
        };
        let found = match (call.name.as_str(), call.args.as_slice()) {
            ("length", []) => {
                is_builder(&converted)
                    || converted.is_string()
                    || converted.is_class("java.lang.CharSequence")
            }
            ("equals", [argument]) => {
                is_builder(&converted) && string_literal_length(argument) == Some(0)
            }
            _ => false,
        };
        if found {
            out.push(Diagnostic::new(
                &LENGTH_META,
                node.text_range(),
                "call `length()` on the character sequence itself, without `toString()`",
            ));
        }
    }
}

// --- Concatenation inside append ---------------------------------------------------

/// `sb.append("a" + b)` builds a second, hidden builder for the `+` and
/// then copies its result into `sb`. `sb.append("a").append(b)` does not.
pub(crate) struct InefficientStringBuffering;

static BUFFERING_META: RuleMeta = RuleMeta::new(
    "inefficient-string-buffering",
    "strings should not be concatenated in the argument of a string builder's `append` or constructor",
)
.pmd("performance", "InefficientStringBuffering")
.opt_in();

impl Rule for InefficientStringBuffering {
    fn meta(&self) -> &'static RuleMeta {
        &BUFFERING_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let arguments = match node.kind() {
            METHOD_CALL => {
                let Some(call) = call(node) else {
                    return;
                };
                if call.name != "append"
                    || !call
                        .receiver
                        .map(|receiver| ctx.types().of(&receiver))
                        .is_some_and(|ty| is_builder(&ty))
                {
                    return;
                }
                call.args
            }
            NEW_EXPR => {
                if !is_new_builder(ctx.types(), node) {
                    return;
                }
                new_arguments(node)
            }
            _ => return,
        };
        let [argument] = arguments.as_slice() else {
            return;
        };
        let argument = ast::unparenthesized(argument);
        if argument.kind() == BINARY_EXPR
            && is_string(ctx.types(), &argument)
            && !ctx.types().is_constant(&argument)
        {
            out.push(Diagnostic::new(
                &BUFFERING_META,
                argument.text_range(),
                "append the parts one by one instead of concatenating them first",
            ));
        }
    }
}

// --- trim() to test for blank --------------------------------------------------------

/// `s.trim().length() == 0` makes a trimmed copy of the string only to
/// see whether anything is left of it. `isBlank()`, or a loop over the
/// characters, tells without the copy.
pub(crate) struct InefficientEmptyStringCheck;

static EMPTY_CHECK_META: RuleMeta = RuleMeta::new(
    "inefficient-empty-string-check",
    "a string should not be trimmed only to see whether it is blank",
)
.pmd("performance", "InefficientEmptyStringCheck")
.opt_in();

/// Whether an expression is `s.trim()` or `s.strip()` on a string.
fn is_trimmed_string(types: &Types, expr: &SyntaxNode) -> bool {
    call(&ast::unparenthesized(expr)).is_some_and(|call| {
        matches!(call.name.as_str(), "trim" | "strip")
            && call.args.is_empty()
            && call
                .receiver
                .is_some_and(|receiver| is_string(types, &receiver))
    })
}

/// Whether an expression is `s.trim().length()`.
fn is_trimmed_length(types: &Types, expr: &SyntaxNode) -> bool {
    call(&ast::unparenthesized(expr)).is_some_and(|call| {
        call.name == "length"
            && call.args.is_empty()
            && call
                .receiver
                .is_some_and(|receiver| is_trimmed_string(types, &receiver))
    })
}

/// The value of an expression that is a plain decimal `int` literal.
fn int_literal(expr: &SyntaxNode) -> Option<u32> {
    let token = ast::literal(&ast::unparenthesized(expr))?;
    (token.kind() == INT_LITERAL)
        .then(|| token.text().parse().ok())
        .flatten()
}

/// Whether `length <operator> number` asks if the length is zero, or if it
/// is not.
fn asks_whether_empty(operator: &str, number: u32) -> bool {
    match number {
        0 => matches!(operator, "==" | "!=" | ">" | "<=" | "<" | ">="),
        1 => matches!(operator, "<" | ">="),
        _ => false,
    }
}

/// A comparison's operator as it reads with its operands swapped.
pub(super) fn mirrored(operator: &str) -> &str {
    match operator {
        "<" => ">",
        ">" => "<",
        "<=" => ">=",
        ">=" => "<=",
        other => other,
    }
}

impl Rule for InefficientEmptyStringCheck {
    fn meta(&self) -> &'static RuleMeta {
        &EMPTY_CHECK_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let types = ctx.types();
        let found = match node.kind() {
            METHOD_CALL => call(node).is_some_and(|call| {
                matches!(call.name.as_str(), "isEmpty" | "isBlank")
                    && call.args.is_empty()
                    && call
                        .receiver
                        .is_some_and(|receiver| is_trimmed_string(types, &receiver))
            }),
            BINARY_EXPR => {
                let operator = ast::operator(node);
                let mut operands = node.children();
                let (Some(left), Some(right)) = (operands.next(), operands.next()) else {
                    return;
                };
                if is_trimmed_length(types, &left) {
                    int_literal(&right).is_some_and(|number| asks_whether_empty(&operator, number))
                } else if is_trimmed_length(types, &right) {
                    int_literal(&left)
                        .is_some_and(|number| asks_whether_empty(mirrored(&operator), number))
                } else {
                    false
                }
            }
            _ => false,
        };
        if found {
            out.push(Diagnostic::new(
                &EMPTY_CHECK_META,
                node.text_range(),
                "this trims a copy of the string only to see whether it is blank",
            ));
        }
    }
}

// --- toString() on a string ------------------------------------------------------------

/// A string's `toString()` is the string.
pub(crate) struct StringToString;

static TO_STRING_META: RuleMeta = RuleMeta::new(
    "string-to-string",
    "`toString()` should not be called on a string",
)
.pmd("performance", "StringToString")
.opt_in();

impl Rule for StringToString {
    fn meta(&self) -> &'static RuleMeta {
        &TO_STRING_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(call) = call(node) else {
            return;
        };
        if call.name == "toString"
            && call.args.is_empty()
            && call
                .receiver
                .is_some_and(|receiver| is_string(ctx.types(), &receiver))
        {
            out.push(Diagnostic::new(
                &TO_STRING_META,
                node.text_range(),
                "this is already a string; `toString()` returns it unchanged",
            ));
        }
    }
}

// --- String.valueOf in a concatenation ---------------------------------------------------

/// `"a" + String.valueOf(i)` is `"a" + i`: concatenation converts its
/// operands itself.
pub(crate) struct UselessStringValueOf;

static VALUE_OF_META: RuleMeta = RuleMeta::new(
    "useless-string-value-of",
    "`String.valueOf` is not needed on an operand of a string concatenation",
)
.pmd("performance", "UselessStringValueOf")
.opt_in();

impl Rule for UselessStringValueOf {
    fn meta(&self) -> &'static RuleMeta {
        &VALUE_OF_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(call) = call(node) else {
            return;
        };
        let [argument] = call.args.as_slice() else {
            return;
        };
        if call.name != "valueOf"
            || !call.receiver.is_some_and(|receiver| {
                matches!(&*ast::compact(&receiver), "String" | "java.lang.String")
            })
        {
            return;
        }
        // `String.valueOf(char[])` is the characters; the array itself
        // would concatenate as its address.
        if matches!(ctx.types().of(argument), Type::Array(_)) {
            return;
        }
        let Some(parent) = node
            .parent()
            .filter(|parent| parent.kind() == BINARY_EXPR && ast::operator(parent) == "+")
        else {
            return;
        };
        if parent
            .children()
            .any(|operand| operand != *node && is_string(ctx.types(), &operand))
        {
            out.push(Diagnostic::new(
                &VALUE_OF_META,
                node.text_range(),
                "concatenation converts the operand already; drop `String.valueOf`",
            ));
        }
    }
}

// --- Literals appended one after another -------------------------------------------------

/// `sb.append("Hello").append(" ").append("World")` does at run time, three
/// times over, what the compiler does for `sb.append("Hello World")`.
pub(crate) struct ConsecutiveLiteralAppends;

static LITERAL_APPENDS_META: RuleMeta = RuleMeta::new(
    "consecutive-literal-appends",
    "literals appended to a string builder one after another should be one literal",
)
.pmd("performance", "ConsecutiveLiteralAppends")
.opt_in()
.options(&[OptionSpec {
    name: "threshold",
    default: OptionDefault::Int(1),
    help: "how many literals may be appended in a row",
}]);

/// What appending an argument does to a run of appended literals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Appended {
    /// One more literal.
    Literal,
    /// Something else, after which the run goes on: a concatenation that
    /// does not end in a literal.
    Other,
    /// Something that ends the run.
    End,
}

/// Whether an expression is a literal, possibly negated or cast.
fn is_literal_value(expr: &SyntaxNode) -> bool {
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        LITERAL => true,
        PREFIX_EXPR if matches!(ast::operator(&expr).as_str(), "-" | "+") => expr
            .children()
            .next()
            .is_some_and(|operand| is_literal_value(&operand)),
        CAST_EXPR => expr
            .children()
            .filter(|child| !ast::is_type(child.kind()))
            .last()
            .is_some_and(|operand| is_literal_value(&operand)),
        _ => false,
    }
}

fn appended(types: &Types, argument: &SyntaxNode) -> Appended {
    let argument = ast::unparenthesized(argument);
    if is_literal_value(&argument) {
        return Appended::Literal;
    }
    if argument.kind() != BINARY_EXPR || ast::operator(&argument) != "+" {
        return Appended::End;
    }
    let operands = concatenated(&argument);
    if operands.iter().all(is_literal_value) {
        Appended::Literal
    } else if !is_string(types, &argument) {
        Appended::End
    } else if operands
        .last()
        .is_some_and(|last| ast::is_literal(&ast::unparenthesized(last), STRING_LITERAL))
    {
        Appended::Literal
    } else {
        Appended::Other
    }
}

/// The part of the code a use of a variable is in, such that a run of
/// appends does not go on from one part into another: a branch of an `if`,
/// a loop, a `case`, a `catch` or `finally`, a lambda, a method.
fn branch(usage: &SyntaxNode, scope: &SyntaxNode) -> Option<SyntaxNode> {
    let mut child = usage.clone();
    for ancestor in usage.ancestors().skip(1) {
        match ancestor.kind() {
            IF_STMT | CONDITIONAL_EXPR => return Some(child),
            FOR_STMT | FOREACH_STMT | WHILE_STMT | DO_STMT | SWITCH_GROUP | SWITCH_RULE
            | CATCH_CLAUSE | FINALLY_CLAUSE | LAMBDA_EXPR | METHOD_DECL | CONSTRUCTOR_DECL
            | INITIALIZER_BLOCK => return Some(ancestor),
            _ => {}
        }
        if ancestor == *scope {
            break;
        }
        child = ancestor;
    }
    None
}

/// A run of literals appended to one builder.
struct Run<'a> {
    types: &'a Types,
    threshold: i64,
    count: i64,
    first: Option<SyntaxNode>,
    out: &'a mut Vec<Diagnostic>,
}

impl Run<'_> {
    fn literal(&mut self, argument: &SyntaxNode) {
        if self.count == 0 {
            self.first = Some(argument.clone());
        }
        self.count += 1;
    }

    fn end(&mut self) {
        if self.count > self.threshold
            && let Some(first) = self.first.take()
        {
            self.out.push(Diagnostic::new(
                &LITERAL_APPENDS_META,
                first.text_range(),
                format!(
                    "{} literals are appended in a row; append them as one",
                    self.count
                ),
            ));
        }
        self.count = 0;
        self.first = None;
    }

    /// Follows the calls chained onto `start`, a builder.
    fn chain(&mut self, start: &SyntaxNode) {
        let mut current = start.clone();
        loop {
            let Some(parent) = current.parent() else {
                break;
            };
            if parent.kind() == PAREN_EXPR {
                current = parent;
                continue;
            }
            let Some(call) = call(&parent).filter(|call| call.receiver.as_ref() == Some(&current))
            else {
                break;
            };
            match (call.name.as_str(), call.args.first()) {
                ("append", Some(argument)) => match appended(self.types, argument) {
                    Appended::Literal => self.literal(argument),
                    Appended::Other => {}
                    Appended::End => self.end(),
                },
                _ => self.end(),
            }
            if !matches!(
                call.name.as_str(),
                "append" | "insert" | "reverse" | "replace" | "delete" | "deleteCharAt"
            ) {
                break;
            }
            current = parent;
        }
    }
}

/// The builder variables a node declares: fields, local variables and
/// parameters declared as `StringBuilder` or `StringBuffer`.
fn declared_builders(types: &Types, node: &SyntaxNode) -> Vec<SyntaxNode> {
    let declared: Vec<SyntaxNode> = match node.kind() {
        FIELD_DECL | LOCAL_VAR_DECL => node
            .children()
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
            .collect(),
        PARAM => vec![node.clone()],
        _ => Vec::new(),
    };
    declared
        .into_iter()
        .filter(|declared| is_builder(&types.variable_type(declared)))
        .collect()
}

/// Where the uses of a variable are to be found.
fn uses_scope(declared: &SyntaxNode) -> Option<SyntaxNode> {
    let is_field = declared
        .parent()
        .is_some_and(|parent| parent.kind() == FIELD_DECL);
    if is_field {
        declared.ancestors().find(|node| node.kind() == CLASS_BODY)
    } else {
        usages::scope_of(declared)
    }
}

impl Rule for ConsecutiveLiteralAppends {
    fn meta(&self) -> &'static RuleMeta {
        &LITERAL_APPENDS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for builder in declared_builders(ctx.types(), node) {
            let Some(scope) = uses_scope(&builder) else {
                continue;
            };
            let mut run = Run {
                types: ctx.types(),
                threshold: ctx.options.int("threshold"),
                count: 0,
                first: None,
                out,
            };
            let mut within = branch(&builder, &scope);
            // What the builder is made with: `new StringBuilder("a")`
            // starts a run, and appends may be chained onto it.
            if builder.kind() == VARIABLE_DECLARATOR
                && let Some(made) = flow::initializer(&builder)
                && let Some(new) = made
                    .descendants()
                    .chain(std::iter::once(made.clone()))
                    .find(|inner| is_new_builder(ctx.types(), inner) && chain_root(&made) == *inner)
            {
                if let [argument] = new_arguments(&new).as_slice()
                    && ast::is_literal(&ast::unparenthesized(argument), STRING_LITERAL)
                {
                    run.literal(argument);
                }
                run.chain(&new);
            }
            for usage in usages::uses(&scope, &builder) {
                let here = branch(&usage, &scope);
                if here != within {
                    run.end();
                    within = here;
                }
                let is_receiver = usage
                    .parent()
                    .and_then(|parent| call(&parent))
                    .is_some_and(|call| call.receiver.as_ref() == Some(&usage));
                if is_receiver {
                    run.chain(&usage);
                } else {
                    run.end();
                }
            }
            run.end();
        }
    }
}

/// What a chain of calls starts from: the receiver of its first call.
fn chain_root(expr: &SyntaxNode) -> SyntaxNode {
    let mut current = ast::unparenthesized(expr);
    while let Some(receiver) = call(&current).and_then(|call| call.receiver) {
        current = ast::unparenthesized(&receiver);
    }
    current
}

// --- Builders made too small ------------------------------------------------------------

/// A builder that outgrows its buffer copies everything into a bigger
/// one. Where the literals appended to a builder alone come to more than
/// the size it was made with (sixteen, if none was given), it should be
/// made bigger.
pub(crate) struct InsufficientStringBufferDeclaration;

static INSUFFICIENT_META: RuleMeta = RuleMeta::new(
    "insufficient-string-buffer-declaration",
    "a string builder should be made big enough for what is known to be appended to it",
)
.pmd("performance", "InsufficientStringBufferDeclaration")
.opt_in();

/// The value of an `int` expression the compiler can work out: literals,
/// `final` variables initialized with such, and arithmetic on them.
fn constant_int(types: &Types, expr: &SyntaxNode, depth: usize) -> Option<i64> {
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        LITERAL => {
            let token = ast::literal(&expr)?;
            (token.kind() == INT_LITERAL)
                .then(|| token.text().replace('_', "").parse().ok())
                .flatten()
        }
        BINARY_EXPR => {
            let mut operands = expr.children();
            let left = constant_int(types, &operands.next()?, depth)?;
            let right = constant_int(types, &operands.next()?, depth)?;
            match ast::operator(&expr).as_str() {
                "+" => left.checked_add(right),
                "-" => left.checked_sub(right),
                "*" => left.checked_mul(right),
                _ => None,
            }
        }
        NAME_EXPR | FIELD_ACCESS if depth < 4 => {
            constant_value(types, &expr).and_then(|value| constant_int(types, &value, depth + 1))
        }
        _ => None,
    }
}

/// What a name stands for, if it names a `final` variable with an
/// initializer.
fn constant_value(types: &Types, name: &SyntaxNode) -> Option<SyntaxNode> {
    let declarator = variable(types, name)?
        .node
        .filter(|node| node.kind() == VARIABLE_DECLARATOR)?;
    ast::has_modifier(&declarator.parent()?, FINAL_KW)
        .then(|| flow::initializer(&declarator))
        .flatten()
}

/// How many characters appending an expression is known to add: the
/// length of a literal as it prints, of the literals in a concatenation,
/// of the longer branch of a conditional; nothing for what is not known.
fn appended_length(types: &Types, expr: &SyntaxNode, depth: usize) -> i64 {
    let expr = ast::unparenthesized(expr);
    let length = |count: usize| i64::try_from(count).unwrap_or(0);
    match expr.kind() {
        LITERAL => {
            if let Some(count) = string_literal_length(&expr) {
                return length(count);
            }
            let Some(token) = ast::literal(&expr) else {
                return 0;
            };
            match token.kind() {
                CHAR_LITERAL => 1,
                INT_LITERAL | FLOAT_LITERAL => length(
                    token
                        .text()
                        .trim_end_matches(['l', 'L', 'f', 'F', 'd', 'D'])
                        .len(),
                ),
                TEXT_BLOCK => 0,
                _ => length(token.text().len()),
            }
        }
        CAST_EXPR => expr
            .children()
            .filter(|child| !ast::is_type(child.kind()))
            .last()
            .map_or(0, |operand| appended_length(types, &operand, depth)),
        BINARY_EXPR if ast::operator(&expr) == "+" => concatenated(&expr)
            .iter()
            .map(|operand| appended_length(types, operand, depth))
            .sum(),
        CONDITIONAL_EXPR => expr
            .children()
            .skip(1)
            .map(|branch| appended_length(types, &branch, depth))
            .max()
            .unwrap_or(0),
        NAME_EXPR | FIELD_ACCESS if depth < 4 => constant_value(types, &expr)
            .map_or(0, |value| appended_length(types, &value, depth + 1)),
        _ => 0,
    }
}

/// A builder as it was made, and what has been appended to it since.
struct Sized<'a> {
    types: &'a Types,
    made: SyntaxNode,
    capacity: i64,
    /// Appended wherever control goes.
    always: i64,
    /// Appended in the branches of an `if` or `switch`: for each such
    /// statement, each branch with what is appended in it. Only one branch
    /// runs, so the statement counts for its longest.
    branches: Vec<(SyntaxNode, Vec<(SyntaxNode, i64)>)>,
}

impl<'a> Sized<'a> {
    /// A builder made by `new`, if how big it is made can be told.
    fn made_by(types: &'a Types, new: &SyntaxNode) -> Option<Sized<'a>> {
        if !is_new_builder(types, new) {
            return None;
        }
        let (capacity, always) = match new_arguments(new).as_slice() {
            [] => (16, 0),
            [argument] => match string_literal_length(argument) {
                Some(count) => {
                    let count = i64::try_from(count).unwrap_or(0);
                    (16 + count, count)
                }
                None => (constant_int(types, argument, 0)?, 0),
            },
            _ => return None,
        };
        Some(Sized {
            types,
            made: new.clone(),
            capacity,
            always,
            branches: Vec::new(),
        })
    }

    fn total(&self) -> i64 {
        self.always
            + self
                .branches
                .iter()
                .map(|(_, branches)| branches.iter().map(|(_, sum)| *sum).max().unwrap_or(0))
                .sum::<i64>()
    }

    fn add(&mut self, length: i64, place: Option<(SyntaxNode, SyntaxNode)>) {
        let Some((statement, branch)) = place else {
            self.always += length;
            return;
        };
        let index = match self.branches.iter().position(|(s, _)| *s == statement) {
            Some(index) => index,
            None => {
                self.branches.push((statement, Vec::new()));
                self.branches.len() - 1
            }
        };
        let branches = &mut self.branches[index].1;
        match branches.iter_mut().find(|(b, _)| *b == branch) {
            Some((_, sum)) => *sum += length,
            None => branches.push((branch, length)),
        }
    }

    /// Follows the calls chained onto `start`, the builder.
    fn chain(&mut self, start: &SyntaxNode, scope: &SyntaxNode) {
        let place = branching(start, scope);
        let mut current = start.clone();
        loop {
            let Some(parent) = current.parent() else {
                break;
            };
            if parent.kind() == PAREN_EXPR {
                current = parent;
                continue;
            }
            let Some(call) = call(&parent).filter(|call| call.receiver.as_ref() == Some(&current))
            else {
                break;
            };
            match (call.name.as_str(), call.args.as_slice()) {
                ("append", arguments) => {
                    let length = arguments
                        .iter()
                        .map(|argument| appended_length(self.types, argument, 0))
                        .sum();
                    self.add(length, place.clone());
                }
                ("setLength", [length]) => {
                    if let Some(length) = constant_int(self.types, length, 0) {
                        self.always = length;
                        self.branches.clear();
                    }
                }
                ("ensureCapacity", [capacity]) => {
                    if let Some(capacity) = constant_int(self.types, capacity, 0) {
                        self.capacity = self.capacity.max(capacity);
                    }
                }
                _ => {}
            }
            if !matches!(
                call.name.as_str(),
                "append" | "insert" | "reverse" | "replace" | "delete" | "deleteCharAt"
            ) {
                break;
            }
            current = parent;
        }
    }

    fn check(&self, out: &mut Vec<Diagnostic>) {
        let total = self.total();
        if total > self.capacity {
            out.push(Diagnostic::new(
                &INSUFFICIENT_META,
                self.made.text_range(),
                format!(
                    "this builder is made with room for {} characters, but at least {total} are appended",
                    self.capacity
                ),
            ));
        }
    }
}

/// The outermost `if` or `switch` a use is in, below `scope`, and the
/// branch of the innermost one that it is in.
fn branching(usage: &SyntaxNode, scope: &SyntaxNode) -> Option<(SyntaxNode, SyntaxNode)> {
    let mut found: Option<(SyntaxNode, SyntaxNode)> = None;
    let mut child = usage.clone();
    for ancestor in usage.ancestors().skip(1) {
        if ancestor == *scope {
            break;
        }
        let branch = match ancestor.kind() {
            IF_STMT => Some(child.clone()),
            SWITCH_STMT | SWITCH_EXPR => usage.ancestors().find(|node| {
                matches!(node.kind(), SWITCH_GROUP | SWITCH_RULE)
                    && node.parent().and_then(|block| block.parent()).as_ref() == Some(&ancestor)
            }),
            _ => None,
        };
        if let Some(branch) = branch {
            found = Some(match found {
                Some((_, innermost)) => (ancestor.clone(), innermost),
                None => (ancestor.clone(), branch),
            });
        }
        child = ancestor;
    }
    found
}

impl Rule for InsufficientStringBufferDeclaration {
    fn meta(&self) -> &'static RuleMeta {
        &INSUFFICIENT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if node.kind() == PARAM {
            return;
        }
        for builder in declared_builders(ctx.types(), node) {
            let Some(scope) = uses_scope(&builder) else {
                continue;
            };
            let made = |value: &SyntaxNode| {
                let new = chain_root(value);
                let mut sized = Sized::made_by(ctx.types(), &new)?;
                sized.chain(&new, &scope);
                Some(sized)
            };
            let mut sized = flow::initializer(&builder).and_then(|value| made(&value));
            for usage in usages::uses(&scope, &builder) {
                let assigned = usage
                    .parent()
                    .filter(|parent| {
                        parent.kind() == ASSIGN_EXPR
                            && ast::operator(parent) == "="
                            && parent.children().next().as_ref() == Some(&usage)
                    })
                    .and_then(|assignment| assignment.children().nth(1));
                if let Some(value) = assigned {
                    if let Some(sized) = &sized {
                        sized.check(out);
                    }
                    sized = made(&value);
                } else if let Some(sized) = &mut sized {
                    sized.chain(&usage, &scope);
                }
            }
            if let Some(sized) = &sized {
                sized.check(out);
            }
        }
    }
}

/// `new StringBuilder('a')` is empty: the character is taken for a number,
/// the 97 characters to make room for.
pub(crate) struct StringBufferInstantiationWithChar;

static WITH_CHAR_META: RuleMeta = RuleMeta::new(
    "string-buffer-instantiation-with-char",
    "a `StringBuilder` made with a `char` does not start with it",
)
.pmd("errorprone", "StringBufferInstantiationWithChar")
.opt_in();

impl Rule for StringBufferInstantiationWithChar {
    fn meta(&self) -> &'static RuleMeta {
        &WITH_CHAR_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NEW_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let [argument] = &new_arguments(node)[..] else {
            return;
        };
        let types = ctx.types();
        let is_builder = ast::declared_type(node)
            .map(|ty| types.written(&ty))
            .is_some_and(|ty| {
                ty.is_class("java.lang.StringBuilder") || ty.is_class("java.lang.StringBuffer")
            });
        if is_builder && types.of(argument) == Type::Primitive("char") {
            out.push(Diagnostic::new(
                &WITH_CHAR_META,
                node.text_range(),
                "the `char` is taken for a capacity; pass a string to start with",
            ));
        }
    }
}

/// `equalsIgnoreCase` compares without making a copy in lower case first,
/// and does not depend on the language of the machine.
pub(crate) struct UnnecessaryCaseChange;

static CASE_CHANGE_META: RuleMeta = RuleMeta::new(
    "unnecessary-case-change",
    "compare with `equalsIgnoreCase`, not by changing the case first",
)
.pmd("errorprone", "UnnecessaryCaseChange")
.opt_in();

impl Rule for UnnecessaryCaseChange {
    fn meta(&self) -> &'static RuleMeta {
        &CASE_CHANGE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(comparison) = call(node) else {
            return;
        };
        let ([argument], "equals" | "equalsIgnoreCase") =
            (&comparison.args[..], comparison.name.as_str())
        else {
            return;
        };
        let changes_case = |expr: &SyntaxNode| {
            call(&ast::unparenthesized(expr)).is_some_and(|call| {
                matches!(call.name.as_str(), "toLowerCase" | "toUpperCase") && call.args.is_empty()
            })
        };
        if changes_case(argument) || comparison.receiver.as_ref().is_some_and(changes_case) {
            out.push(Diagnostic::new(
                &CASE_CHANGE_META,
                node.text_range(),
                "`equalsIgnoreCase` compares without changing the case first",
            ));
        }
    }
}
