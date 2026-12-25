//! What is passed to methods that take any number of arguments.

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

/// `log(names)`, where `log` takes `Object...` and `names` is a
/// `String[]`: is that to log all names, or one array?
pub(crate) struct ConfusingArgumentToVarargsMethod;

static CONFUSING_META: RuleMeta = RuleMeta::new(
    "confusing-argument-to-varargs-method",
    "an array or `null` for a varargs method should be cast to say what is meant",
)
.pmd("errorprone", "ConfusingArgumentToVarargsMethod")
.opt_in();

impl Rule for ConfusingArgumentToVarargsMethod {
    fn meta(&self) -> &'static RuleMeta {
        &CONFUSING_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[ARG_LIST]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let args = ast::arguments(node);
        let (Some(argument), Some(call)) = (args.last(), node.parent()) else {
            return;
        };
        let types = ctx.types();
        let ty = types.of(argument);
        let is_null = Types::is_null(argument);
        if !is_null && !matches!(ty, Type::Array(_)) {
            return;
        }
        let Some(found) = types.resolve(&call, false) else {
            return;
        };
        let method = &found.method;
        let is_whole = method.is_varargs && !found.one_by_one && method.params.len() == args.len();
        let Some(Type::Array(element)) = method.params.last().filter(|_| is_whole) else {
            return;
        };
        // Whether it could be one of the elements just as well.
        let is_confusing = if is_null {
            !element.is_primitive()
        } else {
            let is_given = |wanted: &Type| ty.erased() == wanted.erased();
            // For `new Box<>(array)`, what the box holds follows from the array.
            let is_inferred = call.kind() == NEW_EXPR
                && matches!(found.declared_param(args.len() - 1), Some(Type::Array(of)) if matches!(*of, Type::Var(_) | Type::Infer(_)));
            !is_given(element)
                && !is_given(&element.clone().array())
                && !is_inferred
                && types.is_subtype(&ty, element) == Some(true)
        };
        if is_confusing {
            let element = match &**element {
                Type::Infer(_) => Type::object(),
                element => element.erased(),
            };
            out.push(Diagnostic::new(
                &CONFUSING_META,
                argument.text_range(),
                format!(
                    "is this one argument, or all of them? Cast it to `{element}` or `{element}[]`"
                ),
            ));
        }
    }
}
