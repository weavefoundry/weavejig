//! Rules about uses of JDK classes that have better alternatives, or that
//! tie code to more than it needs.

use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange, WalkEvent, child_node, child_token,
    first_token,
};

use super::unused::is_suppressed;
use super::{exceptions, strings};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, scope, usages};

// --- Types, as far as one file knows them -----------------------------------

/// Whether a type, written as `written`, is the class `qualified`: named in
/// full, brought in by an import or by `java.lang`, or a class of the
/// file's own package.
pub(super) fn names_class(root: &SyntaxNode, written: &str, qualified: &str) -> bool {
    if classes::refers_to(root, written, qualified)
        || qualified.rsplit_once('.').is_some_and(|(package, simple)| {
            simple == written && ast::package_name(root) == package
        })
    {
        return true;
    }
    // A nested class written with the class around it: `Sets.SetView`.
    written.split_once('.').is_some_and(|(outer, _)| {
        qualified
            .strip_suffix(written)
            .and_then(|package| package.strip_suffix('.'))
            .is_some_and(|package| names_class(root, outer, &format!("{package}.{outer}")))
    })
}

fn root_of(node: &SyntaxNode) -> SyntaxNode {
    node.ancestors().last().unwrap_or_else(|| node.clone())
}

/// The class, interface, enum or record of this file that `written` names.
fn declared_in_file(root: &SyntaxNode, written: &str) -> Option<SyntaxNode> {
    let simple = classes::simple_name(written);
    ast::names(root).types(simple).first().cloned()
}

/// The types a declaration extends and implements, as written.
pub(super) fn supertypes(declaration: &SyntaxNode) -> Vec<String> {
    declaration
        .children()
        .filter(|child| matches!(child.kind(), EXTENDS_CLAUSE | IMPLEMENTS_CLAUSE))
        .flat_map(|clause| {
            clause
                .children()
                .filter(|ty| ast::is_type(ty.kind()))
                .map(|ty| scope::type_text(&ty))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Whether the type written as `written` is one of `known`, or is declared
/// in this file with one of them among its supertypes.
pub(super) fn is_a(ctx: &Context<'_>, written: &str, known: &[&[&str]]) -> bool {
    fn within(ctx: &Context<'_>, written: &str, known: &[&[&str]], depth: u8) -> bool {
        let simple = classes::simple_name(written);

        if known.iter().any(|names| {
            names
                .iter()
                .any(|name| name.ends_with(simple) && names_class(ctx.root, written, name))
        }) {
            return true;
        }
        depth > 0
            && declared_here(ctx, written).is_some_and(|declaration| {
                supertypes(declaration)
                    .iter()
                    .any(|supertype| within(ctx, supertype, known, depth - 1))
            })
    }
    within(ctx, written, known, 6)
}

/// As [`declared_in_file`], from what the file is already known to declare.
pub(super) fn declared_here<'a>(ctx: &Context<'a>, written: &str) -> Option<&'a SyntaxNode> {
    ctx.type_named(classes::simple_name(written))
}

/// The range of the first token of a node.
fn head(node: &SyntaxNode) -> TextRange {
    first_token(node).map_or(node.text_range(), |token| token.text_range())
}

/// A type node with its array dimensions taken off, and how many there
/// were.
fn element_type(ty: &SyntaxNode) -> (SyntaxNode, usize) {
    let mut current = ty.clone();
    let mut dimensions = 0;
    while current.kind() == ARRAY_TYPE {
        dimensions += ast::tokens(&current)
            .filter(|token| token.kind() == L_BRACK)
            .count();
        match current.children().find(|child| ast::is_type(child.kind())) {
            Some(element) => current = element,
            None => break,
        }
    }
    (current, dimensions)
}

/// The outermost type node `ty` is the element type of: itself, or the
/// array type around it.
fn outermost_type(ty: &SyntaxNode) -> SyntaxNode {
    let mut current = ty.clone();
    while let Some(parent) = current
        .parent()
        .filter(|parent| parent.kind() == ARRAY_TYPE)
    {
        current = parent;
    }
    current
}

// --- LooseCoupling ----------------------------------------------------------

/// The collection and map classes of `java.base`.
const JDK_COLLECTIONS: [&str; 41] = [
    "java.security.AuthProvider",
    "java.security.Provider",
    "java.util.AbstractCollection",
    "java.util.AbstractList",
    "java.util.AbstractMap",
    "java.util.AbstractQueue",
    "java.util.AbstractSequentialList",
    "java.util.AbstractSet",
    "java.util.ArrayDeque",
    "java.util.ArrayList",
    "java.util.EnumMap",
    "java.util.EnumSet",
    "java.util.HashMap",
    "java.util.HashSet",
    "java.util.Hashtable",
    "java.util.IdentityHashMap",
    "java.util.LinkedHashMap",
    "java.util.LinkedHashSet",
    "java.util.LinkedList",
    "java.util.PriorityQueue",
    "java.util.Properties",
    "java.util.Stack",
    "java.util.TreeMap",
    "java.util.TreeSet",
    "java.util.Vector",
    "java.util.WeakHashMap",
    "java.util.concurrent.ArrayBlockingQueue",
    "java.util.concurrent.ConcurrentHashMap",
    "java.util.concurrent.ConcurrentLinkedDeque",
    "java.util.concurrent.ConcurrentLinkedQueue",
    "java.util.concurrent.ConcurrentSkipListMap",
    "java.util.concurrent.ConcurrentSkipListSet",
    "java.util.concurrent.CopyOnWriteArrayList",
    "java.util.concurrent.CopyOnWriteArraySet",
    "java.util.concurrent.DelayQueue",
    "java.util.concurrent.LinkedBlockingDeque",
    "java.util.concurrent.LinkedBlockingQueue",
    "java.util.concurrent.LinkedTransferQueue",
    "java.util.concurrent.PriorityBlockingQueue",
    "java.util.concurrent.SynchronousQueue",
    "java.util.jar.Attributes",
];

/// Guava's collection and map classes.
const GUAVA_COLLECTIONS: [&str; 40] = [
    "com.google.common.collect.ConcurrentHashMultiset",
    "com.google.common.collect.ContiguousSet",
    "com.google.common.collect.EnumBiMap",
    "com.google.common.collect.EnumHashBiMap",
    "com.google.common.collect.EnumMultiset",
    "com.google.common.collect.EvictingQueue",
    "com.google.common.collect.ForwardingBlockingDeque",
    "com.google.common.collect.ForwardingCollection",
    "com.google.common.collect.ForwardingConcurrentMap",
    "com.google.common.collect.ForwardingDeque",
    "com.google.common.collect.ForwardingList",
    "com.google.common.collect.ForwardingMap",
    "com.google.common.collect.ForwardingMultiset",
    "com.google.common.collect.ForwardingNavigableMap",
    "com.google.common.collect.ForwardingNavigableSet",
    "com.google.common.collect.ForwardingQueue",
    "com.google.common.collect.ForwardingSet",
    "com.google.common.collect.ForwardingSortedMap",
    "com.google.common.collect.ForwardingSortedMultiset",
    "com.google.common.collect.ForwardingSortedSet",
    "com.google.common.collect.HashBiMap",
    "com.google.common.collect.HashMultiset",
    "com.google.common.collect.ImmutableBiMap",
    "com.google.common.collect.ImmutableClassToInstanceMap",
    "com.google.common.collect.ImmutableCollection",
    "com.google.common.collect.ImmutableList",
    "com.google.common.collect.ImmutableMap",
    "com.google.common.collect.ImmutableMultiset",
    "com.google.common.collect.ImmutableSet",
    "com.google.common.collect.ImmutableSortedMap",
    "com.google.common.collect.ImmutableSortedMultiset",
    "com.google.common.collect.ImmutableSortedSet",
    "com.google.common.collect.LinkedHashMultiset",
    "com.google.common.collect.MinMaxPriorityQueue",
    "com.google.common.collect.MutableClassToInstanceMap",
    "com.google.common.collect.TreeMultiset",
    "com.google.common.reflect.ImmutableTypeToInstanceMap",
    "com.google.common.reflect.MutableTypeToInstanceMap",
    "com.google.common.util.concurrent.ForwardingBlockingDeque",
    "com.google.common.util.concurrent.ForwardingBlockingQueue",
];

/// The collection classes Guava keeps to itself. PMD knows them, because it
/// runs with Guava on its own class path; they only come up in Guava's own
/// packages.
const GUAVA_INTERNAL_COLLECTIONS: [&str; 46] = [
    "com.google.common.cache.LocalCache",
    "com.google.common.collect.AbstractBiMap",
    "com.google.common.collect.AbstractMapBasedMultiset",
    "com.google.common.collect.AbstractMultiset",
    "com.google.common.collect.AbstractNavigableMap",
    "com.google.common.collect.AbstractSortedMultiset",
    "com.google.common.collect.CartesianList",
    "com.google.common.collect.CompactHashMap",
    "com.google.common.collect.CompactHashSet",
    "com.google.common.collect.CompactLinkedHashMap",
    "com.google.common.collect.CompactLinkedHashSet",
    "com.google.common.collect.DescendingImmutableSortedMultiset",
    "com.google.common.collect.DescendingImmutableSortedSet",
    "com.google.common.collect.DescendingMultiset",
    "com.google.common.collect.EmptyContiguousSet",
    "com.google.common.collect.FilteredMultimapValues",
    "com.google.common.collect.ImmutableAsList",
    "com.google.common.collect.ImmutableEnumMap",
    "com.google.common.collect.ImmutableEnumSet",
    "com.google.common.collect.ImmutableMapEntrySet",
    "com.google.common.collect.ImmutableMapKeySet",
    "com.google.common.collect.ImmutableMapValues",
    "com.google.common.collect.ImmutableSortedAsList",
    "com.google.common.collect.IndexedImmutableSet",
    "com.google.common.collect.JdkBackedImmutableBiMap",
    "com.google.common.collect.JdkBackedImmutableMap",
    "com.google.common.collect.JdkBackedImmutableMultiset",
    "com.google.common.collect.JdkBackedImmutableSet",
    "com.google.common.collect.MapMakerInternalMap",
    "com.google.common.collect.RegularContiguousSet",
    "com.google.common.collect.RegularImmutableAsList",
    "com.google.common.collect.RegularImmutableBiMap",
    "com.google.common.collect.RegularImmutableList",
    "com.google.common.collect.RegularImmutableMap",
    "com.google.common.collect.RegularImmutableMultiset",
    "com.google.common.collect.RegularImmutableSet",
    "com.google.common.collect.RegularImmutableSortedMultiset",
    "com.google.common.collect.RegularImmutableSortedSet",
    "com.google.common.collect.SingletonImmutableBiMap",
    "com.google.common.collect.SingletonImmutableList",
    "com.google.common.collect.SingletonImmutableSet",
    "com.google.common.collect.UnmodifiableSortedMultiset",
    "com.google.common.graph.EdgesConnecting",
    "com.google.common.graph.IncidentEdgeSet",
    "com.google.common.graph.InvalidatableSet",
    "com.google.common.graph.MultiEdgesConnecting",
];

/// Collection classes of the other libraries PMD runs with, jsoup and Gson.
const OTHER_COLLECTIONS: [&str; 5] = [
    "org.jsoup.parser.ParseErrorList",
    "org.jsoup.select.Elements",
    "org.jsoup.select.Nodes",
    "com.google.gson.internal.LinkedTreeMap",
    "com.google.gson.internal.NonNullElementWrapperList",
];

/// Nested collection classes that are public.
const NESTED_COLLECTIONS: [&str; 3] = [
    "java.util.concurrent.ConcurrentHashMap.KeySetView",
    "com.google.common.collect.Sets.SetView",
    "com.google.common.reflect.TypeToken.TypeSet",
];

/// The collection interfaces: a class of this file that implements one is
/// an implementation type too.
const COLLECTION_INTERFACES: [&str; 22] = [
    "java.util.Collection",
    "java.util.List",
    "java.util.Set",
    "java.util.SortedSet",
    "java.util.NavigableSet",
    "java.util.Queue",
    "java.util.Deque",
    "java.util.Map",
    "java.util.SortedMap",
    "java.util.NavigableMap",
    "java.util.SequencedCollection",
    "java.util.SequencedSet",
    "java.util.SequencedMap",
    "java.util.concurrent.BlockingQueue",
    "java.util.concurrent.BlockingDeque",
    "java.util.concurrent.TransferQueue",
    "java.util.concurrent.ConcurrentMap",
    "java.util.concurrent.ConcurrentNavigableMap",
    "com.google.common.collect.Multiset",
    "com.google.common.collect.SortedMultiset",
    "com.google.common.collect.BiMap",
    "com.google.common.collect.ClassToInstanceMap",
];

/// A variable declared as `ArrayList` can only ever hold an `ArrayList`; one
/// declared as `List` can hold whatever list later turns out to be right.
/// Declaring by the interface keeps that choice open, and keeps callers from
/// depending on one implementation.
pub(crate) struct LooseCoupling;

static LOOSE_COUPLING_META: RuleMeta = RuleMeta::new(
    "loose-coupling",
    "variables, parameters and return types should be collection interfaces, not implementations",
)
.pmd("bestpractices", "LooseCoupling")
.opt_in()
.options(&[OptionSpec {
    name: "allowed-types",
    default: OptionDefault::List(&["java.util.Properties"]),
    help: "implementation types that may be used as types, by qualified name",
}]);

/// Whether a type, as written, is a collection class rather than a
/// collection interface.
fn is_collection_class(ctx: &Context<'_>, written: &str) -> bool {
    let root = ctx.root;
    // Few types are named like a collection at all.
    let simple = classes::simple_name(written);
    let libraries: [&[&str]; 5] = [
        &JDK_COLLECTIONS,
        &GUAVA_COLLECTIONS,
        &GUAVA_INTERNAL_COLLECTIONS,
        &OTHER_COLLECTIONS,
        &NESTED_COLLECTIONS,
    ];
    if libraries.iter().any(|names| {
        names
            .iter()
            .any(|name| name.ends_with(simple) && names_class(root, written, name))
    }) {
        return true;
    }
    // A class of this file that is a collection.
    declared_here(ctx, written).is_some_and(|declaration| {
        declaration.kind() == CLASS_DECL
            && supertypes(declaration).iter().any(|supertype| {
                is_a(
                    ctx,
                    supertype,
                    &[
                        &JDK_COLLECTIONS,
                        &GUAVA_COLLECTIONS,
                        &GUAVA_INTERNAL_COLLECTIONS,
                        &OTHER_COLLECTIONS,
                        &NESTED_COLLECTIONS,
                        &COLLECTION_INTERFACES,
                    ],
                )
            })
    })
}

/// Whether a type is the return type or a parameter type of a method that
/// overrides another: there the type is the overridden method's choice.
fn is_in_overriding_signature(ty: &SyntaxNode) -> bool {
    let Some(parent) = ty
        .ancestors()
        .skip(1)
        .find(|ancestor| !ast::is_type(ancestor.kind()) && ancestor.kind() != TYPE_ARGS)
    else {
        return false;
    };
    let method = match parent.kind() {
        METHOD_DECL => Some(parent),
        PARAM => parent
            .parent()
            .filter(|list| list.kind() == PARAM_LIST)
            .and_then(|list| list.parent()),
        _ => None,
    };
    method.is_some_and(|method| {
        method.kind() == METHOD_DECL && ast::has_annotation(&method, "Override")
    })
}

impl Rule for LooseCoupling {
    fn meta(&self) -> &'static RuleMeta {
        &LOOSE_COUPLING_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NAMED_TYPE]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let outer = outermost_type(node);
        // Where an object is made, cast or tested, its class has to be named.
        if outer.parent().is_none_or(|parent| {
            matches!(
                parent.kind(),
                NEW_EXPR
                    | ARRAY_CREATION_EXPR
                    | EXTENDS_CLAUSE
                    | IMPLEMENTS_CLAUSE
                    | PERMITS_CLAUSE
                    | THROWS_CLAUSE
                    | INSTANCEOF_EXPR
                    | METHOD_REF
                    | UNION_TYPE
            )
        }) || node
            .parent()
            .is_some_and(|parent| parent.kind() == CAST_EXPR)
        {
            return;
        }
        let written = scope::type_text(node);
        let root = ctx.root;
        if !is_collection_class(ctx, &written) {
            return;
        }
        // An allowed type, or a class of this file that extends one.
        let allowed = ctx.options.list("allowed-types");
        let is_allowed = |written: &str| {
            allowed
                .iter()
                .any(|allowed| names_class(root, written, allowed))
        };
        let mut subclass_of_allowed = false;
        let mut current = declared_here(ctx, &written);
        for _ in 0..6 {
            let Some(parent) = current.and_then(classes::superclass) else {
                break;
            };
            if is_allowed(&parent) {
                subclass_of_allowed = true;
                break;
            }
            current = declared_here(ctx, &parent);
        }
        if is_allowed(&written) || subclass_of_allowed || is_in_overriding_signature(node) {
            return;
        }
        out.push(Diagnostic::new(
            &LOOSE_COUPLING_META,
            head(node),
            format!(
                "`{}` is an implementation type; declare the interface it implements instead",
                classes::simple_name(&written)
            ),
        ));
    }
}

// --- UseVarargs -------------------------------------------------------------

/// A method whose last parameter is an array makes every caller build the
/// array. Declared as `T...`, the same method takes the array or the
/// elements, and nothing else about it changes.
pub(crate) struct UseVarargs;

static USE_VARARGS_META: RuleMeta = RuleMeta::new(
    "use-varargs",
    "a last parameter that is an array should be declared as varargs",
)
.pmd("bestpractices", "UseVarargs")
.opt_in();

impl Rule for UseVarargs {
    fn meta(&self) -> &'static RuleMeta {
        &USE_VARARGS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL, CONSTRUCTOR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::has_annotation(node, "Override") {
            return;
        }
        let params = ast::params(node);
        let Some(last) = params.last() else {
            return;
        };
        if ast::tokens(last).any(|token| token.kind() == ELLIPSIS) {
            return;
        }
        let Some(ty) = ast::declared_type(last) else {
            return;
        };
        let (element, type_dimensions) = element_type(&ty);
        let dimensions = type_dimensions
            + ast::tokens(last)
                .filter(|token| token.kind() == L_BRACK)
                .count();
        if dimensions == 0 {
            return;
        }
        let element = scope::type_text(&element);
        // Bytes come as arrays; so do the arguments of `main`.
        if matches!(element.as_str(), "byte" | "Byte" | "java.lang.Byte") {
            return;
        }
        if node.kind() == METHOD_DECL
            && ast::name_text(node) == "main"
            && params.len() == 1
            && dimensions == 1
            && matches!(element.as_str(), "String" | "java.lang.String")
            && ast::has_modifier(node, STATIC_KW)
        {
            return;
        }
        out.push(Diagnostic::new(
            &USE_VARARGS_META,
            last.text_range(),
            format!(
                "the last parameter `{}` is an array; declare it as varargs",
                ast::name_text(last)
            ),
        ));
    }
}

// --- UseConcurrentHashMap ---------------------------------------------------

/// A `Map` shared between threads needs a map made for that. This rule
/// reports each `Map` variable that is given another kind of map, as a
/// prompt to check whether it is shared.
pub(crate) struct UseConcurrentHashMap;

static USE_CONCURRENT_HASH_MAP_META: RuleMeta = RuleMeta::new(
    "use-concurrent-hash-map",
    "a `Map` that threads share should be a `ConcurrentHashMap`",
)
.pmd("multithreading", "UseConcurrentHashMap")
.opt_in();

impl Rule for UseConcurrentHashMap {
    fn meta(&self) -> &'static RuleMeta {
        &USE_CONCURRENT_HASH_MAP_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FIELD_DECL, LOCAL_VAR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(ty) = ast::declared_type(node).filter(|ty| ty.kind() == NAMED_TYPE) else {
            return;
        };
        let root = root_of(node);
        if !names_class(&root, &scope::type_text(&ty), "java.util.Map") {
            return;
        }
        for declarator in node
            .children()
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
        {
            let Some(created) = declarator
                .children()
                .last()
                .filter(|init| init.kind() == NEW_EXPR)
                .and_then(|init| classes::instantiated(&init))
            else {
                continue;
            };
            let class = scope::type_text(&created);
            if names_class(&root, &class, "java.util.concurrent.ConcurrentHashMap") {
                continue;
            }
            out.push(Diagnostic::new(
                &USE_CONCURRENT_HASH_MAP_META,
                ast::name(&declarator).map_or(head(&declarator), |name| name.text_range()),
                format!(
                    "`{}` is a `{}`; if threads share it, use a `ConcurrentHashMap`",
                    ast::name_text(&declarator),
                    classes::simple_name(&class)
                ),
            ));
            break;
        }
    }
}

// --- ReplaceJavaUtilDate and ReplaceJavaUtilCalendar ------------------------

const DATES: [&str; 4] = [
    "java.util.Date",
    "java.sql.Date",
    "java.sql.Time",
    "java.sql.Timestamp",
];

const CALENDARS: [&str; 2] = ["java.util.Calendar", "java.util.GregorianCalendar"];

/// Reports the variables declared as one of `known`, and the objects made
/// of them.
fn check_legacy_type(
    node: &SyntaxNode,
    ctx: &Context<'_>,
    known: &[&str],
    meta: &'static RuleMeta,
    advice: &str,
    out: &mut Vec<Diagnostic>,
) {
    let ty = match node.kind() {
        FIELD_DECL | LOCAL_VAR_DECL | PARAM | RESOURCE | TYPE_PATTERN => {
            ast::declared_type(node).filter(|ty| ty.kind() == NAMED_TYPE)
        }
        NEW_EXPR => classes::instantiated(node),
        _ => None,
    };
    let Some(ty) = ty else {
        return;
    };
    let written = scope::type_text(&ty);
    if is_a(ctx, &written, &[known]) {
        out.push(Diagnostic::new(
            meta,
            head(&ty),
            format!("`{}` {advice}", classes::simple_name(&written)),
        ));
    }
}

/// `java.util.Date` can be changed after it is made, counts years from 1900
/// and months from zero, and holds an instant while reading like a date.
/// The classes of `java.time` each say which of those things they are.
pub(crate) struct ReplaceJavaUtilDate;

static REPLACE_DATE_META: RuleMeta = RuleMeta::new(
    "replace-java-util-date",
    "`java.util.Date` should give way to the classes of `java.time`",
)
.pmd("errorprone", "ReplaceJavaUtilDate")
.opt_in();

impl Rule for ReplaceJavaUtilDate {
    fn meta(&self) -> &'static RuleMeta {
        &REPLACE_DATE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        check_legacy_type(
            node,
            ctx,
            &DATES,
            &REPLACE_DATE_META,
            "is the old date class; use `Instant`, `LocalDate` or `LocalDateTime` from `java.time`",
            out,
        );
    }
}

/// `java.util.Calendar` is mutable, not safe to share between threads, and
/// counts months from zero. `java.time` replaces it.
pub(crate) struct ReplaceJavaUtilCalendar;

static REPLACE_CALENDAR_META: RuleMeta = RuleMeta::new(
    "replace-java-util-calendar",
    "`java.util.Calendar` should give way to the classes of `java.time`",
)
.pmd("errorprone", "ReplaceJavaUtilCalendar")
.opt_in();

impl Rule for ReplaceJavaUtilCalendar {
    fn meta(&self) -> &'static RuleMeta {
        &REPLACE_CALENDAR_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        check_legacy_type(
            node,
            ctx,
            &CALENDARS,
            &REPLACE_CALENDAR_META,
            "is the old calendar class; use `LocalDate`, `LocalDateTime` or `ZonedDateTime` from `java.time`",
            out,
        );
    }
}

// --- UseShortArrayInitializer -----------------------------------------------

/// `int[] x = new int[] {1, 2}` names the type twice. Where an array
/// variable is declared, `{1, 2}` alone is enough.
pub(crate) struct UseShortArrayInitializer;

static USE_SHORT_ARRAY_INITIALIZER_META: RuleMeta = RuleMeta::new(
    "use-short-array-initializer",
    "an array variable should be initialized with `{…}`, without `new T[]`",
)
.pmd("codestyle", "UseShortArrayInitializer")
.opt_in();

impl Rule for UseShortArrayInitializer {
    fn meta(&self) -> &'static RuleMeta {
        &USE_SHORT_ARRAY_INITIALIZER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[VARIABLE_DECLARATOR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if child_token(node, EQ).is_none() {
            return;
        }
        let Some(declaration) = node
            .parent()
            .filter(|parent| matches!(parent.kind(), FIELD_DECL | LOCAL_VAR_DECL))
        else {
            return;
        };
        // The variable has to be declared as an array: `var` and `Object`
        // need the type named.
        let declared = ast::declared_type(&declaration);
        let is_array = declared.as_ref().is_some_and(|ty| ty.kind() == ARRAY_TYPE)
            || ast::tokens(node).any(|token| token.kind() == L_BRACK);
        // An array of a generic type cannot be made by braces alone, unless
        // its type arguments are all `?`: `Class<?>[] types = {...}` is
        // fine.
        let is_generic = declared.as_ref().is_some_and(|ty| {
            child_node(&element_type(ty).0, TYPE_ARGS).is_some_and(|arguments| {
                arguments
                    .children()
                    .any(|argument| ast::compact(&argument) != "?")
            })
        });
        if !is_array || is_generic {
            return;
        }
        let Some(init) = node
            .children()
            .last()
            .map(|init| ast::unparenthesized(&init))
        else {
            return;
        };
        if init.kind() == ARRAY_CREATION_EXPR && child_node(&init, ARRAY_INIT).is_some() {
            out.push(Diagnostic::new(
                &USE_SHORT_ARRAY_INITIALIZER_META,
                head(&init),
                format!(
                    "`{}` can be initialized with the braces alone, without `new`",
                    ast::name_text(node)
                ),
            ));
        }
    }
}

// --- UseProperClassLoader ---------------------------------------------------

/// In an application server, the class loader that loaded a class is often
/// not the one that can see the application's resources. The thread's
/// context class loader is.
pub(crate) struct UseProperClassLoader;

static USE_PROPER_CLASS_LOADER_META: RuleMeta = RuleMeta::new(
    "use-proper-class-loader",
    "use the thread's context class loader, not a class's own",
)
.pmd("errorprone", "UseProperClassLoader")
.opt_in();

impl Rule for UseProperClassLoader {
    fn meta(&self) -> &'static RuleMeta {
        &USE_PROPER_CLASS_LOADER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, arguments)) = ast::call(node) else {
            return;
        };
        if name.text() != "getClassLoader" || !ast::arguments(&arguments).is_empty() {
            return;
        }
        let Some(receiver) = ast::receiver(node) else {
            return;
        };
        // Only what this file shows to be a `Class`: other things have a
        // `getClassLoader` of their own.
        let is_class = match receiver.kind() {
            CLASS_LITERAL => true,
            METHOD_CALL => ast::call(&receiver).is_some_and(|(called, arguments)| {
                called.text() == "getClass" && ast::arguments(&arguments).is_empty()
            }),
            _ => scope::evident_type(&receiver)
                .or_else(|| var_type(&receiver))
                .is_some_and(|ty| names_class(&root_of(node), &ty, "java.lang.Class")),
        };
        if !is_class {
            return;
        }
        out.push(Diagnostic::new(
            &USE_PROPER_CLASS_LOADER_META,
            name.text_range(),
            "`getClassLoader()` may not see what the application can; use `Thread.currentThread().getContextClassLoader()`",
        ));
    }
}

// --- SystemPrintln ----------------------------------------------------------

/// `System.out.println` is how debugging output gets left in production
/// code. A logger can be turned down or off, and says where a message came
/// from.
pub(crate) struct SystemPrintln;

static SYSTEM_PRINTLN_META: RuleMeta = RuleMeta::new(
    "system-println",
    "use a logger, not `System.out` or `System.err`",
)
.pmd("bestpractices", "SystemPrintln")
.opt_in();

impl Rule for SystemPrintln {
    fn meta(&self) -> &'static RuleMeta {
        &SYSTEM_PRINTLN_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, _)) = ast::call(node) else {
            return;
        };
        if !matches!(name.text(), "println" | "print" | "printf") {
            return;
        }
        let Some(receiver) = ast::receiver(node) else {
            return;
        };
        let stream = ast::compact(&receiver);
        if matches!(
            stream.as_str(),
            "System.out" | "System.err" | "java.lang.System.out" | "java.lang.System.err"
        ) {
            out.push(Diagnostic::new(
                &SYSTEM_PRINTLN_META,
                head(node),
                format!(
                    "`{stream}.{}` writes to the console; use a logger",
                    name.text()
                ),
            ));
        }
    }
}

// --- ArrayIsStoredDirectly and MethodReturnsInternalArray -------------------

/// Whether a variable is declared as an array.
fn is_array_variable(declared: &scope::Declared) -> bool {
    declared
        .ty
        .as_ref()
        .is_some_and(|ty| ty.kind() == ARRAY_TYPE)
        || ast::tokens(&declared.node).any(|token| matches!(token.kind(), L_BRACK | ELLIPSIS))
}

/// The method or constructor a node is in, looking out through lambdas but
/// not through classes.
fn enclosing_method(node: &SyntaxNode) -> Option<SyntaxNode> {
    node.ancestors()
        .skip(1)
        .find(|ancestor| matches!(ancestor.kind(), METHOD_DECL | CONSTRUCTOR_DECL | CLASS_BODY))
        .filter(|found| found.kind() != CLASS_BODY)
}

/// The field of the class around that an expression names: `f`, `this.f`
/// or `Outer.f`.
fn field_named(expr: &SyntaxNode) -> Option<scope::Declared> {
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        NAME_EXPR => {
            let name = ast::name(&expr)?;
            scope::resolve(&expr, name.text()).filter(|declared| declared.is_field)
        }
        FIELD_ACCESS => {
            let receiver = ast::receiver(&expr)?;
            let name = ast::tokens(&expr)
                .filter(|token| token.kind() == IDENT)
                .last()?;
            let owner = ast::enclosing_type(&expr)?;
            let own = match receiver.kind() {
                THIS_EXPR => receiver.children().next().is_none(),
                NAME_EXPR => ast::name_text(&receiver) == ast::name_text(&owner),
                _ => false,
            };
            own.then(|| scope::field(&owner, name.text())).flatten()
        }
        _ => None,
    }
}

/// An array a caller passes in is still the caller's: stored as it is, the
/// object's state can be changed from outside, behind its back. Store a
/// copy.
pub(crate) struct ArrayIsStoredDirectly;

static ARRAY_IS_STORED_DIRECTLY_META: RuleMeta = RuleMeta::new(
    "array-is-stored-directly",
    "an array parameter should be copied before it is stored in a field",
)
.pmd("bestpractices", "ArrayIsStoredDirectly")
.opt_in();

impl Rule for ArrayIsStoredDirectly {
    fn meta(&self) -> &'static RuleMeta {
        &ARRAY_IS_STORED_DIRECTLY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[ASSIGN_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::operator(node) != "=" {
            return;
        }
        let mut sides = node.children();
        let (Some(target), Some(value)) = (sides.next(), sides.next()) else {
            return;
        };
        let value = ast::unparenthesized(&value);
        if value.kind() != NAME_EXPR {
            return;
        }
        let Some(method) = enclosing_method(node) else {
            return;
        };
        let is_private = ast::has_modifier(&method, PRIVATE_KW)
            || (method.kind() == CONSTRUCTOR_DECL
                && ast::owner(&method).is_some_and(|owner| owner.kind() == ENUM_DECL));
        if is_private {
            return;
        }
        let name = ast::name_text(&value);
        let Some(parameter) = scope::resolve(&value, &name)
            .filter(|declared| declared.node.kind() == PARAM && is_array_variable(declared))
            .filter(|declared| ast::params(&method).contains(&declared.node))
        else {
            return;
        };
        let Some(field) = field_named(&target) else {
            return;
        };
        let is_static = field
            .node
            .parent()
            .is_some_and(|declaration| ast::has_modifier(&declaration, STATIC_KW));
        if is_static {
            return;
        }
        out.push(Diagnostic::new(
            &ARRAY_IS_STORED_DIRECTLY_META,
            node.text_range(),
            format!(
                "the array `{}` is stored as the caller passed it; store a copy",
                ast::name_text(&parameter.node)
            ),
        ));
    }
}

/// The type of a variable declared with `var`, where its initializer says
/// it: a cast or a `new`.
pub(super) fn var_type(expr: &SyntaxNode) -> Option<String> {
    let expr = ast::unparenthesized(expr);
    if expr.kind() != NAME_EXPR {
        return None;
    }
    let declared = scope::resolve(&expr, &ast::name_text(&expr))?;
    if declared.node.kind() != VARIABLE_DECLARATOR
        || declared
            .ty
            .as_ref()
            .is_none_or(|ty| ast::compact(ty) != "var")
    {
        return None;
    }
    let init = ast::unparenthesized(&declared.node.children().last()?);
    match init.kind() {
        CAST_EXPR | NEW_EXPR => Some(scope::type_text(&ast::declared_type(&init)?)),
        _ => None,
    }
}

/// A method that returns the array a field holds hands the caller the
/// object's own state to change. Return a copy.
pub(crate) struct MethodReturnsInternalArray;

static METHOD_RETURNS_INTERNAL_ARRAY_META: RuleMeta = RuleMeta::new(
    "method-returns-internal-array",
    "a method should return a copy of an array field, not the array",
)
.pmd("bestpractices", "MethodReturnsInternalArray")
.opt_in();

/// Whether a field is a constant array with nothing in it, which nobody can
/// change: `static final`, and given an empty array where it is declared.
fn is_empty_array(field: &scope::Declared) -> bool {
    let constant = field.node.parent().is_some_and(|decl| {
        ast::has_modifier(&decl, STATIC_KW) && ast::has_modifier(&decl, FINAL_KW)
    });
    if !constant || child_token(&field.node, EQ).is_none() {
        return false;
    }
    let Some(init) = field.node.children().last() else {
        return false;
    };
    match init.kind() {
        ARRAY_INIT => init.children().next().is_none(),
        ARRAY_CREATION_EXPR => match child_node(&init, ARRAY_INIT) {
            Some(elements) => elements.children().next().is_none(),
            None => child_node(&init, DIM_EXPR)
                .and_then(|dimension| dimension.children().next())
                .is_some_and(|length| {
                    ast::is_literal(&length, INT_LITERAL) && ast::compact(&length) == "0"
                }),
        },
        _ => false,
    }
}

/// The number of array dimensions a variable is declared with.
fn dimensions(declared: &scope::Declared) -> usize {
    declared.ty.as_ref().map_or(0, |ty| element_type(ty).1)
        + ast::tokens(&declared.node)
            .filter(|token| matches!(token.kind(), L_BRACK | ELLIPSIS))
            .count()
}

/// The field a name refers to when it is not declared where it is used: a
/// field of a superclass that this file declares.
fn inherited_field(expr: &SyntaxNode) -> Option<scope::Declared> {
    let name = ast::name(expr)?;
    if scope::resolve(expr, name.text()).is_some() {
        return None;
    }
    let root = root_of(expr);
    let mut class = ast::enclosing_type(expr)?;
    for _ in 0..6 {
        let parent = classes::superclass(&class)?;
        class = declared_in_file(&root, &parent)?;
        if let Some(field) = scope::field(&class, name.text()) {
            return Some(field);
        }
    }
    None
}

/// The array field of this class that a returned expression is, or is
/// part of: the field itself, an array inside it, a local variable that
/// was given either, an arm of a conditional, or `toArray` given it to
/// fill.
fn internal_array(expr: &SyntaxNode, depth: u8) -> Option<scope::Declared> {
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        CONDITIONAL_EXPR => {
            return expr
                .children()
                .skip(1)
                .find_map(|arm| internal_array(&arm, depth));
        }
        CAST_EXPR => return internal_array(&expr.children().last()?, depth),
        // An array held in an array field.
        ARRAY_ACCESS => {
            let mut array = expr.clone();
            let mut indexes = 0;
            while array.kind() == ARRAY_ACCESS {
                indexes += 1;
                array = ast::unparenthesized(&array.children().next()?);
            }
            return field_named(&array)
                .or_else(|| inherited_field(&array))
                .filter(|field| dimensions(field) > indexes);
        }
        METHOD_CALL => {
            let (name, arguments) = ast::call(&expr)?;
            let arguments = ast::arguments(&arguments);
            return (name.text() == "toArray" && arguments.len() == 1)
                .then(|| internal_array(&arguments[0], 0))
                .flatten();
        }
        _ => {}
    }
    if let Some(field) = field_named(&expr).or_else(|| inherited_field(&expr)) {
        return (is_array_variable(&field) && !is_empty_array(&field)).then_some(field);
    }
    if expr.kind() != NAME_EXPR || depth == 0 {
        return None;
    }
    // A local variable that was given the field.
    let local = scope::resolve(&expr, &ast::name_text(&expr))?;
    if local.node.kind() != VARIABLE_DECLARATOR {
        return None;
    }
    let initial = child_token(&local.node, EQ).and_then(|_| local.node.children().last());
    let assigned = enclosing_method(&expr)
        .map(|method| {
            crate::usages::uses(&method, &local.node)
                .into_iter()
                .filter(|usage| crate::usages::access(usage) == crate::usages::Access::Write)
                .filter_map(|usage| {
                    usage
                        .parent()
                        .and_then(|assignment| assignment.children().nth(1))
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    initial
        .into_iter()
        .chain(assigned)
        .find_map(|value| internal_array(&value, depth - 1))
}

impl Rule for MethodReturnsInternalArray {
    fn meta(&self) -> &'static RuleMeta {
        &METHOD_RETURNS_INTERNAL_ARRAY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[RETURN_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(value) = node.children().next() else {
            return;
        };
        let Some(method) = enclosing_method(node).filter(|method| method.kind() == METHOD_DECL)
        else {
            return;
        };
        if ast::has_modifier(&method, PRIVATE_KW)
            || !ast::declared_type(&method).is_some_and(|ty| ty.kind() == ARRAY_TYPE)
        {
            return;
        }
        // A `return` inside a lambda returns from the lambda.
        if node
            .ancestors()
            .take_while(|ancestor| *ancestor != method)
            .any(|ancestor| ancestor.kind() == LAMBDA_EXPR)
        {
            return;
        }
        if let Some(field) = internal_array(&value, 1) {
            out.push(Diagnostic::new(
                &METHOD_RETURNS_INTERNAL_ARRAY_META,
                node.text_range(),
                format!(
                    "this returns the array of the field `{}` itself; return a copy",
                    ast::name_text(&field.node)
                ),
            ));
        }
    }
}

// --- Small rules about single calls and types --------------------------------

/// The name a method call invokes, with its receiver as compact text and its
/// arguments.
fn call_parts(node: &SyntaxNode) -> Option<(String, Option<String>, Vec<SyntaxNode>)> {
    let (name, args) = ast::call(node)?;
    let receiver = ast::receiver(node).map(|receiver| ast::compact(&receiver));
    Some((name.text().to_string(), receiver, ast::arguments(&args)))
}

/// The arguments of a `new` expression.
fn new_arguments(node: &SyntaxNode) -> Vec<SyntaxNode> {
    child_node(node, ARG_LIST).map_or_else(Vec::new, |args| ast::arguments(&args))
}

/// Whether a `new` expression instantiates one of `known`, and which.
fn instantiates<'a>(node: &SyntaxNode, known: &[&'a str]) -> Option<&'a str> {
    let ty = classes::instantiated(node)?;
    let written = scope::type_text(&ty);
    let root = root_of(node);
    known
        .iter()
        .find(|name| names_class(&root, &written, name))
        .copied()
}

/// Reports every use of a type, written anywhere, that names one of `known`;
/// with `once`, a declaration and the `new` that initializes it count as
/// one use.
fn check_type_use(
    node: &SyntaxNode,
    known: &[&str],
    once: bool,
    meta: &'static RuleMeta,
    message: &str,
    out: &mut Vec<Diagnostic>,
) {
    if node.kind() != NAMED_TYPE {
        return;
    }
    let root = root_of(node);
    let named = |ty: &SyntaxNode| {
        let written = scope::type_text(ty);
        known.iter().any(|name| names_class(&root, &written, name))
    };
    let declared_too = once
        && node
            .parent()
            .filter(|new| new.kind() == NEW_EXPR)
            .and_then(|new| new.parent())
            .filter(|declarator| declarator.kind() == VARIABLE_DECLARATOR)
            .and_then(|declarator| declarator.parent())
            .and_then(|decl| ast::declared_type(&decl))
            .is_some_and(|ty| named(&ty));
    if !declared_too && named(node) {
        out.push(Diagnostic::new(meta, head(node), message.to_string()));
    }
}

/// `java.lang.ThreadGroup` has methods that are not thread safe.
pub(crate) struct AvoidThreadGroup;

static AVOID_THREAD_GROUP_META: RuleMeta = RuleMeta::new(
    "avoid-thread-group",
    "avoid `java.lang.ThreadGroup`, which is not thread safe",
)
.pmd("multithreading", "AvoidThreadGroup")
.opt_in();

impl Rule for AvoidThreadGroup {
    fn meta(&self) -> &'static RuleMeta {
        &AVOID_THREAD_GROUP_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        const MESSAGE: &str = "avoid `ThreadGroup`; it is not thread safe";
        if let Some((name, _, args)) = call_parts(node)
            && name == "getThreadGroup"
            && args.is_empty()
        {
            out.push(Diagnostic::new(
                &AVOID_THREAD_GROUP_META,
                head(node),
                MESSAGE,
            ));
        } else if node.kind() == NEW_EXPR
            && instantiates(node, &["java.lang.ThreadGroup"]).is_some()
        {
            out.push(Diagnostic::new(
                &AVOID_THREAD_GROUP_META,
                head(node),
                MESSAGE,
            ));
        }
    }
}

/// `System.gc()` and its kin: a program should behave the same whether or
/// not explicit collection is turned off, and the collector knows better
/// when to run.
pub(crate) struct DoNotCallGarbageCollectionExplicitly;

static DO_NOT_CALL_GC_META: RuleMeta = RuleMeta::new(
    "do-not-call-garbage-collection-explicitly",
    "do not trigger a garbage collection explicitly",
)
.pmd("errorprone", "DoNotCallGarbageCollectionExplicitly")
.opt_in();

impl Rule for DoNotCallGarbageCollectionExplicitly {
    fn meta(&self) -> &'static RuleMeta {
        &DO_NOT_CALL_GC_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, Some(receiver), args)) = call_parts(node) else {
            return;
        };
        if !args.is_empty() || !matches!(name.as_str(), "gc" | "runFinalization") {
            return;
        }
        let runtime = matches!(
            receiver.as_str(),
            "Runtime.getRuntime()" | "java.lang.Runtime.getRuntime()"
        ) || ast::receiver(node)
            .and_then(|receiver| {
                (receiver.kind() == NAME_EXPR)
                    .then(|| scope::resolve(&receiver, &ast::name_text(&receiver)))
                    .flatten()
            })
            .and_then(|declared| declared.ty)
            .is_some_and(|ty| classes::is_type(&ty, "java.lang.Runtime"));
        if runtime || matches!(receiver.as_str(), "System" | "java.lang.System") {
            out.push(Diagnostic::new(
                &DO_NOT_CALL_GC_META,
                head(node),
                "do not trigger a garbage collection explicitly",
            ));
        }
    }
}

/// `toArray(new T[size])` makes the JVM zero an array that is about to be
/// filled; given `new T[0]`, it allocates the right size itself.
pub(crate) struct OptimizableToArrayCall;

static OPTIMIZABLE_TO_ARRAY_META: RuleMeta = RuleMeta::new(
    "optimizable-to-array-call",
    "pass `toArray` an array of size zero",
)
.pmd("performance", "OptimizableToArrayCall")
.opt_in();

impl Rule for OptimizableToArrayCall {
    fn meta(&self) -> &'static RuleMeta {
        &OPTIMIZABLE_TO_ARRAY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, Some(_), args)) = call_parts(node) else {
            return;
        };
        let [arg] = args.as_slice() else {
            return;
        };
        let arg = ast::unparenthesized(arg);
        if name != "toArray" || arg.kind() != ARRAY_CREATION_EXPR {
            return;
        }
        let Some(size) = child_node(&arg, DIM_EXPR).and_then(|dim| dim.children().next()) else {
            return;
        };
        let size = ast::unparenthesized(&size);
        // A size another method works out may not be the collection's.
        let other_call = call_parts(&size).is_some_and(|(name, _, _)| name != "size");
        if !other_call && !ast::literal(&size).is_some_and(|token| token.text() == "0") {
            out.push(Diagnostic::new(
                &OPTIMIZABLE_TO_ARRAY_META,
                head(node),
                "pass `toArray` an array of size zero",
            ));
        }
    }
}

/// `(String[]) list.toArray()` always fails: `toArray()` makes an
/// `Object[]`.
pub(crate) struct ClassCastExceptionWithToArray;

static CLASS_CAST_TO_ARRAY_META: RuleMeta = RuleMeta::new(
    "class-cast-exception-with-to-array",
    "casting the result of `toArray()` throws a `ClassCastException`",
)
.pmd("errorprone", "ClassCastExceptionWithToArray")
.opt_in();

impl Rule for ClassCastExceptionWithToArray {
    fn meta(&self) -> &'static RuleMeta {
        &CLASS_CAST_TO_ARRAY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CAST_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(ty) = ast::declared_type(node).filter(|ty| ty.kind() == ARRAY_TYPE) else {
            return;
        };
        if matches!(
            scope::type_text(&ty).as_str(),
            "Object[]" | "java.lang.Object[]"
        ) {
            return;
        }
        let Some(operand) = node
            .children()
            .last()
            .map(|operand| ast::unparenthesized(&operand))
        else {
            return;
        };
        if let Some((name, Some(_), args)) = call_parts(&operand)
            && name == "toArray"
            && args.is_empty()
        {
            out.push(Diagnostic::new(
                &CLASS_CAST_TO_ARRAY_META,
                head(node),
                "`toArray()` returns an `Object[]`; pass it an array of the type wanted",
            ));
        }
    }
}

/// `new Foo().getClass()` makes an object only to ask its class; `Foo.class`
/// says the same.
pub(crate) struct InstantiationToGetClass;

static INSTANTIATION_TO_GET_CLASS_META: RuleMeta = RuleMeta::new(
    "instantiation-to-get-class",
    "use `.class`, not an instance made to call `getClass()`",
)
.pmd("errorprone", "InstantiationToGetClass")
.opt_in();

impl Rule for InstantiationToGetClass {
    fn meta(&self) -> &'static RuleMeta {
        &INSTANTIATION_TO_GET_CLASS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, Some(_), args)) = call_parts(node) else {
            return;
        };
        if name == "getClass"
            && args.is_empty()
            && ast::receiver(node)
                .is_some_and(|receiver| ast::unparenthesized(&receiver).kind() == NEW_EXPR)
        {
            out.push(Diagnostic::new(
                &INSTANTIATION_TO_GET_CLASS_META,
                head(node),
                "use `.class`, not an instance made to call `getClass()`",
            ));
        }
    }
}

/// `setAccessible` reaches past the access rules a class was written with.
pub(crate) struct AvoidAccessibilityAlteration;

static AVOID_ACCESSIBILITY_ALTERATION_META: RuleMeta = RuleMeta::new(
    "avoid-accessibility-alteration",
    "do not change the accessibility of members with `setAccessible`",
)
.pmd("errorprone", "AvoidAccessibilityAlteration")
.opt_in();

/// Whether a node is in an anonymous `PrivilegedAction`.
fn is_privileged(node: &SyntaxNode) -> bool {
    node.ancestors().any(|ancestor| {
        ancestor.kind() == NEW_EXPR
            && child_node(&ancestor, CLASS_BODY).is_some()
            && classes::instantiated(&ancestor).is_some_and(|ty| {
                classes::simple_name(&scope::type_text(&ty)) == "PrivilegedAction"
            })
    })
}

impl Rule for AvoidAccessibilityAlteration {
    fn meta(&self) -> &'static RuleMeta {
        &AVOID_ACCESSIBILITY_ALTERATION_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, Some(receiver), args)) = call_parts(node) else {
            return;
        };
        if name != "setAccessible"
            || args
                .last()
                .is_some_and(|flag| ast::is_literal(flag, FALSE_KW))
            || is_privileged(node)
        {
            return;
        }
        // `AccessibleObject.setAccessible(array, flag)`, or `setAccessible`
        // on a member; other methods of that name are someone else's.
        let reflective = |written: &str| {
            matches!(
                classes::simple_name(written),
                "AccessibleObject" | "Field" | "Method" | "Constructor" | "Executable"
            )
        };
        let member = match ast::receiver(node).map(|receiver| ast::unparenthesized(&receiver)) {
            Some(receiver) if receiver.kind() == NAME_EXPR => {
                match scope::resolve(&receiver, &ast::name_text(&receiver)) {
                    // A variable: its declared type says, and one with
                    // none, a lambda's parameter, is not known to be.
                    Some(declared) => declared.ty.is_some_and(|ty| {
                        let written = scope::type_text(&ty);
                        written == "var"
                            || reflective(&written)
                            || scope::bound_of(&receiver, &written)
                                .is_some_and(|bound| reflective(&bound))
                    }),
                    // A class: only `AccessibleObject` has a static
                    // `setAccessible`.
                    None => ast::name_text(&receiver) == "AccessibleObject",
                }
            }
            _ => true,
        };
        let shape = if classes::simple_name(&receiver) == "AccessibleObject" {
            args.len() == 2
        } else {
            args.len() == 1
        };
        if member && shape {
            out.push(Diagnostic::new(
                &AVOID_ACCESSIBILITY_ALTERATION_META,
                head(node),
                "do not change the accessibility of members with `setAccessible`",
            ));
        }
    }
}

/// `FileInputStream` and its kin have finalizers, which hold up garbage
/// collection; `Files.newInputStream` and the rest do not.
pub(crate) struct AvoidFileStream;

static AVOID_FILE_STREAM_META: RuleMeta = RuleMeta::new(
    "avoid-file-stream",
    "use `Files.newInputStream` and its kin, not the `java.io` file streams",
)
.pmd("performance", "AvoidFileStream")
.opt_in();

impl Rule for AvoidFileStream {
    fn meta(&self) -> &'static RuleMeta {
        &AVOID_FILE_STREAM_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NEW_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let known = [
            "java.io.FileInputStream",
            "java.io.FileOutputStream",
            "java.io.FileReader",
            "java.io.FileWriter",
        ];
        if let Some(class) = instantiates(node, &known) {
            out.push(Diagnostic::new(
                &AVOID_FILE_STREAM_META,
                head(node),
                format!(
                    "`{}` has a finalizer; use the `java.nio.file.Files` factories",
                    classes::simple_name(class)
                ),
            ));
        }
    }
}

/// `Vector` and `Stack` synchronize every call; `ArrayList` and `ArrayDeque`
/// do not need to.
pub(crate) struct ReplaceJavaUtilVector;

static REPLACE_VECTOR_META: RuleMeta = RuleMeta::new(
    "replace-java-util-vector",
    "use `ArrayList` or `ArrayDeque`, not `Vector` or `Stack`",
)
.pmd("bestpractices", "ReplaceJavaUtilVector")
.opt_in();

impl Rule for ReplaceJavaUtilVector {
    fn meta(&self) -> &'static RuleMeta {
        &REPLACE_VECTOR_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NAMED_TYPE]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        check_type_use(
            node,
            &["java.util.Vector", "java.util.Stack"],
            true,
            &REPLACE_VECTOR_META,
            "use `ArrayList` or `ArrayDeque`, not `Vector` or `Stack`",
            out,
        );
    }
}

/// `Hashtable` synchronizes every call; a `HashMap`, or a
/// `ConcurrentHashMap` where threads share it, does better.
pub(crate) struct ReplaceHashtableWithMap;

static REPLACE_HASHTABLE_META: RuleMeta =
    RuleMeta::new("replace-hashtable-with-map", "use a `Map`, not `Hashtable`")
        .pmd("bestpractices", "ReplaceHashtableWithMap")
        .opt_in();

impl Rule for ReplaceHashtableWithMap {
    fn meta(&self) -> &'static RuleMeta {
        &REPLACE_HASHTABLE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NAMED_TYPE]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        check_type_use(
            node,
            &["java.util.Hashtable"],
            false,
            &REPLACE_HASHTABLE_META,
            "use a `Map`, not `Hashtable`",
            out,
        );
    }
}

/// The constructors of the primitive wrappers are deprecated; `valueOf` can
/// reuse instances.
pub(crate) struct PrimitiveWrapperInstantiation;

static PRIMITIVE_WRAPPER_META: RuleMeta = RuleMeta::new(
    "primitive-wrapper-instantiation",
    "use `valueOf`, not the constructor of a primitive wrapper",
)
.pmd("bestpractices", "PrimitiveWrapperInstantiation")
.opt_in();

impl Rule for PrimitiveWrapperInstantiation {
    fn meta(&self) -> &'static RuleMeta {
        &PRIMITIVE_WRAPPER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // `Boolean.valueOf(true)` and `Boolean.valueOf("true")` are
        // `Boolean.TRUE`.
        if let Some((name, Some(receiver), args)) = call_parts(node)
            && name == "valueOf"
            && matches!(receiver.as_str(), "Boolean" | "java.lang.Boolean")
            && let [arg] = args.as_slice()
            && ast::literal(&ast::unparenthesized(arg))
                .is_some_and(|token| matches!(token.kind(), TRUE_KW | FALSE_KW | STRING_LITERAL))
        {
            out.push(Diagnostic::new(
                &PRIMITIVE_WRAPPER_META,
                head(node),
                "use `Boolean.TRUE` or `Boolean.FALSE`, not `Boolean.valueOf`",
            ));
            return;
        }
        if node.kind() != NEW_EXPR || child_node(node, CLASS_BODY).is_some() {
            return;
        }
        let known = [
            "java.lang.Boolean",
            "java.lang.Byte",
            "java.lang.Character",
            "java.lang.Double",
            "java.lang.Float",
            "java.lang.Integer",
            "java.lang.Long",
            "java.lang.Short",
        ];
        if let Some(class) = instantiates(node, &known) {
            let simple = classes::simple_name(class);
            out.push(Diagnostic::new(
                &PRIMITIVE_WRAPPER_META,
                head(node),
                format!("use `{simple}.valueOf(...)`, not `new {simple}(...)`"),
            ));
        }
    }
}

/// `new BigInteger("0")` makes what `BigInteger.ZERO` already is.
pub(crate) struct BigIntegerInstantiation;

static BIG_INTEGER_INSTANTIATION_META: RuleMeta = RuleMeta::new(
    "big-integer-instantiation",
    "use the `ZERO`, `ONE` and `TEN` constants of `BigInteger` and `BigDecimal`",
)
.pmd("performance", "BigIntegerInstantiation")
.opt_in();

impl Rule for BigIntegerInstantiation {
    fn meta(&self) -> &'static RuleMeta {
        &BIG_INTEGER_INSTANTIATION_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NEW_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if child_node(node, CLASS_BODY).is_some() {
            return;
        }
        let Some(class) = instantiates(node, &["java.math.BigInteger", "java.math.BigDecimal"])
        else {
            return;
        };
        let args = new_arguments(node);
        let [arg] = args.as_slice() else {
            return;
        };
        let Some(literal) = ast::literal(&ast::unparenthesized(arg)) else {
            return;
        };
        let decimal = class.ends_with("BigDecimal");
        // A number is compared by its value, however it is written; a
        // string by its text.
        let value = if literal.kind() == INT_LITERAL {
            integer_value(literal.text()).map(|value| value.to_string())
        } else {
            Some(literal.text().trim_matches('"').to_string())
        };
        let constant = match value.as_deref() {
            Some("0") => "ZERO",
            Some("0.") if decimal => "ZERO",
            Some("1") => "ONE",
            Some("2") => "TWO",
            Some("10") => "TEN",
            _ => return,
        };
        let simple = classes::simple_name(class);
        out.push(Diagnostic::new(
            &BIG_INTEGER_INSTANTIATION_META,
            head(node),
            format!("use `{simple}.{constant}`, not a new instance"),
        ));
    }
}

/// The charsets every JVM has, which `StandardCharsets` names.
const STANDARD_CHARSETS: [&str; 6] = [
    "US-ASCII",
    "ISO-8859-1",
    "UTF-8",
    "UTF-16BE",
    "UTF-16LE",
    "UTF-16",
];

/// The value of an integer literal: decimal, hexadecimal, octal or binary,
/// with or without underscores and an `L`.
fn integer_value(text: &str) -> Option<u64> {
    let text = text.to_ascii_lowercase().replace('_', "");
    let digits = text.trim_end_matches('l');
    if let Some(hex) = digits.strip_prefix("0x") {
        u64::from_str_radix(hex, 16).ok()
    } else if let Some(binary) = digits.strip_prefix("0b") {
        u64::from_str_radix(binary, 2).ok()
    } else if digits.len() > 1 && digits.starts_with('0') {
        u64::from_str_radix(&digits[1..], 8).ok()
    } else {
        digits.parse().ok()
    }
}

/// The value of a string constant: a literal, or a final variable that one
/// initializes.
fn string_constant(expr: &SyntaxNode) -> Option<String> {
    let expr = ast::unparenthesized(expr);
    if let Some(literal) = ast::literal(&expr) {
        let text = literal.text();
        return (literal.kind() == STRING_LITERAL).then(|| text[1..text.len() - 1].to_string());
    }
    if expr.kind() != NAME_EXPR {
        return None;
    }
    let declared = scope::resolve(&expr, &ast::name_text(&expr))?;
    let decl = declared.node.parent()?;
    if declared.node.kind() != VARIABLE_DECLARATOR || !ast::has_modifier(&decl, FINAL_KW) {
        return None;
    }
    child_token(&declared.node, EQ)?;
    let init = declared.node.children().last()?;
    let literal = ast::literal(&ast::unparenthesized(&init))?;
    let text = literal.text();
    (literal.kind() == STRING_LITERAL).then(|| text[1..text.len() - 1].to_string())
}

fn is_standard_charset(expr: &SyntaxNode) -> bool {
    string_constant(expr).is_some_and(|name| STANDARD_CHARSETS.contains(&name.as_str()))
}

/// `Charset.forName("UTF-8")` and `getBytes("UTF-8")` look a charset up by
/// name, and can fail for a misspelling; the constants of
/// `StandardCharsets` cannot.
pub(crate) struct UseStandardCharsets;

static USE_STANDARD_CHARSETS_META: RuleMeta = RuleMeta::new(
    "use-standard-charsets",
    "use the constants of `StandardCharsets`, not charset names",
)
.pmd("bestpractices", "UseStandardCharsets")
.opt_in();

impl Rule for UseStandardCharsets {
    fn meta(&self) -> &'static RuleMeta {
        &USE_STANDARD_CHARSETS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // Methods and constructors that also take a `Charset` where they
        // take its name.
        let named = if let Some((name, receiver, args)) = call_parts(node) {
            let receiver = receiver.as_deref().map(classes::simple_name);
            let wanted = match (name.as_str(), receiver) {
                ("forName", Some("Charset")) => args.len() == 1,
                ("encode", Some("URLEncoder")) | ("decode", Some("URLDecoder")) => args.len() == 2,
                ("getBytes" | "toString" | "charset", Some(_)) => args.len() == 1,
                _ => false,
            };
            wanted.then_some(args)
        } else if node.kind() == NEW_EXPR {
            let known = [
                "java.lang.String",
                "java.io.PrintStream",
                "java.io.PrintWriter",
                "java.io.InputStreamReader",
                "java.io.OutputStreamWriter",
                "java.util.Scanner",
                "java.util.Formatter",
            ];
            instantiates(node, &known).map(|_| new_arguments(node))
        } else {
            None
        };
        if named.is_some_and(|args| args.last().is_some_and(is_standard_charset)) {
            out.push(Diagnostic::new(
                &USE_STANDARD_CHARSETS_META,
                head(node),
                "use the constants of `StandardCharsets`, not charset names",
            ));
        }
    }
}

/// A `Thread` subclass that overrides `run` ties the work to the thread
/// that runs it; a `Runnable` can be run by an executor as well.
pub(crate) struct OverridingThreadRun;

static OVERRIDING_THREAD_RUN_META: RuleMeta = RuleMeta::new(
    "overriding-thread-run",
    "pass a `Runnable` to a `Thread`, not override `Thread.run`",
)
.pmd("multithreading", "OverridingThreadRun")
.opt_in();

impl Rule for OverridingThreadRun {
    fn meta(&self) -> &'static RuleMeta {
        &OVERRIDING_THREAD_RUN_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::name_text(node) != "run"
            || !ast::params(node).is_empty()
            || ast::has_modifier(node, STATIC_KW)
        {
            return;
        }
        let Some(owner) = ast::owner(node) else {
            return;
        };
        let extended = match owner.kind() {
            CLASS_DECL => {
                child_node(&owner, EXTENDS_CLAUSE).and_then(|clause| ast::declared_type(&clause))
            }
            NEW_EXPR => classes::instantiated(&owner),
            _ => None,
        };
        let Some(extended) = extended else {
            return;
        };
        if is_a(ctx, &scope::type_text(&extended), &[&["java.lang.Thread"]]) {
            let name = ast::name(node).map_or_else(|| head(node), |name| name.text_range());
            out.push(Diagnostic::new(
                &OVERRIDING_THREAD_RUN_META,
                name,
                "pass a `Runnable` to the `Thread` rather than override `run`",
            ));
        }
    }
}

/// `notify()` wakes one waiting thread, and which one is chance: if it was
/// waiting for something else, the thread that could go on sleeps on.
/// `notifyAll()` lets each look for itself.
pub(crate) struct UseNotifyAllInsteadOfNotify;

static USE_NOTIFY_ALL_META: RuleMeta = RuleMeta::new(
    "use-notify-all-instead-of-notify",
    "wake waiting threads with `notifyAll()`, not `notify()`",
)
.pmd("multithreading", "UseNotifyAllInsteadOfNotify")
.opt_in();

impl Rule for UseNotifyAllInsteadOfNotify {
    fn meta(&self) -> &'static RuleMeta {
        &USE_NOTIFY_ALL_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if let Some((name, _, args)) = call_parts(node)
            && name == "notify"
            && args.is_empty()
        {
            out.push(Diagnostic::new(
                &USE_NOTIFY_ALL_META,
                node.text_range(),
                "`notify()` wakes one thread, chosen by chance; use `notifyAll()`",
            ));
        }
    }
}

/// A `SimpleDateFormat` keeps the date it is working on in fields of its
/// own. Shared by a static field and used by two threads at once, it gives
/// one the other's answer.
pub(crate) struct UnsynchronizedStaticFormatter;

static UNSYNCHRONIZED_FORMATTER_META: RuleMeta = RuleMeta::new(
    "unsynchronized-static-formatter",
    "a `java.text` formatter in a static field should be used inside `synchronized`",
)
.pmd("multithreading", "UnsynchronizedStaticFormatter")
.opt_in()
.options(&[OptionSpec {
    name: "allow-method-level-synchronization",
    default: OptionDefault::Bool(false),
    help: "accept the use of a formatter in a method that is `static synchronized`",
}]);

/// Whether an expression names a static field of this file whose type is a
/// `java.text.Format`.
fn is_static_formatter(ctx: &Context<'_>, expr: &SyntaxNode) -> bool {
    let types = ctx.types();
    let Some(field) = types.referenced(expr).filter(|field| field.is_field) else {
        return false;
    };
    let is_static = field
        .node
        .and_then(|declarator| declarator.parent())
        .is_some_and(|declaration| {
            ast::has_modifier(&declaration, STATIC_KW)
                || ast::owner(&declaration).is_some_and(|owner| ast::is_interface(&owner))
        });
    is_static && types.is_a(&field.ty, "java.text.Format")
}

impl Rule for UnsynchronizedStaticFormatter {
    fn meta(&self) -> &'static RuleMeta {
        &UNSYNCHRONIZED_FORMATTER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(receiver) = ast::receiver(node) else {
            return;
        };
        let used = ast::unparenthesized(&receiver);
        if !matches!(used.kind(), NAME_EXPR | FIELD_ACCESS) {
            return;
        }
        if !is_static_formatter(ctx, &used) {
            return;
        }
        // While a class is initialized, one thread at a time has it.
        if node
            .ancestors()
            .any(|outer| outer.kind() == INITIALIZER_BLOCK && ast::has_modifier(&outer, STATIC_KW))
        {
            return;
        }
        if ctx.options.bool("allow-method-level-synchronization")
            && enclosing_method(node).is_some_and(|method| {
                ast::has_modifier(&method, SYNCHRONIZED_KW) && ast::has_modifier(&method, STATIC_KW)
            })
        {
            return;
        }
        // The innermost `synchronized` has to be on the formatter itself.
        let lock = node
            .ancestors()
            .find(|outer| outer.kind() == SYNCHRONIZED_STMT)
            .and_then(|statement| statement.children().next())
            .map(|lock| ast::compact(&ast::unparenthesized(&lock)));
        let written = ast::compact(&used);
        if lock.as_ref() != Some(&written) {
            out.push(Diagnostic::new(
                &UNSYNCHRONIZED_FORMATTER_META,
                receiver.text_range(),
                format!(
                    "`{written}` is shared by all threads and is not thread safe; use it inside `synchronized ({written})`"
                ),
            ));
        }
    }
}

/// A `Calendar` works out years, weeks and time zones. To know what time it
/// is, `new Date()` or `System.currentTimeMillis()` will do.
pub(crate) struct AvoidCalendarDateCreation;

static CALENDAR_META: RuleMeta = RuleMeta::new(
    "avoid-calendar-date-creation",
    "a `Calendar` should not be made only to ask for the current time",
)
.pmd("performance", "AvoidCalendarDateCreation")
.opt_in();

/// Whether an expression makes a `Calendar` for now: `getInstance()` or
/// `new GregorianCalendar()`.
fn makes_calendar(ctx: &Context<'_>, expr: &SyntaxNode) -> bool {
    let expr = ast::unparenthesized(expr);
    let types = ctx.types();
    match expr.kind() {
        NEW_EXPR => {
            new_arguments(&expr).is_empty()
                && ast::declared_type(&expr)
                    .is_some_and(|ty| types.written(&ty).is_class("java.util.GregorianCalendar"))
        }
        METHOD_CALL => ast::call(&expr).is_some_and(|(name, args)| {
            name.text() == "getInstance"
                && ast::arguments(&args).is_empty()
                && ast::receiver(&expr)
                    .and_then(|class| types.class_named(&class))
                    .is_some_and(|class| types.is_a(&class, "java.util.Calendar"))
        }),
        _ => false,
    }
}

/// Whether a local variable holds the calendar it is initialized with as it
/// was made: nothing is set or added.
fn is_untouched_calendar(ctx: &Context<'_>, variable: &SyntaxNode) -> bool {
    let is_made = variable
        .children()
        .next()
        .is_some_and(|value| makes_calendar(ctx, &value));
    let Some(scope) = usages::scope_of(variable).filter(|_| is_made) else {
        return false;
    };
    usages::uses(&scope, variable).iter().all(|usage| {
        let mut value = usage.clone();
        while let Some(parent) = value.parent().filter(|parent| parent.kind() == PAREN_EXPR) {
            value = parent;
        }
        let call = value
            .parent()
            .filter(|call| ast::receiver(call).as_ref() == Some(&value));
        call.and_then(|call| ast::call(&call))
            .is_none_or(|(name, _)| {
                let name = name.text();
                !name.starts_with("set") && !matches!(name, "add" | "clear" | "roll")
            })
    })
}

impl Rule for AvoidCalendarDateCreation {
    fn meta(&self) -> &'static RuleMeta {
        &CALENDAR_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let (Some((name, args)), Some(receiver)) = (ast::call(node), ast::receiver(node)) else {
            return;
        };
        if !matches!(name.text(), "getTime" | "getTimeInMillis")
            || !ast::arguments(&args).is_empty()
        {
            return;
        }
        let made_here = makes_calendar(ctx, &receiver)
            || ast::unparenthesized(&receiver).kind() == NAME_EXPR
                && ctx
                    .types()
                    .referenced(&receiver)
                    .filter(|variable| !variable.is_field)
                    .and_then(|variable| variable.node)
                    .is_some_and(|variable| {
                        variable.kind() == VARIABLE_DECLARATOR
                            && is_untouched_calendar(ctx, &variable)
                    });
        if made_here {
            let better = match name.text() {
                "getTime" => "new Date()",
                _ => "System.currentTimeMillis()",
            };
            out.push(Diagnostic::new(
                &CALENDAR_META,
                node.text_range(),
                format!("a `Calendar` is a lot to make for the current time; `{better}` will do"),
            ));
        }
    }
}

/// The type of an expression, as far as the file shows it.
pub(super) fn type_of(expr: &SyntaxNode) -> Option<String> {
    strings::expr_type(expr).or_else(|| var_type(expr))
}

// --- DoNotTerminateVM --------------------------------------------------------

/// `System.exit` ends every other application in the same JVM, and leaves
/// callers no way to handle the failure. Throw an exception; only `main`
/// knows that the program is its own.
pub(crate) struct DoNotTerminateVm;

static DO_NOT_TERMINATE_VM_META: RuleMeta = RuleMeta::new(
    "do-not-terminate-vm",
    "only a `main` method should call `System.exit` or stop the runtime",
)
.pmd("errorprone", "DoNotTerminateVM")
.opt_in();

/// Whether a method is one the launcher starts a program with.
fn is_launched(method: &SyntaxNode) -> bool {
    ast::name_text(method) == "main"
        && ast::declared_type(method).is_none_or(|ty| ast::compact(&ty) == "void")
        && match ast::params(method).as_slice() {
            [] => true,
            [args] => {
                let mut declared = ast::compact(args);
                if let Some(modifiers) = ast::modifiers(args) {
                    declared = declared.split_off(ast::compact(&modifiers).len());
                }
                declared.starts_with("String[]")
                    || declared.starts_with("String...")
                    || (declared.starts_with("String") && declared.ends_with("[]"))
            }
            _ => false,
        }
}

/// What a call ends the JVM with: `System.exit` or a method of `Runtime`.
fn terminator(call: &SyntaxNode, ctx: &Context<'_>) -> Option<&'static str> {
    let (name, list) = ast::call(call)?;
    let exits = name.text() == "exit";
    if !(exits || name.text() == "halt") {
        return None;
    }
    let args = ast::arguments(&list);
    let [status] = args.as_slice() else {
        return None;
    };
    if type_of(status).as_deref() == Some("String") {
        return None;
    }
    let is_system = |written: &str| names_class(ctx.root, written, "java.lang.System");
    let Some(receiver) = ast::receiver(call) else {
        let is_imported = ast::names(ctx.root).imports.iter().any(|import| {
            import.is_static
                && import.qualifier() == "java.lang.System"
                && import.simple_name().is_none_or(|name| name == "exit")
        });
        return (exits && is_imported).then_some("System.exit");
    };
    let receiver = ast::unparenthesized(&receiver);
    let is_variable = strings::variable(&receiver).is_some();
    if exits && !is_variable && is_system(&ast::compact(&receiver)) {
        return Some("System.exit");
    }
    let is_runtime = |written: &str| names_class(ctx.root, written, "java.lang.Runtime");
    let gets_runtime = |expr: &SyntaxNode| {
        ast::call(expr).is_some_and(|(name, _)| name.text() == "getRuntime")
            && ast::receiver(expr).is_some_and(|class| is_runtime(&ast::compact(&class)))
    };
    let holds_runtime = gets_runtime(&receiver)
        || type_of(&receiver).is_some_and(|ty| is_runtime(&ty))
        || strings::variable(&receiver)
            .and_then(|declared| strings::initializer(&declared.node))
            .is_some_and(|value| gets_runtime(&value));
    holds_runtime.then_some(if exits {
        "Runtime.exit"
    } else {
        "Runtime.halt"
    })
}

impl Rule for DoNotTerminateVm {
    fn meta(&self) -> &'static RuleMeta {
        &DO_NOT_TERMINATE_VM_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(method) = terminator(node, ctx) else {
            return;
        };
        // As in PMD, code that runs while an object or class is initialized
        // is left alone, but for initializer blocks.
        let place = node.ancestors().skip(1).find(|around| {
            matches!(
                around.kind(),
                METHOD_DECL | CONSTRUCTOR_DECL | FIELD_DECL | INITIALIZER_BLOCK | CLASS_BODY
            )
        });
        let is_allowed = place.is_none_or(|place| match place.kind() {
            METHOD_DECL => is_launched(&place),
            kind => kind != INITIALIZER_BLOCK,
        });
        if is_allowed {
            return;
        }
        out.push(Diagnostic::new(
            &DO_NOT_TERMINATE_VM_META,
            node.text_range(),
            format!("`{method}` stops the whole JVM; throw an exception instead"),
        ));
    }
}

// --- UseTryWithResources -----------------------------------------------------

/// `try (...)` closes what it opens on every way out, and keeps the first
/// exception where closing throws another. A `finally` that does the same
/// takes a check for `null` and a `try` of its own.
pub(crate) struct UseTryWithResources;

static USE_TRY_WITH_RESOURCES_META: RuleMeta = RuleMeta::new(
    "use-try-with-resources",
    "resources should be closed by a `try` with resources, not in a `finally`",
)
.pmd("bestpractices", "UseTryWithResources")
.opt_in()
.options(&[OptionSpec {
    name: "close-methods",
    default: OptionDefault::List(&["close", "closeQuietly"]),
    help: "names of methods that close the object they are called on, or an argument",
}]);

/// The JDK classes that implement `AutoCloseable`.
const CLOSEABLE_CLASSES: [&str; 134] = [
    "java.beans.XMLDecoder",
    "java.beans.XMLEncoder",
    "java.io.BufferedInputStream",
    "java.io.BufferedOutputStream",
    "java.io.BufferedReader",
    "java.io.BufferedWriter",
    "java.io.ByteArrayInputStream",
    "java.io.ByteArrayOutputStream",
    "java.io.CharArrayReader",
    "java.io.CharArrayWriter",
    "java.io.Closeable",
    "java.io.DataInputStream",
    "java.io.DataOutputStream",
    "java.io.FileInputStream",
    "java.io.FileOutputStream",
    "java.io.FileReader",
    "java.io.FileWriter",
    "java.io.FilterInputStream",
    "java.io.FilterOutputStream",
    "java.io.FilterReader",
    "java.io.FilterWriter",
    "java.io.InputStream",
    "java.io.InputStreamReader",
    "java.io.LineNumberInputStream",
    "java.io.LineNumberReader",
    "java.io.ObjectInput",
    "java.io.ObjectInputStream",
    "java.io.ObjectOutput",
    "java.io.ObjectOutputStream",
    "java.io.OutputStream",
    "java.io.OutputStreamWriter",
    "java.io.PipedInputStream",
    "java.io.PipedOutputStream",
    "java.io.PipedReader",
    "java.io.PipedWriter",
    "java.io.PrintStream",
    "java.io.PrintWriter",
    "java.io.PushbackInputStream",
    "java.io.PushbackReader",
    "java.io.RandomAccessFile",
    "java.io.Reader",
    "java.io.SequenceInputStream",
    "java.io.StringBufferInputStream",
    "java.io.StringReader",
    "java.io.StringWriter",
    "java.io.Writer",
    "java.lang.AutoCloseable",
    "java.lang.module.ModuleReader",
    "java.net.DatagramSocket",
    "java.net.MulticastSocket",
    "java.net.ServerSocket",
    "java.net.Socket",
    "java.net.URLClassLoader",
    "java.net.http.HttpClient",
    "java.nio.channels.AsynchronousByteChannel",
    "java.nio.channels.AsynchronousChannel",
    "java.nio.channels.AsynchronousFileChannel",
    "java.nio.channels.AsynchronousServerSocketChannel",
    "java.nio.channels.AsynchronousSocketChannel",
    "java.nio.channels.ByteChannel",
    "java.nio.channels.Channel",
    "java.nio.channels.DatagramChannel",
    "java.nio.channels.FileChannel",
    "java.nio.channels.FileLock",
    "java.nio.channels.GatheringByteChannel",
    "java.nio.channels.InterruptibleChannel",
    "java.nio.channels.MulticastChannel",
    "java.nio.channels.NetworkChannel",
    "java.nio.channels.Pipe.SinkChannel",
    "java.nio.channels.Pipe.SourceChannel",
    "java.nio.channels.ReadableByteChannel",
    "java.nio.channels.ScatteringByteChannel",
    "java.nio.channels.SeekableByteChannel",
    "java.nio.channels.SelectableChannel",
    "java.nio.channels.Selector",
    "java.nio.channels.ServerSocketChannel",
    "java.nio.channels.SocketChannel",
    "java.nio.channels.WritableByteChannel",
    "java.nio.channels.spi.AbstractInterruptibleChannel",
    "java.nio.channels.spi.AbstractSelectableChannel",
    "java.nio.channels.spi.AbstractSelector",
    "java.nio.file.DirectoryStream",
    "java.nio.file.FileSystem",
    "java.nio.file.SecureDirectoryStream",
    "java.nio.file.WatchService",
    "java.security.DigestInputStream",
    "java.security.DigestOutputStream",
    "java.sql.CallableStatement",
    "java.sql.Connection",
    "java.sql.PreparedStatement",
    "java.sql.ResultSet",
    "java.sql.Statement",
    "java.util.Formatter",
    "java.util.Scanner",
    "java.util.concurrent.AbstractExecutorService",
    "java.util.concurrent.ExecutorService",
    "java.util.concurrent.ForkJoinPool",
    "java.util.concurrent.ScheduledExecutorService",
    "java.util.concurrent.ScheduledThreadPoolExecutor",
    "java.util.concurrent.SubmissionPublisher",
    "java.util.concurrent.ThreadPoolExecutor",
    "java.util.jar.JarFile",
    "java.util.jar.JarInputStream",
    "java.util.jar.JarOutputStream",
    "java.util.stream.BaseStream",
    "java.util.stream.DoubleStream",
    "java.util.stream.IntStream",
    "java.util.stream.LongStream",
    "java.util.stream.Stream",
    "java.util.zip.CheckedInputStream",
    "java.util.zip.CheckedOutputStream",
    "java.util.zip.Deflater",
    "java.util.zip.DeflaterInputStream",
    "java.util.zip.DeflaterOutputStream",
    "java.util.zip.GZIPInputStream",
    "java.util.zip.GZIPOutputStream",
    "java.util.zip.Inflater",
    "java.util.zip.InflaterInputStream",
    "java.util.zip.InflaterOutputStream",
    "java.util.zip.ZipFile",
    "java.util.zip.ZipInputStream",
    "java.util.zip.ZipOutputStream",
    "javax.crypto.CipherInputStream",
    "javax.crypto.CipherOutputStream",
    "javax.imageio.stream.ImageInputStream",
    "javax.imageio.stream.ImageOutputStream",
    "javax.management.remote.JMXConnector",
    "javax.net.ssl.SSLServerSocket",
    "javax.net.ssl.SSLSocket",
    "javax.sound.sampled.AudioInputStream",
    "javax.sound.sampled.Clip",
    "javax.sql.RowSet",
    "javax.sql.rowset.CachedRowSet",
    "javax.sql.rowset.JdbcRowSet",
];

/// Whether the value of an expression can be closed by a `try` with
/// resources, as far as the file shows its type.
fn is_closeable(expr: &SyntaxNode, ctx: &Context<'_>) -> bool {
    let expr = ast::unparenthesized(expr);
    if matches!(expr.kind(), THIS_EXPR | SUPER_EXPR) {
        return ast::enclosing_type(&expr).is_some_and(|class| {
            supertypes(&class)
                .iter()
                .any(|supertype| is_a(ctx, supertype, &[&CLOSEABLE_CLASSES]))
        });
    }
    let Some(ty) = type_of(&expr) else {
        return false;
    };
    let ty = scope::bound_of(&expr, &ty).unwrap_or(ty);
    is_a(ctx, &ty, &[&CLOSEABLE_CLASSES])
}

impl Rule for UseTryWithResources {
    fn meta(&self) -> &'static RuleMeta {
        &USE_TRY_WITH_RESOURCES_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[TRY_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(finally) = child_node(node, FINALLY_CLAUSE) else {
            return;
        };
        let names = ctx.options.list("close-methods");
        let mut walk = finally.preorder();
        while let Some(event) = walk.next() {
            let WalkEvent::Enter(inner) = event else {
                continue;
            };
            if matches!(inner.kind(), LAMBDA_EXPR | CLASS_BODY) {
                walk.skip_subtree();
                continue;
            }
            let Some((name, list)) = ast::call(&inner) else {
                continue;
            };
            if !names.iter().any(|listed| listed == name.text()) {
                continue;
            }
            let closes = ast::receiver(&inner)
                .into_iter()
                .chain(ast::arguments(&list))
                .any(|subject| is_closeable(&subject, ctx));
            if closes {
                out.push(Diagnostic::new(
                    &USE_TRY_WITH_RESOURCES_META,
                    head(node),
                    "open the resource in `try (...)` rather than close it in `finally`",
                ));
                return;
            }
        }
    }
}

// --- MissingSerialVersionUID -------------------------------------------------

/// Without a `serialVersionUID`, the version of a serializable class is
/// computed from its members, so that any change to them, or another
/// compiler, makes data written before unreadable.
pub(crate) struct MissingSerialVersionUid;

static MISSING_SERIAL_VERSION_UID_META: RuleMeta = RuleMeta::new(
    "missing-serial-version-uid",
    "a serializable class should declare its `serialVersionUID`",
)
.pmd("errorprone", "MissingSerialVersionUID")
.opt_in();

/// The JDK classes that implement `Serializable` and that others may
/// extend, but for exceptions.
const SERIALIZABLE_CLASSES: [&str; 195] = [
    "java.awt.AWTEvent",
    "java.awt.Canvas",
    "java.awt.Color",
    "java.awt.Component",
    "java.awt.Container",
    "java.awt.Dialog",
    "java.awt.Dimension",
    "java.awt.Font",
    "java.awt.Frame",
    "java.awt.Panel",
    "java.awt.Point",
    "java.awt.Rectangle",
    "java.awt.Window",
    "java.awt.datatransfer.DataFlavor",
    "java.awt.datatransfer.FlavorEvent",
    "java.awt.event.ActionEvent",
    "java.beans.PropertyChangeEvent",
    "java.beans.PropertyChangeSupport",
    "java.io.Externalizable",
    "java.io.File",
    "java.io.Serializable",
    "java.lang.Enum",
    "java.lang.Number",
    "java.lang.reflect.Proxy",
    "java.math.BigDecimal",
    "java.math.BigInteger",
    "java.net.InetSocketAddress",
    "java.net.SocketAddress",
    "java.rmi.server.RemoteObject",
    "java.rmi.server.RemoteObjectInvocationHandler",
    "java.rmi.server.RemoteRef",
    "java.rmi.server.RemoteServer",
    "java.rmi.server.ServerRef",
    "java.rmi.server.UnicastRemoteObject",
    "java.security.AsymmetricKey",
    "java.security.AuthProvider",
    "java.security.BasicPermission",
    "java.security.CodeSource",
    "java.security.GuardedObject",
    "java.security.Key",
    "java.security.KeyRep",
    "java.security.Permission",
    "java.security.PermissionCollection",
    "java.security.PrivateKey",
    "java.security.Provider",
    "java.security.PublicKey",
    "java.security.SecureRandom",
    "java.security.SecureRandomSpi",
    "java.security.cert.CertPath",
    "java.security.cert.CertPath.CertPathRep",
    "java.security.cert.CertPathValidatorException.Reason",
    "java.security.cert.Certificate",
    "java.security.cert.Certificate.CertificateRep",
    "java.security.cert.X509Certificate",
    "java.text.AttributedCharacterIterator.Attribute",
    "java.text.ChoiceFormat",
    "java.text.DateFormat",
    "java.text.DateFormat.Field",
    "java.text.DateFormatSymbols",
    "java.text.DecimalFormat",
    "java.text.DecimalFormatSymbols",
    "java.text.Format",
    "java.text.Format.Field",
    "java.text.MessageFormat",
    "java.text.MessageFormat.Field",
    "java.text.NumberFormat",
    "java.text.NumberFormat.Field",
    "java.text.SimpleDateFormat",
    "java.util.AbstractMap.SimpleEntry",
    "java.util.AbstractMap.SimpleImmutableEntry",
    "java.util.ArrayDeque",
    "java.util.ArrayList",
    "java.util.BitSet",
    "java.util.Calendar",
    "java.util.Date",
    "java.util.EnumMap",
    "java.util.EventObject",
    "java.util.GregorianCalendar",
    "java.util.HashMap",
    "java.util.HashSet",
    "java.util.Hashtable",
    "java.util.IdentityHashMap",
    "java.util.LinkedHashMap",
    "java.util.LinkedHashSet",
    "java.util.LinkedList",
    "java.util.PriorityQueue",
    "java.util.Properties",
    "java.util.Random",
    "java.util.SimpleTimeZone",
    "java.util.Stack",
    "java.util.TimeZone",
    "java.util.TreeMap",
    "java.util.TreeSet",
    "java.util.Vector",
    "java.util.concurrent.ArrayBlockingQueue",
    "java.util.concurrent.ConcurrentHashMap",
    "java.util.concurrent.ConcurrentLinkedDeque",
    "java.util.concurrent.ConcurrentLinkedQueue",
    "java.util.concurrent.ConcurrentSkipListMap",
    "java.util.concurrent.ConcurrentSkipListSet",
    "java.util.concurrent.CopyOnWriteArrayList",
    "java.util.concurrent.CopyOnWriteArraySet",
    "java.util.concurrent.CountedCompleter",
    "java.util.concurrent.ForkJoinTask",
    "java.util.concurrent.LinkedBlockingDeque",
    "java.util.concurrent.LinkedBlockingQueue",
    "java.util.concurrent.LinkedTransferQueue",
    "java.util.concurrent.PriorityBlockingQueue",
    "java.util.concurrent.RecursiveAction",
    "java.util.concurrent.RecursiveTask",
    "java.util.concurrent.Semaphore",
    "java.util.concurrent.SynchronousQueue",
    "java.util.concurrent.atomic.AtomicBoolean",
    "java.util.concurrent.atomic.AtomicInteger",
    "java.util.concurrent.atomic.AtomicIntegerArray",
    "java.util.concurrent.atomic.AtomicLong",
    "java.util.concurrent.atomic.AtomicLongArray",
    "java.util.concurrent.atomic.AtomicReference",
    "java.util.concurrent.atomic.AtomicReferenceArray",
    "java.util.concurrent.atomic.DoubleAccumulator",
    "java.util.concurrent.atomic.DoubleAdder",
    "java.util.concurrent.atomic.LongAccumulator",
    "java.util.concurrent.atomic.LongAdder",
    "java.util.concurrent.locks.AbstractOwnableSynchronizer",
    "java.util.concurrent.locks.AbstractQueuedLongSynchronizer",
    "java.util.concurrent.locks.AbstractQueuedLongSynchronizer.ConditionObject",
    "java.util.concurrent.locks.AbstractQueuedSynchronizer",
    "java.util.concurrent.locks.AbstractQueuedSynchronizer.ConditionObject",
    "java.util.concurrent.locks.ReentrantLock",
    "java.util.concurrent.locks.ReentrantReadWriteLock",
    "java.util.concurrent.locks.ReentrantReadWriteLock.ReadLock",
    "java.util.concurrent.locks.ReentrantReadWriteLock.WriteLock",
    "java.util.concurrent.locks.StampedLock",
    "java.util.logging.Level",
    "java.util.logging.LogRecord",
    "javax.crypto.SealedObject",
    "javax.crypto.SecretKey",
    "javax.crypto.spec.SecretKeySpec",
    "javax.management.MBeanInfo",
    "javax.management.Notification",
    "javax.management.NotificationFilter",
    "javax.management.ObjectName",
    "javax.net.ssl.HandshakeCompletedEvent",
    "javax.net.ssl.SSLSessionBindingEvent",
    "javax.swing.AbstractAction",
    "javax.swing.AbstractListModel",
    "javax.swing.Box",
    "javax.swing.DefaultCellEditor",
    "javax.swing.DefaultComboBoxModel",
    "javax.swing.DefaultListCellRenderer",
    "javax.swing.DefaultListModel",
    "javax.swing.ImageIcon",
    "javax.swing.JApplet",
    "javax.swing.JButton",
    "javax.swing.JCheckBox",
    "javax.swing.JComboBox",
    "javax.swing.JComponent",
    "javax.swing.JDesktopPane",
    "javax.swing.JDialog",
    "javax.swing.JEditorPane",
    "javax.swing.JFrame",
    "javax.swing.JInternalFrame",
    "javax.swing.JLabel",
    "javax.swing.JLayeredPane",
    "javax.swing.JList",
    "javax.swing.JMenu",
    "javax.swing.JMenuBar",
    "javax.swing.JMenuItem",
    "javax.swing.JPanel",
    "javax.swing.JPopupMenu",
    "javax.swing.JProgressBar",
    "javax.swing.JRadioButton",
    "javax.swing.JScrollPane",
    "javax.swing.JSlider",
    "javax.swing.JSpinner",
    "javax.swing.JSplitPane",
    "javax.swing.JTabbedPane",
    "javax.swing.JTable",
    "javax.swing.JTextArea",
    "javax.swing.JTextField",
    "javax.swing.JTextPane",
    "javax.swing.JToggleButton",
    "javax.swing.JToolBar",
    "javax.swing.JTree",
    "javax.swing.JWindow",
    "javax.swing.event.ChangeEvent",
    "javax.swing.table.AbstractTableModel",
    "javax.swing.table.DefaultTableCellRenderer",
    "javax.swing.table.DefaultTableModel",
    "javax.swing.text.DefaultStyledDocument",
    "javax.swing.text.PlainDocument",
    "javax.swing.tree.DefaultMutableTreeNode",
    "javax.swing.tree.DefaultTreeCellRenderer",
    "javax.swing.tree.DefaultTreeModel",
    "javax.xml.namespace.QName",
];

impl Rule for MissingSerialVersionUid {
    fn meta(&self) -> &'static RuleMeta {
        &MISSING_SERIAL_VERSION_UID_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // Enums and records are serialized without it.
        if scope::field(node, "serialVersionUID").is_some() {
            return;
        }
        let is_serializable = supertypes(node).iter().any(|supertype| {
            is_a(ctx, supertype, &[&SERIALIZABLE_CLASSES])
                || exceptions::is_throwable(ctx.root, supertype)
        });
        if !is_serializable || is_suppressed(node, "serial") {
            return;
        }
        if let Some(name) = ast::name(node) {
            out.push(Diagnostic::new(
                &MISSING_SERIAL_VERSION_UID_META,
                name.text_range(),
                format!(
                    "`{}` is serializable, so it should declare a `serialVersionUID`",
                    name.text()
                ),
            ));
        }
    }
}
