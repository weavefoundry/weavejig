//! Rules that measure code and report what is over a limit: too many
//! paths through a method, too many statements, too many members.
//!
//! The measures themselves are in `complexity.rs`. Checkstyle and PMD
//! both have rules for most of them; where the two count alike one rule
//! here mirrors both, and where they do not there are two.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange, child_node, child_token};

use super::complexity::{self, Cyclo, NPath};
use crate::ast;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// Whether a list option names `flag`, however it is spelled:
/// `ignore-boolean-paths` or PMD's `ignoreBooleanPaths`.
fn has_flag(ctx: &Context<'_>, option: &str, flag: &str) -> bool {
    let plain = |text: &str| text.replace(['-', '_'], "").to_ascii_lowercase();
    ctx.options
        .list(option)
        .iter()
        .any(|listed| plain(listed) == plain(flag))
}

/// What PMD calls a declaration in its messages, and WeaveJig after it.
fn kind_name(node: &SyntaxNode) -> &'static str {
    match node.kind() {
        CLASS_DECL => "class",
        INTERFACE_DECL => "interface",
        ENUM_DECL => "enum",
        RECORD_DECL => "record",
        ANNOTATION_TYPE_DECL => "annotation",
        CONSTRUCTOR_DECL => "constructor",
        INITIALIZER_BLOCK => "initializer",
        _ => "method",
    }
}

/// The methods and constructors of a type, as PMD measures them: with or
/// without a body, but not the compact constructor of a record.
pub(super) fn operations(ty: &SyntaxNode) -> Vec<SyntaxNode> {
    ast::members(ty)
        .into_iter()
        .filter(|member| match member.kind() {
            METHOD_DECL => true,
            CONSTRUCTOR_DECL => child_node(member, PARAM_LIST).is_some(),
            _ => false,
        })
        .collect()
}

// --- Cyclomatic complexity, as PMD counts it ---------------------------------

/// A method with many branches is hard to read and hard to test: every
/// branch is another case to keep in mind. PMD counts one for the method
/// and one for each `if`, loop, `case`, `catch` and conditional expression,
/// and one for each `&&` and `||` in their conditions. A class is reported
/// too when its methods together reach a limit of their own.
pub(crate) struct CyclomaticComplexityPmd;

static CYCLO_PMD_META: RuleMeta = RuleMeta::new(
    "cyclomatic-complexity-pmd",
    "methods should not have too many branches, nor the methods of a class together",
)
.pmd("design", "CyclomaticComplexity")
.opt_in()
.options(&[
    OptionSpec {
        name: "class-report-level",
        default: OptionDefault::Int(80),
        help: "the total complexity of its methods at which a class is reported",
    },
    OptionSpec {
        name: "method-report-level",
        default: OptionDefault::Int(10),
        help: "the complexity at which a method is reported",
    },
    OptionSpec {
        name: "cyclo-options",
        default: OptionDefault::List(&[]),
        help: "`consider-assert` to count `assert` statements, `ignore-boolean-paths` not to count `&&` and `||`",
    },
]);

impl Rule for CyclomaticComplexityPmd {
    fn meta(&self) -> &'static RuleMeta {
        &CYCLO_PMD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[
            CLASS_DECL,
            INTERFACE_DECL,
            ENUM_DECL,
            RECORD_DECL,
            ANNOTATION_TYPE_DECL,
            NEW_EXPR,
            ENUM_CONSTANT,
        ]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !node.kind().is_type_decl() && !is_anonymous(node) {
            return;
        }
        let how = Cyclo {
            operators_everywhere: false,
            operators: !has_flag(ctx, "cyclo-options", "ignore-boolean-paths"),
            asserts: has_flag(ctx, "cyclo-options", "consider-assert"),
            switch_as_one: false,
            throws: true,
            lambdas: false,
        };
        let method_level = ctx.options.int("method-report-level");
        let (mut total, mut highest) = (0, 0);
        for operation in operations(node) {
            let body = complexity::operation_body(&operation);
            let value = complexity::cyclomatic(body.as_ref(), how);
            total += value;
            highest = highest.max(value);
            if value as i64 >= method_level
                && let Some(name) = ast::name(&operation)
            {
                out.push(Diagnostic::new(
                    &CYCLO_PMD_META,
                    name.text_range(),
                    format!(
                        "the {} `{}` has a cyclomatic complexity of {value}; the limit is {}",
                        kind_name(&operation),
                        name.text(),
                        method_level - 1
                    ),
                ));
            }
        }
        let class_level = ctx.options.int("class-report-level");
        if total as i64 >= class_level
            && !ast::is_interface(node)
            && let Some((range, name)) = type_label(node)
        {
            out.push(Diagnostic::new(
                &CYCLO_PMD_META,
                range,
                format!(
                    "the methods of {name} have a total cyclomatic complexity of {total} (highest {highest}); the limit is {}",
                    class_level - 1
                ),
            ));
        }
    }
}

/// Where a type is reported, and what it is called in a message: a named
/// type at its name, an anonymous class at its `new`.
pub(super) fn type_label(node: &SyntaxNode) -> Option<(TextRange, String)> {
    if node.kind() == NEW_EXPR {
        let new = child_token(node, NEW_KW)?;
        return Some((new.text_range(), "the anonymous class".to_string()));
    }
    let name = ast::name(node)?;
    let what = match node.kind() {
        ENUM_CONSTANT => "enum constant",
        _ => kind_name(node),
    };
    Some((name.text_range(), format!("the {what} `{}`", name.text())))
}

/// Whether a node is an anonymous class or an enum constant with a body.
pub(super) fn is_anonymous(node: &SyntaxNode) -> bool {
    matches!(node.kind(), NEW_EXPR | ENUM_CONSTANT) && child_node(node, CLASS_BODY).is_some()
}

// --- Cyclomatic complexity, as Checkstyle counts it ---------------------------

/// The same measure as Checkstyle takes it: one for the method, and one
/// for each `if`, loop, `case`, `catch`, conditional expression, `&&` and
/// `||` in it, wherever the operators stand. Lambdas in a method are part
/// of it; classes in it are not.
pub(crate) struct CyclomaticComplexity;

static CYCLO_META: RuleMeta = RuleMeta::new(
    "cyclomatic-complexity",
    "methods should not have too many branches",
)
.checkstyle("CyclomaticComplexity")
.opt_in()
.options(&[
    OptionSpec {
        name: "max",
        default: OptionDefault::Int(10),
        help: "the highest complexity a method may have",
    },
    OptionSpec {
        name: "switch-block-as-single-decision-point",
        default: OptionDefault::Bool(false),
        help: "count a `switch` once, however many cases it has",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "while",
            "do",
            "for",
            "if",
            "switch",
            "case",
            "catch",
            "conditional",
            "and",
            "or",
            "when",
        ]),
        help: "what counts as a branch: `while`, `do`, `for`, `if`, `switch`, `case`, `catch`, `conditional` (`?:`), `and` (`&&`), `or` (`||`), `when`",
    },
]);

/// The code Checkstyle measures as one piece: a method or constructor
/// with a body, or an initializer.
fn is_checkstyle_operation(node: &SyntaxNode) -> bool {
    match node.kind() {
        // The elements of an annotation type are not methods to Checkstyle.
        METHOD_DECL => ast::owner(node).is_none_or(|owner| owner.kind() != ANNOTATION_TYPE_DECL),
        CONSTRUCTOR_DECL | INITIALIZER_BLOCK => true,
        _ => false,
    }
}

/// Where Checkstyle reports a declaration: at its first token, which may
/// be an annotation or a modifier.
fn first_token_range(node: &SyntaxNode) -> TextRange {
    weavejig_syntax::first_token(node).map_or(node.text_range(), |token| token.text_range())
}

impl Rule for CyclomaticComplexity {
    fn meta(&self) -> &'static RuleMeta {
        &CYCLO_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL, CONSTRUCTOR_DECL, INITIALIZER_BLOCK]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_checkstyle_operation(node) {
            return;
        }
        let body = complexity::operation_body(node);
        let tokens = ctx.options.list("tokens");
        let counts = |name: &str| tokens.iter().any(|token| token == name);
        let value = complexity::cyclomatic_tokens(
            body.as_ref(),
            ctx.options.bool("switch-block-as-single-decision-point"),
            &counts,
        );
        let max = ctx.options.int("max");
        if value as i64 > max {
            out.push(Diagnostic::new(
                &CYCLO_META,
                first_token_range(node),
                format!("cyclomatic complexity of {value}; the limit is {max}"),
            ));
        }
    }
}

// --- NPath complexity ---------------------------------------------------------

/// NPath counts the ways through a method from its start to its end: two
/// `if` statements one after the other make four, where cyclomatic
/// complexity counts three. It grows fast, and a method with hundreds of
/// paths cannot be tested path by path.
pub(crate) struct NPathComplexityPmd;

static NPATH_PMD_META: RuleMeta = RuleMeta::new(
    "npath-complexity-pmd",
    "methods should not have too many paths through them",
)
.pmd("design", "NPathComplexity")
.opt_in()
.options(&[OptionSpec {
    name: "report-level",
    default: OptionDefault::Int(200),
    help: "the number of paths at which a method is reported",
}]);

impl Rule for NPathComplexityPmd {
    fn meta(&self) -> &'static RuleMeta {
        &NPATH_PMD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[
            CLASS_DECL,
            INTERFACE_DECL,
            ENUM_DECL,
            RECORD_DECL,
            ANNOTATION_TYPE_DECL,
            NEW_EXPR,
            ENUM_CONSTANT,
        ]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !node.kind().is_type_decl() && !is_anonymous(node) {
            return;
        }
        let level = ctx.options.int("report-level");
        for operation in operations(node) {
            let body = complexity::operation_body(&operation);
            let value = body.map_or(1, |body| complexity::npath(&body, NPath::Pmd));
            if value >= level.max(0) as u128
                && let Some(name) = ast::name(&operation)
            {
                out.push(Diagnostic::new(
                    &NPATH_PMD_META,
                    name.text_range(),
                    format!(
                        "the {} `{}` has an NPath complexity of {value}; the limit is {}",
                        kind_name(&operation),
                        name.text(),
                        level - 1
                    ),
                ));
            }
        }
    }
}

/// NPath as Checkstyle counts it.
pub(crate) struct NPathComplexity;

static NPATH_META: RuleMeta = RuleMeta::new(
    "npath-complexity",
    "methods should not have too many paths through them",
)
.checkstyle("NPathComplexity")
.opt_in()
.options(&[OptionSpec {
    name: "max",
    default: OptionDefault::Int(200),
    help: "the most paths a method may have",
}]);

impl Rule for NPathComplexity {
    fn meta(&self) -> &'static RuleMeta {
        &NPATH_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL, CONSTRUCTOR_DECL, INITIALIZER_BLOCK]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_checkstyle_operation(node) {
            return;
        }
        let Some(body) = complexity::operation_body(node) else {
            return;
        };
        let value = complexity::npath(&body, NPath::Checkstyle);
        let max = ctx.options.int("max");
        if value > max.max(0) as u128 {
            out.push(Diagnostic::new(
                &NPATH_META,
                first_token_range(node),
                format!("NPath complexity of {value}; the limit is {max}"),
            ));
        }
    }
}

// --- Counting members and imports -----------------------------------------------

/// Reads a non-negative limit from an option.
pub(super) fn limit(ctx: &Context<'_>, option: &str) -> usize {
    usize::try_from(ctx.options.int(option)).unwrap_or(0)
}

/// Where a class is reported: at its name.
pub(super) fn report_at_name(
    meta: &'static RuleMeta,
    node: &SyntaxNode,
    message: String,
    out: &mut Vec<Diagnostic>,
) {
    if let Some(name) = ast::name(node) {
        out.push(Diagnostic::new(meta, name.text_range(), message));
    }
}

/// Whether a method is a getter or setter: named `get…`, `set…` or `is…`,
/// with at most one statement.
fn is_accessor(method: &SyntaxNode) -> bool {
    let name = ast::name_text(method);
    ["get", "set", "is"]
        .iter()
        .any(|prefix| name.starts_with(prefix))
        && ast::body(method).is_none_or(|body| ast::statements(&body).len() <= 1)
}

/// Whether a member is public, written so or implied by an interface.
pub(super) fn is_public(member: &SyntaxNode) -> bool {
    ast::has_modifier(member, PUBLIC_KW)
        || member.kind() == ENUM_CONSTANT
        || (ast::owner(member).is_some_and(|owner| ast::is_interface(&owner))
            && !ast::has_modifier(member, PRIVATE_KW))
}

/// Whether a field is a constant: `static` and `final`, written so or
/// implied by an interface.
fn is_constant(field: &SyntaxNode) -> bool {
    ast::owner(field).is_some_and(|owner| ast::is_interface(&owner))
        || (ast::has_modifier(field, STATIC_KW) && ast::has_modifier(field, FINAL_KW))
}

/// A class with many methods does many things; it is likely several
/// classes in one. Getters and setters are not counted.
pub(crate) struct TooManyMethods;

static TOO_MANY_METHODS_META: RuleMeta = RuleMeta::new(
    "too-many-methods",
    "classes should not have too many methods",
)
.pmd("design", "TooManyMethods")
.opt_in()
.options(&[OptionSpec {
    name: "maxmethods",
    default: OptionDefault::Int(10),
    help: "the most methods a class or interface may have, not counting getters and setters",
}]);

impl Rule for TooManyMethods {
    fn meta(&self) -> &'static RuleMeta {
        &TOO_MANY_METHODS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL, INTERFACE_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let count = ast::members(node)
            .iter()
            .filter(|member| member.kind() == METHOD_DECL && !is_accessor(member))
            .count();
        let max = limit(ctx, "maxmethods");
        if count > max {
            report_at_name(
                &TOO_MANY_METHODS_META,
                node,
                format!(
                    "this class has {count} methods besides getters and setters; the limit is {max}"
                ),
                out,
            );
        }
    }
}

/// Static imports bring names in without saying where they come from; with
/// many of them, a reader cannot tell what a bare name refers to.
pub(crate) struct TooManyStaticImports;

static TOO_MANY_STATIC_IMPORTS_META: RuleMeta = RuleMeta::new(
    "too-many-static-imports",
    "files should not have too many static imports",
)
.pmd("codestyle", "TooManyStaticImports")
.opt_in()
.options(&[OptionSpec {
    name: "maximum-static-imports",
    default: OptionDefault::Int(4),
    help: "the most static imports a file may have",
}]);

impl Rule for TooManyStaticImports {
    fn meta(&self) -> &'static RuleMeta {
        &TOO_MANY_STATIC_IMPORTS_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let statics: Vec<SyntaxNode> = ast::imports(ctx.root)
            .into_iter()
            .filter(|(_, import)| import.is_static)
            .map(|(node, _)| node)
            .collect();
        let max = limit(ctx, "maximum-static-imports");
        if statics.len() > max {
            out.push(Diagnostic::new(
                &TOO_MANY_STATIC_IMPORTS_META,
                statics[0].text_range(),
                format!(
                    "this file has {} static imports; the limit is {max}",
                    statics.len()
                ),
            ));
        }
    }
}

/// A file that imports many classes depends on many classes, and changes
/// whenever any of them does.
pub(crate) struct ExcessiveImports;

static EXCESSIVE_IMPORTS_META: RuleMeta = RuleMeta::new(
    "excessive-imports",
    "files should not have too many imports",
)
.pmd("design", "ExcessiveImports")
.opt_in()
.options(&[OptionSpec {
    name: "minimum",
    default: OptionDefault::Int(30),
    help: "the number of imports from which a file is reported",
}]);

impl Rule for ExcessiveImports {
    fn meta(&self) -> &'static RuleMeta {
        &EXCESSIVE_IMPORTS_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let imports = ast::imports(ctx.root);
        let minimum = limit(ctx, "minimum");
        if let Some((first, _)) = imports.first()
            && imports.len() >= minimum
        {
            out.push(Diagnostic::new(
                &EXCESSIVE_IMPORTS_META,
                first.text_range(),
                format!(
                    "this file has {} imports; {minimum} or more is too many",
                    imports.len()
                ),
            ));
        }
    }
}

/// Every public member is something callers may come to depend on, and
/// something to test. A class with very many is hard to change. Constants
/// are not counted.
pub(crate) struct ExcessivePublicCount;

static EXCESSIVE_PUBLIC_COUNT_META: RuleMeta = RuleMeta::new(
    "excessive-public-count",
    "classes should not have too many public members",
)
.pmd("design", "ExcessivePublicCount")
.opt_in()
.options(&[OptionSpec {
    name: "minimum",
    default: OptionDefault::Int(45),
    help: "the number of public members from which a class is reported",
}]);

impl Rule for ExcessivePublicCount {
    fn meta(&self) -> &'static RuleMeta {
        &EXCESSIVE_PUBLIC_COUNT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        crate::ast::TYPE_DECLS
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // A declaration counts once, however many variables it declares.
        let count = ast::members(node)
            .iter()
            .filter(|member| is_public(member))
            .filter(|member| member.kind() != FIELD_DECL || !is_constant(member))
            .count();
        let minimum = limit(ctx, "minimum");
        if count >= minimum && count > 0 {
            report_at_name(
                &EXCESSIVE_PUBLIC_COUNT_META,
                node,
                format!(
                    "this {} has {count} public members; {minimum} or more is too many",
                    kind_name(node)
                ),
                out,
            );
        }
    }
}

/// A class with many fields holds many things at once; some of them
/// likely belong together in a class of their own. Neither `static` nor
/// `final` fields are counted.
pub(crate) struct TooManyFields;

static TOO_MANY_FIELDS_META: RuleMeta = RuleMeta::new(
    "too-many-fields",
    "classes should not have too many fields",
)
.pmd("design", "TooManyFields")
.opt_in()
.options(&[OptionSpec {
    name: "maxfields",
    default: OptionDefault::Int(15),
    help: "the most field declarations a class may have, not counting `static` or `final` ones",
}]);

impl Rule for TooManyFields {
    fn meta(&self) -> &'static RuleMeta {
        &TOO_MANY_FIELDS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // A declaration counts once, however many variables it declares.
        let count = ast::members(node)
            .iter()
            .filter(|member| member.kind() == FIELD_DECL)
            .filter(|field| {
                !ast::has_modifier(field, STATIC_KW) && !ast::has_modifier(field, FINAL_KW)
            })
            .count();
        let max = limit(ctx, "maxfields");
        if count > max {
            report_at_name(
                &TOO_MANY_FIELDS_META,
                node,
                format!(
                    "this class declares {count} fields that are neither `static` nor `final`; the limit is {max}"
                ),
                out,
            );
        }
    }
}

// --- Nesting --------------------------------------------------------------------

/// Whether an `if` is the `else` branch of another: `else if`.
fn is_else_if(node: &SyntaxNode) -> bool {
    node.kind() == IF_STMT
        && node.parent().is_some_and(|parent| {
            parent.kind() == IF_STMT && complexity::if_branches(&parent).1.as_ref() == Some(node)
        })
}

/// An `if` inside an `if` inside an `if` is hard to follow: the reader has
/// to keep every condition in mind at once. An `else if` is not nested
/// deeper than the `if` it continues.
pub(crate) struct AvoidDeeplyNestedIfStmts;

static DEEPLY_NESTED_IF_META: RuleMeta = RuleMeta::new(
    "avoid-deeply-nested-if-stmts",
    "`if` statements should not be nested too deep",
)
.pmd("design", "AvoidDeeplyNestedIfStmts")
.opt_in()
.options(&[OptionSpec {
    name: "problem-depth",
    default: OptionDefault::Int(3),
    help: "the depth of nesting at which an `if` is reported; the ones nested deeper in it are not",
}]);

impl Rule for AvoidDeeplyNestedIfStmts {
    fn meta(&self) -> &'static RuleMeta {
        &DEEPLY_NESTED_IF_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[IF_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if is_else_if(node) {
            return;
        }
        let depth = node
            .ancestors()
            .filter(|ancestor| ancestor.kind() == IF_STMT && !is_else_if(ancestor))
            .count();
        if depth != limit(ctx, "problem-depth") {
            return;
        }
        if let Some(keyword) = child_token(node, IF_KW) {
            out.push(Diagnostic::new(
                &DEEPLY_NESTED_IF_META,
                keyword.text_range(),
                format!("this `if` is nested {depth} deep"),
            ));
        }
    }
}

// --- Cognitive complexity -------------------------------------------------------

/// Code with many branches, nested deep, and conditions mixing `&&` with
/// `||` takes effort to follow. Unlike cyclomatic complexity, this weighs
/// nesting: an `if` three levels deep costs more than one at the top.
pub(crate) struct CognitiveComplexity;

static COGNITIVE_META: RuleMeta = RuleMeta::new(
    "cognitive-complexity",
    "methods should not be too hard to understand",
)
.pmd("design", "CognitiveComplexity")
.opt_in()
.options(&[OptionSpec {
    name: "report-level",
    default: OptionDefault::Int(15),
    help: "the cognitive complexity at which a method is reported",
}]);

impl Rule for CognitiveComplexity {
    fn meta(&self) -> &'static RuleMeta {
        &COGNITIVE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[
            CLASS_DECL,
            INTERFACE_DECL,
            ENUM_DECL,
            RECORD_DECL,
            ANNOTATION_TYPE_DECL,
            NEW_EXPR,
            ENUM_CONSTANT,
        ]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !node.kind().is_type_decl() && !is_anonymous(node) {
            return;
        }
        let level = ctx.options.int("report-level").max(0) as u64;
        for operation in operations(node) {
            let Some(body) = complexity::operation_body(&operation) else {
                continue;
            };
            let Some(name) = ast::name(&operation) else {
                continue;
            };
            let value = complexity::cognitive(&body, &complexity::Operation::of(&operation));
            if value >= level {
                out.push(Diagnostic::new(
                    &COGNITIVE_META,
                    name.text_range(),
                    format!(
                        "the {} `{}` has a cognitive complexity of {value}; the limit is {}",
                        kind_name(&operation),
                        name.text(),
                        level.saturating_sub(1)
                    ),
                ));
            }
        }
    }
}

// --- Counting statements --------------------------------------------------------

/// A long method or class does a lot, and is hard to take in. Counting
/// statements and declarations, rather than lines, measures that whatever
/// the layout and the comments.
pub(crate) struct NcssCount;

static NCSS_PMD_META: RuleMeta = RuleMeta::new(
    "ncss-count",
    "methods and classes should not have too many statements",
)
.pmd("design", "NcssCount")
.opt_in()
.options(&[
    OptionSpec {
        name: "method-report-level",
        default: OptionDefault::Int(60),
        help: "the number of statements at which a method is reported",
    },
    OptionSpec {
        name: "class-report-level",
        default: OptionDefault::Int(1500),
        help: "the number of statements at which a class is reported",
    },
    OptionSpec {
        name: "ncss-options",
        default: OptionDefault::List(&[]),
        help: "`count-imports` to count the file's `package` and `import` declarations in each class",
    },
]);

impl Rule for NcssCount {
    fn meta(&self) -> &'static RuleMeta {
        &NCSS_PMD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[
            CLASS_DECL,
            INTERFACE_DECL,
            ENUM_DECL,
            RECORD_DECL,
            ANNOTATION_TYPE_DECL,
            NEW_EXPR,
            ENUM_CONSTANT,
        ]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !node.kind().is_type_decl() && !is_anonymous(node) {
            return;
        }
        let per_type = if has_flag(ctx, "ncss-options", "count-imports") {
            ctx.root
                .children()
                .filter(|child| matches!(child.kind(), PACKAGE_DECL | IMPORT_DECL))
                .count() as u64
        } else {
            0
        };
        let how = complexity::Ncss {
            checkstyle: false,
            per_type,
        };
        let method_level = ctx.options.int("method-report-level").max(0) as u64;
        for operation in operations(node) {
            let value = complexity::ncss_operation(&operation, how);
            if value >= method_level
                && let Some(name) = ast::name(&operation)
            {
                out.push(Diagnostic::new(
                    &NCSS_PMD_META,
                    name.text_range(),
                    format!(
                        "the {} `{}` has {value} statements; the limit is {}",
                        kind_name(&operation),
                        name.text(),
                        method_level.saturating_sub(1)
                    ),
                ));
            }
        }
        let body = if node.kind().is_type_decl() {
            node.clone()
        } else {
            child_node(node, CLASS_BODY).unwrap_or_else(|| node.clone())
        };
        let value = complexity::ncss_type(&body, how);
        let class_level = ctx.options.int("class-report-level").max(0) as u64;
        if value >= class_level
            && let Some((range, name)) = type_label(node)
        {
            out.push(Diagnostic::new(
                &NCSS_PMD_META,
                range,
                format!(
                    "{name} has {value} statements; the limit is {}",
                    class_level.saturating_sub(1)
                ),
            ));
        }
    }
}

/// The same measure as Checkstyle takes it, which reports a whole file too,
/// and records against a lower limit than classes.
pub(crate) struct JavaNcss;

static JAVA_NCSS_META: RuleMeta = RuleMeta::new(
    "java-ncss",
    "methods, classes and files should not have too many statements",
)
.checkstyle("JavaNCSS")
.opt_in()
.options(&[
    OptionSpec {
        name: "method-maximum",
        default: OptionDefault::Int(50),
        help: "the most statements a method, constructor or initializer may have",
    },
    OptionSpec {
        name: "class-maximum",
        default: OptionDefault::Int(1500),
        help: "the most statements a class may have",
    },
    OptionSpec {
        name: "record-maximum",
        default: OptionDefault::Int(150),
        help: "the most statements a record may have",
    },
    OptionSpec {
        name: "file-maximum",
        default: OptionDefault::Int(2000),
        help: "the most statements a file may have",
    },
]);

const CHECKSTYLE_NCSS: complexity::Ncss = complexity::Ncss {
    checkstyle: true,
    per_type: 0,
};

impl Rule for JavaNcss {
    fn meta(&self) -> &'static RuleMeta {
        &JAVA_NCSS_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let value: u64 = ctx
            .root
            .children()
            .map(|child| match child.kind() {
                PACKAGE_DECL | IMPORT_DECL => 1,
                kind if kind.is_type_decl() => complexity::ncss_type(&child, CHECKSTYLE_NCSS),
                _ => 0,
            })
            .sum();
        let max = ctx.options.int("file-maximum").max(0) as u64;
        if value > max
            && let Some(first) = weavejig_syntax::first_token(ctx.root)
        {
            out.push(Diagnostic::new(
                &JAVA_NCSS_META,
                first.text_range(),
                format!("this file has {value} statements; the limit is {max}"),
            ));
        }
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let (value, option, what) = match node.kind() {
            METHOD_DECL | CONSTRUCTOR_DECL | INITIALIZER_BLOCK
                if !node
                    .ancestors()
                    .any(|ancestor| ancestor.kind() == ANNOTATION_TYPE_DECL) =>
            {
                (
                    complexity::ncss_operation(node, CHECKSTYLE_NCSS),
                    "method-maximum",
                    kind_name(node),
                )
            }
            CLASS_DECL => (
                complexity::ncss_type(node, CHECKSTYLE_NCSS),
                "class-maximum",
                "class",
            ),
            RECORD_DECL => (
                complexity::ncss_type(node, CHECKSTYLE_NCSS),
                "record-maximum",
                "record",
            ),
            _ => return,
        };
        let max = ctx.options.int(option).max(0) as u64;
        if value > max {
            out.push(Diagnostic::new(
                &JAVA_NCSS_META,
                first_token_range(node),
                format!("this {what} has {value} statements; the limit is {max}"),
            ));
        }
    }
}

// --- Boolean expressions --------------------------------------------------------

/// Whether a kind of node is an expression.
fn is_expression(kind: weavejig_syntax::SyntaxKind) -> bool {
    matches!(
        kind,
        LITERAL
            | NAME_EXPR
            | FIELD_ACCESS
            | METHOD_CALL
            | ARRAY_ACCESS
            | THIS_EXPR
            | SUPER_EXPR
            | PAREN_EXPR
            | PREFIX_EXPR
            | POSTFIX_EXPR
            | BINARY_EXPR
            | INSTANCEOF_EXPR
            | ASSIGN_EXPR
            | CONDITIONAL_EXPR
            | CAST_EXPR
            | LAMBDA_EXPR
            | METHOD_REF
            | NEW_EXPR
            | ARRAY_CREATION_EXPR
            | CLASS_LITERAL
            | SWITCH_EXPR
    )
}

/// Whether an expression is one Checkstyle measures on its own: one that
/// is not part of a larger expression, or an argument, an array index or
/// the body of a lambda.
fn is_whole_expression(node: &SyntaxNode) -> bool {
    if !is_expression(node.kind()) {
        return false;
    }
    let Some(parent) = node.parent() else {
        return false;
    };
    !is_expression(parent.kind())
        || parent.kind() == LAMBDA_EXPR
        || (parent.kind() == ARRAY_ACCESS && parent.children().next().as_ref() != Some(node))
}

/// The token Checkstyle places an expression at: its operator, or for
/// other expressions their first token.
fn expression_token(expr: &SyntaxNode) -> Option<weavejig_syntax::SyntaxToken> {
    let token = |kinds: &[weavejig_syntax::SyntaxKind]| {
        expr.children_with_tokens()
            .filter_map(weavejig_syntax::NodeOrToken::into_token)
            .find(|token| kinds.contains(&token.kind()))
    };
    match expr.kind() {
        BINARY_EXPR | ASSIGN_EXPR | INSTANCEOF_EXPR | PREFIX_EXPR | POSTFIX_EXPR => expr
            .children_with_tokens()
            .filter_map(weavejig_syntax::NodeOrToken::into_token)
            .find(|token| !token.kind().is_trivia()),
        CONDITIONAL_EXPR => token(&[QUESTION]),
        METHOD_CALL => child_node(expr, ARG_LIST).and_then(|args| child_token(&args, L_PAREN)),
        FIELD_ACCESS => token(&[DOT]),
        ARRAY_ACCESS => token(&[L_BRACK]),
        LAMBDA_EXPR => token(&[ARROW]),
        _ => None,
    }
    .or_else(|| weavejig_syntax::first_token(expr))
}

/// Where Checkstyle reports an expression: at what holds it, a statement's
/// keyword, a variable's `=`, a lambda's arrow, an index's bracket, or,
/// for an expression statement, the brace of its block; at the expression
/// itself where it is an argument or a `for` condition.
fn expression_anchor(expr: &SyntaxNode) -> Option<weavejig_syntax::SyntaxToken> {
    let parent = expr.parent()?;
    match parent.kind() {
        IF_STMT | WHILE_STMT | DO_STMT | SWITCH_STMT | SWITCH_EXPR | SYNCHRONIZED_STMT
        | RETURN_STMT | THROW_STMT | YIELD_STMT | ASSERT_STMT => {
            weavejig_syntax::first_token(&parent)
        }
        VARIABLE_DECLARATOR => child_token(&parent, EQ),
        LAMBDA_EXPR => child_token(&parent, ARROW),
        ARRAY_ACCESS => child_token(&parent, L_BRACK),
        EXPR_STMT => {
            let holder = parent.parent()?;
            match holder.kind() {
                BLOCK => child_token(&holder, L_BRACE),
                // A `case` group has no brace: Checkstyle places it at its
                // first statement.
                SWITCH_GROUP => {
                    let first = ast::statements(&holder).into_iter().next()?;
                    match first.children().next() {
                        Some(inner) if first.kind() == EXPR_STMT => expression_token(&inner),
                        _ => weavejig_syntax::first_token(&first),
                    }
                }
                _ => weavejig_syntax::first_token(&holder),
            }
        }
        _ => expression_token(expr),
    }
}

/// A condition with many `&&`, `||`, `&`, `|` and `^` is hard to read and
/// easy to get wrong; it is clearer split into named parts.
pub(crate) struct BooleanExpressionComplexity;

static BOOLEAN_COMPLEXITY_META: RuleMeta = RuleMeta::new(
    "boolean-expression-complexity",
    "expressions should not have too many boolean operators",
)
.checkstyle("BooleanExpressionComplexity")
.opt_in()
.options(&[
    OptionSpec {
        name: "max",
        default: OptionDefault::Int(3),
        help: "the most boolean operators an expression may have",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&["land", "band", "lor", "bor", "bxor"]),
        help: "the operators to count: `land` (`&&`), `band` (`&`), `lor` (`||`), `bor` (`|`), `bxor` (`^`)",
    },
]);

impl Rule for BooleanExpressionComplexity {
    fn meta(&self) -> &'static RuleMeta {
        &BOOLEAN_COMPLEXITY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // Checkstyle measures only expressions in methods and constructors,
        // and not in `equals` methods, which compare field after field.
        if !is_whole_expression(node) {
            return;
        }
        let operation = node
            .ancestors()
            .find(|ancestor| matches!(ancestor.kind(), METHOD_DECL | CONSTRUCTOR_DECL));
        if operation.is_none_or(|operation| {
            operation.kind() == METHOD_DECL && ast::name_text(&operation) == "equals"
        }) {
            return;
        }
        let tokens = ctx.options.list("tokens");
        let counted = |operator: &str| {
            let name = match operator {
                "&&" => "land",
                "&" => "band",
                "||" => "lor",
                "|" => "bor",
                "^" => "bxor",
                _ => return false,
            };
            tokens.iter().any(|token| token.eq_ignore_ascii_case(name))
        };
        // A bitwise operator that makes up the whole of an argument is
        // taken to combine flags, and is not counted.
        let flags = (node
            .parent()
            .is_some_and(|parent| parent.kind() == ARG_LIST)
            && matches!(
                ast::operator(&ast::unparenthesized(node)).as_str(),
                "&" | "|" | "^"
            ))
        .then(|| ast::unparenthesized(node));
        let mut count = 0;
        let mut visit = |child: &SyntaxNode| {
            if child.kind() == BINARY_EXPR
                && counted(&ast::operator(child))
                && flags.as_ref() != Some(child)
            {
                count += 1;
            }
        };
        visit(node);
        complexity::walk(node, &mut |child| {
            if is_whole_expression(child) || matches!(child.kind(), CLASS_BODY | BLOCK) {
                return false;
            }
            visit(child);
            true
        });
        let max = limit(ctx, "max");
        if count > max
            && let Some(anchor) = expression_anchor(node)
        {
            out.push(Diagnostic::new(
                &BOOLEAN_COMPLEXITY_META,
                anchor.text_range(),
                format!("this expression has {count} boolean operators; the limit is {max}"),
            ));
        }
    }
}

// --- Coupling -------------------------------------------------------------------

/// The classes Checkstyle's coupling checks leave out by default: those
/// of `java.lang` and the collections and streams every class uses.
const COMMON_CLASSES: &[&str] = &[
    "ArrayIndexOutOfBoundsException",
    "ArrayList",
    "Boolean",
    "Byte",
    "Character",
    "Class",
    "Collection",
    "Deprecated",
    "Deque",
    "Double",
    "DoubleStream",
    "EnumSet",
    "Exception",
    "Float",
    "FunctionalInterface",
    "HashMap",
    "HashSet",
    "IllegalArgumentException",
    "IllegalStateException",
    "IndexOutOfBoundsException",
    "IntStream",
    "Integer",
    "LinkedHashMap",
    "LinkedHashSet",
    "LinkedList",
    "List",
    "Long",
    "LongStream",
    "Map",
    "NullPointerException",
    "Object",
    "Optional",
    "OptionalDouble",
    "OptionalInt",
    "OptionalLong",
    "Override",
    "Queue",
    "RuntimeException",
    "SafeVarargs",
    "SecurityException",
    "Set",
    "Short",
    "SortedMap",
    "SortedSet",
    "Stream",
    "String",
    "StringBuffer",
    "StringBuilder",
    "SuppressWarnings",
    "Throwable",
    "TreeMap",
    "TreeSet",
    "UnsupportedOperationException",
    "Void",
    "boolean",
    "byte",
    "char",
    "double",
    "float",
    "int",
    "long",
    "short",
    "var",
    "void",
];

/// A type as it is written, without its type arguments or annotations:
/// `Map.Entry` for `Map.Entry<K, V>`.
fn written_type(ty: &SyntaxNode) -> String {
    let mut name = String::new();
    for element in ty.descendants_with_tokens() {
        let Some(token) = element.into_token() else {
            continue;
        };
        let inside_arguments = token
            .parent_ancestors()
            .take_while(|ancestor| ancestor != ty)
            .any(|ancestor| matches!(ancestor.kind(), TYPE_ARGS | ANNOTATION));
        if inside_arguments {
            continue;
        }
        match token.kind() {
            IDENT => name.push_str(token.text()),
            DOT => name.push('.'),
            kind if kind.is_keyword() => name.push_str(token.text()),
            _ => {}
        }
    }
    name
}

/// The class an annotation counts as. As Checkstyle has it, annotations
/// written with their packages are all one class between them.
fn annotation_class(annotation: &SyntaxNode) -> String {
    let name = ast::annotation_name(annotation);
    if name.contains('.') {
        ".".to_string()
    } else {
        name
    }
}

/// The classes a class depends on, by the names they are written with,
/// leaving out those the options exclude, the class itself, and what is in
/// `java.lang` and the packages under it. With `fan_out`, every class it
/// names as a type or an annotation; otherwise the classes it creates
/// objects of.
fn coupled_classes(
    node: &SyntaxNode,
    ctx: &Context<'_>,
    fan_out: bool,
) -> std::collections::BTreeSet<String> {
    let excluded = ctx.options.list("excluded-classes");
    let packages = ctx.options.list("excluded-packages");
    let patterns: Vec<regex::Regex> = ctx
        .options
        .list("exclude-classes-regexps")
        .iter()
        .filter_map(|pattern| regex::Regex::new(pattern).ok())
        .collect();
    let imports = ast::imports(ctx.root);
    // The full name of a class, where the file says it: as written, or
    // from its import.
    let full_name = |name: &str| -> String {
        if name.contains('.') {
            return name.to_string();
        }
        imports
            .iter()
            .find(|(_, import)| !import.is_static && import.simple_name() == Some(name))
            .map_or_else(
                || name.to_string(),
                |(_, import)| format!("{}.{name}", import.qualifier()),
            )
    };
    let own = ast::name_text(node);
    // The class's own name with the file's package before it is the class
    // itself as well, as Checkstyle has it.
    let own_in_package = format!("{}.{own}", ast::package_name(ctx.root));
    let mut classes = std::collections::BTreeSet::new();
    let mut count = |name: String| {
        let full = full_name(&name);
        let package = full.rsplit_once('.').map_or("", |(package, _)| package);
        let significant = !name.is_empty()
            && name != own
            && name != own_in_package
            && !full.starts_with("java.lang.")
            && !excluded.contains(&name)
            && !packages.iter().any(|excluded| excluded == package)
            && !patterns.iter().any(|pattern| pattern.is_match(&name));
        if significant {
            classes.insert(name);
        }
    };
    // The class's own annotations and the types it extends are its
    // own; a class declared inside it is measured on its own.
    let mut visit = |child: &SyntaxNode| -> bool {
        if child.kind().is_type_decl() {
            return false;
        }
        if fan_out {
            match child.kind() {
                // `Type.class` is not counted, nor are the classes a
                // sealed one permits, nor type arguments and bounds, but
                // for their annotations.
                CLASS_LITERAL | PERMITS_CLAUSE => return false,
                NAMED_TYPE | TYPE_ARGS | TYPE_PARAMS => {
                    if child.kind() == NAMED_TYPE {
                        count(written_type(child));
                    }
                    for annotation in child.descendants().filter(|node| node.kind() == ANNOTATION) {
                        count(annotation_class(&annotation));
                    }
                    return false;
                }
                ANNOTATION => {
                    count(annotation_class(child));
                    return true;
                }
                _ => {}
            }
        }
        let created = match child.kind() {
            NEW_EXPR | ARRAY_CREATION_EXPR => {
                child.children().find(|part| ast::is_type(part.kind()))
            }
            // A reference to a constructor: `Type::new`.
            METHOD_REF if child_token(child, NEW_KW).is_some() => child.children().next(),
            _ => None,
        };
        if let Some(ty) = created {
            let ty = if ty.kind() == ARRAY_TYPE {
                ty.children().next().unwrap_or(ty)
            } else {
                ty
            };
            if !fan_out {
                count(written_type(&ty));
            }
        }
        if fan_out
            && child.kind() == METHOD_REF
            && child_token(child, NEW_KW).is_some()
            && let Some(target) = child
                .children()
                .next()
                .filter(|target| !ast::is_type(target.kind()))
        {
            count(written_type(&target));
        }
        true
    };
    for child in node.children() {
        if visit(&child) {
            complexity::walk(&child, &mut visit);
        }
    }
    classes
}

/// The more classes a class creates objects of, the more it depends on
/// how they are built, and the harder it is to change or to test alone.
pub(crate) struct ClassDataAbstractionCoupling;

static DATA_ABSTRACTION_META: RuleMeta = RuleMeta::new(
    "class-data-abstraction-coupling",
    "classes should not create objects of too many other classes",
)
.checkstyle("ClassDataAbstractionCoupling")
.opt_in()
.options(&[
    OptionSpec {
        name: "max",
        default: OptionDefault::Int(7),
        help: "the most classes a class may create objects of",
    },
    OptionSpec {
        name: "excluded-classes",
        default: OptionDefault::List(COMMON_CLASSES),
        help: "classes not counted, by the name they are written with",
    },
    OptionSpec {
        name: "excluded-packages",
        default: OptionDefault::List(&[]),
        help: "packages whose classes are not counted",
    },
    OptionSpec {
        name: "exclude-classes-regexps",
        default: OptionDefault::List(&["^$"]),
        help: "patterns for the names of classes not counted",
    },
]);

impl Rule for ClassDataAbstractionCoupling {
    fn meta(&self) -> &'static RuleMeta {
        &DATA_ABSTRACTION_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        crate::ast::TYPE_DECLS
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !node.kind().is_type_decl() || node.kind() == ANNOTATION_TYPE_DECL {
            return;
        }
        let classes = coupled_classes(node, ctx, false);
        let max = limit(ctx, "max");
        if classes.len() > max {
            let names: Vec<&str> = classes.iter().map(String::as_str).collect();
            out.push(Diagnostic::new(
                &DATA_ABSTRACTION_META,
                first_token_range(node),
                format!(
                    "this {} creates objects of {} classes ({}); the limit is {max}",
                    kind_name(node),
                    classes.len(),
                    names.join(", ")
                ),
            ));
        }
    }
}

/// A class that names many other classes depends on all of them, and may
/// have to change whenever any of them does.
pub(crate) struct ClassFanOutComplexity;

static FAN_OUT_META: RuleMeta = RuleMeta::new(
    "class-fan-out-complexity",
    "classes should not depend on too many other classes",
)
.checkstyle("ClassFanOutComplexity")
.opt_in()
.options(&[
    OptionSpec {
        name: "max",
        default: OptionDefault::Int(20),
        help: "the most classes a class may name",
    },
    OptionSpec {
        name: "excluded-classes",
        default: OptionDefault::List(COMMON_CLASSES),
        help: "classes not counted, by the name they are written with",
    },
    OptionSpec {
        name: "excluded-packages",
        default: OptionDefault::List(&[]),
        help: "packages whose classes are not counted",
    },
    OptionSpec {
        name: "exclude-classes-regexps",
        default: OptionDefault::List(&["^$"]),
        help: "patterns for the names of classes not counted",
    },
]);

impl Rule for ClassFanOutComplexity {
    fn meta(&self) -> &'static RuleMeta {
        &FAN_OUT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        crate::ast::TYPE_DECLS
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !node.kind().is_type_decl() || node.kind() == ANNOTATION_TYPE_DECL {
            return;
        }
        let classes = coupled_classes(node, ctx, true);
        let max = limit(ctx, "max");
        if classes.len() > max {
            out.push(Diagnostic::new(
                &FAN_OUT_META,
                first_token_range(node),
                format!(
                    "this {} depends on {} classes; the limit is {max}",
                    kind_name(node),
                    classes.len()
                ),
            ));
        }
    }
}
