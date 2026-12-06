use weavejig_syntax::{SyntaxKind::*, SyntaxNode, SyntaxToken, first_token};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// Two statements on one line: the second is easy to miss, and a debugger
/// cannot stop between them.
///
/// Declarations count as statements here: fields, methods without a body,
/// the constants of an enum, and whole types, so that `class A {} class B {}`
/// is two. A method with a body is not one, and neither are the parts of a
/// `for` header or the resources of a `try`. A type declared in another
/// type's body on the line its body opens, as in `class A { class B {} }`,
/// is the second statement there.
pub(crate) struct OneStatementPerLine;

static META: RuleMeta = RuleMeta::new(
    "one-statement-per-line",
    "each statement should be on a line of its own",
)
.checkstyle("OneStatementPerLine")
.options(&[OptionSpec {
    name: "treat-try-resources-as-statement",
    default: OptionDefault::Bool(false),
    help: "whether the resources a `try` declares are statements, each wanting a line of its own",
}]);

/// What a `;` or `}` token ends, if it ends a statement: the statement,
/// and whether it can be the second on a line. The `;` right after the
/// constants of an enum ends them, but is never reported itself.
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
        // Only after a constant: after a trailing comma, or with no
        // constants before it, it ends nothing.
        (SEMI, CLASS_BODY)
            if parent
                .parent()
                .is_some_and(|owner| owner.kind() == ENUM_DECL)
                && weavejig_syntax::prev_significant_token(token)
                    .is_some_and(|previous| !matches!(previous.kind(), COMMA | L_BRACE)) =>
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

/// Whether a type is declared in another type's body on the line that body
/// opens, as `B` is in `class A { class B {} }`. Such a type is reported
/// where it starts, whatever else is on the line.
fn opens_with_body(ty: &SyntaxNode, ctx: &Context<'_>) -> bool {
    ty.kind().is_type_decl()
        && ty
            .parent()
            .filter(|body| body.kind() == CLASS_BODY)
            .and_then(|body| weavejig_syntax::child_token(&body, L_BRACE))
            .zip(first_token(ty))
            .is_some_and(|(open, first)| ctx.line_of(&open) == ctx.line_of(&first))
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
            // A type on the line its owner's body opens is reported below,
            // once, where it starts: not here as well, where it ends.
            if reported
                && !encloses_previous
                && previous_end == Some(ctx.line_of(&first))
                && !opens_with_body(&statement, ctx)
            {
                out.push(Diagnostic::new(
                    &META,
                    current.text_range(),
                    "only one statement per line",
                ));
            }
            previous_end = Some(ctx.line_of(&current));
            previous_token = Some(current.text_range().start());
        }
        if ctx.options.bool("treat-try-resources-as-statement") {
            for list in ctx
                .root
                .descendants()
                .filter(|node| node.kind() == RESOURCE_LIST)
            {
                // The resources that declare a variable; one that only
                // names a variable is no statement.
                let declared: Vec<SyntaxNode> = list
                    .children()
                    .filter(|resource| {
                        resource.kind() == RESOURCE && crate::ast::declared_type(resource).is_some()
                    })
                    .collect();
                for pair in declared.windows(2) {
                    let (Some(end), Some(start)) =
                        (weavejig_syntax::last_token(&pair[0]), first_token(&pair[1]))
                    else {
                        continue;
                    };
                    if ctx.line_of(&end) == ctx.line_of(&start) {
                        out.push(Diagnostic::new(
                            &META,
                            start.text_range(),
                            "only one statement per line",
                        ));
                    }
                }
            }
        }
        for body in ctx
            .root
            .descendants()
            .filter(|node| node.kind() == CLASS_BODY)
        {
            for member in body
                .children()
                .filter(|member| opens_with_body(member, ctx))
            {
                if let Some(first) = first_token(&member) {
                    out.push(Diagnostic::new(
                        &META,
                        first.text_range(),
                        "only one statement per line",
                    ));
                }
            }
        }
    }
}
