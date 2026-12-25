//! String literals that are written more than once.

use std::collections::BTreeMap;

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, SyntaxToken};

use crate::options::{OptionDefault, OptionSpec};
use crate::rules::util::excerpt;
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// The same string written in several places has to be changed in all of
/// them at once; a constant says what it is and is changed in one.
pub(crate) struct MultipleStringLiterals;

static META: RuleMeta = RuleMeta::new(
    "multiple-string-literals",
    "a string literal should not be written more than once in a file",
)
.checkstyle("MultipleStringLiterals")
.opt_in()
.options(&[
    OptionSpec {
        name: "allowed-duplicates",
        default: OptionDefault::Int(1),
        help: "how many times a string may be written",
    },
    OptionSpec {
        name: "ignore-strings-regexp",
        default: OptionDefault::Regex("^\"\"$"),
        help: "strings, with their quotation marks, that may be written any number of times",
    },
    OptionSpec {
        name: "ignore-occurrence-context",
        default: OptionDefault::List(&["annotation"]),
        help: "where a string does not count, by Checkstyle's names for tokens in lower case: `annotation`, `plus`, `assign`, `method-call`, `literal-new`, `literal-return`, `literal-throw`, `literal-case`, `static-init`, `instance-init`, `variable-def`, `method-def`, `ctor-def`, `class-def`, `enum-constant-def`, `lambda`, `question`, `array-init`",
    },
]);

/// Whether `node` is what Checkstyle's token `context` names.
fn is_context(node: &SyntaxNode, context: &str) -> bool {
    match (context, node.kind()) {
        ("annotation", ANNOTATION)
        | ("method-call", METHOD_CALL)
        | ("literal-new", NEW_EXPR | ARRAY_CREATION_EXPR)
        | ("literal-return", RETURN_STMT)
        | ("literal-throw", THROW_STMT)
        | ("literal-case", CASE_LABEL) => true,
        ("plus", BINARY_EXPR) => ast::operator(node) == "+",
        ("assign", ASSIGN_EXPR) => ast::operator(node) == "=",
        ("assign", VARIABLE_DECLARATOR) => true,
        ("variable-def", FIELD_DECL | LOCAL_VAR_DECL)
        | ("method-def", METHOD_DECL)
        | ("ctor-def", CONSTRUCTOR_DECL)
        | ("class-def", CLASS_DECL)
        | ("enum-constant-def", ENUM_CONSTANT)
        | ("lambda", LAMBDA_EXPR)
        | ("question", CONDITIONAL_EXPR)
        | ("array-init", ARRAY_INIT) => true,
        ("static-init", INITIALIZER_BLOCK) => ast::has_modifier(node, STATIC_KW),
        ("instance-init", INITIALIZER_BLOCK) => !ast::has_modifier(node, STATIC_KW),
        _ => false,
    }
}

/// A literal as it counts: a string as it is written, so that an escape
/// and the character it stands for are two strings, and a text block as
/// its lines without their indentation.
fn counted(token: &SyntaxToken) -> String {
    let text = token.text();
    if token.kind() != TEXT_BLOCK {
        return text.to_string();
    }
    let inner = text.trim_start_matches("\"\"\"").trim_end_matches("\"\"\"");
    let lines: Vec<&str> = inner.lines().skip(1).map(str::trim).collect();
    format!("\"{}\"", lines.join("\n"))
}

impl Rule for MultipleStringLiterals {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let contexts = ctx.options.list("ignore-occurrence-context");
        let mut found: BTreeMap<String, Vec<SyntaxToken>> = BTreeMap::new();
        let literals = ctx
            .root
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .filter(|token| matches!(token.kind(), STRING_LITERAL | TEXT_BLOCK));
        for token in literals {
            let text = counted(&token);
            if ctx.options.matches("ignore-strings-regexp", &text)
                || token.parent_ancestors().any(|outer| {
                    contexts
                        .iter()
                        .any(|context| is_context(&outer, context.trim()))
                })
            {
                continue;
            }
            found.entry(text).or_default().push(token);
        }
        let allowed = usize::try_from(ctx.options.int("allowed-duplicates")).unwrap_or(0);
        let mut repeated: Vec<(String, Vec<SyntaxToken>)> = found
            .into_iter()
            .filter(|(_, tokens)| tokens.len() > allowed)
            .collect();
        repeated.sort_by_key(|(_, tokens)| tokens[0].text_range().start());
        for (text, tokens) in repeated {
            out.push(Diagnostic::new(
                &META,
                tokens[0].text_range(),
                format!(
                    "the string {} is written {} times in this file",
                    excerpt(&text),
                    tokens.len()
                ),
            ));
        }
    }
}
