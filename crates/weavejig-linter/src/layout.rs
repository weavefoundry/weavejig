//! What the rules about layout share: Checkstyle's names for tokens, and
//! questions about the text around a token.
//!
//! Checkstyle's layout checks are configured by the kinds of token they
//! look at, and many of those kinds depend on where a token stands: `<` is
//! an operator or the start of type arguments, `{` opens a class body, a
//! block or an array initializer. [`Cs`] has the kinds, and [`cs`] says
//! which one a token is. The rules take them as options under Checkstyle's
//! names in lower case, with `-` for `_`.
//!
//! The checks look at the characters next to a token in its line, so the
//! questions here are about a line too: nothing in them crosses a line
//! terminator.

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, TextSize};

use crate::{Diagnostic, Edit, RuleMeta};

macro_rules! cs_kinds {
    ($($variant:ident = $name:literal,)*) => {
        /// A kind of token, as Checkstyle names it.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub(crate) enum Cs {
            $($variant,)*
        }

        impl Cs {
            const ALL: &'static [(Cs, &'static str)] = &[$((Cs::$variant, $name),)*];

            /// The kind an option names, as options write it or as
            /// Checkstyle does: `method-def` or `METHOD_DEF`.
            pub(crate) fn named(name: &str) -> Option<Cs> {
                let name = name.trim().to_ascii_lowercase().replace('_', "-");
                Cs::ALL.iter().find(|(_, known)| *known == name).map(|(kind, _)| *kind)
            }

            /// The name options use: Checkstyle's, in lower case.
            pub(crate) fn name(self) -> &'static str {
                Cs::ALL[self as usize].1
            }
        }
    };
}

cs_kinds! {
    Annotation = "annotation",
    AnnotationArrayInit = "annotation-array-init",
    AnnotationDef = "annotation-def",
    AnnotationFieldDef = "annotation-field-def",
    Annotations = "annotations",
    ArrayDeclarator = "array-declarator",
    ArrayInit = "array-init",
    Assign = "assign",
    At = "at",
    Band = "band",
    BandAssign = "band-assign",
    BlockCommentBegin = "block-comment-begin",
    Bnot = "bnot",
    Bor = "bor",
    BorAssign = "bor-assign",
    Bsr = "bsr",
    BsrAssign = "bsr-assign",
    Bxor = "bxor",
    BxorAssign = "bxor-assign",
    CaseGroup = "case-group",
    ClassDef = "class-def",
    Colon = "colon",
    Comma = "comma",
    CompactCtorDef = "compact-ctor-def",
    CtorCall = "ctor-call",
    CtorDef = "ctor-def",
    Dec = "dec",
    Div = "div",
    DivAssign = "div-assign",
    DoWhile = "do-while",
    Dot = "dot",
    Ellipsis = "ellipsis",
    EnumConstantDef = "enum-constant-def",
    EnumDef = "enum-def",
    Equal = "equal",
    Expr = "expr",
    Ge = "ge",
    GenericEnd = "generic-end",
    GenericStart = "generic-start",
    Gt = "gt",
    Import = "import",
    Inc = "inc",
    IndexOp = "index-op",
    InstanceInit = "instance-init",
    InterfaceDef = "interface-def",
    LabeledStat = "labeled-stat",
    Lambda = "lambda",
    Land = "land",
    Lcurly = "lcurly",
    Le = "le",
    LiteralAssert = "literal-assert",
    LiteralCase = "literal-case",
    LiteralCatch = "literal-catch",
    LiteralDefault = "literal-default",
    LiteralDo = "literal-do",
    LiteralElse = "literal-else",
    LiteralFinally = "literal-finally",
    LiteralFor = "literal-for",
    LiteralIf = "literal-if",
    LiteralInstanceof = "literal-instanceof",
    LiteralNew = "literal-new",
    LiteralReturn = "literal-return",
    LiteralSwitch = "literal-switch",
    LiteralSynchronized = "literal-synchronized",
    LiteralTry = "literal-try",
    LiteralWhen = "literal-when",
    LiteralWhile = "literal-while",
    LiteralYield = "literal-yield",
    Lnot = "lnot",
    Lor = "lor",
    Lparen = "lparen",
    Lt = "lt",
    MethodCall = "method-call",
    MethodDef = "method-def",
    MethodRef = "method-ref",
    Minus = "minus",
    MinusAssign = "minus-assign",
    Mod = "mod",
    ModAssign = "mod-assign",
    ModuleDef = "module-def",
    ModuleImport = "module-import",
    NotEqual = "not-equal",
    Objblock = "objblock",
    PackageDef = "package-def",
    Plus = "plus",
    PlusAssign = "plus-assign",
    PostDec = "post-dec",
    PostInc = "post-inc",
    Question = "question",
    Rbrack = "rbrack",
    Rcurly = "rcurly",
    RecordDef = "record-def",
    RecordPatternDef = "record-pattern-def",
    ResourceSpecification = "resource-specification",
    Rparen = "rparen",
    Semi = "semi",
    SingleLineComment = "single-line-comment",
    Sl = "sl",
    SlAssign = "sl-assign",
    Slist = "slist",
    Sr = "sr",
    SrAssign = "sr-assign",
    Star = "star",
    StarAssign = "star-assign",
    StaticImport = "static-import",
    StaticInit = "static-init",
    SuperCtorCall = "super-ctor-call",
    SwitchRule = "switch-rule",
    TypeExtensionAnd = "type-extension-and",
    Typecast = "typecast",
    UnaryMinus = "unary-minus",
    UnaryPlus = "unary-plus",
    VariableDef = "variable-def",
    WildcardType = "wildcard-type",
    // A token Checkstyle's layout checks have no name for, or the second
    // and third `>` of a shift operator, which belong to the first.
    Other = "",
}

/// A set of kinds, as an option that lists tokens gives it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct CsSet(u128);

impl CsSet {
    pub(crate) fn of(names: &[String]) -> CsSet {
        let mut set = 0;
        for name in names {
            if let Some(kind) = Cs::named(name) {
                set |= 1 << kind as u8;
            }
        }
        CsSet(set)
    }

    pub(crate) fn has(self, kind: Cs) -> bool {
        self.0 & (1 << kind as u8) != 0
    }
}

/// Whether a `>` in an expression is followed by another without anything
/// between them: the two are one shift operator.
fn joined_gt(token: &SyntaxToken) -> Option<SyntaxToken> {
    token
        .next_token()
        .filter(|next| next.kind() == GT && next.parent() == token.parent())
}

/// The operator a token starts: itself, or for the first `>` of `>>` and
/// `>>>` all of it. `None` for a `>` that is not the first of its
/// operator.
pub(crate) fn operator_range(token: &SyntaxToken) -> Option<TextRange> {
    if token.kind() != GT
        || token
            .parent()
            .is_none_or(|parent| parent.kind() != BINARY_EXPR)
    {
        return Some(token.text_range());
    }
    let after_gt = token
        .prev_token()
        .is_some_and(|prev| prev.kind() == GT && prev.parent() == token.parent());
    if after_gt {
        return None;
    }
    let mut last = token.clone();
    while let Some(next) = joined_gt(&last) {
        last = next;
    }
    Some(token.text_range().cover(last.text_range()))
}

/// Whether an array initializer is the value of an annotation's element,
/// or part of one.
fn in_annotation(init: &SyntaxNode) -> bool {
    init.ancestors()
        .skip(1)
        .find(|node| node.kind() != ARRAY_INIT)
        .is_some_and(|node| {
            matches!(
                node.kind(),
                ANNOTATION_ARGS | ANNOTATION_PAIR | DEFAULT_VALUE
            )
        })
}

/// Checkstyle's kind for a token.
pub(crate) fn cs(token: &SyntaxToken) -> Cs {
    let Some(parent) = token.parent() else {
        return Cs::Other;
    };
    let within = parent.kind();
    match token.kind() {
        EQ => Cs::Assign,
        PLUS_EQ => Cs::PlusAssign,
        MINUS_EQ => Cs::MinusAssign,
        STAR_EQ => Cs::StarAssign,
        SLASH_EQ => Cs::DivAssign,
        PERCENT_EQ => Cs::ModAssign,
        AMP_EQ => Cs::BandAssign,
        PIPE_EQ => Cs::BorAssign,
        CARET_EQ => Cs::BxorAssign,
        LT_LT_EQ => Cs::SlAssign,
        GT_GT_EQ => Cs::SrAssign,
        GT_GT_GT_EQ => Cs::BsrAssign,
        LT_LT => Cs::Sl,
        AMP if matches!(within, TYPE_BOUND | INTERSECTION_TYPE) => Cs::TypeExtensionAnd,
        AMP => Cs::Band,
        PIPE => Cs::Bor,
        CARET => Cs::Bxor,
        STAR => Cs::Star,
        SLASH => Cs::Div,
        PERCENT => Cs::Mod,
        PLUS if within == PREFIX_EXPR => Cs::UnaryPlus,
        PLUS => Cs::Plus,
        MINUS if within == PREFIX_EXPR => Cs::UnaryMinus,
        // Of `non-sealed`, which is one keyword.
        MINUS if within == MODIFIERS => Cs::Other,
        MINUS => Cs::Minus,
        PLUS_PLUS if within == POSTFIX_EXPR => Cs::PostInc,
        PLUS_PLUS => Cs::Inc,
        MINUS_MINUS if within == POSTFIX_EXPR => Cs::PostDec,
        MINUS_MINUS => Cs::Dec,
        BANG => Cs::Lnot,
        TILDE => Cs::Bnot,
        EQ_EQ => Cs::Equal,
        BANG_EQ => Cs::NotEqual,
        LT_EQ => Cs::Le,
        GT_EQ => Cs::Ge,
        AMP_AMP => Cs::Land,
        PIPE_PIPE => Cs::Lor,
        LT if matches!(within, TYPE_ARGS | TYPE_PARAMS) => Cs::GenericStart,
        LT => Cs::Lt,
        GT if matches!(within, TYPE_ARGS | TYPE_PARAMS) => Cs::GenericEnd,
        GT => match operator_range(token).map(|range| u32::from(range.len())) {
            Some(1) => Cs::Gt,
            Some(2) => Cs::Sr,
            Some(_) => Cs::Bsr,
            None => Cs::Other,
        },
        QUESTION if within == WILDCARD_TYPE => Cs::WildcardType,
        QUESTION => Cs::Question,
        COLON if within == LABELED_STMT => Cs::LabeledStat,
        COLON => Cs::Colon,
        ARROW => Cs::Lambda,
        COLON_COLON => Cs::MethodRef,
        DOT => Cs::Dot,
        COMMA => Cs::Comma,
        // An empty statement is a token of its own to Checkstyle.
        SEMI if within == EMPTY_STMT => Cs::Other,
        SEMI => Cs::Semi,
        ELLIPSIS => Cs::Ellipsis,
        AT => Cs::At,
        L_BRACE => match within {
            CLASS_BODY | SWITCH_BLOCK => Cs::Lcurly,
            BLOCK => Cs::Slist,
            ARRAY_INIT if in_annotation(&parent) => Cs::AnnotationArrayInit,
            ARRAY_INIT => Cs::ArrayInit,
            _ => Cs::Other,
        },
        R_BRACE => Cs::Rcurly,
        L_PAREN if within == CAST_EXPR => Cs::Typecast,
        L_PAREN => Cs::Lparen,
        R_PAREN => Cs::Rparen,
        L_BRACK if within == ARRAY_ACCESS => Cs::IndexOp,
        L_BRACK => Cs::ArrayDeclarator,
        R_BRACK => Cs::Rbrack,
        IF_KW => Cs::LiteralIf,
        ELSE_KW => Cs::LiteralElse,
        WHILE_KW if within == DO_STMT => Cs::DoWhile,
        WHILE_KW => Cs::LiteralWhile,
        DO_KW => Cs::LiteralDo,
        FOR_KW => Cs::LiteralFor,
        TRY_KW => Cs::LiteralTry,
        CATCH_KW => Cs::LiteralCatch,
        FINALLY_KW => Cs::LiteralFinally,
        RETURN_KW => Cs::LiteralReturn,
        SWITCH_KW => Cs::LiteralSwitch,
        SYNCHRONIZED_KW => Cs::LiteralSynchronized,
        ASSERT_KW => Cs::LiteralAssert,
        CASE_KW => Cs::LiteralCase,
        DEFAULT_KW => Cs::LiteralDefault,
        NEW_KW => Cs::LiteralNew,
        INSTANCEOF_KW => Cs::LiteralInstanceof,
        IDENT if within == YIELD_STMT && token.text() == "yield" => Cs::LiteralYield,
        IDENT if within == GUARD && token.text() == "when" => Cs::LiteralWhen,
        _ => Cs::Other,
    }
}

/// What a pair of braces belongs to, by Checkstyle's name for it: the
/// declaration or the statement whose body it is. `Slist` for a block
/// that stands on its own, `Other` for braces that are no body.
pub(crate) fn brace_owner(braced: &SyntaxNode) -> Cs {
    let Some(parent) = braced.parent() else {
        return Cs::Other;
    };
    match (braced.kind(), parent.kind()) {
        (CLASS_BODY, CLASS_DECL) => Cs::ClassDef,
        (CLASS_BODY, INTERFACE_DECL) => Cs::InterfaceDef,
        (CLASS_BODY, ENUM_DECL) => Cs::EnumDef,
        (CLASS_BODY, RECORD_DECL) => Cs::RecordDef,
        (CLASS_BODY, ANNOTATION_TYPE_DECL) => Cs::AnnotationDef,
        (CLASS_BODY, NEW_EXPR) => Cs::LiteralNew,
        (CLASS_BODY, ENUM_CONSTANT) => Cs::EnumConstantDef,
        (SWITCH_BLOCK, _) => Cs::LiteralSwitch,
        (BLOCK, METHOD_DECL) => Cs::MethodDef,
        (BLOCK, CONSTRUCTOR_DECL) => {
            if parent.children().any(|child| child.kind() == PARAM_LIST) {
                Cs::CtorDef
            } else {
                Cs::CompactCtorDef
            }
        }
        (BLOCK, INITIALIZER_BLOCK) => {
            if crate::ast::has_modifier(&parent, STATIC_KW) {
                Cs::StaticInit
            } else {
                Cs::InstanceInit
            }
        }
        (BLOCK, IF_STMT) => {
            let after_else = braced
                .siblings_with_tokens(weavejig_syntax::Direction::Prev)
                .any(|element| element.kind() == ELSE_KW);
            if after_else {
                Cs::LiteralElse
            } else {
                Cs::LiteralIf
            }
        }
        (BLOCK, WHILE_STMT) => Cs::LiteralWhile,
        (BLOCK, DO_STMT) => Cs::LiteralDo,
        (BLOCK, FOR_STMT | FOREACH_STMT) => Cs::LiteralFor,
        (BLOCK, TRY_STMT) => Cs::LiteralTry,
        (BLOCK, CATCH_CLAUSE) => Cs::LiteralCatch,
        (BLOCK, FINALLY_CLAUSE) => Cs::LiteralFinally,
        (BLOCK, SYNCHRONIZED_STMT) => Cs::LiteralSynchronized,
        (BLOCK, LAMBDA_EXPR) => Cs::Lambda,
        (BLOCK, SWITCH_RULE) => Cs::SwitchRule,
        (BLOCK, _) => Cs::Slist,
        _ => Cs::Other,
    }
}

/// Whether a pair of braces has nothing between them but whitespace and
/// comments.
pub(crate) fn is_empty(braced: &SyntaxNode) -> bool {
    weavejig_syntax::significant_children(braced).count() == 2
}

/// `Character.isWhitespace`, which is what Checkstyle asks of a character.
pub(crate) fn is_whitespace(c: char) -> bool {
    match c {
        ' ' | '\t' | '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{1c}'..='\u{1f}' => true,
        // The spaces that do not break are not whitespace to Java.
        '\u{a0}' | '\u{2007}' | '\u{202f}' => false,
        _ => c.is_whitespace() && !matches!(c, '\u{85}'),
    }
}

fn ends_line(c: char) -> bool {
    matches!(c, '\n' | '\r')
}

/// The character before `offset` in its line: `None` at the start of one.
pub(crate) fn char_before(text: &str, offset: TextSize) -> Option<char> {
    text[..usize::from(offset)]
        .chars()
        .next_back()
        .filter(|c| !ends_line(*c))
}

/// The character at `offset` in its line: `None` at the end of one.
pub(crate) fn char_after(text: &str, offset: TextSize) -> Option<char> {
    text[usize::from(offset)..]
        .chars()
        .next()
        .filter(|c| !ends_line(*c))
}

/// The offset at which the line of `offset` starts.
pub(crate) fn line_start(text: &str, offset: TextSize) -> TextSize {
    let before = &text[..usize::from(offset)];
    let start = before.rfind(ends_line).map_or(0, |at| at + 1);
    TextSize::new(start as u32)
}

/// The offset at which the line of `offset` ends, before its terminator.
pub(crate) fn line_end(text: &str, offset: TextSize) -> TextSize {
    let at = usize::from(offset);
    let end = text[at..]
        .find(ends_line)
        .map_or(text.len(), |len| at + len);
    TextSize::new(end as u32)
}

/// Whether there is nothing but whitespace in the line before `offset`.
/// So it is at the very start of a line.
pub(crate) fn blank_before(text: &str, offset: TextSize) -> bool {
    text[usize::from(line_start(text, offset))..usize::from(offset)]
        .chars()
        .all(is_whitespace)
}

/// Whether there is nothing but whitespace in the line from `offset` on.
pub(crate) fn blank_after(text: &str, offset: TextSize) -> bool {
    text[usize::from(offset)..usize::from(line_end(text, offset))]
        .chars()
        .all(is_whitespace)
}

/// The whitespace of the line that ends at `offset`.
pub(crate) fn space_before(text: &str, offset: TextSize) -> TextRange {
    let line = &text[usize::from(line_start(text, offset))..usize::from(offset)];
    let kept = line.trim_end_matches(is_whitespace).len();
    TextRange::new(offset - TextSize::new((line.len() - kept) as u32), offset)
}

/// The whitespace of the line that starts at `offset`.
pub(crate) fn space_after(text: &str, offset: TextSize) -> TextRange {
    let line = &text[usize::from(offset)..usize::from(line_end(text, offset))];
    let kept = line.trim_start_matches(is_whitespace).len();
    TextRange::new(offset, offset + TextSize::new((line.len() - kept) as u32))
}

/// The whitespace a line starts with: the line `offset` is in.
pub(crate) fn indentation(text: &str, offset: TextSize) -> &str {
    let start = usize::from(line_start(text, offset));
    let line = &text[start..usize::from(line_end(text, offset))];
    &line[..line.len() - line.trim_start_matches(is_whitespace).len()]
}

/// A line break and the indentation of the line `offset` is in: what a
/// fix puts before a token to give it a line of its own, level with that
/// line.
pub(crate) fn line_break(text: &str, offset: TextSize) -> String {
    let ending = if text.contains("\r\n") { "\r\n" } else { "\n" };
    format!("{ending}{}", indentation(text, offset))
}

/// The whitespace between two offsets, if there is nothing else there.
pub(crate) fn gap(text: &str, from: TextSize, to: TextSize) -> Option<TextRange> {
    (from <= to
        && text[usize::from(from)..usize::from(to)]
            .chars()
            .all(is_whitespace))
    .then(|| TextRange::new(from, to))
}

/// A token is not preceded by whitespace, and should be.
pub(crate) fn not_preceded(meta: &'static RuleMeta, at: TextRange, what: &str) -> Diagnostic {
    Diagnostic::new(meta, at, format!("`{what}` is not preceded by whitespace")).with_fix(
        format!("add a space before `{what}`"),
        vec![Edit::insert(at.start(), " ")],
    )
}

/// A token is not followed by whitespace, and should be.
pub(crate) fn not_followed(meta: &'static RuleMeta, at: TextRange, what: &str) -> Diagnostic {
    Diagnostic::new(meta, at, format!("`{what}` is not followed by whitespace")).with_fix(
        format!("add a space after `{what}`"),
        vec![Edit::insert(at.end(), " ")],
    )
}

/// A token is preceded by whitespace, and should not be. The fix takes
/// the whitespace of the line away, and where the token starts its line,
/// the line break before it as well.
pub(crate) fn preceded(
    meta: &'static RuleMeta,
    text: &str,
    at: TextRange,
    what: &str,
) -> Diagnostic {
    let mut gap = space_before(text, at.start());
    if gap.start() == line_start(text, at.start()) {
        let kept = text[..usize::from(gap.start())]
            .trim_end_matches(is_whitespace)
            .len();
        gap = TextRange::new(TextSize::new(kept as u32), gap.end());
    }
    let diagnostic = Diagnostic::new(meta, at, format!("`{what}` is preceded by whitespace"));
    // What is before the gap must not be a `//` comment, which would
    // swallow the token.
    if gap.is_empty() || ends_in_line_comment(text, gap.start()) {
        return diagnostic;
    }
    diagnostic.with_fix(
        format!("remove the whitespace before `{what}`"),
        vec![Edit::delete(gap)],
    )
}

/// A token is followed by whitespace, and should not be.
pub(crate) fn followed(
    meta: &'static RuleMeta,
    text: &str,
    at: TextRange,
    what: &str,
) -> Diagnostic {
    let mut gap = space_after(text, at.end());
    if gap.end() == line_end(text, at.end()) {
        let rest = &text[usize::from(gap.end())..];
        let kept = rest.trim_start_matches(is_whitespace).len();
        gap = TextRange::new(
            gap.start(),
            gap.end() + TextSize::new((rest.len() - kept) as u32),
        );
    }
    let diagnostic = Diagnostic::new(meta, at, format!("`{what}` is followed by whitespace"));
    if gap.is_empty() {
        return diagnostic;
    }
    diagnostic.with_fix(
        format!("remove the whitespace after `{what}`"),
        vec![Edit::delete(gap)],
    )
}

/// Whether the line that ends at `offset` ends inside a `//` comment.
/// A guess from the text, good enough to keep a fix from joining code to
/// the end of a comment: it errs towards saying yes.
pub(crate) fn ends_in_line_comment(text: &str, offset: TextSize) -> bool {
    text[usize::from(line_start(text, offset))..usize::from(offset)].contains("//")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for (kind, name) in Cs::ALL {
            assert_eq!(kind.name(), *name);
            if !name.is_empty() {
                assert_eq!(Cs::named(name), Some(*kind));
            }
        }
        assert!(Cs::ALL.len() <= 128);
    }

    #[test]
    fn kinds_depend_on_where_a_token_stands() {
        let text = "class A<T extends B & C> { int f(int[] a) { return a[0] >>> 2 > 1 ? -a[1] : a.length - 1; } }";
        let parse = weavejig_syntax::parse(text);
        let kinds: Vec<&str> = parse
            .syntax()
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .filter(|token| !token.kind().is_trivia())
            .map(|token| cs(&token).name())
            .filter(|name| !name.is_empty())
            .collect();
        assert_eq!(
            kinds,
            [
                "generic-start",
                "type-extension-and",
                "generic-end",
                "lcurly",
                "lparen",
                "array-declarator",
                "rbrack",
                "rparen",
                "slist",
                "literal-return",
                "index-op",
                "rbrack",
                "bsr",
                "gt",
                "question",
                "unary-minus",
                "index-op",
                "rbrack",
                "colon",
                "dot",
                "minus",
                "semi",
                "rcurly",
                "rcurly",
            ]
        );
    }

    #[test]
    fn text_around_an_offset_stays_in_its_line() {
        let text = "a\n  b  \nc";
        let b = TextSize::new(4);
        assert_eq!(char_before(text, b), Some(' '));
        assert_eq!(char_before(text, TextSize::new(2)), None);
        assert_eq!(char_after(text, TextSize::new(7)), None);
        assert!(blank_before(text, b));
        assert!(blank_after(text, TextSize::new(5)));
        assert_eq!(space_before(text, b), TextRange::new(2.into(), 4.into()));
        assert_eq!(
            space_after(text, TextSize::new(5)),
            TextRange::new(5.into(), 7.into())
        );
    }
}
