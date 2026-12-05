//! Where a variable is used, within one file.
//!
//! Rules about variables that are never read, or written when they should
//! not be, ask the same two questions: which names refer to this
//! declaration, and what does each do with it.

use weavejig_syntax::{SyntaxKind::*, SyntaxNode};

use crate::{ast, scope};

/// What an expression does with the variable it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Access {
    Read,
    /// The target of `=`.
    Write,
    /// The target of `+=` and the like, or of `++` or `--`.
    ReadWrite,
}

impl Access {
    pub(crate) fn writes(self) -> bool {
        self != Access::Read
    }
}

/// The uses of a variable within `within`: each `NAME_EXPR` that refers to
/// `declaration` (a declarator, parameter, resource or pattern), and for a
/// field each `this.name` too. A use is found by resolving the name where
/// it stands, so a variable that shadows this one takes its uses.
pub(crate) fn uses(within: &SyntaxNode, declaration: &SyntaxNode) -> Vec<SyntaxNode> {
    let Some(name) = ast::name(declaration) else {
        return Vec::new();
    };
    let name = name.text();
    within
        .descendants()
        .filter(|node| match node.kind() {
            NAME_EXPR => {
                ast::name(node).is_some_and(|token| token.text() == name)
                    && scope::resolve(node, name).is_some_and(|found| found.node == *declaration)
            }
            FIELD_ACCESS => {
                is_this_access(node, name)
                    && ast::enclosing_type(node)
                        .and_then(|owner| scope::field(&owner, name))
                        .is_some_and(|found| found.node == *declaration)
            }
            _ => false,
        })
        .collect()
}

/// Whether `node` is `this.name`.
pub(crate) fn is_this_access(node: &SyntaxNode, name: &str) -> bool {
    node.kind() == FIELD_ACCESS
        && ast::receiver(node).is_some_and(|receiver| {
            receiver.kind() == THIS_EXPR && receiver.children().next().is_none()
        })
        && ast::tokens(node)
            .filter(|token| token.kind() == IDENT)
            .last()
            .is_some_and(|token| token.text() == name)
}

/// What the expression `usage` (a name, `this.name`, or an element or field
/// of something) has done to it by the expression around it.
pub(crate) fn access(usage: &SyntaxNode) -> Access {
    let mut inner = usage.clone();
    let mut parent = usage.parent();
    while let Some(node) = &parent
        && node.kind() == PAREN_EXPR
    {
        inner = node.clone();
        parent = node.parent();
    }
    let Some(parent) = parent else {
        return Access::Read;
    };
    match parent.kind() {
        ASSIGN_EXPR if parent.children().next().as_ref() == Some(&inner) => {
            if ast::operator(&parent) == "=" {
                Access::Write
            } else {
                Access::ReadWrite
            }
        }
        PREFIX_EXPR | POSTFIX_EXPR if matches!(ast::operator(&parent).as_str(), "++" | "--") => {
            Access::ReadWrite
        }
        _ => Access::Read,
    }
}

/// The scope a local variable or parameter lives in: the block, loop,
/// method, lambda, `catch` or `try` that its uses are found in.
pub(crate) fn scope_of(declaration: &SyntaxNode) -> Option<SyntaxNode> {
    declaration.ancestors().skip(1).find(|node| {
        matches!(
            node.kind(),
            BLOCK
                | SWITCH_GROUP
                | SWITCH_RULE
                | FOR_STMT
                | FOREACH_STMT
                | TRY_STMT
                | CATCH_CLAUSE
                | LAMBDA_EXPR
                | METHOD_DECL
                | CONSTRUCTOR_DECL
                | RECORD_DECL
        )
    })
}
