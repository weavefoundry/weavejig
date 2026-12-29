//! Conversions that are written out though the compiler would make them:
//! casts, and boxing with `valueOf` and `intValue()`.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange, child_node, first_token};

use crate::types::{Type, Types, binary_promoted, promoted, whole_value};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta, ast};

/// What is made of the value of an expression, which decides what else its
/// type could be.
enum Place {
    /// It is assigned to a variable, returned, or cast, and so converted to
    /// this type.
    Assigned(Type),
    /// It is an argument of the call.
    Argument { call: SyntaxNode, index: usize },
    /// It is one operand of a binary operator, and this the other. The
    /// variable changed by `+=` and the like is an operand, too.
    Operand {
        operator: String,
        other: SyntaxNode,
        is_left: bool,
        is_compound: bool,
    },
    /// It is the operand of `-`, `+` or `~`.
    Signed,
    /// It is one of the branches of `? :`, and this the other.
    Branch { other: SyntaxNode },
    /// It is what an `if`, a loop, `!`, `&&` or `||` decides by.
    Condition,
    /// It is the index of an array element.
    Index,
    /// It is the length of a new array.
    Length,
    /// It is switched on.
    Selector,
    /// It is what a `for` goes through.
    Iterated(SyntaxNode),
    /// A method is called on it, or a field accessed.
    Receiver(SyntaxNode),
    /// An element of it is read.
    Array,
    /// It is locked, thrown, or the message of an `assert`.
    Object,
    /// Anywhere else, its type is what it says.
    Other,
}

/// `expr` with any parentheses around it.
fn with_parentheses(expr: &SyntaxNode) -> SyntaxNode {
    let is_paren = |node: &SyntaxNode| node.kind() == PAREN_EXPR;
    let mut outer = expr.clone();
    while let Some(parent) = outer.parent().filter(is_paren) {
        outer = parent;
    }
    outer
}

fn place(types: &Types, expr: &SyntaxNode) -> Place {
    let value = with_parentheses(expr);
    let Some(parent) = value.parent() else {
        return Place::Other;
    };
    let index = parent.children().position(|child| child == value);
    let is_first = index == Some(0);
    let sibling = || parent.children().find(|child| *child != value);
    match parent.kind() {
        ARG_LIST => match parent.parent().zip(index) {
            Some((call, index)) => Place::Argument { call, index },
            None => Place::Other,
        },
        BINARY_EXPR | ASSIGN_EXPR => {
            let operator = ast::operator(&parent);
            match (operator.as_str(), sibling()) {
                ("&&" | "||", _) => Place::Condition,
                ("=", _) => assigned(types, expr),
                (_, Some(_)) if is_first && parent.kind() == ASSIGN_EXPR => Place::Other,
                (_, Some(other)) => Place::Operand {
                    operator: match parent.kind() {
                        ASSIGN_EXPR => operator.trim_end_matches('=').to_string(),
                        _ => operator,
                    },
                    other,
                    is_left: is_first,
                    is_compound: parent.kind() == ASSIGN_EXPR,
                },
                _ => Place::Other,
            }
        }
        PREFIX_EXPR => match ast::operator(&parent).as_str() {
            "!" => Place::Condition,
            "-" | "+" | "~" => Place::Signed,
            _ => Place::Other,
        },
        CONDITIONAL_EXPR if is_first => Place::Condition,
        CONDITIONAL_EXPR => match parent.children().skip(1).find(|child| *child != value) {
            Some(other) => Place::Branch { other },
            None => Place::Other,
        },
        IF_STMT | WHILE_STMT if is_first => Place::Condition,
        FOR_STMT | DO_STMT => Place::Condition,
        ASSERT_STMT if is_first => Place::Condition,
        ASSERT_STMT | THROW_STMT | SYNCHRONIZED_STMT => Place::Object,
        SWITCH_STMT | SWITCH_EXPR if is_first => Place::Selector,
        FOREACH_STMT => Place::Iterated(parent),
        ARRAY_ACCESS if is_first => {
            let element = with_parentheses(&parent);
            let is_written = element.parent().is_some_and(|parent| {
                parent.kind() == ASSIGN_EXPR && parent.children().next() == Some(element)
            });
            if is_written {
                Place::Other
            } else {
                Place::Array
            }
        }
        ARRAY_ACCESS => Place::Index,
        DIM_EXPR => Place::Length,
        METHOD_CALL | FIELD_ACCESS => Place::Receiver(parent),
        _ => assigned(types, expr),
    }
}

/// The place of an expression that is assigned, or in one of the branches of
/// a `switch` that is.
fn assigned(types: &Types, expr: &SyntaxNode) -> Place {
    let whole = whole_value(expr);
    match whole.parent() {
        // The parameter of a method is chosen by its arguments.
        Some(parent) if parent.kind() == ARG_LIST => Place::Other,
        // PMD does not look at what a lambda is assigned to.
        _ => types.target(expr).map_or(Place::Other, Place::Assigned),
    }
}

// --- Casts --------------------------------------------------------------------

/// A cast to a type that the expression has already, or would be converted
/// to without it, says nothing, and stays silent when the types change and
/// it should have said something.
pub(crate) struct UnnecessaryCast;

static CAST_META: RuleMeta = RuleMeta::new(
    "unnecessary-cast",
    "casts that the compiler does not need should be left out",
)
.pmd("codestyle", "UnnecessaryCast")
.fixable()
.opt_in();

/// Whether every value of the primitive type `from` stays what it is in the
/// numeric type `to`.
fn is_exact(from: &str, to: &str) -> bool {
    match to {
        "float" => matches!(from, "byte" | "short" | "char" | "float"),
        "double" => from != "long",
        _ => true,
    }
}

/// Whether a value converted from the type `from` to `via` and then to `to`
/// comes out as if it were converted at once.
fn is_same_through(from: &Type, via: &Type, to: &Type) -> bool {
    match (from.unboxed(), via.unboxed(), to) {
        (Some(from), Some(via), Type::Primitive(to)) => is_exact(from, via) || via == *to,
        // In a box, a number has the type it had.
        (Some(from), Some(via), _) => from == via,
        _ => true,
    }
}

fn is_boolean(ty: &Type) -> bool {
    ty.unboxed() == Some("boolean")
}

/// Whether an operator does the same with an operand of type `from` as with
/// one cast to `to`.
fn is_same_operand(types: &Types, place: &Place, from: &Type, to: &Type) -> bool {
    let Place::Operand {
        operator,
        other,
        is_left,
        is_compound,
    } = place
    else {
        return false;
    };
    let operator = operator.as_str();
    let other_type = types.of(other);
    if operator == "+" && (other_type.is_string() || from.is_string() || to.is_string()) {
        // The characters of a `char[]` are not what it has for a string.
        return !to.is_primitive()
            && !from.is_primitive()
            && !matches!(from, Type::Array(_))
            && (other_type.is_string() || from.is_string());
    }
    let (narrow, wide) = (
        binary_promoted(from, &other_type),
        binary_promoted(to, &other_type),
    );
    let is_exact_in = |wide: &Type| match (from.unboxed(), to.unboxed(), wide) {
        (Some(from), Some(to), Type::Primitive(wide)) => is_exact(from, to) || to == *wide,
        _ => false,
    };
    match operator {
        "<<" | ">>" | ">>>" if *is_left => {
            promoted(from).is_known() && promoted(from) == promoted(to)
        }
        "<<" | ">>" | ">>>" => promoted(to).is_known(),
        "==" | "!=" => {
            let is_value = |ty: &Type| ty.is_primitive();
            if is_value(&other_type)
                || is_value(from) && is_value(to) && other_type.unboxed().is_some()
            {
                let exact = |ty: &Type| match (ty.unboxed(), &wide) {
                    (Some(ty), Type::Primitive(wide)) => is_exact(ty, wide),
                    _ => false,
                };
                is_boolean(from) && is_boolean(&other_type)
                    || wide.is_known() && narrow == wide && is_exact_in(&wide)
                    || exact(from) && exact(&other_type)
            } else {
                !from.is_primitive()
                    && !to.is_primitive()
                    && (types.is_subtype(from, &other_type) == Some(true)
                        || types.is_subtype(&other_type, from) == Some(true))
            }
        }
        "&" | "|" | "^" if is_boolean(from) => is_boolean(&other_type),
        // What is left of a `long` in an `int` does not depend on the rest.
        "+" | "-" | "*" | "&" | "|" | "^" if *is_compound => {
            let is_integer = |ty: &Type| matches!(ty, Type::Primitive("int" | "long"));
            wide.is_known()
                && (narrow == wide && is_exact_in(&wide)
                    || is_integer(&narrow) && is_integer(&wide))
        }
        _ => wide.is_known() && narrow == wide && is_exact_in(&wide),
    }
}

/// Whether an expression of type `from` could stand where it is cast to
/// `to`, and mean the same.
fn is_needless(types: &Types, cast: &SyntaxNode, from: &Type, to: &Type) -> bool {
    if from == to {
        return *from != Type::Null;
    }
    if !types.is_assignable(from, to) {
        return false;
    }
    match place(types, cast) {
        Place::Assigned(target) => {
            target.is_known()
                && types.is_assignable(from, &target)
                && is_same_through(from, to, &target)
        }
        place @ Place::Operand { .. } => is_same_operand(types, &place, from, to),
        Place::Signed => promoted(from) == promoted(to),
        Place::Condition => is_boolean(from),
        Place::Index | Place::Length => promoted(from) == Type::Primitive("int"),
        Place::Selector => true,
        Place::Iterated(statement) => {
            let (element, cast) = (types.element(from), types.element(to));
            let is_var = child_node(&statement, LOCAL_VAR_DECL)
                .and_then(|variable| ast::declared_type(&variable))
                .is_none_or(|ty| ast::compact(&ty) == "var");
            cast.is_known() && (element == cast || !is_var && types.is_assignable(&element, &cast))
        }
        Place::Receiver(access) if access.kind() == METHOD_CALL => {
            !from.is_primitive() && *from != Type::Null && types.is_same_on(&access, from)
        }
        Place::Receiver(access) => match (from, types.referenced(&access)) {
            (Type::Array(_), _) => true,
            (_, Some(field)) => ast::tokens(&access)
                .last()
                .and_then(|name| types.field(from, name.text()))
                .is_some_and(|other| field.node.is_some() && other.node == field.node),
            _ => false,
        },
        Place::Array => matches!(from, Type::Array(_)),
        Place::Object => !from.is_primitive() && *from != Type::Null,
        Place::Argument { .. } | Place::Branch { .. } | Place::Other => false,
    }
}

/// Leaves only the operand of a cast, without the parentheses around the cast
/// if the operand can do without them: `((Foo) a).b()` becomes `a.b()`.
fn removal(cast: &SyntaxNode, operand: &SyntaxNode) -> Vec<Edit> {
    let is_primary = matches!(
        operand.kind(),
        NAME_EXPR | FIELD_ACCESS | METHOD_CALL | ARRAY_ACCESS | THIS_EXPR | PAREN_EXPR
    );
    // In `return((Foo) a)`, they are all that is between two words.
    let is_apart = |paren: &SyntaxNode| {
        first_token(paren)
            .and_then(|first| first.prev_token())
            .is_none_or(|before| !before.text().ends_with(char::is_alphanumeric))
    };
    let whole = cast
        .parent()
        .filter(|parent| is_primary && parent.kind() == PAREN_EXPR && is_apart(parent))
        .unwrap_or_else(|| cast.clone());
    let (outer, inner) = (whole.text_range(), operand.text_range());
    // In `return(int) a` and `-(int) -a`, the cast is all that keeps two
    // tokens apart. Of several casts in a row, all may go.
    let outermost = whole
        .ancestors()
        .take_while(|node| *node == whole || node.kind() == CAST_EXPR)
        .last();
    let before = outermost
        .and_then(|outermost| first_token(&outermost)?.prev_token())
        .and_then(|before| before.text().chars().next_back());
    let after = first_token(operand).and_then(|after| after.text().chars().next());
    let is_word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '$');
    let would_join = before.zip(after).is_some_and(|(before, after)| {
        is_word(before) && is_word(after) || matches!(before, '+' | '-') && before == after
    });
    let gap = if would_join { " " } else { "" };
    let start = TextRange::new(outer.start(), inner.start());
    let mut edits = vec![Edit::replace(start, gap)];
    if inner.end() < outer.end() {
        edits.push(Edit::delete(TextRange::new(inner.end(), outer.end())));
    }
    edits
}

/// Whether something else needs a cast that makes no difference by itself.
fn is_relied_on(types: &Types, cast: &SyntaxNode) -> bool {
    match place(types, cast) {
        // Of the two in `(double) a / (double) b`, one has to stay, or it is
        // whole numbers that are divided. The fixes are made together.
        Place::Operand {
            other,
            is_left: true,
            ..
        } => other.descendants().any(|node| node.kind() == CAST_EXPR),
        // What is private is not a member of the classes that extend its
        // own, though they are in the same file.
        Place::Receiver(access) => {
            let member = match access.kind() {
                METHOD_CALL => types
                    .resolve(&access, false)
                    .and_then(|call| call.method.node),
                _ => types.referenced(&access).and_then(|field| field.node),
            };
            let declaration = member.and_then(|member| {
                member
                    .ancestors()
                    .find(|node| matches!(node.kind(), FIELD_DECL | METHOD_DECL))
            });
            declaration.is_some_and(|member| ast::has_modifier(&member, PRIVATE_KW))
        }
        _ => false,
    }
}

impl Rule for UnnecessaryCast {
    fn meta(&self) -> &'static RuleMeta {
        &CAST_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CAST_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // `(A & B) c` is there to say that it is both.
        let Some(written) = ast::declared_type(node).filter(|ty| ty.kind() != INTERSECTION_TYPE)
        else {
            return;
        };
        let Some(operand) = node.children().last().filter(|last| *last != written) else {
            return;
        };
        let types = ctx.types();
        let to = types.written(&written);
        if !to.is_known() {
            return;
        }
        let is_function = matches!(
            ast::unparenthesized(&operand).kind(),
            LAMBDA_EXPR | METHOD_REF
        );
        let is_needless = if is_function {
            matches!(place(types, node), Place::Assigned(target) if target == to)
        } else {
            let from = types.of(&operand);
            from.is_known() && is_needless(types, node, &from, &to)
        };
        if is_needless {
            let diagnostic = Diagnostic::new(
                &CAST_META,
                node.text_range(),
                format!(
                    "the cast to `{}` makes no difference",
                    ast::compact(&written)
                ),
            );
            out.push(if is_relied_on(types, node) {
                diagnostic
            } else {
                diagnostic.with_fix("remove the cast", removal(node, &operand))
            });
        }
    }
}

// --- Boxing -------------------------------------------------------------------

/// The compiler puts a number in a box where one is needed, and takes it
/// out again. `valueOf` and `intValue()` are for the rare place where it
/// would do something else.
pub(crate) struct UnnecessaryBoxing;

static BOXING_META: RuleMeta = RuleMeta::new(
    "unnecessary-boxing",
    "boxing and unboxing that the compiler does by itself should be left to it",
)
.pmd("codestyle", "UnnecessaryBoxing")
.fixable()
.opt_in();

/// The method that makes a primitive type of a string, without a box.
fn parser(primitive: &str) -> Option<&'static str> {
    Some(match primitive {
        "boolean" => "Boolean.parseBoolean",
        "byte" => "Byte.parseByte",
        "double" => "Double.parseDouble",
        "float" => "Float.parseFloat",
        "int" => "Integer.parseInt",
        "long" => "Long.parseLong",
        "short" => "Short.parseShort",
        _ => return None,
    })
}

/// A call or `new` that puts a value into a box, or takes it out.
struct Conversion {
    /// What is converted.
    value: SyntaxNode,
    from: Type,
    /// The primitive type that goes into the box, or comes out.
    primitive: &'static str,
    is_boxing: bool,
}

impl Conversion {
    fn find(types: &Types, node: &SyntaxNode) -> Option<Conversion> {
        let (class, args) = if node.kind() == NEW_EXPR {
            if child_node(node, CLASS_BODY).is_some() {
                return None;
            }
            (
                types.written(&ast::declared_type(node)?),
                child_node(node, ARG_LIST)?,
            )
        } else {
            let (name, args) = ast::call(node)?;
            let receiver = ast::receiver(node)?;
            if let Some(primitive) = unboxed_by(name.text()) {
                let from = types.of(&receiver);
                let is_unboxing = !from.is_primitive()
                    && from.unboxed().is_some()
                    && ast::arguments(&args).is_empty();
                return is_unboxing.then_some(Conversion {
                    value: receiver,
                    from,
                    primitive,
                    is_boxing: false,
                });
            }
            if name.text() != "valueOf" {
                return None;
            }
            (types.class_named(&receiver)?, args)
        };
        let primitive = class.unboxed()?;
        let args = ast::arguments(&args);
        let value = args.first()?.clone();
        let from = types.of(&value);
        // `Integer.valueOf(text, 16)` is as good as `parseInt(text, 16)`.
        (args.len() == 1 || from.is_string()).then_some(Conversion {
            value,
            from,
            primitive,
            is_boxing: true,
        })
    }
}

/// The primitive type that `intValue()` and the like return.
fn unboxed_by(method: &str) -> Option<&'static str> {
    Some(match method {
        "booleanValue" => "boolean",
        "byteValue" => "byte",
        "charValue" => "char",
        "doubleValue" => "double",
        "floatValue" => "float",
        "intValue" => "int",
        "longValue" => "long",
        "shortValue" => "short",
        _ => return None,
    })
}

/// The lambda that `expr` is the result of, if any.
fn lambda_returning(expr: &SyntaxNode) -> Option<SyntaxNode> {
    let parent = whole_value(expr).parent()?;
    match parent.kind() {
        LAMBDA_EXPR => Some(parent),
        RETURN_STMT => parent
            .ancestors()
            .find(|node| matches!(node.kind(), LAMBDA_EXPR | METHOD_DECL))
            .filter(|node| node.kind() == LAMBDA_EXPR),
        _ => None,
    }
}

/// Whether the compiler would box or unbox `expr` by itself where it stands,
/// if its type were `other`: the box of the primitive type it has, or the
/// other way around.
fn is_automatic(types: &Types, expr: &SyntaxNode, other: &Type) -> bool {
    match place(types, expr) {
        Place::Assigned(target) => {
            let is_cast = with_parentheses(expr)
                .parent()
                .is_some_and(|parent| parent.kind() == CAST_EXPR);
            if is_cast {
                // `(long) (Integer) i` is one conversion too many.
                return !target.is_primitive() && target.is_known()
                    || target.unboxed() == other.unboxed();
            }
            types.is_assignable(other, &target)
                || !target.is_known() && lambda_returning(expr).is_some()
        }
        Place::Argument { call, index } => types.is_same_with_argument(&call, index, other),
        Place::Operand {
            operator,
            other: beside,
            is_left,
            ..
        } => {
            let operand = types.of(&beside);
            match operator.as_str() {
                // Next to an unknown type, it may be a string that is made.
                "+" => !operand.is_string() && (operand.is_known() || !other.is_primitive()),
                // Of two that are taken out of boxes, one has to be, or it
                // would be the boxes that are compared.
                "==" | "!=" => {
                    let is_unboxed = |node| {
                        Conversion::find(types, &node)
                            .is_some_and(|conversion| !conversion.is_boxing)
                    };
                    operand.is_primitive()
                        && !(is_left && is_unboxed(ast::unparenthesized(&beside)))
                }
                "<" | ">" | "<=" | ">=" => operand.unboxed().is_some(),
                _ => true,
            }
        }
        Place::Branch { other: branch } => {
            let conditional = with_parentheses(expr).parent();
            let ty = types.of(&branch);
            if ty.is_primitive() || ty.unboxed().is_none() {
                return ty.is_known();
            }
            // Next to a box, a number takes what is in that out, and there
            // may be nothing in it.
            (!other.is_primitive() || is_boxed_here(types, &branch))
                && conditional.is_some_and(|whole| is_automatic(types, &whole, other))
        }
        Place::Signed | Place::Condition | Place::Index | Place::Selector => true,
        _ => false,
    }
}

/// Whether an expression is a box that is being made, and so never `null`.
fn is_boxed_here(types: &Types, expr: &SyntaxNode) -> bool {
    Conversion::find(types, &ast::unparenthesized(expr))
        .is_some_and(|conversion| conversion.is_boxing)
}

/// Whether an expression of the box type of `primitive` is only made to be
/// taken out of the box.
fn is_unboxed(types: &Types, expr: &SyntaxNode, primitive: &'static str) -> bool {
    let wanted = Type::Primitive(primitive);
    match place(types, expr) {
        Place::Assigned(target) => target == wanted,
        Place::Argument { call, index } => {
            types
                .resolve(&call, false)
                .and_then(|call| call.declared_param(index))
                == Some(wanted)
        }
        Place::Branch { other } => types.of(&other).is_primitive(),
        _ => is_automatic(types, expr, &wanted),
    }
}

/// Whether a number that is widened by a detour over a box, or by
/// `longValue()`, would be widened just so by itself.
fn is_widened(types: &Types, expr: &SyntaxNode, from: &Type, primitive: &'static str) -> bool {
    let to = Type::Primitive(primitive);
    if !types.is_assignable(from, &to) {
        return false;
    }
    match place(types, expr) {
        Place::Assigned(target) => {
            target.is_primitive()
                && types.is_assignable(&to, &target)
                && is_same_through(from, &to, &target)
        }
        Place::Argument { call, index } => {
            let param = types
                .resolve(&call, false)
                .and_then(|call| call.declared_param(index));
            param.is_some_and(|param| param.is_primitive() && is_same_through(from, &to, &param))
                && types.is_same_with_argument(&call, index, from)
        }
        Place::Operand {
            operator,
            other,
            is_left,
            is_compound,
        } => {
            // A comparison comes out the same in any type that has both.
            if matches!(operator.as_str(), "<" | ">" | "<=" | ">=") {
                let is_exact = |ty: &Type| ty.unboxed().is_some_and(|ty| is_exact(ty, primitive));
                return is_exact(from) && is_exact(&types.of(&other));
            }
            let place = Place::Operand {
                operator,
                other,
                is_left,
                is_compound,
            };
            is_same_operand(types, &place, from, &to)
        }
        Place::Branch { other } => {
            let other = types.of(&other);
            other.is_primitive() && binary_promoted(from, &other) == binary_promoted(&to, &other)
        }
        Place::Signed => promoted(from) == promoted(&to),
        _ => false,
    }
}

impl Rule for UnnecessaryBoxing {
    fn meta(&self) -> &'static RuleMeta {
        &BOXING_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL, NEW_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let types = ctx.types();
        let Some(conversion) = Conversion::find(types, node) else {
            return;
        };
        let Conversion {
            value,
            from,
            primitive,
            is_boxing,
        } = &conversion;
        let (is_boxing, is_call) = (*is_boxing, node.kind() == METHOD_CALL);
        let message = if from.is_string() {
            let Some(parser) = parser(primitive).filter(|_| is_call) else {
                return;
            };
            if !is_unboxed(types, node, primitive) {
                return;
            }
            format!("the box this makes is unpacked at once; use `{parser}`")
        } else if from.unboxed() != Some(primitive) {
            if !is_widened(types, node, from, primitive) {
                return;
            }
            format!("`{from}` is converted to `{primitive}` without this")
        } else if is_boxing && !from.is_primitive() {
            if !is_call {
                return;
            }
            "this is in a box already".to_string()
        } else if is_automatic(types, node, from) {
            let what = if is_boxing { "boxed" } else { "unboxed" };
            format!("the value is {what} without this")
        } else {
            return;
        };
        let diagnostic = Diagnostic::new(&BOXING_META, node.text_range(), message);
        // Where a variable of a known type takes it, there is nothing else
        // to it. `new` makes a box of its own, which may matter, and so may
        // that taking `null` out of a box fails.
        let is_plain = is_call
            && from.unboxed() == Some(primitive)
            && node.parent().is_some_and(|parent| {
                matches!(
                    parent.kind(),
                    VARIABLE_DECLARATOR | ASSIGN_EXPR | RETURN_STMT
                )
            })
            && types
                .target(node)
                .is_some_and(|target| target.is_known() && (is_boxing || target.is_primitive()));
        out.push(if is_plain {
            let edit = Edit::replace(node.text_range(), value.text().to_string());
            diagnostic.with_fix("leave it to the compiler", vec![edit])
        } else {
            diagnostic
        });
    }
}
