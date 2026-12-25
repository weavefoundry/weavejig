//! What a program takes from the machine it runs on without saying so: its
//! language and its character set.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node};

use crate::types::{Method, Type};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// `toUpperCase()` goes by the language of the machine: in Turkish, `i`
/// becomes `İ`, and `"title".toUpperCase()` is not `"TITLE"`.
pub(crate) struct UseLocaleWithCaseConversions;

static LOCALE_META: RuleMeta = RuleMeta::new(
    "use-locale-with-case-conversions",
    "`toLowerCase()` and `toUpperCase()` should be given a `Locale`",
)
.pmd("errorprone", "UseLocaleWithCaseConversions")
.opt_in();

impl Rule for UseLocaleWithCaseConversions {
    fn meta(&self) -> &'static RuleMeta {
        &LOCALE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, args)) = ast::call(node) else {
            return;
        };
        if !matches!(name.text(), "toLowerCase" | "toUpperCase")
            || !ast::arguments(&args).is_empty()
        {
            return;
        }
        let Some(receiver) = ast::receiver(node) else {
            return;
        };
        // The digits of a number are the same in every language.
        let is_hex = ast::call(&receiver).is_some_and(|(name, _)| name.text() == "toHexString");
        if !is_hex && ctx.types().of(&receiver).is_string() {
            out.push(Diagnostic::new(
                &LOCALE_META,
                node.text_range(),
                format!(
                    "`{}()` depends on the language of the machine; pass it a `Locale`",
                    name.text()
                ),
            ));
        }
    }
}

/// Bytes read on one machine with the character set of another come out as
/// other text. Since Java 18 the default is UTF-8 everywhere, but the
/// programs still run on what came before.
pub(crate) struct RelianceOnDefaultCharset;

static CHARSET_META: RuleMeta = RuleMeta::new(
    "reliance-on-default-charset",
    "text should be read and written with a character set that is named",
)
.pmd("bestpractices", "RelianceOnDefaultCharset")
.opt_in();

/// Whether a method or constructor of the JDK turns text to bytes, or bytes
/// to text, with the default character set.
fn uses_default_charset(method: &Method) -> bool {
    let first = method.params.first();
    let first_is =
        |classes: &[&str]| first.is_some_and(|ty| classes.iter().any(|class| ty.is_class(class)));
    let has_charset = || {
        method
            .params
            .iter()
            .any(|ty| ty.is_class("java.nio.charset.Charset"))
    };
    // A second name is that of a character set.
    let count = method.params.len();
    let has_name = || method.params.iter().skip(1).any(Type::is_string);
    match (&*method.owner, &*method.name) {
        ("java.io.InputStreamReader" | "java.io.OutputStreamWriter", "new") => count == 1,
        ("java.io.FileReader" | "java.io.FileWriter", "new") => !has_charset(),
        ("java.io.PrintStream", "new") => !has_charset() && !has_name(),
        ("java.io.PrintWriter", "new") => {
            !has_charset() && !has_name() && !first_is(&["java.io.Writer"])
        }
        ("java.util.Scanner", "new") => {
            count == 1 && !first_is(&["java.lang.String", "java.lang.Readable"])
        }
        ("java.util.Formatter", "new") => {
            count == 0 || count == 1 && !first_is(&["java.lang.Appendable", "java.util.Locale"])
        }
        ("java.lang.String", "new") => {
            first.is_some_and(|ty| *ty == Type::Primitive("byte").array())
                && !has_charset()
                && !has_name()
                // The one with a `hibyte` is no better, but says so.
                && matches!(count, 1 | 3)
        }
        ("java.lang.String", "getBytes") | ("java.io.ByteArrayOutputStream", "toString") => {
            count == 0
        }
        ("java.net.URLEncoder", "encode") | ("java.net.URLDecoder", "decode") => count == 1,
        _ => false,
    }
}

impl Rule for RelianceOnDefaultCharset {
    fn meta(&self) -> &'static RuleMeta {
        &CHARSET_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NEW_EXPR, METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        match node.kind() {
            NEW_EXPR if child_node(node, ARG_LIST).is_some() => {}
            METHOD_CALL => {
                // Most calls have another name.
                let is_named = ast::call(node).is_some_and(|(name, _)| {
                    matches!(name.text(), "getBytes" | "toString" | "encode" | "decode")
                });
                if !is_named {
                    return;
                }
            }
            _ => return,
        }
        let Some(call) = ctx.types().resolve(node, false) else {
            return;
        };
        if call.is_certain && uses_default_charset(&call.method) {
            out.push(Diagnostic::new(
                &CHARSET_META,
                node.text_range(),
                "this uses the default character set; name the one that is meant",
            ));
        }
    }
}
