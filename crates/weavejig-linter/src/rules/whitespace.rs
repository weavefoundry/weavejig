//! Whitespace next to tokens: where there must be some, and where there
//! must be none.
//!
//! These mirror Checkstyle's checks of the same names, which look at the
//! one character before or after a token in its line. Which tokens is an
//! option of each: Checkstyle's names for kinds of token, in lower case
//! (`plus-assign`, `literal-if`, `generic-start`).

use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, TextSize, last_token,
    next_significant_token, prev_significant_token, significant_children,
};

use crate::layout::{
    Cs, blank_before, brace_owner, char_after, char_before, cs, followed, is_empty, is_whitespace,
    line_end, not_followed, not_preceded, operator_range, preceded,
};
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

// --- Whitespace around ----------------------------------------------------------

/// Operators, braces and keywords are set off by whitespace on both sides.
///
/// A token at the start of its line is preceded well enough, and one at the
/// end is followed well enough. `return;` is fine, and so is a `}` before
/// `)`, `;`, `,` or `.`: the end of an anonymous class or a lambda in an
/// expression. The braces of `{{ ... }}` may touch.
///
/// The `allow-empty-` options excuse a `{}` of the kind they name. The
/// colon of a `case`, the `*` of an import, and the `}` of an array
/// initializer are never checked.
pub(crate) struct WhitespaceAround;

static AROUND_META: RuleMeta = RuleMeta::new(
    "whitespace-around",
    "operators, braces and keywords should be surrounded by whitespace",
)
.checkstyle("WhitespaceAround")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "allow-empty-catches",
        default: OptionDefault::Bool(false),
        help: "accept `{}` as the body of a `catch`",
    },
    OptionSpec {
        name: "allow-empty-constructors",
        default: OptionDefault::Bool(false),
        help: "accept `{}` as the body of a constructor",
    },
    OptionSpec {
        name: "allow-empty-lambdas",
        default: OptionDefault::Bool(false),
        help: "accept `{}` as the body of a lambda",
    },
    OptionSpec {
        name: "allow-empty-loops",
        default: OptionDefault::Bool(false),
        help: "accept `{}` as the body of a loop",
    },
    OptionSpec {
        name: "allow-empty-methods",
        default: OptionDefault::Bool(false),
        help: "accept `{}` as the body of a method",
    },
    OptionSpec {
        name: "allow-empty-switch-block-statements",
        default: OptionDefault::Bool(false),
        help: "accept `{}` as the body of a `case`",
    },
    OptionSpec {
        name: "allow-empty-types",
        default: OptionDefault::Bool(false),
        help: "accept `{}` as the body of a class, interface, enum, record or annotation, and of a `switch`",
    },
    OptionSpec {
        name: "ignore-enhanced-for-colon",
        default: OptionDefault::Bool(true),
        help: "leave the colon of `for (x : xs)` alone",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "assign",
            "band",
            "band-assign",
            "bor",
            "bor-assign",
            "bsr",
            "bsr-assign",
            "bxor",
            "bxor-assign",
            "colon",
            "div",
            "div-assign",
            "do-while",
            "equal",
            "ge",
            "gt",
            "lambda",
            "land",
            "lcurly",
            "le",
            "literal-catch",
            "literal-do",
            "literal-else",
            "literal-finally",
            "literal-for",
            "literal-if",
            "literal-return",
            "literal-switch",
            "literal-synchronized",
            "literal-try",
            "literal-while",
            "lor",
            "lt",
            "minus",
            "minus-assign",
            "mod",
            "mod-assign",
            "not-equal",
            "plus",
            "plus-assign",
            "question",
            "rcurly",
            "sl",
            "slist",
            "sl-assign",
            "sr",
            "sr-assign",
            "star",
            "star-assign",
            "literal-assert",
            "type-extension-and",
            "literal-when",
        ]),
        help: "the tokens to check, by Checkstyle's names in lower case; `array-init`, `ellipsis`, `generic-start`, `generic-end` and `wildcard-type` are five more",
    },
]);

/// The statement or declaration a block is the body of.
fn owner(block: &SyntaxNode) -> Option<SyntaxNode> {
    block.parent()
}

/// Whether the braces a token is one of are an empty pair that the
/// options excuse.
fn excused_empty(token: &SyntaxToken, kind: Cs, braced: &SyntaxNode, ctx: &Context<'_>) -> bool {
    if !matches!(kind, Cs::Slist | Cs::Rcurly | Cs::Lcurly) || !is_empty(braced) {
        return false;
    }
    let Some(of) = owner(braced) else {
        return false;
    };
    let allowed = |option: &str| ctx.options.bool(option);
    match (braced.kind(), of.kind()) {
        // The `{` of an empty constructor is still to be preceded.
        (BLOCK, CONSTRUCTOR_DECL) => allowed("allow-empty-constructors") && token.kind() == R_BRACE,
        (BLOCK, METHOD_DECL) => allowed("allow-empty-methods"),
        (BLOCK, WHILE_STMT | FOR_STMT | FOREACH_STMT | DO_STMT) => allowed("allow-empty-loops"),
        (BLOCK, LAMBDA_EXPR) => allowed("allow-empty-lambdas"),
        (BLOCK, CATCH_CLAUSE) => allowed("allow-empty-catches"),
        (BLOCK, SWITCH_RULE | SWITCH_GROUP) => allowed("allow-empty-switch-block-statements"),
        // An empty `switch` has the braces of a type, to Checkstyle.
        (CLASS_BODY | SWITCH_BLOCK, _) => allowed("allow-empty-types"),
        _ => false,
    }
}

/// Whether a token is the `{` of an instance initializer.
fn opens_initializer(token: &SyntaxToken) -> bool {
    token.kind() == L_BRACE
        && token.parent().is_some_and(|block| {
            block.kind() == BLOCK
                && block
                    .parent()
                    .is_some_and(|init| init.kind() == INITIALIZER_BLOCK && first_is_block(&init))
        })
}

/// An initializer without `static`.
fn first_is_block(init: &SyntaxNode) -> bool {
    significant_children(init)
        .next()
        .is_some_and(|first| first.kind() == BLOCK)
}

/// Whether a token is the `}` of an instance initializer.
fn closes_initializer(token: &SyntaxToken) -> bool {
    token.kind() == R_BRACE
        && token.parent().is_some_and(|block| {
            block.kind() == BLOCK
                && block
                    .parent()
                    .is_some_and(|init| init.kind() == INITIALIZER_BLOCK && first_is_block(&init))
        })
}

/// Whether an expression is what an operator works on, parentheses
/// aside: a `switch` that is all of an argument, of a value or of the
/// body of a lambda is not, and its keyword is left alone.
fn is_operand(expression: &SyntaxNode) -> bool {
    let mut node = expression.clone();
    while let Some(parent) = node.parent() {
        if parent.kind() != PAREN_EXPR {
            return matches!(
                parent.kind(),
                PREFIX_EXPR
                    | POSTFIX_EXPR
                    | BINARY_EXPR
                    | INSTANCEOF_EXPR
                    | ASSIGN_EXPR
                    | CONDITIONAL_EXPR
                    | CAST_EXPR
                    | FIELD_ACCESS
                    | METHOD_CALL
                    | ARRAY_ACCESS
            );
        }
        node = parent;
    }
    false
}

fn in_class_body(token: &SyntaxToken) -> bool {
    token
        .parent()
        .is_some_and(|parent| parent.kind() == CLASS_BODY)
}

impl Rule for WhitespaceAround {
    fn meta(&self) -> &'static RuleMeta {
        &AROUND_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let kind = cs(token);
        if kind == Cs::Other || !ctx.checks(kind) {
            return;
        }
        let Some(parent) = token.parent() else {
            return;
        };
        let irrelevant = match (kind, parent.kind()) {
            (Cs::Star, IMPORT_DECL) => true,
            (Cs::Colon, SWITCH_GROUP | CASE_LABEL) => true,
            (Cs::Colon, FOREACH_STMT) => ctx.options.bool("ignore-enhanced-for-colon"),
            (Cs::Rcurly, ARRAY_INIT) => true,
            (Cs::LiteralSwitch, SWITCH_EXPR) => !is_operand(&parent),
            _ => excused_empty(token, kind, &parent, ctx),
        };
        if irrelevant {
            return;
        }
        let Some(range) = operator_range(token) else {
            return;
        };
        let what = &ctx.text[range];
        if let Some(before) = char_before(ctx.text, range.start())
            && !is_whitespace(before)
        {
            // `{{` and `}}` of an anonymous class with an initializer.
            let prev = prev_significant_token(token);
            let double = (opens_initializer(token)
                && prev
                    .as_ref()
                    .is_some_and(|prev| prev.kind() == L_BRACE && in_class_body(prev)))
                || (token.kind() == R_BRACE
                    && in_class_body(token)
                    && prev.as_ref().is_some_and(closes_initializer));
            if !double {
                out.push(not_preceded(&AROUND_META, range, what));
            }
        }
        if let Some(after) = char_after(ctx.text, range.end())
            && !is_whitespace(after)
        {
            let next = next_significant_token(token);
            let excused = match kind {
                Cs::ArrayInit => true,
                Cs::LiteralReturn => next.as_ref().is_some_and(|next| next.kind() == SEMI),
                Cs::Rcurly if matches!(after, ')' | ';' | ',' | '.') => true,
                Cs::Rcurly => {
                    closes_initializer(token)
                        && next
                            .as_ref()
                            .is_some_and(|next| next.kind() == R_BRACE && in_class_body(next))
                }
                Cs::Lcurly => in_class_body(token) && next.as_ref().is_some_and(opens_initializer),
                Cs::Slist => {
                    parent
                        .parent()
                        .is_some_and(|of| of.kind() == CONSTRUCTOR_DECL)
                        && is_empty(&parent)
                        && ctx.options.bool("allow-empty-constructors")
                }
                _ => false,
            };
            if !excused {
                out.push(not_followed(&AROUND_META, range, what));
            }
        }
    }
}

// --- Whitespace after -----------------------------------------------------------

/// Commas, semicolons, casts and keywords are followed by whitespace.
///
/// A token at the end of its line is fine. So is a `;` before another `;`
/// or a `)`, as in `for (;;)`.
///
/// Two more tokens can be added. With
/// `annotations`, the annotation of a type, a package, a constant or a
/// record component is followed by whitespace: the first, if it has
/// several. With `single-line-comment`, the `//` or `///` of a comment is.
pub(crate) struct WhitespaceAfter;

static AFTER_META: RuleMeta = RuleMeta::new(
    "whitespace-after",
    "commas, semicolons, casts and keywords should be followed by whitespace",
)
.checkstyle("WhitespaceAfter")
.opt_in()
.fixable()
.options(&[OptionSpec {
    name: "tokens",
    default: OptionDefault::List(&[
        "comma",
        "semi",
        "typecast",
        "literal-if",
        "literal-else",
        "literal-while",
        "literal-do",
        "literal-for",
        "literal-finally",
        "literal-return",
        "literal-yield",
        "literal-catch",
        "do-while",
        "ellipsis",
        "literal-switch",
        "literal-synchronized",
        "literal-try",
        "literal-case",
        "lambda",
        "literal-when",
    ]),
    help: "the tokens to check, by Checkstyle's names in lower case; a `typecast` is checked after its `)`. `annotations` and `single-line-comment` can be added",
}]);

/// The end of an annotation, given its `@`, if it is one of those that
/// Checkstyle does not count among modifiers, and the first of them.
fn end_of_annotation(at: &SyntaxToken) -> Option<SyntaxToken> {
    let annotation = at.parent().filter(|parent| parent.kind() == ANNOTATION)?;
    let holder = annotation.parent()?;
    let is_checked = match holder.kind() {
        MODIFIERS => {
            let declaration = holder.parent()?;
            matches!(
                declaration.kind(),
                PACKAGE_DECL | MODULE_DECL | ENUM_CONSTANT
            ) || crate::ast::declaration_kind(&declaration) == Some("record-component")
        }
        // Within another annotation.
        ANNOTATION_ARGS | ANNOTATION_PAIR | ARRAY_INIT | DEFAULT_VALUE => false,
        _ => true,
    };
    let is_first = significant_children(&holder)
        .take_while(|element| element.as_node() != Some(&annotation))
        .last()
        .is_none_or(|before| before.kind() != ANNOTATION);
    (is_checked && is_first)
        .then(|| last_token(&annotation))
        .flatten()
}

impl Rule for WhitespaceAfter {
    fn meta(&self) -> &'static RuleMeta {
        &AFTER_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    /// Reports the comments, which are not offered as tokens. There is no
    /// fix: tools read `//$NON-NLS-1$` and the like as it is.
    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !ctx.checks(Cs::SingleLineComment) {
            return;
        }
        let comments = ctx
            .root
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .filter(|token| token.kind() == LINE_COMMENT);
        for comment in comments {
            // `///` and longer runs count as one.
            let text = comment.text();
            let slashes = text.len() - text.trim_start_matches('/').len();
            let slashes =
                TextRange::at(comment.text_range().start(), TextSize::of(&text[..slashes]));
            if char_after(ctx.text, slashes.end()).is_some_and(|after| !is_whitespace(after)) {
                out.push(Diagnostic::new(
                    &AFTER_META,
                    slashes,
                    "`//` is not followed by whitespace",
                ));
            }
        }
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if token.kind() == AT && ctx.checks(Cs::Annotations) {
            if let Some(end) = end_of_annotation(token)
                && char_after(ctx.text, end.text_range().end())
                    .is_some_and(|after| !is_whitespace(after))
            {
                out.push(not_followed(&AFTER_META, end.text_range(), end.text()));
            }
            return;
        }
        let kind = cs(token);
        if kind == Cs::Other || !ctx.checks(kind) {
            return;
        }
        // A cast is followed after its `)`.
        let target = if kind == Cs::Typecast {
            let Some(close) = token
                .parent()
                .and_then(|cast| weavejig_syntax::child_token(&cast, R_PAREN))
            else {
                return;
            };
            close
        } else {
            token.clone()
        };
        let range = target.text_range();
        let Some(after) = char_after(ctx.text, range.end()) else {
            return;
        };
        if is_whitespace(after) {
            return;
        }
        if kind == Cs::LiteralReturn && after == ';' {
            return;
        }
        // The comma that ends the constants of an enum, before its `;`.
        if kind == Cs::Comma && after == ';' {
            return;
        }
        if kind == Cs::Semi {
            if matches!(after, ';' | ')') {
                return;
            }
            // The `;` before an empty update of a `for`.
            let before_update = target
                .parent()
                .is_some_and(|parent| parent.kind() == FOR_STMT)
                && next_significant_token(&target).is_some_and(|next| next.kind() == R_PAREN);
            if before_update {
                return;
            }
        }
        out.push(not_followed(&AFTER_META, range, target.text()));
    }
}

// --- No whitespace before -------------------------------------------------------

/// Commas, semicolons, `++` and `--` after their operand, `...` and the
/// colon of a label have no whitespace before them.
///
/// With `allow-line-breaks`, such a token may start a line. The `;` after
/// an empty initializer or condition of a `for` is left alone.
pub(crate) struct NoWhitespaceBefore;

static BEFORE_META: RuleMeta = RuleMeta::new(
    "no-whitespace-before",
    "commas, semicolons and postfix operators should not be preceded by whitespace",
)
.checkstyle("NoWhitespaceBefore")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "allow-line-breaks",
        default: OptionDefault::Bool(false),
        help: "accept a token that is the first on its line",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "comma",
            "semi",
            "post-inc",
            "post-dec",
            "ellipsis",
            "labeled-stat",
        ]),
        help: "the tokens to check, by Checkstyle's names in lower case; `dot`, `generic-start`, `generic-end` and `method-ref` are four more",
    },
]);

/// Whether a `;` of a `for` comes after an initializer or a condition
/// that is not there.
fn after_empty_for_part(semi: &SyntaxToken) -> bool {
    semi.kind() == SEMI
        && semi
            .parent()
            .is_some_and(|parent| parent.kind() == FOR_STMT)
        && prev_significant_token(semi).is_some_and(|prev| {
            matches!(prev.kind(), L_PAREN | SEMI) && prev.parent() == semi.parent()
        })
}

impl Rule for NoWhitespaceBefore {
    fn meta(&self) -> &'static RuleMeta {
        &BEFORE_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let kind = cs(token);
        if kind == Cs::Other || !ctx.checks(kind) {
            return;
        }
        let range = token.text_range();
        let spaced = char_before(ctx.text, range.start()).is_none_or(is_whitespace);
        if !spaced || after_empty_for_part(token) {
            return;
        }
        if ctx.options.bool("allow-line-breaks") && blank_before(ctx.text, range.start()) {
            return;
        }
        out.push(preceded(&BEFORE_META, ctx.text, range, token.text()));
    }
}

// --- No whitespace after --------------------------------------------------------

/// `@`, `.`, the prefix operators and the `{` of an array initializer have
/// no whitespace after them, and no whitespace comes before the `[` of an
/// array type or of an index.
///
/// With `allow-line-breaks`, which is the default, such a token may end a
/// line. `synchronized` is checked only where it starts a statement.
pub(crate) struct NoWhitespaceAfter;

static NO_AFTER_META: RuleMeta = RuleMeta::new(
    "no-whitespace-after",
    "prefix operators, `.`, `@` and array brackets should not be followed by whitespace",
)
.checkstyle("NoWhitespaceAfter")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "allow-line-breaks",
        default: OptionDefault::Bool(true),
        help: "accept a token that is the last on its line",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "array-init",
            "at",
            "inc",
            "dec",
            "unary-minus",
            "unary-plus",
            "bnot",
            "lnot",
            "dot",
            "array-declarator",
            "index-op",
        ]),
        help: "the tokens to check, by Checkstyle's names in lower case; `typecast`, `literal-synchronized` and `method-ref` are three more. For `array-declarator` and `index-op` it is what comes before the `[` that is checked",
    },
]);

/// Whether a token ends an annotation: `@NonNull` in `char @NonNull []`.
fn ends_annotation(token: &SyntaxToken) -> bool {
    token
        .parent_ancestors()
        .take_while(|node| node.text_range().end() == token.text_range().end())
        .any(|node| node.kind() == ANNOTATION)
}

/// Whether a sign would become another operator without the whitespace
/// after it: `- -x` is not `--x`.
fn joins_next_sign(token: &SyntaxToken) -> bool {
    let next = token
        .next_token()
        .filter(|next| next.kind() == WHITESPACE)
        .and_then(|space| space.next_token())
        .map(|next| next.kind());
    match token.kind() {
        MINUS => matches!(next, Some(MINUS | MINUS_MINUS)),
        PLUS => matches!(next, Some(PLUS | PLUS_PLUS)),
        _ => false,
    }
}

impl Rule for NoWhitespaceAfter {
    fn meta(&self) -> &'static RuleMeta {
        &NO_AFTER_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let kind = cs(token);
        if kind == Cs::Other || !ctx.checks(kind) {
            return;
        }
        // The token that nothing may follow.
        let target = match kind {
            Cs::Typecast => {
                let Some(close) = token
                    .parent()
                    .and_then(|cast| weavejig_syntax::child_token(&cast, R_PAREN))
                else {
                    return;
                };
                close
            }
            Cs::ArrayDeclarator | Cs::IndexOp => {
                let Some(prev) = prev_significant_token(token) else {
                    return;
                };
                if ends_annotation(&prev) {
                    return;
                }
                prev
            }
            Cs::LiteralSynchronized => {
                if token
                    .parent()
                    .is_none_or(|parent| parent.kind() != SYNCHRONIZED_STMT)
                {
                    return;
                }
                token.clone()
            }
            _ => token.clone(),
        };
        let end = target.text_range().end();
        let same_line = line_end(ctx.text, end) == line_end(ctx.text, token.text_range().start());
        let trailing = match char_after(ctx.text, end) {
            Some(after) if same_line => is_whitespace(after),
            _ => !ctx.options.bool("allow-line-breaks"),
        };
        if !trailing {
            return;
        }
        let mut diagnostic = followed(&NO_AFTER_META, ctx.text, target.text_range(), target.text());
        // Reported where Checkstyle reports it: at the `[` or the `(`.
        diagnostic.range = token.text_range();
        if joins_next_sign(&target) {
            diagnostic.fix = None;
        }
        out.push(diagnostic);
    }
}

// --- Generic whitespace ---------------------------------------------------------

/// The angle brackets of generics are written the usual way: `List<String>
/// x`, `<T> void f()`, `Collections.<T>emptyList()`, `new Box<>()`.
///
/// No whitespace follows `<` or precedes `>`. None precedes `<` either,
/// except that the type parameters of a method or constructor are set off
/// from what is before them. After a `>` there is whitespace or one of
/// `)`, `,`, `[`, `.`, `:` and `;`; before the name of a method, the
/// arguments of a constructor and the header of a record there is none.
pub(crate) struct GenericWhitespace;

static GENERIC_META: RuleMeta = RuleMeta::new(
    "generic-whitespace",
    "the angle brackets of generics should be spaced the conventional way",
)
.checkstyle("GenericWhitespace")
.opt_in()
.fixable();

impl Rule for GenericWhitespace {
    fn meta(&self) -> &'static RuleMeta {
        &GENERIC_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let kind = cs(token);
        if !matches!(kind, Cs::GenericStart | Cs::GenericEnd) {
            return;
        }
        let Some(list) = token.parent() else {
            return;
        };
        let Some(of) = list.parent() else {
            return;
        };
        let range = token.text_range();
        let text = ctx.text;
        let before = char_before(text, range.start());
        let after = char_after(text, range.end());
        let leads = blank_before(text, range.start());
        // Type arguments that come before what they are for: a method's
        // name, or the class of a `new`.
        let prefix =
            list.kind() == TYPE_ARGS && matches!(of.kind(), METHOD_CALL | METHOD_REF | NEW_EXPR);
        if kind == Cs::GenericStart {
            if let Some(before) = before {
                let set_off = (list.kind() == TYPE_PARAMS
                    && matches!(of.kind(), METHOD_DECL | CONSTRUCTOR_DECL))
                    || (prefix && of.kind() == NEW_EXPR);
                if set_off {
                    if !is_whitespace(before) {
                        out.push(not_preceded(&GENERIC_META, range, "<"));
                    }
                } else if is_whitespace(before) && !leads {
                    out.push(preceded(&GENERIC_META, text, range, "<"));
                }
            }
            if after.is_some_and(is_whitespace) {
                out.push(followed(&GENERIC_META, text, range, "<"));
            }
            return;
        }
        if before.is_some_and(is_whitespace) && !leads {
            out.push(preceded(&GENERIC_META, text, range, ">"));
        }
        let Some(after) = after else {
            return;
        };
        let nested = of
            .ancestors()
            .any(|node| matches!(node.kind(), TYPE_ARGS | TYPE_PARAMS));
        if nested {
            // Inside other brackets a `>` is followed by `>`, `,` or `&`,
            // and only `&` is set off, by one space.
            let rest = &text[usize::from(range.end())..usize::from(line_end(text, range.end()))];
            let gap = rest
                .find('&')
                .filter(|at| rest[..*at].chars().all(is_whitespace));
            match gap {
                Some(0) => {
                    let amp = TextRange::at(range.end(), TextSize::of('&'));
                    let mut diagnostic = not_preceded(&GENERIC_META, amp, "&");
                    diagnostic.range = range;
                    out.push(diagnostic);
                }
                Some(1) => {}
                Some(_) => out.push(followed(&GENERIC_META, text, range, ">")),
                None if after == ' ' => out.push(followed(&GENERIC_META, text, range, ">")),
                None => {}
            }
            return;
        }
        // Before a method's name, a constructor's arguments or a record's
        // header.
        let type_of_new = list.kind() == TYPE_ARGS
            && of.kind() == NAMED_TYPE
            && of
                .ancestors()
                .skip(1)
                .take_while(|node| node.kind() == NAMED_TYPE)
                .last()
                .unwrap_or(of.clone())
                .parent()
                .is_some_and(|new| new.kind() == NEW_EXPR);
        let record_header = (list.kind() == TYPE_PARAMS && of.kind() == RECORD_DECL)
            || (list.kind() == TYPE_ARGS
                && of.kind() == NAMED_TYPE
                && of
                    .parent()
                    .is_some_and(|pattern| pattern.kind() == RECORD_PATTERN));
        if prefix && of.kind() != NEW_EXPR || type_of_new || record_header {
            if is_whitespace(after) {
                out.push(followed(&GENERIC_META, text, range, ">"));
            }
        } else if !is_whitespace(after) && !matches!(after, ')' | ',' | '[' | '.' | ':' | ';') {
            let mut diagnostic = not_followed(&GENERIC_META, range, ">");
            diagnostic.message =
                format!("`>` is followed by `{after}`, which should not come right after it");
            out.push(diagnostic);
        }
    }
}

// --- Array brackets -------------------------------------------------------------

/// Square brackets hug what is inside them and what they follow, and a
/// `]` is set off from a word or an operator after it.
///
/// So `int[] a`, `a[0] + 1` and `new int[] {1}`, and not `int [] a`,
/// `a[ 0 ]`, `a[0]+ 1` or `new int[]{1}`. After a `]` another bracket,
/// `.`, `,`, `;`, `)`, `}`, `++`, `--`, `::`, `...` and the `>` of type
/// arguments come without whitespace. The brackets after an annotation
/// are the other way round: `int @A [] a`. A bracket at the end of its
/// line is followed well enough.
pub(crate) struct ArrayBracketNoWhitespace;

static BRACKET_META: RuleMeta = RuleMeta::new(
    "array-bracket-no-whitespace",
    "square brackets should have no whitespace inside or before them, and some after",
)
.checkstyle("ArrayBracketNoWhitespace")
.opt_in()
.fixable();

/// Whether a token may come right after a `]`.
fn follows_bracket(token: &SyntaxToken) -> bool {
    match token.kind() {
        L_BRACK | R_BRACK | DOT | COMMA | SEMI | R_PAREN | R_BRACE | PLUS_PLUS | MINUS_MINUS
        | COLON_COLON | ELLIPSIS => true,
        GT => cs(token) == Cs::GenericEnd,
        _ => false,
    }
}

impl Rule for ArrayBracketNoWhitespace {
    fn meta(&self) -> &'static RuleMeta {
        &BRACKET_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let text = ctx.text;
        let range = token.text_range();
        let before = char_before(text, range.start());
        let after = char_after(text, range.end());
        match token.kind() {
            L_BRACK => {
                let annotated =
                    prev_significant_token(token).is_some_and(|prev| ends_annotation(&prev));
                if annotated {
                    if before.is_some_and(|c| !is_whitespace(c)) {
                        out.push(not_preceded(&BRACKET_META, range, "["));
                    }
                } else if before.is_some_and(is_whitespace) {
                    out.push(preceded(&BRACKET_META, text, range, "["));
                }
                if after.is_some_and(is_whitespace) {
                    out.push(followed(&BRACKET_META, text, range, "["));
                }
            }
            R_BRACK => {
                if before.is_some_and(is_whitespace) {
                    out.push(preceded(&BRACKET_META, text, range, "]"));
                }
                let Some(after) = after else {
                    return;
                };
                let Some(next) = next_significant_token(token) else {
                    return;
                };
                let allowed = follows_bracket(&next);
                if !is_whitespace(after) {
                    if !allowed {
                        out.push(not_followed(&BRACKET_META, range, "]"));
                    }
                } else if allowed && ctx.line_of(&next) == ctx.line_of(token) {
                    out.push(followed(&BRACKET_META, text, range, "]"));
                }
            }
            _ => {}
        }
    }
}

// --- Single space separator -----------------------------------------------------

/// What is on a line is separated by one space at most: no runs of
/// spaces, and no tabs.
///
/// Indentation and whitespace at the end of a line are not looked at, and
/// nor is the inside of a comment or a string. The whitespace next to a
/// comment is checked only with `validate-comments`, so that comments at
/// the end of lines may be lined up.
pub(crate) struct SingleSpaceSeparator;

static SINGLE_META: RuleMeta = RuleMeta::new(
    "single-space-separator",
    "tokens on a line should be separated by a single space at most",
)
.checkstyle("SingleSpaceSeparator")
.opt_in()
.fixable()
.options(&[OptionSpec {
    name: "validate-comments",
    default: OptionDefault::Bool(false),
    help: "check the whitespace before and after comments too",
}]);

impl Rule for SingleSpaceSeparator {
    fn meta(&self) -> &'static RuleMeta {
        &SINGLE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let comments = ctx.options.bool("validate-comments");
        let gaps = ctx
            .root
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .filter(|token| token.kind() == WHITESPACE);
        for gap in gaps {
            let space = gap.text();
            if space == " " || space.contains(['\n', '\r']) {
                continue;
            }
            // At the start of the file it is indentation, and at the end
            // it trails.
            let (Some(prev), Some(next)) = (gap.prev_token(), gap.next_token()) else {
                continue;
            };
            if next.kind() == EOF {
                continue;
            }
            if !comments && (prev.kind().is_comment() || next.kind().is_comment()) {
                continue;
            }
            out.push(
                Diagnostic::new(
                    &SINGLE_META,
                    gap.text_range(),
                    "more than a single space separates two tokens",
                )
                .with_fix(
                    "replace the whitespace with one space",
                    vec![Edit::replace(gap.text_range(), " ")],
                ),
            );
        }
    }
}

// --- No whitespace before the colon of a case -----------------------------------

/// The colon of `case 1:` and `default:` comes right after the label.
///
/// A colon that starts its line is preceded by whitespace too.
pub(crate) struct NoWhitespaceBeforeCaseDefaultColon;

static CASE_COLON_META: RuleMeta = RuleMeta::new(
    "no-whitespace-before-case-default-colon",
    "the colon of a `case` or `default` should not be preceded by whitespace",
)
.checkstyle("NoWhitespaceBeforeCaseDefaultColon")
.opt_in()
.fixable();

impl Rule for NoWhitespaceBeforeCaseDefaultColon {
    fn meta(&self) -> &'static RuleMeta {
        &CASE_COLON_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if token.kind() != COLON
            || token
                .parent()
                .is_none_or(|parent| parent.kind() != SWITCH_GROUP)
        {
            return;
        }
        let range = token.text_range();
        if char_before(ctx.text, range.start()).is_none_or(is_whitespace) {
            out.push(preceded(&CASE_COLON_META, ctx.text, range, ":"));
        }
    }
}

// --- Whitespace before an empty body --------------------------------------------

/// The `{` of an empty body is set off from what comes before it:
/// `void run() {}`, not `void run(){}`.
///
/// A body with nothing in it but comments is empty too. A `{` that
/// starts its line is fine.
pub(crate) struct WhitespaceBeforeEmptyBody;

static EMPTY_BODY_META: RuleMeta = RuleMeta::new(
    "whitespace-before-empty-body",
    "the `{` of an empty body should be preceded by whitespace",
)
.checkstyle("WhitespaceBeforeEmptyBody")
.opt_in()
.fixable()
.options(&[OptionSpec {
    name: "tokens",
    default: OptionDefault::List(&[
        "method-def",
        "ctor-def",
        "compact-ctor-def",
        "class-def",
        "interface-def",
        "record-def",
        "enum-def",
        "annotation-def",
        "literal-new",
        "literal-do",
        "literal-while",
        "literal-for",
        "literal-if",
        "literal-else",
        "static-init",
        "literal-try",
        "literal-catch",
        "literal-finally",
        "literal-synchronized",
        "literal-switch",
        "lambda",
    ]),
    help: "whose bodies to check, by Checkstyle's names in lower case",
}]);

impl Rule for WhitespaceBeforeEmptyBody {
    fn meta(&self) -> &'static RuleMeta {
        &EMPTY_BODY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[BLOCK, CLASS_BODY, SWITCH_BLOCK]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_empty(node) {
            return;
        }
        let Some(open) = weavejig_syntax::child_token(node, L_BRACE) else {
            return;
        };
        // Right after a token, with not even a comment between them.
        let touches = open
            .prev_token()
            .is_some_and(|prev| !prev.kind().is_trivia());
        if touches && ctx.checks(brace_owner(node)) {
            out.push(not_preceded(&EMPTY_BODY_META, open.text_range(), "{"));
        }
    }
}
