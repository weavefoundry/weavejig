//! The rule about where the annotations of a declaration are written.

use weavejig_syntax::{
    NodeOrToken, SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, child_node,
    first_token, last_token, next_significant_token, significant_children,
};

use crate::layout::{Cs, blank_before, gap, indentation, line_break, space_before};
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// The annotations of a declaration each have a line, above the
/// declaration and level with each other.
///
/// One annotation without arguments may stay on the line of what it
/// annotates: `@Override public String toString()`. That is
/// `allow-sameline-single-parameterless-annotation`. With
/// `allow-sameline-parameterized-annotation` one with arguments may too,
/// and with `allow-sameline-multiple-annotations` any number of them.
///
/// The annotations looked at are those that start the declaration. One
/// after a modifier, as in `public @Nullable String name()`, is taken to
/// be about the type.
pub(crate) struct AnnotationLocation;

static META: RuleMeta = RuleMeta::new(
    "annotation-location",
    "an annotation should be on a line of its own, above what it annotates",
)
.checkstyle("AnnotationLocation")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "allow-sameline-multiple-annotations",
        default: OptionDefault::Bool(false),
        help: "accept any annotations on the line of what they annotate",
    },
    OptionSpec {
        name: "allow-sameline-parameterized-annotation",
        default: OptionDefault::Bool(false),
        help: "accept one annotation with arguments on the line of what it annotates",
    },
    OptionSpec {
        name: "allow-sameline-single-parameterless-annotation",
        default: OptionDefault::Bool(true),
        help: "accept one annotation without arguments on the line of what it annotates",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "class-def",
            "interface-def",
            "package-def",
            "enum-constant-def",
            "enum-def",
            "method-def",
            "ctor-def",
            "variable-def",
            "record-def",
            "compact-ctor-def",
        ]),
        help: "the declarations to check, by Checkstyle's names in lower case; `annotation-def` and `annotation-field-def` can be added",
    },
]);

/// What a declaration is to the rule. A field is a variable to it, and a
/// local variable is not.
pub(super) fn annotated(node: &SyntaxNode) -> Option<Cs> {
    Some(match node.kind() {
        PACKAGE_DECL => Cs::PackageDef,
        CLASS_DECL => Cs::ClassDef,
        INTERFACE_DECL => Cs::InterfaceDef,
        ENUM_DECL => Cs::EnumDef,
        RECORD_DECL => Cs::RecordDef,
        ANNOTATION_TYPE_DECL => Cs::AnnotationDef,
        ENUM_CONSTANT => Cs::EnumConstantDef,
        METHOD_DECL => {
            let of_annotation = node
                .parent()
                .and_then(|body| body.parent())
                .is_some_and(|owner| owner.kind() == ANNOTATION_TYPE_DECL);
            if of_annotation {
                Cs::AnnotationFieldDef
            } else {
                Cs::MethodDef
            }
        }
        CONSTRUCTOR_DECL if node.children().any(|child| child.kind() == PARAM_LIST) => Cs::CtorDef,
        CONSTRUCTOR_DECL => Cs::CompactCtorDef,
        FIELD_DECL => Cs::VariableDef,
        _ => return None,
    })
}

/// Whether an annotation has arguments, as the rule sees them: an empty
/// `()` is none, and neither is an array or an annotation given alone.
fn has_arguments(annotation: &SyntaxNode) -> bool {
    annotation
        .children()
        .find(|child| child.kind() == ANNOTATION_ARGS)
        .is_some_and(|arguments| {
            arguments
                .children()
                .any(|argument| !matches!(argument.kind(), ARRAY_INIT | ANNOTATION))
        })
}

/// The annotations of a declaration before its first modifier that is a
/// keyword, and what follows each of them.
pub(super) fn leading_annotations(node: &SyntaxNode) -> Vec<(SyntaxNode, SyntaxToken)> {
    let mut annotations = Vec::new();
    let Some(modifiers) = child_node(node, MODIFIERS) else {
        return annotations;
    };
    let mut elements = significant_children(&modifiers).peekable();
    while let Some(NodeOrToken::Node(annotation)) = elements.next() {
        if annotation.kind() != ANNOTATION {
            break;
        }
        let next = match elements.peek() {
            Some(NodeOrToken::Node(next)) => first_token(next),
            Some(NodeOrToken::Token(next)) => Some(next.clone()),
            None => last_token(&modifiers).and_then(|last| next_significant_token(&last)),
        };
        // Only a broken file ends with an annotation.
        let Some(next) = next else {
            break;
        };
        annotations.push((annotation, next));
    }
    annotations
}

/// The edit that puts what follows `from` on a line of its own, indented
/// as the line of `level`: if only whitespace is between them.
fn break_between(
    ctx: &Context<'_>,
    from: &SyntaxToken,
    to: &SyntaxToken,
    level: &SyntaxToken,
) -> Option<Edit> {
    let between = gap(ctx.text, from.text_range().end(), to.text_range().start())?;
    Some(Edit::replace(
        between,
        line_break(ctx.text, level.text_range().start()),
    ))
}

impl Rule for AnnotationLocation {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(kind) = annotated(node) else {
            return;
        };
        if !ctx.checks(kind) {
            return;
        }
        let annotations = leading_annotations(node);
        let Some(level) = annotations
            .first()
            .and_then(|(first, _)| first_token(first))
        else {
            return;
        };
        let any = ctx.options.bool("allow-sameline-multiple-annotations");
        let mut previous: Option<(SyntaxToken, SyntaxToken)> = None;
        for (annotation, next) in &annotations {
            let (Some(at), Some(end)) = (first_token(annotation), last_token(annotation)) else {
                return;
            };
            let line = ctx.line_of(&at);
            let before = previous
                .as_ref()
                .filter(|(start, _)| ctx.line_of(start) == line)
                .map(|(_, end)| end.clone());
            let after = ctx.line_of(next) == line;
            let allowed = ctx.options.bool(if has_arguments(annotation) {
                "allow-sameline-parameterized-annotation"
            } else {
                "allow-sameline-single-parameterless-annotation"
            });
            let name = annotation
                .children()
                .find(|child| child.kind() == NAME)
                .map(|name| name.text().to_string())
                .unwrap_or_default();
            let alone = any || allowed && before.is_none() || before.is_none() && !after;
            if !alone {
                let diagnostic = Diagnostic::new(
                    &META,
                    TextRange::new(at.text_range().start(), end.text_range().end()),
                    format!("annotation `@{name}` should be alone on its line"),
                );
                let mut edits = Vec::new();
                // The annotation before breaks the line between them
                // itself, if it is reported.
                if let Some(before) = before.filter(|_| {
                    out.last()
                        .is_none_or(|last| last.range.end() != before_end(&previous))
                }) {
                    edits.extend(break_between(ctx, &before, &at, &level));
                }
                if after {
                    edits.extend(break_between(ctx, &end, next, &level));
                }
                out.push(if edits.is_empty() {
                    diagnostic
                } else {
                    diagnostic.with_fix("give the annotation a line of its own", edits)
                });
            } else if before.is_none()
                && ctx.column(at.text_range().start()) != ctx.column(level.text_range().start())
            {
                let diagnostic = Diagnostic::new(
                    &META,
                    TextRange::new(at.text_range().start(), end.text_range().end()),
                    format!("annotation `@{name}` should be level with the first annotation"),
                );
                let start = at.text_range().start();
                // The line of the first annotation says how far to indent
                // only where the annotation is what starts it.
                let levels = blank_before(ctx.text, level.text_range().start());
                out.push(if levels && blank_before(ctx.text, start) {
                    diagnostic.with_fix(
                        "indent the annotation as the first one",
                        vec![Edit::replace(
                            space_before(ctx.text, start),
                            indentation(ctx.text, level.text_range().start()),
                        )],
                    )
                } else {
                    diagnostic
                });
            }
            previous = Some((at, end));
        }
    }
}

/// Where the annotation before ends, to tell whether the last diagnostic
/// is about it.
fn before_end(previous: &Option<(SyntaxToken, SyntaxToken)>) -> weavejig_syntax::TextSize {
    previous
        .as_ref()
        .map(|(_, end)| end.text_range().end())
        .unwrap_or_default()
}
