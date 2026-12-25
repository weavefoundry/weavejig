//! Rules about how values are compared.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode};

use crate::options::{OptionDefault, OptionSpec};
use crate::types::{Type, Types};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, scope};

/// `name.equals("x")` throws when `name` is null; `"x".equals(name)` is
/// false. A constant string is as safe a receiver as a literal: it is never
/// null either.
///
/// `equals-avoid-null` is Checkstyle's version, which looks at `equals` and
/// `equalsIgnoreCase` on variables only. This one follows PMD: any receiver,
/// constants as well as literals, and the comparing methods of `String`
/// too.
pub(crate) struct LiteralsFirstInComparisons;

static META: RuleMeta = RuleMeta::new(
    "literals-first-in-comparisons",
    "string comparisons should be called on the literal, which is never null",
)
.pmd("bestpractices", "LiteralsFirstInComparisons")
.opt_in();

/// Whether an expression is a constant string: a literal, a `final`
/// `String` variable set to one where it is declared, or several of these
/// joined with `+`.
fn is_constant_string(expr: &SyntaxNode, depth: u8) -> bool {
    if depth > 8 {
        return false;
    }
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        LITERAL => ast::literal(&expr)
            .is_some_and(|token| matches!(token.kind(), STRING_LITERAL | TEXT_BLOCK)),
        // `(String) "x"`.
        CAST_EXPR => expr
            .children()
            .last()
            .is_some_and(|operand| is_constant_string(&operand, depth + 1)),
        BINARY_EXPR if ast::operator(&expr) == "+" => {
            let operands: Vec<SyntaxNode> = expr.children().collect();
            operands.len() == 2
                && operands
                    .iter()
                    .all(|operand| is_constant(operand, depth + 1))
                && operands
                    .iter()
                    .any(|operand| is_constant_string(operand, depth + 1))
        }
        NAME_EXPR => ast::name(&expr)
            .and_then(|name| scope::resolve(&expr, name.text()))
            .is_some_and(|declared| is_string_constant(&declared, depth)),
        // `Type.NAME`, where `Type` is a class of this file.
        FIELD_ACCESS => {
            let Some(receiver) = ast::receiver(&expr).filter(|r| r.kind() == NAME_EXPR) else {
                return false;
            };
            let Some(field) = ast::tokens(&expr).filter(|t| t.kind() == IDENT).last() else {
                return false;
            };
            let type_name = ast::name_text(&receiver);
            if scope::resolve(&receiver, &type_name).is_some() {
                return false;
            }
            let root = expr.ancestors().last().unwrap_or_else(|| expr.clone());
            ast::names(&root)
                .types(&type_name)
                .iter()
                .filter_map(|ty| scope::field(ty, field.text()))
                .any(|declared| {
                    is_static_field(&declared.node) && is_string_constant(&declared, depth)
                })
        }
        _ => false,
    }
}

/// A constant of any type that may be joined to a string.
fn is_constant(expr: &SyntaxNode, depth: u8) -> bool {
    let inner = ast::unparenthesized(expr);
    (inner.kind() == LITERAL && !ast::is_literal(&inner, NULL_KW))
        || is_constant_string(&inner, depth)
}

/// The field declaration a declarator belongs to is static, in so many
/// words or by standing in an interface.
fn is_static_field(declarator: &SyntaxNode) -> bool {
    declarator.parent().is_some_and(|field| {
        ast::has_modifier(&field, STATIC_KW)
            || ast::owner(&field).is_some_and(|o| ast::is_interface(&o))
    })
}

fn is_string_constant(declared: &scope::Declared, depth: u8) -> bool {
    if declared.node.kind() != VARIABLE_DECLARATOR {
        return false;
    }
    let Some(decl) = declared.node.parent() else {
        return false;
    };
    let is_final = ast::has_modifier(&decl, FINAL_KW)
        || (declared.is_field && ast::owner(&decl).is_some_and(|o| ast::is_interface(&o)));
    let is_string = declared
        .ty
        .as_ref()
        .is_some_and(|ty| matches!(scope::type_text(ty).as_str(), "String" | "java.lang.String"));
    is_final
        && is_string
        && declared
            .node
            .children()
            .last()
            .is_some_and(|init| is_constant_string(&init, depth + 1))
}

/// Whether the receiver of a call is evidently a `String`.
fn is_string(expr: &SyntaxNode) -> bool {
    let expr = ast::unparenthesized(expr);
    if let Some((name, arguments)) = ast::call(&expr) {
        return name.text() == "toString" && ast::arguments(&arguments).is_empty();
    }
    scope::evident_type(&expr)
        .is_some_and(|ty| matches!(ty.as_str(), "String" | "java.lang.String"))
}

impl Rule for LiteralsFirstInComparisons {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, arguments)) = ast::call(node) else {
            return;
        };
        let any_receiver = matches!(name.text(), "equals" | "equalsIgnoreCase");
        if !any_receiver
            && !matches!(
                name.text(),
                "compareTo" | "compareToIgnoreCase" | "contentEquals"
            )
        {
            return;
        }
        let Some(receiver) = ast::receiver(node) else {
            return;
        };
        let arguments = ast::arguments(&arguments);
        let [argument] = arguments.as_slice() else {
            return;
        };
        if !is_constant_string(argument, 0) || is_constant_string(&receiver, 0) {
            return;
        }
        // The methods that only `String` has are reported where the
        // receiver is seen to be one.
        let known_string = match name.text() {
            // Nothing but `String` has `contentEquals`.
            "contentEquals" => scope::evident_type(&ast::unparenthesized(&receiver))
                .is_none_or(|ty| matches!(ty.as_str(), "String" | "java.lang.String")),
            _ => is_string(&receiver),
        };
        if !any_receiver && !known_string {
            return;
        }
        out.push(Diagnostic::new(
            &META,
            node.text_range(),
            format!(
                "call `{}` on the constant, which cannot be null",
                name.text()
            ),
        ));
    }
}

// --- ComparisonWithNaN --------------------------------------------------------

/// `x == Double.NaN` is false whatever `x` is, NaN included, and `!=` is
/// always true. `Double.isNaN(x)` is the test that was meant.
pub(crate) struct ComparisonWithNaN;

static COMPARISON_WITH_NAN_META: RuleMeta = RuleMeta::new(
    "comparison-with-nan",
    "use `Double.isNaN` or `Float.isNaN`: nothing compares equal to `NaN`",
)
.pmd("errorprone", "ComparisonWithNaN")
.opt_in();

impl Rule for ComparisonWithNaN {
    fn meta(&self) -> &'static RuleMeta {
        &COMPARISON_WITH_NAN_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[BINARY_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let operator = ast::operator(node);
        if !matches!(operator.as_str(), "==" | "!=" | "<" | "<=" | ">" | ">=") {
            return;
        }
        for operand in node.children() {
            let class = match ast::compact(&ast::unparenthesized(&operand)).as_str() {
                "Double.NaN" | "java.lang.Double.NaN" => "Double",
                "Float.NaN" | "java.lang.Float.NaN" => "Float",
                _ => continue,
            };
            let answer = if operator == "!=" { "true" } else { "false" };
            out.push(Diagnostic::new(
                &COMPARISON_WITH_NAN_META,
                operand.text_range(),
                format!("comparing with `NaN` is always {answer}; use `{class}.isNaN(...)`"),
            ));
        }
    }
}

/// `a == b` asks whether the two are the same object. Whether they are
/// equal, `equals` tells.
pub(crate) struct CompareObjectsWithEquals;

static OBJECTS_META: RuleMeta = RuleMeta::new(
    "compare-objects-with-equals",
    "objects should be compared with `equals`, not `==`",
)
.pmd("errorprone", "CompareObjectsWithEquals")
.opt_in()
.options(&[OptionSpec {
    name: "types-that-compare-by-reference",
    default: OptionDefault::List(&[]),
    help: "classes, by their full names, whose objects may be compared with `==`, and those of their subclasses",
}]);

/// Whether an expression names a constant, going by its capitals. Those
/// that stand for something special are meant to be compared like this.
fn is_named_as_constant(expr: &SyntaxNode) -> bool {
    let expr = ast::unparenthesized(expr);
    let name = match expr.kind() {
        NAME_EXPR | FIELD_ACCESS => ast::tokens(&expr)
            .filter(|token| token.kind() == IDENT)
            .last(),
        _ => None,
    };
    name.is_some_and(|name| {
        name.text().starts_with(char::is_uppercase)
            && name
                .text()
                .chars()
                .all(|c| c.is_uppercase() || c.is_ascii_digit() || c == '_')
    })
}

/// Whether `==` is for certain not the way to compare the objects of a
/// type: enum constants, and the classes themselves, exist only once.
fn is_compared_by_value(types: &Types, ty: &Type) -> bool {
    match ty {
        Type::Class(..) => {
            types.is_declared(ty) && !types.is_enum(ty) && !ty.is_class("java.lang.Class")
        }
        Type::Array(_) | Type::Var(_) => ty.is_known(),
        _ => false,
    }
}

/// Whether an expression is in a method called `equals`, where `==` is a
/// fair first question.
fn is_in_equals(expr: &SyntaxNode) -> bool {
    expr.ancestors()
        .find(|node| matches!(node.kind(), METHOD_DECL | CLASS_BODY))
        .is_some_and(|node| node.kind() == METHOD_DECL && ast::name_text(&node) == "equals")
}

impl Rule for CompareObjectsWithEquals {
    fn meta(&self) -> &'static RuleMeta {
        &OBJECTS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[BINARY_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let operator = ast::operator(node);
        if !matches!(&*operator, "==" | "!=") {
            return;
        }
        let types = ctx.types();
        let allowed = ctx.options.list("types-that-compare-by-reference");
        let is_fine = |operand: &SyntaxNode| {
            ast::is_literal(&ast::unparenthesized(operand), NULL_KW)
                || is_named_as_constant(operand)
                || {
                    let ty = types.of(operand);
                    !is_compared_by_value(types, &ty)
                        || allowed.iter().any(|name| types.is_a(&ty, name))
                }
        };
        if node.children().any(|operand| is_fine(&operand)) || is_in_equals(node) {
            return;
        }
        out.push(Diagnostic::new(
            &OBJECTS_META,
            node.text_range(),
            format!("`{operator}` compares references; `equals` compares objects"),
        ));
    }
}
