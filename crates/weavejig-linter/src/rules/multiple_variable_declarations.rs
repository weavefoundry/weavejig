use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange, first_token};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// One variable per declaration, and one declaration per line: `int a, b;`
/// and `int a; int b;` both make a variable easy to overlook.
///
/// The variables of a `for` loop header are left alone.
///
/// `one-declaration-per-line` is PMD's version, which looks only at
/// declarations of several variables.
pub(crate) struct MultipleVariableDeclarations;

static META: RuleMeta = RuleMeta::new(
    "multiple-variable-declarations",
    "each variable should be declared in its own statement, on its own line",
)
.checkstyle("MultipleVariableDeclarations");

/// `int a, b;` declares two variables where a reader looks for one. Two
/// declarations on one line, as in `int a; int b;`, are another matter and
/// are let be; so, unless `strict-mode` is set, is a declaration that puts
/// each of its variables on a line of its own.
///
/// The variables of a `for` loop header are left alone.
pub(crate) struct OneDeclarationPerLine;

static PMD_META: RuleMeta = RuleMeta::new(
    "one-declaration-per-line",
    "a declaration should not declare several variables on one line",
)
.pmd("bestpractices", "OneDeclarationPerLine")
.opt_in()
.options(&[OptionSpec {
    name: "strict-mode",
    default: OptionDefault::Bool(false),
    help: "report a declaration of several variables even when each is on a line of its own",
}]);

fn is_declaration(node: &SyntaxNode) -> bool {
    matches!(node.kind(), FIELD_DECL | LOCAL_VAR_DECL)
        && !node
            .parent()
            .is_some_and(|parent| matches!(parent.kind(), FOR_STMT | FOREACH_STMT))
}

impl Rule for MultipleVariableDeclarations {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL, LOCAL_VAR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_declaration(node) {
            return;
        }
        let Some(first) = first_token(node) else {
            return;
        };
        let declarators = node
            .children()
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
            .count();
        if declarators > 1 {
            out.push(Diagnostic::new(
                &META,
                first.text_range(),
                "each variable should be declared in its own statement",
            ));
        }
        let Some(next) = node.next_sibling().filter(is_declaration) else {
            return;
        };
        if ctx.first_line(&next) == ctx.last_line(node)
            && let Some(next_first) = first_token(&next)
        {
            out.push(Diagnostic::new(
                &META,
                next_first.text_range(),
                "only one variable declaration per line",
            ));
        }
    }
}

impl Rule for OneDeclarationPerLine {
    fn meta(&self) -> &'static RuleMeta {
        &PMD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL, LOCAL_VAR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_declaration(node) {
            return;
        }
        let declarators: Vec<SyntaxNode> = node
            .children()
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
            .collect();
        if declarators.len() < 2 {
            return;
        }
        let shares_a_line = declarators
            .windows(2)
            .any(|pair| ctx.first_line(&pair[1]) == ctx.last_line(&pair[0]));
        if !shares_a_line && !ctx.options.bool("strict-mode") {
            return;
        }
        // From the type, where PMD reports it, past any annotation above.
        let start = ast::declared_type(node).map_or(node.text_range(), |ty| ty.text_range());
        out.push(Diagnostic::new(
            &PMD_META,
            TextRange::new(start.start(), node.text_range().end()),
            "declare each variable on a line of its own",
        ));
    }
}
