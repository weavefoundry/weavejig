use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange, child_node, last_token};

use crate::{Context, Diagnostic, Edit, Rule, RuleMeta, ast, classes};

/// A sealed type permits the types of its own file that extend it without
/// being told to; a `permits` clause that lists only such types repeats
/// what the file says already.
pub(crate) struct UnnecessaryPermitsClause;

static META: RuleMeta = RuleMeta::new(
    "unnecessary-permits-clause",
    "`permits` is not needed when every permitted type is in the same file",
)
.checkstyle("UnnecessaryPermitsClause")
.opt_in()
.fixable();

/// Whether `permitted` is declared in this file as a type that directly
/// extends or implements `sealed`: then the compiler finds it by itself.
fn is_found_by_itself(ctx: &Context<'_>, permitted: &SyntaxNode, sealed: &str) -> bool {
    let name = classes::type_name(permitted);
    ctx.type_named(&name).is_some_and(|declaration| {
        declaration
            .children()
            .filter(|child| matches!(child.kind(), EXTENDS_CLAUSE | IMPLEMENTS_CLAUSE))
            .flat_map(|clause| clause.children())
            .any(|ty| classes::type_name(&ty) == sealed)
    })
}

impl Rule for UnnecessaryPermitsClause {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL, INTERFACE_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(clause) = child_node(node, PERMITS_CLAUSE) else {
            return;
        };
        let permitted: Vec<SyntaxNode> = clause
            .children()
            .filter(|child| ast::is_type(child.kind()))
            .collect();
        let is_local = |ty: &SyntaxNode| {
            ctx.type_named(classes::simple_name(&classes::type_name(ty)))
                .is_some_and(|declaration| declaration.kind() != ANNOTATION_TYPE_DECL)
        };
        if !permitted.iter().all(is_local) {
            return;
        }
        let Some(keyword) = clause.first_token() else {
            return;
        };
        let mut diagnostic = Diagnostic::new(
            &META,
            keyword.text_range(),
            "every type this `permits` lists is in this file: the clause can be left out",
        );
        // The body's brace stays where it is; the clause goes with the
        // space before it.
        let before = clause
            .siblings_with_tokens(weavejig_syntax::Direction::Prev)
            .skip(1)
            .find(|element| element.kind() != WHITESPACE);
        let sealed = ast::name_text(node);
        if let (Some(before), Some(last)) = (before, last_token(&clause))
            && !before.kind().is_comment()
            && !clause
                .descendants_with_tokens()
                .any(|e| e.kind().is_comment())
            && permitted
                .iter()
                .all(|ty| is_found_by_itself(ctx, ty, &sealed))
        {
            let gone = TextRange::new(before.text_range().end(), last.text_range().end());
            diagnostic = diagnostic.with_fix("remove the clause", vec![Edit::delete(gone)]);
        }
        out.push(diagnostic);
    }
}
