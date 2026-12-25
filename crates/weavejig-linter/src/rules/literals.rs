//! Rules about literals: values written into the code that should not be,
//! or that do not mean what they seem to.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, scope};

// --- Hard-coded IP addresses --------------------------------------------------

/// An IP address in a string literal ties the program to one network. Such
/// addresses belong in configuration.
pub(crate) struct AvoidUsingHardCodedIp;

static IP_META: RuleMeta = RuleMeta::new(
    "avoid-using-hard-coded-ip",
    "IP addresses should not be written into the code",
)
.pmd("bestpractices", "AvoidUsingHardCodedIP")
.opt_in()
.options(&[OptionSpec {
    name: "check-address-types",
    default: OptionDefault::List(&["ipv4", "ipv6", "ipv4-mapped-ipv6"]),
    help: "the kinds of address to look for: `ipv4`, `ipv6`, `ipv4-mapped-ipv6`",
}]);

/// `1.2.3.4`: four decimal numbers of up to three digits, none above 255.
fn is_ipv4(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    parts.len() == 4
        && parts.iter().all(|part| {
            (1..=3).contains(&part.len())
                && part.bytes().all(|b| b.is_ascii_digit())
                && part.parse::<u16>().is_ok_and(|value| value <= 255)
        })
}

/// What kind of IPv6 address `text` is, if it is one: plain, or ending in
/// an IPv4 address (`::ffff:1.2.3.4`).
fn ipv6(text: &str) -> Option<bool> {
    if !text.contains(':') || text.contains(":::") {
        return None;
    }
    // At most one `::`, which stands for one or more groups of zeros.
    let compressed = text.matches("::").count();
    if compressed > 1 {
        return None;
    }
    let (head, tail) = match text.split_once("::") {
        Some((head, tail)) => (head, tail),
        None => (text, ""),
    };
    let groups_of = |part: &str| -> Vec<String> {
        if part.is_empty() {
            Vec::new()
        } else {
            part.split(':').map(str::to_string).collect()
        }
    };
    let mut groups = groups_of(head);
    groups.extend(groups_of(tail));
    let mapped = groups.last().is_some_and(|last| last.contains('.'));
    if mapped {
        let last = groups.pop()?;
        // The address takes the place of two groups, and may only end the
        // text.
        if !is_ipv4(&last) || (compressed == 1 && tail.is_empty()) {
            return None;
        }
    }
    let hex = |group: &String| {
        (1..=4).contains(&group.len()) && group.bytes().all(|b| b.is_ascii_hexdigit())
    };
    // `::` alone is not taken for an address.
    if (groups.is_empty() && !mapped) || !groups.iter().all(hex) {
        return None;
    }
    let count = groups.len() + if mapped { 2 } else { 0 };
    let complete = if compressed == 1 {
        count < 8
    } else {
        count == 8
    };
    complete.then_some(mapped)
}

impl Rule for AvoidUsingHardCodedIp {
    fn meta(&self) -> &'static RuleMeta {
        &IP_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if token.kind() != STRING_LITERAL {
            return;
        }
        let text = token.text();
        let Some(content) = text
            .strip_prefix('"')
            .and_then(|rest| rest.strip_suffix('"'))
        else {
            return;
        };
        // The shortest addresses are `::` and `0.0.0.0`.
        if content.is_empty()
            || !content
                .bytes()
                .all(|b| b.is_ascii_hexdigit() || b == b'.' || b == b':')
        {
            return;
        }
        let wanted = |kind: &str| {
            ctx.options
                .list("check-address-types")
                .iter()
                .any(|listed| {
                    listed.eq_ignore_ascii_case(kind)
                        || listed
                            .replace('-', "")
                            .eq_ignore_ascii_case(&kind.replace('-', ""))
                })
        };
        let found = if is_ipv4(content) {
            wanted("ipv4")
        } else {
            match ipv6(content) {
                Some(true) => wanted("ipv4-mapped-ipv6"),
                Some(false) => wanted("ipv6"),
                None => false,
            }
        };
        if found {
            out.push(Diagnostic::new(
                &IP_META,
                token.text_range(),
                format!("the IP address `{content}` is hard-coded"),
            ));
        }
    }
}

// --- Octal values -------------------------------------------------------------

/// An integer literal that starts with `0` is octal: `012` is ten. Most
/// readers take it for twelve.
pub(crate) struct AvoidUsingOctalValues;

static OCTAL_META: RuleMeta = RuleMeta::new(
    "avoid-using-octal-values",
    "integer literals should not start with `0`, which makes them octal",
)
.pmd("errorprone", "AvoidUsingOctalValues")
.opt_in()
.options(&[OptionSpec {
    name: "strict",
    default: OptionDefault::Bool(false),
    help: "report `00` to `07` too, which mean the same in octal and decimal",
}]);

impl Rule for AvoidUsingOctalValues {
    fn meta(&self) -> &'static RuleMeta {
        &OCTAL_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if token.kind() != INT_LITERAL {
            return;
        }
        let digits = token.text().trim_end_matches(['l', 'L']);
        let Some(rest) = digits.strip_prefix('0') else {
            return;
        };
        if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit() || b == b'_') {
            return;
        }
        // `07` and `0_7` are the same digit in either base.
        if rest.bytes().filter(u8::is_ascii_digit).count() == 1 && !ctx.options.bool("strict") {
            return;
        }
        out.push(Diagnostic::new(
            &OCTAL_META,
            token.text_range(),
            format!("`{}` is an octal literal", token.text()),
        ));
    }
}

// --- BigDecimal from a decimal literal ----------------------------------------

/// `new BigDecimal(0.1)` is not one tenth but the `double` nearest to it,
/// with all fifty-five of its decimal places. `new BigDecimal("0.1")` is.
/// The same goes for any `double` or `float`, as far as the file shows that
/// the argument is one.
pub(crate) struct AvoidDecimalLiteralsInBigDecimalConstructor;

static BIG_DECIMAL_META: RuleMeta = RuleMeta::new(
    "avoid-decimal-literals-in-big-decimal-constructor",
    "`BigDecimal` should be made from a string, not from a floating-point literal",
)
.pmd("errorprone", "AvoidDecimalLiteralsInBigDecimalConstructor")
.opt_in();

/// Whether an expression is evidently a `float` or `double`: a literal, a
/// variable declared as one, or a constant of `Double` or `Float`.
fn is_floating(expr: &SyntaxNode) -> bool {
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        PREFIX_EXPR if matches!(ast::operator(&expr).as_str(), "-" | "+") => expr
            .children()
            .next()
            .is_some_and(|operand| is_floating(&operand)),
        FIELD_ACCESS => ast::receiver(&expr).is_some_and(|receiver| {
            matches!(ast::compact(&receiver).as_str(), "Double" | "Float")
                && ast::tokens(&expr)
                    .filter(|token| token.kind() == IDENT)
                    .last()
                    .is_some_and(|name| {
                        matches!(
                            name.text(),
                            "MAX_VALUE"
                                | "MIN_VALUE"
                                | "MIN_NORMAL"
                                | "NaN"
                                | "POSITIVE_INFINITY"
                                | "NEGATIVE_INFINITY"
                        )
                    })
        }),
        _ => scope::evident_type(&expr).is_some_and(|ty| {
            matches!(
                ty.as_str(),
                "double" | "float" | "Double" | "Float" | "java.lang.Double" | "java.lang.Float"
            )
        }),
    }
}

/// The first token of a node: where a diagnostic about all of it starts.
fn first_range(node: &SyntaxNode) -> weavejig_syntax::TextRange {
    weavejig_syntax::first_token(node).map_or(node.text_range(), |token| token.text_range())
}

impl Rule for AvoidDecimalLiteralsInBigDecimalConstructor {
    fn meta(&self) -> &'static RuleMeta {
        &BIG_DECIMAL_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NEW_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(ty) = classes::instantiated(node) else {
            return;
        };
        if !classes::is_type(&ty, "java.math.BigDecimal") {
            return;
        }
        let Some(arguments) = weavejig_syntax::child_node(node, ARG_LIST) else {
            return;
        };
        // The constructor that takes a rounding context as well is the
        // way to say how the `double` is meant.
        let arguments = ast::arguments(&arguments);
        let [first] = arguments.as_slice() else {
            return;
        };
        if is_floating(first) {
            out.push(Diagnostic::new(
                &BIG_DECIMAL_META,
                first_range(node),
                "`BigDecimal` made from a `double` is not exactly the number written",
            ));
        }
    }
}

// --- Octal escapes ------------------------------------------------------------

/// `"\128"` is the character `\12` followed by `8`, and `"\400"` is `\40`
/// followed by `0`: an octal escape ends where a digit would take it past
/// `\377`, or is not octal. That is rarely what was meant.
pub(crate) struct SuspiciousOctalEscape;

static OCTAL_ESCAPE_META: RuleMeta = RuleMeta::new(
    "suspicious-octal-escape",
    "octal escapes in strings should not be followed by a digit",
)
.pmd("errorprone", "SuspiciousOctalEscape")
.opt_in();

/// Whether `content`, the inside of a string literal, has an octal escape
/// that a digit follows.
fn has_suspicious_escape(content: &str) -> bool {
    let bytes = content.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'\\' {
            i += 1;
            continue;
        }
        i += 1;
        let Some(&first) = bytes.get(i) else {
            break;
        };
        if !(b'0'..=b'7').contains(&first) {
            // Some other escape: its character is not looked at again.
            i += 1;
            continue;
        }
        // Up to three octal digits, or two if the first is above 3.
        let limit = if first <= b'3' { 3 } else { 2 };
        let mut len = 0;
        while len < limit
            && bytes
                .get(i + len)
                .is_some_and(|b| (b'0'..=b'7').contains(b))
        {
            len += 1;
        }
        i += len;
        if bytes.get(i).is_some_and(u8::is_ascii_digit) {
            return true;
        }
    }
    false
}

impl Rule for SuspiciousOctalEscape {
    fn meta(&self) -> &'static RuleMeta {
        &OCTAL_ESCAPE_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if token.kind() != STRING_LITERAL {
            return;
        }
        let text = token.text();
        if text.len() >= 2 && has_suspicious_escape(&text[1..text.len() - 1]) {
            out.push(Diagnostic::new(
                &OCTAL_ESCAPE_META,
                token.text_range(),
                "an octal escape is followed by a digit that is not part of it",
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert!(is_ipv4("127.0.0.1") && is_ipv4("255.255.255.255"));
        assert!(!is_ipv4("256.1.1.1") && !is_ipv4("1.2.3") && !is_ipv4("1.2.3.4.5"));
        assert_eq!(ipv6("::1"), Some(false));
        assert_eq!(ipv6("2001:db8::5efe:102:304"), Some(false));
        assert_eq!(ipv6("1:2:3:4:5:6:7:8"), Some(false));
        assert_eq!(ipv6("::FFFF:192.168.0.1"), Some(true));
        assert_eq!(ipv6("1:2:3:4:5:6:7"), None);
        assert_eq!(ipv6("12:30"), None);
        assert_eq!(ipv6("1::2::3"), None);
    }

    #[test]
    fn octal_escapes() {
        assert!(has_suspicious_escape(r"\128"));
        assert!(has_suspicious_escape(r"\400"));
        assert!(!has_suspicious_escape(r"\012"));
        assert!(!has_suspicious_escape(r"\0"));
        assert!(!has_suspicious_escape(r"\\128"));
    }
}
