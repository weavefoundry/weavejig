//! Collections: how to ask whether one is empty, and which one to use.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node};

use super::strings::mirrored;
use crate::types::{Type, Types};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta, ast};

/// `isEmpty()` says what is asked, and some collections have to count their
/// elements to know their size.
pub(crate) struct UseCollectionIsEmpty;

static IS_EMPTY_META: RuleMeta = RuleMeta::new(
    "use-collection-is-empty",
    "ask a collection whether it is empty with `isEmpty()`, not `size()`",
)
.pmd("bestpractices", "UseCollectionIsEmpty")
.fixable()
.opt_in();

/// The value of a decimal, octal or hexadecimal integer literal.
fn integer(expr: &SyntaxNode) -> Option<u64> {
    let token = ast::literal(&ast::unparenthesized(expr))?;
    if token.kind() != INT_LITERAL {
        return None;
    }
    let digits = token.text().to_ascii_lowercase().replace('_', "");
    let digits = digits.trim_end_matches('l');
    match digits.strip_prefix("0x") {
        Some(digits) => u64::from_str_radix(digits, 16).ok(),
        None => digits.parse().ok(),
    }
}

impl Rule for UseCollectionIsEmpty {
    fn meta(&self) -> &'static RuleMeta {
        &IS_EMPTY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[BINARY_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let mut operands = node.children();
        let (Some(left), Some(right)) = (operands.next(), operands.next()) else {
            return;
        };
        let operator = ast::operator(node);
        let (size, operator, number) = match (integer(&left), integer(&right)) {
            (None, Some(number)) => (left, operator.as_str(), number),
            (Some(number), None) => (right, mirrored(&operator), number),
            _ => return,
        };
        let is_empty = match (operator, number) {
            ("==" | "<=", 0) | ("<", 1) => true,
            ("!=" | ">", 0) | (">=", 1) => false,
            _ => return,
        };
        let call = ast::unparenthesized(&size);
        let Some((name, args)) = ast::call(&call) else {
            return;
        };
        let Some(collection) = ast::receiver(&call) else {
            return;
        };
        if name.text() != "size" || !ast::arguments(&args).is_empty() {
            return;
        }
        let types = ctx.types();
        let ty = types.of(&collection);
        if !types.is_a(&ty, "java.util.Collection") && !types.is_a(&ty, "java.util.Map") {
            return;
        }
        let not = if is_empty { "" } else { "!" };
        let diagnostic = Diagnostic::new(
            &IS_EMPTY_META,
            size.text_range(),
            format!("`{not}isEmpty()` says it more plainly than comparing `size()`"),
        );
        // `isEmpty()` may be the method this is in.
        let in_is_empty = node
            .ancestors()
            .any(|outer| outer.kind() == METHOD_DECL && ast::name_text(&outer) == "isEmpty");
        out.push(if in_is_empty {
            diagnostic
        } else {
            let edit = Edit::replace(
                node.text_range(),
                format!("{not}{}.isEmpty()", collection.text()),
            );
            diagnostic.with_fix("use `isEmpty()`", vec![edit])
        });
    }
}

/// An `EnumSet` is a few bits and an `EnumMap` an array, where a `HashSet`
/// or `HashMap` has an object for each element.
pub(crate) struct UseEnumCollections;

static ENUM_COLLECTIONS_META: RuleMeta = RuleMeta::new(
    "use-enum-collections",
    "sets and maps of enum constants should be an `EnumSet` or `EnumMap`",
)
.pmd("bestpractices", "UseEnumCollections")
.opt_in();

/// The type a `new` makes, with the arguments of `<>` as they are inferred.
fn instance_type(types: &Types, new: &SyntaxNode) -> Option<Type> {
    let args = ast::declared_type(new).and_then(|ty| child_node(&ty, TYPE_ARGS))?;
    if args.children().next().is_none() {
        types.diamond(new)
    } else {
        ast::declared_type(new).map(|ty| types.written(&ty))
    }
}

impl Rule for UseEnumCollections {
    fn meta(&self) -> &'static RuleMeta {
        &ENUM_COLLECTIONS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NEW_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(written) = ast::declared_type(node) else {
            return;
        };
        let types = ctx.types();
        let better = match types.written(&written).class_name() {
            Some("java.util.HashSet") => "EnumSet",
            Some("java.util.HashMap") => "EnumMap",
            _ => return,
        };
        let of_enum = instance_type(types, node)
            .and_then(|ty| ty.args().first().cloned())
            .is_some_and(|key| types.is_enum(&key));
        if of_enum {
            out.push(Diagnostic::new(
                &ENUM_COLLECTIONS_META,
                written.text_range(),
                format!("the keys are of an enum, so this could be an `{better}`"),
            ));
        }
    }
}

/// `Iterator` does what `Enumeration` did before Java 1.2, and is what
/// everything else understands.
pub(crate) struct ReplaceEnumerationWithIterator;

static ENUMERATION_META: RuleMeta = RuleMeta::new(
    "replace-enumeration-with-iterator",
    "implement `Iterator` in place of `Enumeration`",
)
.pmd("bestpractices", "ReplaceEnumerationWithIterator")
.opt_in();

impl Rule for ReplaceEnumerationWithIterator {
    fn meta(&self) -> &'static RuleMeta {
        &ENUMERATION_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[IMPLEMENTS_CLAUSE]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for implemented in node.children().filter(|child| ast::is_type(child.kind())) {
            if ctx
                .types()
                .written(&implemented)
                .is_class("java.util.Enumeration")
            {
                out.push(Diagnostic::new(
                    &ENUMERATION_META,
                    implemented.text_range(),
                    "`Iterator` is the newer form of `Enumeration`",
                ));
            }
        }
    }
}
