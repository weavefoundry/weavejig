//! Where a line is broken: before or after an operator or a separator,
//! and in which statements not at all.
//!
//! These mirror Checkstyle's `OperatorWrap`, `SeparatorWrap` and
//! `NoLineWrap`.

use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, child_token, first_token,
    last_token, next_significant_token, prev_significant_token,
};

use crate::layout::{Cs, blank_after, blank_before, cs, operator_range, space_after, space_before};
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// The edits that move a token from the start of its line to the end of
/// the code before it.
fn to_previous_line(
    ctx: &Context<'_>,
    range: TextRange,
    prev: &SyntaxToken,
    spaced: bool,
) -> Vec<Edit> {
    let text = &ctx.text[range];
    let moved = if spaced {
        format!(" {text}")
    } else {
        text.to_string()
    };
    vec![
        Edit::insert(prev.text_range().end(), moved),
        Edit::delete(range.cover(space_after(ctx.text, range.end()))),
    ]
}

/// The edits that move a token from the end of its line to the start of
/// the code after it.
fn to_next_line(
    ctx: &Context<'_>,
    range: TextRange,
    next: &SyntaxToken,
    spaced: bool,
) -> Vec<Edit> {
    let text = &ctx.text[range];
    let moved = if spaced {
        format!("{text} ")
    } else {
        text.to_string()
    };
    vec![
        Edit::delete(space_before(ctx.text, range.start()).cover(range)),
        Edit::insert(next.text_range().start(), moved),
    ]
}

// --- Operator wrap --------------------------------------------------------------

/// Where an expression is broken at an operator, the operator starts the
/// new line.
///
/// That is `option = "nl"`; with `"eol"` the operator ends the old line.
/// `tokens` lists the operators: the assignment operators and `::` can be
/// added to the default. A comment after an operator does not keep it
/// from being the last thing on its line.
pub(crate) struct OperatorWrap;

static OPERATOR_META: RuleMeta = RuleMeta::new(
    "operator-wrap",
    "a line broken at an operator should break before it, or after it, as the style has it",
)
.checkstyle("OperatorWrap")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "option",
        default: OptionDefault::Str("nl"),
        help: "`nl` to start the new line with the operator, `eol` to end the old line with it",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "question",
            "colon",
            "equal",
            "not-equal",
            "div",
            "plus",
            "minus",
            "star",
            "mod",
            "sr",
            "bsr",
            "ge",
            "gt",
            "sl",
            "le",
            "lt",
            "bxor",
            "bor",
            "lor",
            "band",
            "land",
            "type-extension-and",
            "literal-instanceof",
        ]),
        help: "the operators to check, by Checkstyle's names in lower case; `assign`, the other assignment operators and `method-ref` can be added",
    },
]);

/// Whether a token is an operator before its operand, or `new`: what
/// Checkstyle looks past when it looks for where an operand starts.
fn is_prefix(token: &SyntaxToken) -> bool {
    // The `new` of `Type::new` is the operand itself.
    token.parent().is_some_and(|parent| match parent.kind() {
        NEW_EXPR => token.kind() == NEW_KW,
        PREFIX_EXPR => matches!(
            token.kind(),
            PLUS | MINUS | BANG | TILDE | PLUS_PLUS | MINUS_MINUS
        ),
        _ => false,
    })
}

impl Rule for OperatorWrap {
    fn meta(&self) -> &'static RuleMeta {
        &OPERATOR_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let kind = cs(token);
        if kind == Cs::Other || !ctx.checks(kind) {
            return;
        }
        // The colon of a `case` is no operator.
        if kind == Cs::Colon
            && token
                .parent()
                .is_some_and(|parent| parent.kind() == SWITCH_GROUP)
        {
            return;
        }
        let Some(range) = operator_range(token) else {
            return;
        };
        let Some(prev) = prev_significant_token(token) else {
            return;
        };
        let line = ctx.line(range.start());
        let after_left = ctx.line(prev.text_range().end()) == line;
        let what = &ctx.text[range];
        if ctx.options.str("option") == "eol" {
            if !after_left {
                out.push(
                    Diagnostic::new(
                        &OPERATOR_META,
                        range,
                        format!("`{what}` should be on the previous line"),
                    )
                    .with_fix(
                        format!("move the `{what}` to the end of the previous line"),
                        to_previous_line(ctx, range, &prev, true),
                    ),
                );
            }
            return;
        }
        // The last token of the operator: the others of `>>` come first.
        let mut last = token.clone();
        while last.text_range().end() < range.end() {
            match last.next_token() {
                Some(next) => last = next,
                None => return,
            }
        }
        let Some(next) = next_significant_token(&last) else {
            return;
        };
        let mut operand = next.clone();
        while is_prefix(&operand) {
            match next_significant_token(&operand) {
                Some(next) => operand = next,
                None => break,
            }
        }
        if after_left && ctx.line_of(&operand) != line {
            let diagnostic = Diagnostic::new(
                &OPERATOR_META,
                range,
                format!("`{what}` should be on a new line"),
            );
            out.push(if ctx.line_of(&next) != line {
                diagnostic.with_fix(
                    format!("move the `{what}` to the start of the next line"),
                    to_next_line(ctx, range, &next, true),
                )
            } else {
                diagnostic
            });
        }
    }
}

// --- Separator wrap -------------------------------------------------------------

/// Where a line is broken at a `.` or a `,`, the separator ends the old
/// line.
///
/// That is `option = "eol"`; with `"nl"` the separator starts the new
/// line. Projects commonly run the rule twice: `,` with `eol` and `.`
/// with `nl`. `tokens` lists the separators.
pub(crate) struct SeparatorWrap;

static SEPARATOR_META: RuleMeta = RuleMeta::new(
    "separator-wrap",
    "a line broken at a separator should break after it, or before it, as the style has it",
)
.checkstyle("SeparatorWrap")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "option",
        default: OptionDefault::Str("eol"),
        help: "`eol` to end the old line with the separator, `nl` to start the new line with it",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&["dot", "comma"]),
        help: "the separators to check, by Checkstyle's names in lower case: `semi`, `ellipsis`, `at`, `lparen`, `rparen`, `array-declarator`, `rbrack` and `method-ref` are the others",
    },
]);

/// Whether a `(` opens the arguments of a method call, which Checkstyle
/// does not count among the parentheses.
fn opens_call(token: &SyntaxToken) -> bool {
    token.kind() == L_PAREN
        && token.parent().is_some_and(|list| {
            list.kind() == ARG_LIST
                && list.parent().is_some_and(|call| {
                    call.kind() == METHOD_CALL && child_token(&call, IDENT).is_some()
                })
        })
}

impl Rule for SeparatorWrap {
    fn meta(&self) -> &'static RuleMeta {
        &SEPARATOR_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let kind = cs(token);
        if kind == Cs::Other || !ctx.checks(kind) || opens_call(token) {
            return;
        }
        let range = token.text_range();
        let what = token.text();
        // A space goes with a `,` or a `;` that moves, and with nothing
        // else.
        let spaced = matches!(token.kind(), COMMA | SEMI);
        if ctx.options.str("option") == "nl" {
            if blank_after(ctx.text, range.end()) {
                let diagnostic = Diagnostic::new(
                    &SEPARATOR_META,
                    range,
                    format!("`{what}` should be on a new line"),
                );
                let next = next_significant_token(token).filter(|next| next.kind() != EOF);
                out.push(match next {
                    Some(next) if !blank_before(ctx.text, range.start()) => diagnostic.with_fix(
                        format!("move the `{what}` to the start of the next line"),
                        to_next_line(ctx, range, &next, spaced),
                    ),
                    _ => diagnostic,
                });
            }
        } else if blank_before(ctx.text, range.start()) {
            let diagnostic = Diagnostic::new(
                &SEPARATOR_META,
                range,
                format!("`{what}` should be on the previous line"),
            );
            out.push(match prev_significant_token(token) {
                Some(prev) => diagnostic.with_fix(
                    format!("move the `{what}` to the end of the previous line"),
                    to_previous_line(ctx, range, &prev, false),
                ),
                None => diagnostic,
            });
        }
    }
}

// --- No line wrap ---------------------------------------------------------------

/// A `package` or `import` statement is written in one line.
///
/// `tokens` can add the headers of classes, interfaces, enums, records,
/// methods and constructors: all that comes before the body, with its
/// `{`. With `skip-annotations`, which is the default, a declaration that
/// has annotations is measured from after its modifiers.
pub(crate) struct NoLineWrap;

static NO_WRAP_META: RuleMeta = RuleMeta::new(
    "no-line-wrap",
    "`package` and `import` statements should not be wrapped",
)
.checkstyle("NoLineWrap")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "skip-annotations",
        default: OptionDefault::Bool(true),
        help: "measure a declaration that has annotations from after its modifiers",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "package-def",
            "import",
            "static-import",
            "module-import",
            "module-def",
        ]),
        help: "what to check, by Checkstyle's names in lower case: `class-def`, `interface-def`, `enum-def`, `record-def`, `method-def`, `ctor-def` and `compact-ctor-def` can be added",
    },
]);

/// What a statement or a declaration is to `NoLineWrap`, and a word for
/// it.
fn wrap_kind(node: &SyntaxNode) -> Option<(Cs, &'static str)> {
    Some(match node.kind() {
        PACKAGE_DECL => (Cs::PackageDef, "package statement"),
        IMPORT_DECL if child_token(node, STATIC_KW).is_some() => {
            (Cs::StaticImport, "import statement")
        }
        IMPORT_DECL => (Cs::Import, "import statement"),
        MODULE_DECL => (Cs::ModuleDef, "module declaration"),
        CLASS_DECL => (Cs::ClassDef, "class header"),
        INTERFACE_DECL => (Cs::InterfaceDef, "interface header"),
        ENUM_DECL => (Cs::EnumDef, "enum header"),
        RECORD_DECL => (Cs::RecordDef, "record header"),
        // The elements of an annotation type are not methods to Checkstyle.
        METHOD_DECL
            if node
                .parent()
                .and_then(|body| body.parent())
                .is_some_and(|owner| owner.kind() == ANNOTATION_TYPE_DECL) =>
        {
            return None;
        }
        METHOD_DECL => (Cs::MethodDef, "method header"),
        CONSTRUCTOR_DECL if node.children().any(|child| child.kind() == PARAM_LIST) => {
            (Cs::CtorDef, "constructor header")
        }
        CONSTRUCTOR_DECL => (Cs::CompactCtorDef, "constructor header"),
        _ => return None,
    })
}

impl Rule for NoLineWrap {
    fn meta(&self) -> &'static RuleMeta {
        &NO_WRAP_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((kind, name)) = wrap_kind(node) else {
            return;
        };
        if !ctx.checks(kind) {
            return;
        }
        // The annotations of a package are not part of its statement.
        let first = if kind == Cs::PackageDef {
            child_token(node, PACKAGE_KW)
        } else {
            first_token(node)
        };
        let Some(first) = first else {
            return;
        };
        // With annotations, all the modifiers are left out.
        let annotated = (kind == Cs::PackageDef || ctx.options.bool("skip-annotations"))
            && node
                .children()
                .take_while(|child| matches!(child.kind(), MODIFIERS | ANNOTATION))
                .any(|child| {
                    child.kind() == ANNOTATION || child.children().any(|m| m.kind() == ANNOTATION)
                });
        let start = if annotated {
            node.children_with_tokens()
                .filter(|child| {
                    !child.kind().is_trivia() && !matches!(child.kind(), MODIFIERS | ANNOTATION)
                })
                .find_map(|child| match child {
                    weavejig_syntax::NodeOrToken::Node(child) => first_token(&child),
                    weavejig_syntax::NodeOrToken::Token(token) => Some(token),
                })
        } else {
            Some(first.clone())
        };
        // A header ends with the `{` of its body.
        let end = node
            .children()
            .find(|child| matches!(child.kind(), BLOCK | CLASS_BODY))
            .and_then(|body| first_token(&body))
            .or_else(|| child_token(node, L_BRACE))
            .or_else(|| last_token(node));
        let (Some(start), Some(end)) = (start, end) else {
            return;
        };
        if ctx.line_of(&start) == ctx.line_of(&end) {
            return;
        }
        let diagnostic = Diagnostic::new(
            &NO_WRAP_META,
            first.text_range(),
            format!("this {name} should not be wrapped"),
        );
        // Join the lines, if no comment is in the way.
        let mut edits = Vec::new();
        let mut token = start.clone();
        while token != end {
            let Some(next) = token.next_token() else {
                break;
            };
            if next.kind().is_comment() {
                out.push(diagnostic);
                return;
            }
            if next.kind() == WHITESPACE && next.text().contains(['\n', '\r']) {
                let before = next.prev_token().map(|t| t.kind());
                let after = next.next_token().map(|t| t.kind());
                let tight = matches!(before, Some(DOT | L_PAREN | LT | AT))
                    || matches!(after, Some(DOT | COMMA | R_PAREN | SEMI | GT | L_PAREN));
                edits.push(Edit::replace(
                    next.text_range(),
                    if tight { "" } else { " " },
                ));
            }
            token = next;
        }
        out.push(if edits.is_empty() {
            diagnostic
        } else {
            diagnostic.with_fix("join the lines", edits)
        });
    }
}
