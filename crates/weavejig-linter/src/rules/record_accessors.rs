use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, first_token};

use crate::layout::{blank_before, line_break};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta, ast};

/// A method that stands in for the accessor a record would have for one of
/// its components takes `@Override`, as of Java 16. The compiler then
/// checks that there is such a component.
pub(crate) struct MissingOverrideOnRecordAccessor;

static META: RuleMeta = RuleMeta::new(
    "missing-override-on-record-accessor",
    "accessors a record declares itself should be annotated `@Override`",
)
.checkstyle("MissingOverrideOnRecordAccessor")
.opt_in()
.fixable();

impl Rule for MissingOverrideOnRecordAccessor {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[RECORD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let components: Vec<String> = ast::params(node).iter().map(ast::name_text).collect();
        for method in ast::members(node) {
            if method.kind() != METHOD_DECL
                || !ast::params(&method).is_empty()
                || !components.contains(&ast::name_text(&method))
                || ast::has_annotation_written(
                    &method,
                    &["Override".to_string(), "java.lang.Override".to_string()],
                )
            {
                continue;
            }
            let Some(first) = first_token(&method) else {
                continue;
            };
            let start = first.text_range().start();
            let after = if blank_before(ctx.text, start) {
                line_break(ctx.text, start)
            } else {
                " ".to_string()
            };
            out.push(
                Diagnostic::new(
                    &META,
                    first.text_range(),
                    format!(
                        "`{}` is the accessor of a record component: annotate it `@Override`",
                        ast::name_text(&method)
                    ),
                )
                .with_fix(
                    "add `@Override`",
                    vec![Edit::insert(start, format!("@Override{after}"))],
                ),
            );
        }
    }
}
