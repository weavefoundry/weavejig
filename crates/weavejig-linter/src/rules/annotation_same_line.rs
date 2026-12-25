use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, first_token, last_token,
    next_significant_token, prev_significant_token,
};

use crate::layout::gap;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta, ast};

/// The opposite of `annotation-location`: annotations and what they annotate
/// share a line.
pub(crate) struct AnnotationOnSameLine;

static META: RuleMeta = RuleMeta::new(
    "annotation-on-same-line",
    "an annotation should be on the same line as what it annotates",
)
.checkstyle("AnnotationOnSameLine")
.opt_in()
.fixable()
.options(&[OptionSpec {
    name: "tokens",
    default: OptionDefault::List(&[
        "class",
        "interface",
        "enum",
        "method",
        "constructor",
        "variable",
        "record",
        "compact-constructor",
    ]),
    help: "the kinds of declarations to check; `annotation`, `annotation-field` and `parameter` can be added, and for types that are annotated `cast`, `implements`, `new`, `qualified-name`, `throws` and `type-argument`",
}]);

/// What the `tokens` option calls the place of an annotation that belongs to
/// a type.
fn place_of_type(annotation: &SyntaxNode) -> Option<&'static str> {
    let before = first_token(annotation).and_then(|at| prev_significant_token(&at));
    if before.is_some_and(|before| before.kind() == DOT) {
        return Some("qualified-name");
    }
    let holder = annotation
        .ancestors()
        .skip(2)
        .find(|node| node.kind() != ARRAY_TYPE)?;
    Some(match holder.kind() {
        CAST_EXPR => "cast",
        IMPLEMENTS_CLAUSE => "implements",
        NEW_EXPR | ARRAY_CREATION_EXPR => "new",
        THROWS_CLAUSE => "throws",
        TYPE_ARGS => "type-argument",
        _ => return None,
    })
}

/// What an annotation is about, as the `tokens` option calls it, and the
/// token that starts it.
fn target(annotation: &SyntaxNode) -> Option<(&'static str, SyntaxToken)> {
    let holder = annotation.parent()?;
    let mut last = annotation.clone();
    let kind = if holder.kind() == MODIFIERS {
        last = holder.clone();
        ast::declaration_kind(&holder.parent()?)?
    } else {
        while let Some(next) = last.next_sibling().filter(|next| next.kind() == ANNOTATION) {
            last = next;
        }
        place_of_type(annotation)?
    };
    Some((kind, next_significant_token(&last_token(&last)?)?))
}

/// The edit that puts what follows the annotation on the line it ends on,
/// unless a comment is in between.
fn joined(annotation: &SyntaxNode, ctx: &Context<'_>) -> Option<Edit> {
    let end = last_token(annotation)?;
    let next = next_significant_token(&end)?;
    let between = gap(ctx.text, end.text_range().end(), next.text_range().start())?;
    Some(Edit::replace(between, " "))
}

impl Rule for AnnotationOnSameLine {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[ANNOTATION]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((kind, target)) = target(node) else {
            return;
        };
        if ctx.line(node.text_range().start()) == ctx.line_of(&target)
            || !ctx.options.list("tokens").iter().any(|token| token == kind)
        {
            return;
        }
        let diagnostic = Diagnostic::new(
            &META,
            node.text_range(),
            format!(
                "the annotation `@{}` should be on the line of `{}`, which it is about",
                ast::annotation_name(node),
                target.text()
            ),
        );
        out.push(match joined(node, ctx) {
            Some(edit) => diagnostic.with_fix("join the lines", vec![edit]),
            None => diagnostic,
        });
    }
}
