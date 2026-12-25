//! Arrays made for methods that would make them.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange, child_node};

use crate::types::{Type, Types};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta, ast};

/// `asList(new String[] {"a", "b"})` is a long way to write
/// `asList("a", "b")`, from before methods could take any number of
/// arguments.
///
/// An array with nothing but `null` or another array in it is let be, which
/// PMD does not: on its own, that would be taken for the whole array.
pub(crate) struct UnnecessaryVarargsArrayCreation;

static META: RuleMeta = RuleMeta::new(
    "unnecessary-varargs-array-creation",
    "arguments for a varargs method should not be put in an array first",
)
.pmd("bestpractices", "UnnecessaryVarargsArrayCreation")
.fixable()
.opt_in();

/// The elements that an array is made with.
fn elements(array: &SyntaxNode) -> Option<Vec<SyntaxNode>> {
    child_node(array, ARRAY_INIT).map(|init| init.children().collect())
}

/// Whether the call does the same with the elements written as arguments,
/// for certain.
fn is_same_without(
    types: &Types,
    call: &SyntaxNode,
    array: &SyntaxNode,
    elements: &[SyntaxNode],
) -> bool {
    let Type::Array(element) = types.of(array) else {
        return false;
    };
    let is_generic = types
        .resolve(call, false)
        .and_then(|found| found.method.params.last().cloned())
        .is_none_or(|param| param != element.clone().array());
    elements.iter().all(|value| {
        let ty = types.of(value);
        value.kind() != ARRAY_INIT && ty.is_known() && (!is_generic || ty == *element)
    })
}

impl Rule for UnnecessaryVarargsArrayCreation {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[ARG_LIST]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(argument) = node.children().last() else {
            return;
        };
        let array = ast::unparenthesized(&argument);
        if array.kind() != ARRAY_CREATION_EXPR {
            return;
        }
        let (Some(elements), Some(call)) = (elements(&array), node.parent()) else {
            return;
        };
        let types = ctx.types();
        if !types.takes_elements(&call, &array, &elements) {
            return;
        }
        let diagnostic = Diagnostic::new(
            &META,
            argument.text_range(),
            "the method takes these as arguments; they need no array",
        );
        let (first, last) = (elements.first(), elements.last());
        let has_comments = array
            .descendants_with_tokens()
            .any(|element| element.kind().is_comment());
        out.push(match first.zip(last) {
            Some((first, last))
                if !has_comments && is_same_without(types, &call, &array, &elements) =>
            {
                let whole = argument.text_range();
                let edits = vec![
                    Edit::delete(TextRange::new(whole.start(), first.text_range().start())),
                    Edit::delete(TextRange::new(last.text_range().end(), whole.end())),
                ];
                diagnostic.with_fix("pass the elements", edits)
            }
            _ => diagnostic,
        });
    }
}
