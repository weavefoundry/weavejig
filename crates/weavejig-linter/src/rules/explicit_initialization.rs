use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange, child_node, child_token};

use crate::ast;
use crate::options::{OptionDefault, OptionSpec};
use crate::usages::{access, uses};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// A field set to the value it would have anyway: `int n = 0;`,
/// `Object o = null;`, `boolean b = false;`. The initializer does nothing.
///
/// `redundant-field-initializer` is PMD's version, which also sees the
/// default value through parentheses, a sign or a cast to a primitive type.
pub(crate) struct ExplicitInitialization;

static META: RuleMeta = RuleMeta::new(
    "explicit-initialization",
    "fields should not be explicitly initialized to their type's default value",
)
.checkstyle("ExplicitInitialization")
.fixable()
.options(&[OptionSpec {
    name: "only-object-references",
    default: OptionDefault::Bool(false),
    help: "report only `null` initializers, not those of primitive types",
}]);

/// `explicit-initialization` as PMD draws the line: the default value may
/// be written in parentheses, with a sign, as in `-0`, or cast to a
/// primitive type, as in `(long) 0`, and a `char` may be written with any
/// escape for zero, such as `'\u0000'`. A negative floating-point zero,
/// `-0.0`, is reported as PMD reports it, but is not the default, so it
/// has no fix.
pub(crate) struct RedundantFieldInitializer;

static PMD_META: RuleMeta = RuleMeta::new(
    "redundant-field-initializer",
    "fields should not be initialized to their type's default value",
)
.pmd("performance", "RedundantFieldInitializer")
.opt_in()
.fixable();

/// The escapes of a `char` literal for zero.
const ZERO_CHARS: [&str; 4] = ["'\\0'", "'\\00'", "'\\000'", "'\\u0000'"];

/// The expression under parentheses, a sign and casts to primitive types,
/// and whether the signs over it negate it: an odd number of `-`.
fn unwrapped(expr: &SyntaxNode) -> (SyntaxNode, bool) {
    let mut expr = expr.clone();
    let mut negated = false;
    loop {
        let inner = match expr.kind() {
            PAREN_EXPR => expr.children().next(),
            PREFIX_EXPR if matches!(ast::operator(&expr).as_str(), "+" | "-") => {
                negated ^= ast::operator(&expr) == "-";
                expr.children().next()
            }
            CAST_EXPR
                if ast::declared_type(&expr).is_some_and(|ty| ty.kind() == PRIMITIVE_TYPE) =>
            {
                expr.children().last()
            }
            _ => None,
        };
        match inner {
            Some(inner) => expr = inner,
            None => return (expr, negated),
        }
    }
}

/// Whether a numeric literal is zero: `0`, `0L`, `0x0`, `0.0f`, `0e0`.
fn is_zero(literal: &str) -> bool {
    let text = literal.to_ascii_lowercase().replace('_', "");
    let digits = match text.strip_prefix("0x").or_else(|| text.strip_prefix("0b")) {
        // In a hexadecimal literal `f` and `d` are digits. Only `l` is a
        // suffix there; a floating-point one has its suffix after the `p`.
        Some(digits) => digits
            .split('p')
            .next()
            .unwrap_or(digits)
            .trim_end_matches('l'),
        None => text
            .split('e')
            .next()
            .unwrap_or(&text)
            .trim_end_matches(['l', 'f', 'd']),
    };
    !digits.is_empty() && digits.chars().all(|c| c == '0' || c == '.')
}

impl Rule for ExplicitInitialization {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        check(
            &META,
            node,
            ctx.options.bool("only-object-references"),
            false,
            out,
        );
    }
}

impl Rule for RedundantFieldInitializer {
    fn meta(&self) -> &'static RuleMeta {
        &PMD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        check(&PMD_META, node, false, true, out);
    }
}

/// Whether a field may have been given a value before its initializer runs:
/// the constructor of a superclass runs first, and may call a method of this
/// class that sets the field. The initializer then takes that back.
fn may_be_set_before(field: &SyntaxNode, declarator: &SyntaxNode) -> bool {
    let Some(body) = field
        .parent()
        .filter(|_| !ast::has_modifier(field, STATIC_KW))
    else {
        return false;
    };
    let has_superclass = body.parent().is_some_and(|class| match class.kind() {
        CLASS_DECL => child_node(&class, EXTENDS_CLAUSE).is_some(),
        // The class of a constant extends the `enum`.
        kind => matches!(kind, NEW_EXPR | ENUM_CONSTANT),
    });
    has_superclass
        && uses(&body, declarator).iter().any(|usage| {
            access(usage).writes()
                && usage
                    .ancestors()
                    .find(|node| matches!(node.kind(), METHOD_DECL | CONSTRUCTOR_DECL | FIELD_DECL))
                    .is_some_and(|member| member.kind() == METHOD_DECL)
        })
}

/// Reports the fields of a declaration that are initialized to their
/// default value. With `unwrap`, the value is looked for as PMD looks.
fn check(
    meta: &'static RuleMeta,
    node: &SyntaxNode,
    only_object_references: bool,
    unwrap: bool,
    out: &mut Vec<Diagnostic>,
) {
    {
        // A final field has no default: it must be given a value.
        if node.kind() != FIELD_DECL
            || ast::has_modifier(node, FINAL_KW)
            || ast::owner(node).is_none_or(|owner| ast::is_interface(&owner))
        {
            return;
        }
        let Some(ty) = ast::declared_type(node) else {
            return;
        };
        for declarator in node
            .children()
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
        {
            let (Some(name), Some(value)) = (ast::name(&declarator), declarator.children().last())
            else {
                continue;
            };
            let (shown, negated) = if unwrap {
                unwrapped(&value)
            } else {
                (value.clone(), false)
            };
            let Some(literal) = ast::literal(&shown) else {
                continue;
            };
            // `-0.0` is negative zero, which is not the default: `1 / -0.0`
            // is negative infinity. PMD reports it all the same, and so
            // does this, but removing the initializer would change the
            // value, so no fix is offered.
            let negative_zero = negated && literal.kind() == FLOAT_LITERAL;
            // `int a[]` is an array, whatever the declared type says.
            let primitive = (ty.kind() == PRIMITIVE_TYPE
                && child_token(&declarator, L_BRACK).is_none())
            .then(|| ast::compact(&ty));
            let is_default = match primitive.as_deref() {
                None => literal.kind() == NULL_KW,
                Some(_) if only_object_references => false,
                Some("boolean") => literal.kind() == FALSE_KW,
                Some("char") => {
                    (if unwrap {
                        ZERO_CHARS.contains(&literal.text())
                    } else {
                        literal.text() == "'\\0'"
                    }) || (literal.kind() == INT_LITERAL && is_zero(literal.text()))
                }
                Some(_) => {
                    matches!(literal.kind(), INT_LITERAL | FLOAT_LITERAL) && is_zero(literal.text())
                }
            };
            if !is_default {
                continue;
            }
            let Some(before_eq) = child_token(&declarator, EQ)
                .and_then(|eq| weavejig_syntax::prev_significant_token(&eq))
            else {
                continue;
            };
            if negative_zero {
                out.push(Diagnostic::new(
                    meta,
                    name.text_range(),
                    format!(
                        "field `{}` is explicitly initialized to negative zero, which compares equal to its default value",
                        name.text()
                    ),
                ));
                continue;
            }
            let initializer =
                TextRange::new(before_eq.text_range().end(), value.text_range().end());
            let diagnostic = Diagnostic::new(
                meta,
                name.text_range(),
                format!(
                    "field `{}` is explicitly initialized to `{}`, its default value",
                    name.text(),
                    literal.text()
                ),
            );
            out.push(if may_be_set_before(node, &declarator) {
                diagnostic
            } else {
                diagnostic.with_fix("remove the initializer", vec![Edit::delete(initializer)])
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::is_zero;

    #[test]
    fn zeros() {
        for zero in [
            "0", "0L", "00", "0x0", "0x00L", "0.0", "0f", "0.0d", "0e5", "0_0", "0b0", ".0",
            "0x0p0", "0x0.0p0f", "0X0P0D",
        ] {
            assert!(is_zero(zero), "{zero}");
        }
        // `f` and `d` are digits of a hexadecimal literal, not suffixes.
        for other in [
            "1", "0x10", "0.1", "10", "0xf", "1e0", "0b1", "08", "0x0f", "0x0FF", "0x0d", "0x0dL",
            "0x0fp0",
        ] {
            assert!(!is_zero(other), "{other}");
        }
    }
}
