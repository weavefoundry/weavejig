use weavejig_syntax::{SyntaxKind::*, SyntaxNode, SyntaxToken, first_token};

use crate::{Context, Diagnostic, Rule, RuleMeta};

/// Two statements on one line: the second is easy to miss, and a debugger
/// cannot stop between them.
///
/// Declarations count as statements here: fields, methods without a body,
/// the constants of an enum, and whole types, so that `class A {} class B {}`
/// is two. A method with a body is not one, and neither are the parts of a
/// `for` header or the resources of a `try`.
pub(crate) struct OneStatementPerLine;

static META: RuleMeta = RuleMeta::new(
    "one-statement-per-line",
    "each statement should be on a line of its own",
)
.checkstyle("OneStatementPerLine");

/// What a `;` or `}` token ends, if it ends a statement: the statement,
/// and whether it can be the second on a line. The `;` after the constants
/// of an enum ends them, but is never reported itself.
fn ended_by(token: &SyntaxToken) -> Option<(SyntaxNode, bool)> {
    let parent = token.parent()?;
    match (token.kind(), parent.kind()) {
        (
            SEMI,
            EXPR_STMT | RETURN_STMT | THROW_STMT | BREAK_STMT | CONTINUE_STMT | YIELD_STMT
            | ASSERT_STMT | DO_STMT | IMPORT_DECL | PACKAGE_DECL | FIELD_DECL | METHOD_DECL
            // In a `for` header, the declaration's `;` belongs to the loop.
            | LOCAL_VAR_DECL,
        ) => Some((parent, true)),
        (SEMI, CLASS_BODY)
            if parent
                .parent()
                .is_some_and(|owner| owner.kind() == ENUM_DECL) =>
        {
            Some((parent, false))
        }
        (R_BRACE, CLASS_BODY) => parent
            .parent()
            .filter(|owner| owner.kind().is_type_decl())
            .map(|owner| (owner, true)),
        _ => None,
    }
}

impl Rule for OneStatementPerLine {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // Where the previous statement ended: the line, and the token.
        let mut previous_end: Option<u32> = None;
        let mut previous_token = None;
        let mut token = ctx.root.first_token();
        while let Some(current) = token {
            token = current.next_token();
            if !matches!(current.kind(), SEMI | R_BRACE) {
                continue;
            }
            let Some((statement, reported)) = ended_by(&current) else {
                continue;
            };
            let Some(first) = first_token(&statement) else {
                continue;
            };
            // A statement inside this one, such as the body of a lambda
            // among its arguments or a member of a type, is part of it and
            // not its neighbour.
            let encloses_previous =
                previous_token.is_some_and(|end| statement.text_range().contains(end));
            if reported && !encloses_previous && previous_end == Some(ctx.line_of(&first)) {
                out.push(Diagnostic::new(
                    &META,
                    current.text_range(),
                    "only one statement per line",
                ));
            }
            previous_end = Some(ctx.line_of(&current));
            previous_token = Some(current.text_range().start());
        }
    }
}
