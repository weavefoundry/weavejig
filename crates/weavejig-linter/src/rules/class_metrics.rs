//! Rules about what a class is as a whole: one that does too much, one
//! that does nothing, one that knows too many others. They are PMD's, and
//! follow the measures of "Object-Oriented Metrics in Practice".

use std::collections::{HashMap, HashSet};

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange, WalkEvent, child_token};

use super::complexity::{Cyclo, cyclomatic, operation_body};
use super::metrics::{is_anonymous, is_public, limit, operations, report_at_name, type_label};
use crate::options::{OptionDefault, OptionSpec};
use crate::types::{Type, Types, is_var};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// The measure the three rules' limits are made of: how much is "few", and
/// from where the methods of a class are complex together, or very much so.
const FEW: usize = 5;
const HIGH_COMPLEXITY: u64 = 31;
const VERY_HIGH_COMPLEXITY: u64 = 47;

/// How complex the methods and constructors of a class are together.
fn total_complexity(class: &SyntaxNode) -> u64 {
    let how = Cyclo {
        operators_everywhere: false,
        operators: true,
        asserts: false,
        switch_as_one: false,
        throws: true,
        lambdas: false,
    };
    operations(class)
        .iter()
        .map(|operation| cyclomatic(operation_body(operation).as_ref(), how))
        .sum()
}

/// Whether `part` is less than a third of `whole`; none of nothing is.
fn is_below_a_third(part: usize, whole: usize) -> bool {
    part == 0 || 3 * part < whole
}

fn percent(part: usize, whole: usize) -> usize {
    (100 * part).checked_div(whole).unwrap_or(0)
}

// --- God classes ---------------------------------------------------------------

/// A class that does much of a program's work by itself: its methods are
/// complex, have little to do with each other, and work on the data of
/// other classes.
pub(crate) struct GodClass;

static GOD_META: RuleMeta = RuleMeta::new(
    "god-class",
    "a class should not do the work of others besides much of its own",
)
.pmd("design", "GodClass")
.opt_in();

/// Whether a type declares the class that an expression is in, leaving
/// aside lambdas.
fn is_class_around(expr: &SyntaxNode, class: Option<&SyntaxNode>) -> bool {
    let around = ast::enclosing_type(expr);
    around.is_some() && around.as_ref() == class
}

/// Whether an expression is `this`, `super` or `Outer.this`.
fn names_this(expr: &SyntaxNode, keyword: SyntaxKind) -> bool {
    expr.kind() == keyword
}

/// Whether a field access or method call reaches for the data of another
/// class: a field that is not its own, or a getter or setter.
fn is_foreign_access(types: &Types, node: &SyntaxNode) -> bool {
    let Some(receiver) = ast::receiver(node) else {
        return false;
    };
    let receiver = ast::unparenthesized(&receiver);
    if names_this(&receiver, THIS_EXPR) {
        return false;
    }
    if node.kind() == METHOD_CALL {
        return ast::call(node).is_some_and(|(name, args)| {
            let has_args = !ast::arguments(&args).is_empty();
            let is_property = |prefix: &str| {
                (name.text().strip_prefix(prefix))
                    .is_some_and(|rest| rest.starts_with(char::is_uppercase))
            };
            if has_args {
                return is_property("set");
            }
            (is_property("get") || is_property("is"))
                && types
                    .resolve(node, false)
                    .is_none_or(|call| call.method.returns != Type::Primitive("void"))
        });
    }
    if names_this(&receiver, SUPER_EXPR) || types.class_named(&receiver).is_some() {
        return false;
    }
    let Some(field) = types.referenced(node) else {
        return false;
    };
    field.is_field
        && field.node.is_none_or(|variable| {
            let class = variable
                .ancestors()
                .skip(1)
                .find(|node| node.kind().is_type_decl() || is_anonymous(node));
            let is_static = variable
                .parent()
                .is_some_and(|field| ast::has_modifier(&field, STATIC_KW));
            !is_static && !is_class_around(node, class.as_ref())
        })
}

/// How many of the pairs of a class's methods use a field of it together,
/// and how many pairs there are.
fn connected_pairs(types: &Types, class: &SyntaxNode) -> (usize, usize) {
    let methods: Vec<SyntaxNode> = ast::members(class)
        .into_iter()
        .filter(|member| member.kind() == METHOD_DECL)
        .collect();
    let fields: HashSet<TextRange> = ast::fields(class)
        .iter()
        .map(SyntaxNode::text_range)
        .collect();
    let used: Vec<HashSet<TextRange>> = methods
        .iter()
        .map(|method| {
            method
                .descendants()
                .filter(|node| matches!(node.kind(), NAME_EXPR | FIELD_ACCESS))
                .filter_map(|node| types.referenced(&node)?.node)
                .map(|variable| variable.text_range())
                .filter(|variable| fields.contains(variable))
                .collect()
        })
        .collect();
    let mut users: HashMap<TextRange, Vec<usize>> = HashMap::new();
    for (method, fields) in used.iter().enumerate() {
        for field in fields {
            users.entry(*field).or_default().push(method);
        }
    }
    // For each method, the last one it was found to be connected with.
    let mut last_with = vec![usize::MAX; methods.len()];
    let mut connected = 0;
    for (method, fields) in used.iter().enumerate() {
        for other in fields.iter().flat_map(|field| &users[field]) {
            if *other > method && last_with[*other] != method {
                last_with[*other] = method;
                connected += 1;
            }
        }
    }
    let count = methods.len();
    (connected, count * count.saturating_sub(1) / 2)
}

impl Rule for GodClass {
    fn meta(&self) -> &'static RuleMeta {
        &GOD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let complexity = total_complexity(node);
        if complexity < VERY_HIGH_COMPLEXITY {
            return;
        }
        let types = ctx.types();
        let foreign = node
            .descendants()
            .filter(|node| matches!(node.kind(), FIELD_ACCESS | METHOD_CALL))
            .filter(|node| is_foreign_access(types, node))
            .count();
        if foreign <= FEW {
            return;
        }
        let (connected, pairs) = connected_pairs(types, node);
        if is_below_a_third(connected, pairs) {
            let message = format!(
                "this class seems to do too much: its methods have a total complexity of {complexity}, use data of other classes {foreign} times, and only {}% of their pairs share a field",
                percent(connected, pairs)
            );
            report_at_name(&GOD_META, node, message, out);
        }
    }
}

// --- Data classes --------------------------------------------------------------

/// A class that holds data and does nothing with it: public fields, getters
/// and setters. What is done with the data is elsewhere, and may belong
/// here.
pub(crate) struct DataClass;

static DATA_META: RuleMeta = RuleMeta::new(
    "data-class",
    "a class should do something with the data it holds",
)
.pmd("design", "DataClass")
.opt_in();

impl Rule for DataClass {
    fn meta(&self) -> &'static RuleMeta {
        &DATA_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL, ENUM_DECL, RECORD_DECL, NEW_EXPR, ENUM_CONSTANT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !node.kind().is_type_decl() && !is_anonymous(node) {
            return;
        }
        let members = ast::members(node);
        let public_fields: usize = members
            .iter()
            .filter(|member| member.kind() == FIELD_DECL && is_public(member))
            .map(|field| {
                let children = field.children();
                children
                    .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                    .count()
            })
            .sum();
        let properties = ast::properties(node);
        let (mut accessors, mut visible, mut working) = (0, 0, 0);
        for method in members.iter().filter(|m| m.kind() == METHOD_DECL) {
            let is_accessor = ast::is_property_accessor(method, &properties);
            accessors += usize::from(is_accessor);
            if !ast::has_modifier(method, PRIVATE_KW) {
                visible += 1;
                working += usize::from(!is_accessor);
            }
        }
        let data = public_fields + accessors;
        if data < 4 || !is_below_a_third(working, visible) {
            return;
        }
        let complexity = total_complexity(node);
        let is_simple =
            complexity < HIGH_COMPLEXITY || data > FEW && complexity < VERY_HIGH_COMPLEXITY;
        if !is_simple {
            return;
        }
        if let Some((range, name)) = type_label(node) {
            out.push(Diagnostic::new(
                &DATA_META,
                range,
                format!(
                    "{name} mostly holds data: it has {public_fields} public fields and {accessors} getters and setters, and {working} of its {visible} visible methods do more"
                ),
            ));
        }
    }
}

// --- Coupling ------------------------------------------------------------------

/// A class that declares its fields, variables, parameters and results with
/// many different types: a change to any of them can reach it.
pub(crate) struct CouplingBetweenObjects;

static COUPLING_META: RuleMeta = RuleMeta::new(
    "coupling-between-objects",
    "a class should not use too many other types",
)
.pmd("design", "CouplingBetweenObjects")
.opt_in()
.options(&[OptionSpec {
    name: "threshold",
    default: OptionDefault::Int(20),
    help: "the most types that the fields, local variables, parameters and return types of a class may have, not counting primitive types and those of `java.lang`",
}]);

/// Whether a type is primitive, or a class of `java.lang` itself, or an
/// array of them.
fn is_basic(ty: &Type) -> bool {
    match ty {
        Type::Array(element) => is_basic(element),
        Type::Class(name, _) => name
            .strip_prefix("java.lang.")
            .is_some_and(|rest| rest.starts_with(char::is_uppercase)),
        Type::Primitive(_) => true,
        _ => false,
    }
}

/// Whether a parameter is one of a method or constructor.
fn is_of_method(param: &SyntaxNode) -> bool {
    param
        .ancestors()
        .nth(2)
        .is_some_and(|owner| matches!(owner.kind(), METHOD_DECL | CONSTRUCTOR_DECL))
}

impl Rule for CouplingBetweenObjects {
    fn meta(&self) -> &'static RuleMeta {
        &COUPLING_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let types = ctx.types();
        let this = types.declared_by(node);
        let mut used: HashSet<Type> = HashSet::new();
        let mut walk = node.preorder();
        while let Some(event) = walk.next() {
            let WalkEvent::Enter(part) = event else {
                continue;
            };
            let ty = match part.kind() {
                // What a class inside declares counts for that. An enum or
                // a record has no limit of its own.
                CLASS_DECL | INTERFACE_DECL if part != *node => {
                    walk.skip_subtree();
                    continue;
                }
                LOCAL_VAR_DECL | RESOURCE if is_var(&part) => None,
                METHOD_DECL | FIELD_DECL | LOCAL_VAR_DECL | RESOURCE => {
                    ast::declared_type(&part).map(|ty| types.written(&ty))
                }
                PARAM if is_of_method(&part) => ast::declared_type(&part).map(|ty| {
                    let ty = types.written(&ty);
                    match child_token(&part, ELLIPSIS) {
                        Some(_) => ty.array(),
                        None => ty,
                    }
                }),
                _ => None,
            };
            if let Some(ty) = ty
                && !is_basic(&ty)
                && (this.class_name().is_none() || ty.class_name() != this.class_name())
            {
                used.insert(ty);
            }
        }
        let threshold = limit(ctx, "threshold");
        if used.len() > threshold {
            let message = format!(
                "this class declares its fields, variables and methods with {} different types; the limit is {threshold}",
                used.len()
            );
            report_at_name(&COUPLING_META, node, message, out);
        }
    }
}
