//! How annotations are written, and where.

use weavejig_syntax::{
    NodeOrToken, SyntaxKind, SyntaxKind::*, SyntaxNode, child_node, child_token,
};

use super::declarations_extra::trailing_comma;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// A choice as configuration writes it: `compact-no-array`, whatever the
/// case, and with `_` for `-` as Checkstyle has it.
pub(super) fn choice(ctx: &Context<'_>, option: &str) -> String {
    ctx.options
        .str(option)
        .trim()
        .to_ascii_lowercase()
        .replace('_', "-")
}

/// One way to write annotations, of the several Java allows.
///
/// `element-style` is about a lone value: `compact` wants `@A(1)` and not
/// `@A(value = 1)`; `compact-no-array` wants an array of one written as
/// its element as well, `@A(1)` and not `@A({1})`; `expanded` wants the
/// name every time, `@A(value = 1)`.
///
/// `closing-parens` is about annotations without values: `never` wants
/// `@A` and not `@A()`, `always` the opposite.
///
/// `trailing-array-comma` is about the arrays in annotations: `never`
/// wants `{1, 2}` and not `{1, 2,}`, `always` the opposite.
///
/// Each takes `ignore` as well, for no opinion.
pub(crate) struct AnnotationUseStyle;

static USE_STYLE_META: RuleMeta = RuleMeta::new(
    "annotation-use-style",
    "annotations should be written in one style",
)
.checkstyle("AnnotationUseStyle")
.opt_in()
.options(&[
    OptionSpec {
        name: "element-style",
        default: OptionDefault::Str("compact-no-array"),
        help: "how a lone value is written: `compact-no-array`, `compact`, `expanded` or `ignore`",
    },
    OptionSpec {
        name: "closing-parens",
        default: OptionDefault::Str("never"),
        help: "whether an annotation without values has parentheses: `never`, `always` or `ignore`",
    },
    OptionSpec {
        name: "trailing-array-comma",
        default: OptionDefault::Str("never"),
        help: "whether an array in an annotation ends with a comma: `never`, `always` or `ignore`",
    },
]);

impl Rule for AnnotationUseStyle {
    fn meta(&self) -> &'static RuleMeta {
        &USE_STYLE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[ANNOTATION]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let args = child_node(node, ANNOTATION_ARGS);
        let values: Vec<SyntaxNode> = args
            .as_ref()
            .map(|args| args.children().collect())
            .unwrap_or_default();
        let pairs = values
            .iter()
            .filter(|value| value.kind() == ANNOTATION_PAIR)
            .count();
        // An array of one annotation is let be, as Checkstyle has it.
        let one_element = |value: &SyntaxNode| {
            value.kind() == ARRAY_INIT
                && value.children().count() == 1
                && value.children().all(|element| element.kind() != ANNOTATION)
        };
        let style = choice(ctx, "element-style");
        let wrong = match style.as_str() {
            "expanded" => !values.is_empty() && pairs == 0,
            "compact" => values.len() == 1 && pairs == 1 && ast::name_text(&values[0]) == "value",
            "compact-no-array" => values.iter().any(|value| match value.kind() {
                ANNOTATION_PAIR => value.children().last().is_some_and(|v| one_element(&v)),
                _ => one_element(value),
            }),
            _ => false,
        };
        if wrong {
            out.push(Diagnostic::new(
                &USE_STYLE_META,
                node.text_range(),
                match style.as_str() {
                    "expanded" => "annotation should name its value: `value = …`",
                    "compact" => "annotation should give its value without `value =`",
                    _ => "an array of one in an annotation should be written without braces",
                },
            ));
        }
        match choice(ctx, "closing-parens").as_str() {
            "never" if args.is_some() && values.is_empty() => out.push(Diagnostic::new(
                &USE_STYLE_META,
                node.text_range(),
                "annotation without values should not have parentheses",
            )),
            "always" if args.is_none() => out.push(Diagnostic::new(
                &USE_STYLE_META,
                node.text_range(),
                "annotation should have parentheses",
            )),
            _ => {}
        }
        let comma = choice(ctx, "trailing-array-comma");
        if comma != "never" && comma != "always" {
            return;
        }
        // The arrays that are values of this annotation; one inside an
        // annotation that is itself a value belongs to that one.
        let arrays = values.iter().filter_map(|value| match value.kind() {
            ARRAY_INIT => Some(value.clone()),
            ANNOTATION_PAIR => value.children().last().filter(|v| v.kind() == ARRAY_INIT),
            _ => None,
        });
        for array in arrays {
            let trailing = trailing_comma(&array);
            match (comma.as_str(), trailing) {
                ("never", Some(trailing)) => out.push(Diagnostic::new(
                    &USE_STYLE_META,
                    trailing.text_range(),
                    "array in an annotation should not end with a comma",
                )),
                ("always", None) => {
                    if let Some(close) = child_token(&array, R_BRACE) {
                        out.push(Diagnostic::new(
                            &USE_STYLE_META,
                            close.text_range(),
                            "array in an annotation should end with a comma",
                        ));
                    }
                }
                _ => {}
            }
        }
    }
}

/// Annotations of a package belong in its `package-info.java`: the one
/// place a reader looks for them, and the only one where the compiler
/// takes them.
pub(crate) struct PackageAnnotation;

static PACKAGE_ANNOTATION_META: RuleMeta = RuleMeta::new(
    "package-annotation",
    "package annotations should be in `package-info.java`",
)
.checkstyle("PackageAnnotation")
.opt_in();

impl Rule for PackageAnnotation {
    fn meta(&self) -> &'static RuleMeta {
        &PACKAGE_ANNOTATION_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[PACKAGE_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::annotations(node).is_empty() {
            return;
        }
        let in_info = ctx
            .path
            .and_then(|path| path.file_name())
            .is_some_and(|name| name == "package-info.java");
        if in_info {
            return;
        }
        let Some(keyword) = child_token(node, PACKAGE_KW) else {
            return;
        };
        out.push(Diagnostic::new(
            &PACKAGE_ANNOTATION_META,
            keyword.text_range(),
            "package annotations should be in `package-info.java`",
        ));
    }
}

/// What the `tokens` of `suppress-warnings` calls a declaration.
fn declaration_kind(node: &SyntaxNode) -> Option<&'static str> {
    Some(match node.kind() {
        CLASS_DECL => "class",
        INTERFACE_DECL => "interface",
        ENUM_DECL => "enum",
        ANNOTATION_TYPE_DECL => "annotation",
        RECORD_DECL => "record",
        ENUM_CONSTANT => "enum-constant",
        PARAM => "parameter",
        FIELD_DECL | LOCAL_VAR_DECL | RESOURCE => "variable",
        METHOD_DECL
            if node
                .parent()
                .and_then(|body| body.parent())
                .is_some_and(|ty| ty.kind() == ANNOTATION_TYPE_DECL) =>
        {
            "annotation-field"
        }
        METHOD_DECL => "method",
        CONSTRUCTOR_DECL if child_node(node, PARAM_LIST).is_none() => "compact-constructor",
        CONSTRUCTOR_DECL => "constructor",
        TYPE_PATTERN | RECORD_PATTERN => "pattern-variable",
        _ => return None,
    })
}

/// Warnings that may not be switched off with `@SuppressWarnings`: those
/// whose whole name `format` matches. As it is, that is the empty name, which
/// suppresses nothing; a project might forbid `unchecked` or `all`.
///
/// `tokens` limits the rule to annotations on some kinds of declarations.
/// Of several `@SuppressWarnings` on one declaration, the first counts.
pub(crate) struct SuppressWarnings;

static SUPPRESS_WARNINGS_META: RuleMeta = RuleMeta::new(
    "suppress-warnings",
    "the configured warnings should not be suppressed",
)
.checkstyle("SuppressWarnings")
.opt_in()
.options(&[
    OptionSpec {
        name: "format",
        default: OptionDefault::Regex(r"^\s*$"),
        help: "the warnings that may not be suppressed",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "class",
            "interface",
            "enum",
            "annotation",
            "annotation-field",
            "enum-constant",
            "parameter",
            "variable",
            "method",
            "constructor",
            "compact-constructor",
            "record",
            "pattern-variable",
        ]),
        help: "the kinds of declarations whose annotations are checked",
    },
]);

impl Rule for SuppressWarnings {
    fn meta(&self) -> &'static RuleMeta {
        &SUPPRESS_WARNINGS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[MODIFIERS]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(kind) = node.parent().as_ref().and_then(declaration_kind) else {
            return;
        };
        if !ctx.options.list("tokens").iter().any(|token| token == kind) {
            return;
        }
        let annotation = node.children().find(|child| {
            child.kind() == ANNOTATION
                && matches!(
                    ast::annotation_name(child).as_str(),
                    "SuppressWarnings" | "java.lang.SuppressWarnings"
                )
        });
        let Some(args) = annotation.and_then(|annotation| child_node(&annotation, ANNOTATION_ARGS))
        else {
            return;
        };
        // The whole name has to match, as Checkstyle has it: `serial`
        // does not forbid `deserialization`.
        let forbidden = |warning: &str| {
            ctx.options
                .regex("format")
                .is_some_and(|format| format.matches_whole(warning))
        };
        for element in args.descendants_with_tokens() {
            let (warning, at) = match element {
                NodeOrToken::Token(literal) if literal.kind() == STRING_LITERAL => {
                    let text = literal.text();
                    let warning = text
                        .strip_prefix('"')
                        .and_then(|text| text.strip_suffix('"'))
                        .unwrap_or(text);
                    (warning.to_string(), literal.text_range())
                }
                // A list of no warnings counts as one with no name.
                NodeOrToken::Node(list)
                    if list.kind() == ARRAY_INIT && list.children().next().is_none() =>
                {
                    let Some(open) = child_token(&list, L_BRACE) else {
                        continue;
                    };
                    (String::new(), open.text_range())
                }
                _ => continue,
            };
            if forbidden(&warning) {
                out.push(Diagnostic::new(
                    &SUPPRESS_WARNINGS_META,
                    at,
                    format!("the warning `{warning}` should not be suppressed here"),
                ));
            }
        }
    }
}
