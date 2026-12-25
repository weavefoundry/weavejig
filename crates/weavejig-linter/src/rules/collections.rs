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

/// `Set<String> names; names.contains(42)` compiles, since `contains`
/// takes any object, and is always false.
pub(crate) struct CollectionTypeMismatch;

static MISMATCH_META: RuleMeta = RuleMeta::new(
    "collection-type-mismatch",
    "a collection should not be asked for something it cannot contain",
)
.pmd("errorprone", "CollectionTypeMismatch")
.opt_in();

/// What the arguments of a method that takes any object are compared to:
/// for each, the collection class, and which of its type arguments.
fn looked_for(name: &str) -> &'static [(&'static str, usize)] {
    const ELEMENT: (&str, usize) = ("java.util.Collection", 0);
    const KEY: (&str, usize) = ("java.util.Map", 0);
    const VALUE: (&str, usize) = ("java.util.Map", 1);
    match name {
        "contains" => &[ELEMENT, VALUE],
        "remove" => &[ELEMENT, KEY],
        "indexOf"
        | "lastIndexOf"
        | "removeAll"
        | "retainAll"
        | "containsAll"
        | "removeFirstOccurrence"
        | "removeLastOccurrence" => &[ELEMENT],
        "containsKey" | "get" | "getOrDefault" => &[KEY],
        "containsValue" => &[VALUE],
        _ => &[],
    }
}

/// Whether nothing can be both an `a` and a `b`, going by which extends
/// which.
fn are_unrelated(types: &Types, a: &Type, b: &Type) -> bool {
    types.is_subtype(a, b) == Some(false) && types.is_subtype(b, a) == Some(false)
}

/// The type of the elements of a collection, or of the keys or values of a
/// map.
fn type_argument(types: &Types, ty: &Type, class: &str, index: usize) -> Option<Type> {
    let found = types.as_super(ty, class)?.args().get(index)?.clone();
    Some(found.upper()).filter(Type::is_known)
}

impl Rule for CollectionTypeMismatch {
    fn meta(&self) -> &'static RuleMeta {
        &MISMATCH_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, args)) = ast::call(node) else {
            return;
        };
        let expected = looked_for(name.text());
        let args = ast::arguments(&args);
        let (Some(argument), Some(receiver)) = (args.first(), ast::receiver(node)) else {
            return;
        };
        if expected.is_empty() {
            return;
        }
        let types = ctx.types();
        let collection = types.of(&receiver);
        let Some(found) = types.resolve(node, false) else {
            return;
        };
        let wanted = expected
            .iter()
            .find_map(|(class, index)| type_argument(types, &collection, class, *index));
        let (Some(mut wanted), Some(param)) = (wanted, found.method.params.first()) else {
            return;
        };
        // Not `List.remove(int)`, which takes an index.
        let mut given = match param {
            param if param.is_class("java.lang.Object") => types.of(argument).boxed(),
            param if param.is_class("java.util.Collection") => {
                let ty = types.of(argument);
                match type_argument(types, &ty, "java.util.Collection", 0) {
                    Some(element) => element,
                    None => return,
                }
            }
            _ => return,
        };
        // `map.remove(key, value)`.
        if let ("remove", [_, value]) = (name.text(), &args[..])
            && !are_unrelated(types, &given, &wanted)
        {
            let Some(of_map) = type_argument(types, &collection, "java.util.Map", 1) else {
                return;
            };
            (given, wanted) = (types.of(value).boxed(), of_map);
        }
        if given.is_known() && are_unrelated(types, &given, &wanted) {
            out.push(Diagnostic::new(
                &MISMATCH_META,
                node.text_range(),
                format!("this looks for a `{given}` where there can only be a `{wanted}`"),
            ));
        }
    }
}
