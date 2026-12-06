//! Imports that the file would compile the same without, as PMD has them.

use std::collections::HashSet;

use weavejig_syntax::{SyntaxNode, first_token};

use super::unused_imports::{JavadocUse, used_names};
use crate::ast;
use crate::rules::util::delete_lines;
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// An import that nothing needs: of a name the file does not use, of
/// something already imported, or of what is in scope without an import,
/// which is `java.lang` and the file's own package.
///
/// A name counts as used if it appears in code, or where PMD looks for it
/// in Javadoc: after `@see`, `{@link`, `{@value`, `@throws` and
/// `@exception`. A wildcard import is not reported as unused: what it
/// brings in cannot be known from the file alone.
pub(crate) struct UnnecessaryImport;

static META: RuleMeta = RuleMeta::new(
    "unnecessary-import",
    "imports that are unused, repeated or of what is in scope anyway should be removed",
)
.pmd("codestyle", "UnnecessaryImport")
.opt_in()
.fixable();

impl Rule for UnnecessaryImport {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let imports = ast::imports(ctx.root);
        if imports.is_empty() {
            return;
        }
        let package = ast::package_name(ctx.root);
        let used = used_names(ctx.root, JavadocUse::AsPmdReads);
        let mut seen = HashSet::new();
        for (node, import) in imports {
            let star = if import.is_wildcard { ".*" } else { "" };
            let name = format!("{}{star}", import.name);
            let why = if !seen.insert(ast::compact(&node)) {
                Some(format!("duplicate import `{name}`"))
            } else if !import.is_static && !import.is_wildcard && import.qualifier() == "java.lang"
            {
                Some(format!("`{name}` is in `java.lang`, which needs no import"))
            } else if !import.is_static && !package.is_empty() && import.qualifier() == package {
                Some(format!(
                    "`{name}` is in this file's own package, which needs no import"
                ))
            } else if import
                .simple_name()
                .is_some_and(|simple| !used.contains(simple))
            {
                Some(format!("unused import `{name}`"))
            } else {
                None
            };
            if let Some(why) = why {
                report(ctx, &node, why, out);
            }
        }
    }
}

fn report(ctx: &Context<'_>, node: &SyntaxNode, message: String, out: &mut Vec<Diagnostic>) {
    let range = first_token(node).map_or_else(|| node.text_range(), |token| token.text_range());
    out.push(Diagnostic::new(&META, range, message).with_fix(
        "remove the import",
        vec![delete_lines(ctx, node.text_range())],
    ));
}
