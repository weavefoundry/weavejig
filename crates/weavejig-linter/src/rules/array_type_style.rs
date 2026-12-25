use weavejig_syntax::{SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, child_token};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Fix, Rule, RuleMeta};

/// Array brackets belong on the type (`int[] a`), not the name (`int a[]`).
pub(crate) struct ArrayTypeStyle;

static META: RuleMeta = RuleMeta::new(
    "array-type-style",
    "array brackets should be on the type, not the variable name",
)
.checkstyle("ArrayTypeStyle")
.pmd("codestyle", "CStyleArrayDeclaration")
.fixable()
.options(&[OptionSpec {
    name: "java-style",
    default: OptionDefault::Bool(true),
    help: "whether the brackets belong on the type (`int[] a`); when false, on the name (`int a[]`)",
}]);

impl Rule for ArrayTypeStyle {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if token.kind() != L_BRACK {
            return;
        }
        if !ctx.options.bool("java-style") {
            c_style(token, out);
            return;
        }
        // Brackets that are direct children of these nodes follow a name; in
        // a type they would be inside an `ARRAY_TYPE`.
        let Some(parent) = token.parent() else {
            return;
        };
        if !matches!(parent.kind(), VARIABLE_DECLARATOR | PARAM | METHOD_DECL) {
            return;
        }
        let Some(close) = token.next_sibling_or_token().and_then(|el| el.into_token()) else {
            return;
        };
        if close.kind() != R_BRACK {
            return;
        }
        let brackets = token.text_range().cover(close.text_range());
        out.push(Diagnostic {
            rule: META.id,
            severity: crate::Severity::Warning,
            entry: 0,
            message: "array brackets should be on the type, not the name".to_string(),
            range: brackets,
            fix: fix(&parent, brackets),
        });
    }
}

/// With brackets wanted on the name: those on the type of a variable or
/// parameter are reported, and those after a method's parameters, which
/// are on neither.
fn c_style(token: &SyntaxToken, out: &mut Vec<Diagnostic>) {
    let Some(parent) = token.parent() else {
        return;
    };
    // As Checkstyle has it, brackets are on the type when something
    // follows what they are part of: a name, or the `)` or `>` or `,` that
    // closes what the type is written in.
    let in_parens = |node: &SyntaxNode| {
        node.parent()
            .is_some_and(|outer| outer.kind() == PAREN_EXPR)
    };
    let misplaced = match parent.kind() {
        // After a method's parameters, which is on neither.
        METHOD_DECL => true,
        ARRAY_TYPE => {
            let outermost = parent
                .ancestors()
                .take_while(|outer| outer.kind() == ARRAY_TYPE)
                .last()
                .unwrap_or(parent.clone());
            match outermost.parent() {
                // What a method returns is let be; an annotation's element
                // is not.
                Some(owner) if owner.kind() == METHOD_DECL => {
                    crate::ast::declaration_kind(&owner) == Some("annotation-field")
                }
                Some(owner) if owner.kind() == METHOD_REF => false,
                Some(owner) if owner.kind() == CLASS_LITERAL => in_parens(&owner),
                Some(owner) if owner.kind() == INSTANCEOF_EXPR => false,
                _ => true,
            }
        }
        ARRAY_CREATION_EXPR => in_parens(&parent),
        DIM_EXPR => parent.parent().is_some_and(|new| in_parens(&new)),
        _ => false,
    };
    if misplaced {
        out.push(Diagnostic::new(
            &META,
            token.text_range(),
            "array brackets should be on the name, not the type",
        ));
    }
}

/// Moves one pair of brackets to the end of the declared type. Offered only
/// where that cannot change the type of another variable.
fn fix(parent: &SyntaxNode, brackets: TextRange) -> Option<Fix> {
    // `int a @NonNull []`: the annotation would have to move as well.
    if brackets_annotated(parent) {
        return None;
    }

    let owner = match parent.kind() {
        PARAM if child_token(parent, ELLIPSIS).is_none() => parent.clone(),
        VARIABLE_DECLARATOR => {
            let decl = parent.parent()?;
            let declarators = decl
                .children()
                .filter(|n| n.kind() == VARIABLE_DECLARATOR)
                .count();
            if declarators != 1 {
                return None;
            }
            decl
        }
        _ => return None,
    };
    let ty = owner
        .children()
        .find(|n| matches!(n.kind(), PRIMITIVE_TYPE | NAMED_TYPE | ARRAY_TYPE))?;
    Some(Fix {
        description: "move the brackets to the type".to_string(),
        edits: vec![
            Edit::insert(ty.text_range().end(), "[]"),
            Edit::delete(brackets),
        ],
    })
}

/// Whether an annotation is among the brackets after a name.
fn brackets_annotated(parent: &SyntaxNode) -> bool {
    parent.children().any(|child| child.kind() == ANNOTATION)
}
