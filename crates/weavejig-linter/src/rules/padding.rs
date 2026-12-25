//! Whitespace just inside parentheses, and between a name and the
//! parenthesis after it.
//!
//! These mirror Checkstyle's checks of the same names. Each has an
//! `option`: `nospace`, the default, for `f(x)`, or `space` for `f( x )`.

use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, next_significant_token,
    prev_significant_token, significant_children,
};

use crate::layout::{
    Cs, blank_before, char_after, char_before, followed, is_whitespace, not_followed, not_preceded,
    preceded,
};
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

const OPTION: OptionSpec = OptionSpec {
    name: "option",
    default: OptionDefault::Str("nospace"),
    help: "`nospace` for no whitespace, `space` for some",
};

fn wants_space(ctx: &Context<'_>) -> bool {
    ctx.options.str("option") == "space"
}

/// What a pair of parentheses belongs to, as Checkstyle names it: the
/// call, declaration or statement that the option `tokens` lists.
fn owner_of(parens: &SyntaxNode) -> Option<Cs> {
    let of = parens.parent();
    let of_kind = of.as_ref().map(SyntaxNode::kind);
    Some(match parens.kind() {
        ARG_LIST => match of_kind? {
            METHOD_CALL => {
                // `this(...)` and `super(...)` have no name.
                let of = of?;
                let mut parts = significant_children(&of);
                let first = parts.next()?;
                let named = parts.any(|part| part.kind() == IDENT);
                match first.kind() {
                    THIS_EXPR if !named => Cs::CtorCall,
                    SUPER_EXPR if !named => Cs::SuperCtorCall,
                    _ => Cs::MethodCall,
                }
            }
            NEW_EXPR => Cs::LiteralNew,
            ENUM_CONSTANT => Cs::EnumConstantDef,
            _ => return None,
        },
        ANNOTATION_ARGS => Cs::Annotation,
        PARAM_LIST => match of_kind? {
            METHOD_DECL => {
                let in_annotation = of?
                    .parent()
                    .and_then(|body| body.parent())
                    .is_some_and(|ty| ty.kind() == ANNOTATION_TYPE_DECL);
                if in_annotation {
                    Cs::AnnotationFieldDef
                } else {
                    Cs::MethodDef
                }
            }
            CONSTRUCTOR_DECL => Cs::CtorDef,
            RECORD_DECL => Cs::RecordDef,
            _ => return None,
        },
        LAMBDA_PARAMS => Cs::Lambda,
        IF_STMT => Cs::LiteralIf,
        WHILE_STMT => Cs::LiteralWhile,
        DO_STMT => Cs::LiteralDo,
        SWITCH_STMT | SWITCH_EXPR => Cs::LiteralSwitch,
        SYNCHRONIZED_STMT => Cs::LiteralSynchronized,
        CATCH_CLAUSE => Cs::LiteralCatch,
        FOR_STMT | FOREACH_STMT => Cs::LiteralFor,
        RESOURCE_LIST => Cs::ResourceSpecification,
        RECORD_PATTERN => Cs::RecordPatternDef,
        // Checkstyle comes to the parentheses of an expression from the
        // token above them: a `.` they are the left of, a conditional
        // they are an operand of, or else the expression as a whole.
        PAREN_EXPR => match of_kind? {
            FIELD_ACCESS | METHOD_CALL | METHOD_REF => Cs::Dot,
            CONDITIONAL_EXPR => Cs::Question,
            _ => Cs::Expr,
        },
        _ => return None,
    })
}

/// Reports a `(` that is followed the wrong way and a `)` that is
/// preceded the wrong way.
fn check_paren(
    meta: &'static RuleMeta,
    paren: &SyntaxToken,
    ctx: &Context<'_>,
    out: &mut Vec<Diagnostic>,
) {
    let range = paren.text_range();
    let space = wants_space(ctx);
    if paren.kind() == L_PAREN {
        let Some(after) = char_after(ctx.text, range.end()) else {
            return;
        };
        if !space && is_whitespace(after) {
            out.push(followed(meta, ctx.text, range, "("));
        } else if space && !is_whitespace(after) && after != ')' {
            out.push(not_followed(meta, range, "("));
        }
    } else {
        let Some(before) = char_before(ctx.text, range.start()) else {
            return;
        };
        if !space && is_whitespace(before) && !blank_before(ctx.text, range.start()) {
            out.push(preceded(meta, ctx.text, range, ")"));
        } else if space && !is_whitespace(before) && before != '(' {
            out.push(not_preceded(meta, range, ")"));
        }
    }
}

// --- Paren pad --------------------------------------------------------------------

/// No whitespace after a `(` or before a `)`; or, with `option = "space"`,
/// some in both places.
///
/// A `(` at the end of its line and a `)` at the start of one are fine.
/// Casts have a rule of their own, `typecast-paren-pad`, and so have the
/// empty parts of a `for`: `empty-for-initializer-pad` and
/// `empty-for-iterator-pad`.
pub(crate) struct ParenPad;

static PAREN_META: RuleMeta = RuleMeta::new(
    "paren-pad",
    "parentheses should not be padded with whitespace",
)
.checkstyle("ParenPad")
.opt_in()
.fixable()
.options(&[
    OPTION,
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "annotation",
            "annotation-field-def",
            "ctor-call",
            "ctor-def",
            "dot",
            "enum-constant-def",
            "expr",
            "literal-catch",
            "literal-do",
            "literal-for",
            "literal-if",
            "literal-new",
            "literal-switch",
            "literal-synchronized",
            "literal-while",
            "method-call",
            "method-def",
            "question",
            "resource-specification",
            "super-ctor-call",
            "lambda",
            "record-def",
            "record-pattern-def",
        ]),
        help: "whose parentheses to check, by Checkstyle's names in lower case; `expr` is for those around an expression",
    },
]);

impl Rule for ParenPad {
    fn meta(&self) -> &'static RuleMeta {
        &PAREN_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !matches!(token.kind(), L_PAREN | R_PAREN) {
            return;
        }
        let Some(parens) = token.parent() else {
            return;
        };
        let Some(owner) = owner_of(&parens) else {
            return;
        };
        // Every expression is inside one that `expr` stands for.
        let checked =
            ctx.checks(owner) || (matches!(owner, Cs::Dot | Cs::Question) && ctx.checks(Cs::Expr));
        if !checked {
            return;
        }
        // Next to a part of a `for` that is not there, and after the
        // last `;` of the resources of a `try`.
        let skipped = match (parens.kind(), token.kind()) {
            (FOR_STMT, L_PAREN) => {
                next_significant_token(token).is_some_and(|next| next.kind() == SEMI)
            }
            (FOR_STMT | RESOURCE_LIST, _) => {
                prev_significant_token(token).is_some_and(|prev| prev.kind() == SEMI)
            }
            _ => false,
        };
        if !skipped {
            check_paren(&PAREN_META, token, ctx, out);
        }
    }
}

// --- Typecast paren pad -------------------------------------------------------------

/// No whitespace inside the parentheses of a cast; or, with `option =
/// "space"`, some on both sides.
pub(crate) struct TypecastParenPad;

static TYPECAST_META: RuleMeta = RuleMeta::new(
    "typecast-paren-pad",
    "the parentheses of a cast should not be padded with whitespace",
)
.checkstyle("TypecastParenPad")
.opt_in()
.fixable()
.options(&[OPTION]);

impl Rule for TypecastParenPad {
    fn meta(&self) -> &'static RuleMeta {
        &TYPECAST_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if matches!(token.kind(), L_PAREN | R_PAREN)
            && token
                .parent()
                .is_some_and(|parent| parent.kind() == CAST_EXPR)
        {
            check_paren(&TYPECAST_META, token, ctx, out);
        }
    }
}

// --- Method param pad ---------------------------------------------------------------

/// No whitespace between the name of a method or constructor, where it is
/// declared or called, and the `(` after it; or, with `option = "space"`,
/// some.
///
/// The `(` belongs on the line of the name, unless `allow-line-breaks`
/// says it may start a line.
pub(crate) struct MethodParamPad;

static METHOD_META: RuleMeta = RuleMeta::new(
    "method-param-pad",
    "no whitespace should come between a method's name and its `(`",
)
.checkstyle("MethodParamPad")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "allow-line-breaks",
        default: OptionDefault::Bool(false),
        help: "accept a `(` that starts a line",
    },
    OPTION,
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "ctor-def",
            "ctor-call",
            "literal-new",
            "method-call",
            "method-def",
            "super-ctor-call",
            "enum-constant-def",
            "record-def",
            "record-pattern-def",
        ]),
        help: "whose `(` to check, by Checkstyle's names in lower case",
    },
]);

impl Rule for MethodParamPad {
    fn meta(&self) -> &'static RuleMeta {
        &METHOD_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if token.kind() != L_PAREN {
            return;
        }
        let Some(owner) = token.parent().as_ref().and_then(owner_of) else {
            return;
        };
        let named = matches!(
            owner,
            Cs::CtorDef
                | Cs::CtorCall
                | Cs::LiteralNew
                | Cs::MethodCall
                | Cs::MethodDef
                | Cs::SuperCtorCall
                | Cs::EnumConstantDef
                | Cs::RecordDef
                | Cs::RecordPatternDef
        );
        if !named || !ctx.checks(owner) {
            return;
        }
        let range = token.text_range();
        if blank_before(ctx.text, range.start()) {
            if !ctx.options.bool("allow-line-breaks") {
                let mut diagnostic = preceded(&METHOD_META, ctx.text, range, "(");
                diagnostic.message = "`(` should be on the previous line".to_string();
                out.push(diagnostic);
            }
            return;
        }
        let spaced = char_before(ctx.text, range.start()).is_some_and(is_whitespace);
        if wants_space(ctx) && !spaced {
            out.push(not_preceded(&METHOD_META, range, "("));
        } else if !wants_space(ctx) && spaced {
            out.push(preceded(&METHOD_META, ctx.text, range, "("));
        }
    }
}

// --- Empty for pads -----------------------------------------------------------------

/// No whitespace before the `;` of a `for` without an initializer: `for (;
/// i < n; i++)`. With `option = "space"`, some. A `;` that starts a line is
/// left alone.
pub(crate) struct EmptyForInitializerPad;

static INITIALIZER_META: RuleMeta = RuleMeta::new(
    "empty-for-initializer-pad",
    "an empty `for` initializer should not be padded with whitespace",
)
.checkstyle("EmptyForInitializerPad")
.opt_in()
.fixable()
.options(&[OPTION]);

impl Rule for EmptyForInitializerPad {
    fn meta(&self) -> &'static RuleMeta {
        &INITIALIZER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FOR_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let mut parts = significant_children(node).skip_while(|part| part.kind() != L_PAREN);
        parts.next();
        let Some(semi) = parts
            .next()
            .and_then(|part| part.into_token())
            .filter(|token| token.kind() == SEMI)
        else {
            return;
        };
        let range = semi.text_range();
        if blank_before(ctx.text, range.start()) {
            return;
        }
        let spaced = char_before(ctx.text, range.start()).is_some_and(is_whitespace);
        if wants_space(ctx) && !spaced {
            out.push(not_preceded(&INITIALIZER_META, range, ";"));
        } else if !wants_space(ctx) && spaced {
            out.push(preceded(&INITIALIZER_META, ctx.text, range, ";"));
        }
    }
}

/// No whitespace after the last `;` of a `for` without an update: `for (int
/// i = 0; i < n;)`. With `option = "space"`, some. A `;` that ends a line
/// is left alone.
pub(crate) struct EmptyForIteratorPad;

static ITERATOR_META: RuleMeta = RuleMeta::new(
    "empty-for-iterator-pad",
    "an empty `for` update should not be padded with whitespace",
)
.checkstyle("EmptyForIteratorPad")
.opt_in()
.fixable()
.options(&[OPTION]);

impl Rule for EmptyForIteratorPad {
    fn meta(&self) -> &'static RuleMeta {
        &ITERATOR_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FOR_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(close) = weavejig_syntax::child_token(node, R_PAREN) else {
            return;
        };
        let Some(semi) = prev_significant_token(&close).filter(|prev| prev.kind() == SEMI) else {
            return;
        };
        let range = semi.text_range();
        let Some(after) = char_after(ctx.text, range.end()) else {
            return;
        };
        if wants_space(ctx) && !is_whitespace(after) {
            out.push(not_followed(&ITERATOR_META, range, ";"));
        } else if !wants_space(ctx) && is_whitespace(after) {
            out.push(followed(&ITERATOR_META, ctx.text, range, ";"));
        }
    }
}
