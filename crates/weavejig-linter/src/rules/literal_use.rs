//! Rules about how literals are written and how often they are repeated.

use std::collections::HashMap;

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, SyntaxToken, child_node};

use crate::options::{OptionDefault, OptionSpec};
use crate::rules::util::excerpt;
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, scope, usages};

// --- Underscores in numeric literals -----------------------------------------

/// `1000000` and `10000000` are hard to tell apart; `1_000_000` and
/// `10_000_000` are not. Long decimal literals should group their digits
/// in threes, and a literal that has underscores should have them there.
pub(crate) struct UseUnderscoresInNumericLiterals;

static UNDERSCORES_META: RuleMeta = RuleMeta::new(
    "use-underscores-in-numeric-literals",
    "long decimal literals should group their digits in threes with underscores",
)
.pmd("codestyle", "UseUnderscoresInNumericLiterals")
.opt_in()
.options(&[OptionSpec {
    name: "acceptable-decimal-length",
    default: OptionDefault::Int(4),
    help: "how many digits a decimal literal may have without underscores",
}]);

/// Whether a run of digits is grouped in threes from the right: a first
/// group of one to three digits, then groups of exactly three.
fn grouped_from_right(digits: &str) -> bool {
    let mut groups = digits.split('_');
    groups
        .next()
        .is_some_and(|first| (1..=3).contains(&first.len()))
        && groups.all(|group| group.len() == 3)
}

/// The same for the digits after a decimal point, which are grouped from
/// the left: groups of exactly three, then a last one of one to three.
fn grouped_from_left(digits: &str) -> bool {
    let mut groups = digits.rsplit('_');
    groups
        .next()
        .is_some_and(|last| (1..=3).contains(&last.len()))
        && groups.all(|group| group.len() == 3)
}

/// Whether a decimal literal is written as the rule wants: each run of
/// digits either short enough to go without underscores, or grouped.
fn well_grouped(text: &str, acceptable: usize) -> bool {
    let body = text.trim_end_matches(['l', 'L', 'f', 'F', 'd', 'D']);
    let (mantissa, exponent) = match body.find(['e', 'E']) {
        Some(at) => (&body[..at], &body[at + 1..]),
        None => (body, ""),
    };
    let (integer, fraction) = match mantissa.split_once('.') {
        Some((integer, fraction)) => (integer, fraction),
        None => (mantissa, ""),
    };
    let exponent = exponent.trim_start_matches(['+', '-']);
    let fits = |part: &str, grouped: fn(&str) -> bool| {
        if part.contains('_') {
            grouped(part)
        } else {
            part.len() <= acceptable
        }
    };
    fits(integer, grouped_from_right)
        && fits(fraction, grouped_from_left)
        && fits(exponent, grouped_from_right)
}

/// Whether a literal is the value of a variable named `serialVersionUID`,
/// which is a number nobody reads.
fn is_serial_version_uid(token: &SyntaxToken) -> bool {
    token.parent_ancestors().any(|node| {
        node.kind() == VARIABLE_DECLARATOR && ast::name_text(&node) == "serialVersionUID"
    })
}

impl Rule for UseUnderscoresInNumericLiterals {
    fn meta(&self) -> &'static RuleMeta {
        &UNDERSCORES_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !matches!(token.kind(), INT_LITERAL | FLOAT_LITERAL) {
            return;
        }
        let text = token.text();
        // Only base ten: `0x…`, `0b…` and octal literals group otherwise.
        let digits = text.trim_end_matches(['l', 'L']);
        if text.starts_with("0x")
            || text.starts_with("0X")
            || text.starts_with("0b")
            || text.starts_with("0B")
            || (token.kind() == INT_LITERAL && digits.len() > 1 && digits.starts_with('0'))
        {
            return;
        }
        if is_serial_version_uid(token) {
            return;
        }
        let acceptable = usize::try_from(ctx.options.int("acceptable-decimal-length")).unwrap_or(0);
        if !well_grouped(text, acceptable) {
            out.push(Diagnostic::new(
                &UNDERSCORES_META,
                token.text_range(),
                format!("`{text}` should separate every third digit with an underscore"),
            ));
        }
    }
}

// --- Duplicate string literals -----------------------------------------------

/// The same string written out many times in a file is a constant that has
/// not been declared: a change to it has to be made everywhere at once.
pub(crate) struct AvoidDuplicateLiterals;

static DUPLICATE_META: RuleMeta = RuleMeta::new(
    "avoid-duplicate-literals",
    "a string literal should not be repeated many times in a file",
)
.pmd("errorprone", "AvoidDuplicateLiterals")
.opt_in()
.options(&[
    OptionSpec {
        name: "max-duplicate-literals",
        default: OptionDefault::Int(4),
        help: "how many times a literal must appear to be reported",
    },
    OptionSpec {
        name: "minimum-length",
        default: OptionDefault::Int(3),
        help: "the shortest string to look at",
    },
    OptionSpec {
        name: "skip-annotations",
        default: OptionDefault::Bool(false),
        help: "leave literals in annotations alone",
    },
    OptionSpec {
        name: "exception-list",
        default: OptionDefault::List(&[]),
        help: "strings that may be repeated",
    },
]);

impl Rule for AvoidDuplicateLiterals {
    fn meta(&self) -> &'static RuleMeta {
        &DUPLICATE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let max = usize::try_from(ctx.options.int("max-duplicate-literals")).unwrap_or(0);
        let minimum = usize::try_from(ctx.options.int("minimum-length")).unwrap_or(0);
        let skip_annotations = ctx.options.bool("skip-annotations");
        let exceptions = ctx.options.list("exception-list");
        let mut seen: HashMap<(bool, String), (SyntaxToken, usize)> = HashMap::new();
        let mut order: Vec<(bool, String)> = Vec::new();
        for token in ctx
            .root
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .filter(|token| matches!(token.kind(), STRING_LITERAL | TEXT_BLOCK))
        {
            let text = token.text();
            let content = if token.kind() == TEXT_BLOCK {
                text_block_content(text)
            } else {
                text[1..text.len().saturating_sub(1).max(1)].to_string()
            };
            if written_length(&content) < minimum {
                continue;
            }
            if exceptions.contains(&content) {
                continue;
            }
            if skip_annotations && in_annotation(&token) {
                continue;
            }
            // A text block is not counted together with a string literal
            // of the same content.
            let key = (token.kind() == TEXT_BLOCK, content);
            match seen.get_mut(&key) {
                Some((_, count)) => *count += 1,
                None => {
                    seen.insert(key.clone(), (token.clone(), 1));
                    order.push(key);
                }
            }
        }
        for key in order {
            let (first, count) = &seen[&key];
            let content = &key.1;
            if *count >= max {
                out.push(Diagnostic::new(
                    &DUPLICATE_META,
                    first.text_range(),
                    format!(
                        "the string \"{}\" appears {count} times in this file",
                        excerpt(content)
                    ),
                ));
            }
        }
    }
}

/// The length of a literal's content as it is once its Unicode escapes
/// are read: `\\u00e9` is one `char`, while `\\n` is still two.
fn written_length(content: &str) -> usize {
    let mut length = 0;
    let mut chars = content.chars().peekable();
    while let Some(c) = chars.next() {
        length += c.len_utf16();
        if c != BACKSLASH {
            continue;
        }
        match chars.peek() {
            Some('u') => {
                while chars.peek() == Some(&'u') {
                    chars.next();
                }
                for _ in 0..4 {
                    if chars.peek().is_some_and(char::is_ascii_hexdigit) {
                        chars.next();
                    }
                }
            }
            // An escaped backslash does not start a Unicode escape.
            Some(_) => {
                length += chars.next().map_or(0, char::len_utf16);
            }
            None => {}
        }
    }
    length
}

const BACKSLASH: char = 92 as char;

/// The content of a text block: its lines without the indentation they
/// share, without trailing spaces, and without the line of the opening
/// delimiter.
fn text_block_content(text: &str) -> String {
    let inner = text
        .strip_prefix("\"\"\"")
        .and_then(|rest| rest.strip_suffix("\"\"\""))
        .unwrap_or(text);
    let inner = inner.split_once('\n').map_or("", |(_, rest)| rest);
    let lines: Vec<&str> = inner.split('\n').collect();
    let last = lines.len().saturating_sub(1);
    let indent = lines
        .iter()
        .enumerate()
        .filter(|(index, line)| *index == last || !line.trim().is_empty())
        .map(|(_, line)| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    lines
        .iter()
        .map(|line| line.get(indent..).unwrap_or("").trim_end())
        .collect::<Vec<_>>()
        .join("\n")
}

fn in_annotation(token: &SyntaxToken) -> bool {
    token
        .parent_ancestors()
        .any(|node: SyntaxNode| node.kind() == ANNOTATION)
}

// --- Keys and initialization vectors written into the code ------------------------

/// A key that is written into the source is known to everyone who can
/// read the source, or the class file. Keys belong outside the code.
pub(crate) struct HardCodedCryptoKey;

static CRYPTO_KEY_META: RuleMeta = RuleMeta::new(
    "hard-coded-crypto-key",
    "encryption keys should not be written into the code",
)
.pmd("security", "HardCodedCryptoKey")
.opt_in();

/// An initialization vector is there so that the same text does not
/// encrypt to the same bytes twice. One that is written into the code is
/// the same every time; it should be random.
pub(crate) struct InsecureCryptoIv;

static CRYPTO_IV_META: RuleMeta = RuleMeta::new(
    "insecure-crypto-iv",
    "initialization vectors should be random, not written into the code",
)
.pmd("security", "InsecureCryptoIv")
.opt_in();

/// The first argument of `new <class>(...)`, if `node` is that.
fn sink_argument(node: &SyntaxNode, root: &SyntaxNode, class: &str) -> Option<SyntaxNode> {
    if node.kind() != NEW_EXPR {
        return None;
    }
    let ty = ast::declared_type(node)?;
    classes::refers_to(root, &scope::type_text(&ty), class)
        .then(|| child_node(node, ARG_LIST))
        .flatten()?
        .children()
        .next()
}

/// Where the bytes an expression stands for are written into the code:
/// an array made in place, or the string literal whose bytes they are.
/// A variable is followed to what it was last given, as long as nothing
/// else was done with it since.
fn written_bytes(
    expr: &SyntaxNode,
    root: &SyntaxNode,
    class: &str,
    follow_fields: bool,
    depth: usize,
) -> Option<SyntaxNode> {
    if depth > 4 {
        return None;
    }
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        ARRAY_CREATION_EXPR | ARRAY_INIT => Some(expr),
        LITERAL => ast::is_literal(&expr, STRING_LITERAL).then_some(expr),
        METHOD_CALL => {
            let (name, _) = ast::call(&expr)?;
            (name.text() == "getBytes")
                .then(|| ast::receiver(&expr))
                .flatten()
                .and_then(|text| written_bytes(&text, root, class, follow_fields, depth + 1))
        }
        NAME_EXPR => {
            let declared = scope::resolve(&expr, ast::name(&expr)?.text())?;
            if declared.node.kind() != VARIABLE_DECLARATOR {
                return None;
            }
            let mut value = declared.node.children().next();
            if declared.is_field {
                if !follow_fields {
                    return None;
                }
            } else {
                let within = usages::scope_of(&declared.node)?;
                let before = expr.text_range().start();
                for usage in usages::uses(&within, &declared.node) {
                    if usage.text_range().start() >= before {
                        break;
                    }
                    let assigned = usage.parent().filter(|parent| {
                        parent.kind() == ASSIGN_EXPR
                            && ast::operator(parent) == "="
                            && parent.children().next().as_ref() == Some(&usage)
                    });
                    let sunk = usage
                        .parent()
                        .and_then(|arguments| arguments.parent())
                        .is_some_and(|new| sink_argument(&new, root, class).is_some());
                    value = match assigned {
                        Some(assignment) => assignment.children().nth(1),
                        None if sunk => value,
                        // Handed to something that may have filled it in.
                        None => None,
                    };
                }
            }
            written_bytes(&value?, root, class, follow_fields, depth + 1)
        }
        _ => None,
    }
}

/// Reports, once each, the places where what is passed to `new <class>`
/// is written into the code.
fn check_written(
    ctx: &Context<'_>,
    meta: &'static RuleMeta,
    class: &str,
    follow_fields: bool,
    message: &str,
    out: &mut Vec<Diagnostic>,
) {
    // Most files make no keys; do not walk those.
    let simple = class.rsplit('.').next().unwrap_or(class);
    if !ctx.text.contains(simple) {
        return;
    }
    let mut reported = Vec::new();
    for node in ctx.root.descendants() {
        let Some(argument) = sink_argument(&node, ctx.root, class) else {
            continue;
        };
        let Some(origin) = written_bytes(&argument, ctx.root, class, follow_fields, 0) else {
            continue;
        };
        if !reported.contains(&origin) {
            out.push(Diagnostic::new(meta, origin.text_range(), message));
            reported.push(origin);
        }
    }
}

impl Rule for HardCodedCryptoKey {
    fn meta(&self) -> &'static RuleMeta {
        &CRYPTO_KEY_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        check_written(
            ctx,
            &CRYPTO_KEY_META,
            "javax.crypto.spec.SecretKeySpec",
            true,
            "this is used as an encryption key; load the key from outside the code",
            out,
        );
    }
}

impl Rule for InsecureCryptoIv {
    fn meta(&self) -> &'static RuleMeta {
        &CRYPTO_IV_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        check_written(
            ctx,
            &CRYPTO_IV_META,
            "javax.crypto.spec.IvParameterSpec",
            false,
            "this is used as an initialization vector; generate a random one",
            out,
        );
    }
}

// --- DoNotHardCodeSDCard ----------------------------------------------------

/// Where an Android device keeps its external storage differs between
/// devices: `Environment.getExternalStorageDirectory()` knows.
pub(crate) struct DoNotHardCodeSdCard;

static SD_CARD_META: RuleMeta = RuleMeta::new(
    "do-not-hard-code-sd-card",
    "the path of an Android device's external storage should not be written into the code",
)
.pmd("errorprone", "DoNotHardCodeSDCard")
.opt_in();

impl Rule for DoNotHardCodeSdCard {
    fn meta(&self) -> &'static RuleMeta {
        &SD_CARD_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // Few files have one.
        if !ctx.text.contains("/sdcard") {
            return;
        }
        let paths = ctx
            .root
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .filter(|token| {
                token.kind() == STRING_LITERAL && token.text().starts_with("\"/sdcard")
            });
        out.extend(paths.map(|path| {
            Diagnostic::new(
                &SD_CARD_META,
                path.text_range(),
                "ask the environment for the path of the external storage".to_string(),
            )
        }));
    }
}
