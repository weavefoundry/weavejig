//! Checkstyle's checks on how big and how deeply nested code is: nested
//! `if`, `for` and `try`, `return` and `throws` counts, statements per
//! method, methods per class, record components, top-level types, and the
//! length of anonymous classes and lambdas.

use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, child_node, child_token,
};

use super::complexity;
use crate::ast;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// Where Checkstyle reports a declaration: at its first token, which may
/// be an annotation or a modifier.
fn first_token_range(node: &SyntaxNode) -> TextRange {
    weavejig_syntax::first_token(node).map_or(node.text_range(), |token| token.text_range())
}

/// Where Checkstyle reports a method, constructor, initializer or lambda:
/// a lambda at its arrow, the others at their first token.
fn operation_range(node: &SyntaxNode) -> TextRange {
    if node.kind() == LAMBDA_EXPR
        && let Some(arrow) = child_token(node, ARROW)
    {
        return arrow.text_range();
    }
    first_token_range(node)
}

/// Reads a non-negative limit from an option.
fn limit(ctx: &Context<'_>, option: &str) -> usize {
    usize::try_from(ctx.options.int(option)).unwrap_or(0)
}

/// Whether a token list option names `token`, in any case.
fn lists(ctx: &Context<'_>, option: &str, token: &str) -> bool {
    ctx.options
        .list(option)
        .iter()
        .any(|listed| listed.eq_ignore_ascii_case(token))
}

/// Whether a node is a class body or a lambda: code in it is not part of
/// the method around it.
fn is_boundary(node: &SyntaxNode) -> bool {
    matches!(node.kind(), CLASS_BODY | LAMBDA_EXPR) || node.kind().is_type_decl()
}

/// The descendants of `node` of kind `kind`, not counting those in a
/// class or lambda inside it.
fn own_descendants(node: &SyntaxNode, kind: weavejig_syntax::SyntaxKind) -> Vec<SyntaxNode> {
    let mut found = Vec::new();
    complexity::walk(node, &mut |child| {
        if is_boundary(child) {
            return false;
        }
        if child.kind() == kind {
            found.push(child.clone());
        }
        true
    });
    found
}

// --- Nesting --------------------------------------------------------------------

/// How many `if` statements a node is inside, not counting those that
/// continue an `if` before them.
fn if_depth(node: &SyntaxNode) -> usize {
    node.ancestors()
        .skip(1)
        .filter(|ancestor| ancestor.kind() == IF_STMT && !is_else_if(ancestor))
        .count()
}

/// Whether an `if` continues another, as Checkstyle sees it: it is the
/// `else` branch, or the one statement of an `else` block.
fn is_else_if(node: &SyntaxNode) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    let is_else_of = |statement: &SyntaxNode, of: &SyntaxNode| {
        of.kind() == IF_STMT && complexity::if_branches(of).1.as_ref() == Some(statement)
    };
    if is_else_of(node, &parent) {
        return true;
    }
    parent.kind() == BLOCK
        && ast::statements(&parent).len() == 1
        && parent
            .parent()
            .is_some_and(|grandparent| is_else_of(&parent, &grandparent))
}

/// Reports a statement nested deeper than `max`.
fn report_depth(
    meta: &'static RuleMeta,
    node: &SyntaxNode,
    keyword: weavejig_syntax::SyntaxKind,
    depth: usize,
    max: usize,
    what: &str,
    out: &mut Vec<Diagnostic>,
) {
    if depth > max
        && let Some(keyword) = child_token(node, keyword)
    {
        out.push(Diagnostic::new(
            meta,
            keyword.text_range(),
            format!("this {what} is nested {depth} deep; the limit is {max}"),
        ));
    }
}

/// Each `if` inside another adds a condition the reader must hold in mind
/// to understand the code inside it.
pub(crate) struct NestedIfDepth;

static NESTED_IF_META: RuleMeta = RuleMeta::new(
    "nested-if-depth",
    "`if` statements should not be nested too deep",
)
.checkstyle("NestedIfDepth")
.opt_in()
.options(&[OptionSpec {
    name: "max",
    default: OptionDefault::Int(1),
    help: "how many `if` statements an `if` may be nested in",
}]);

impl Rule for NestedIfDepth {
    fn meta(&self) -> &'static RuleMeta {
        &NESTED_IF_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[IF_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_else_if(node) {
            let max = limit(ctx, "max");
            report_depth(
                &NESTED_IF_META,
                node,
                IF_KW,
                if_depth(node),
                max,
                "`if`",
                out,
            );
        }
    }
}

/// A loop inside a loop inside a loop is hard to follow, and its cost
/// grows with every level.
pub(crate) struct NestedForDepth;

static NESTED_FOR_META: RuleMeta = RuleMeta::new(
    "nested-for-depth",
    "`for` loops should not be nested too deep",
)
.checkstyle("NestedForDepth")
.opt_in()
.options(&[OptionSpec {
    name: "max",
    default: OptionDefault::Int(1),
    help: "how many `for` loops a `for` loop may be nested in",
}]);

impl Rule for NestedForDepth {
    fn meta(&self) -> &'static RuleMeta {
        &NESTED_FOR_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FOR_STMT, FOREACH_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let depth = node
            .ancestors()
            .skip(1)
            .filter(|ancestor| matches!(ancestor.kind(), FOR_STMT | FOREACH_STMT))
            .count();
        report_depth(
            &NESTED_FOR_META,
            node,
            FOR_KW,
            depth,
            limit(ctx, "max"),
            "`for` loop",
            out,
        );
    }
}

/// A `try` inside a `try` makes it hard to see which handler catches what;
/// the inner one is usually better as a method of its own.
pub(crate) struct NestedTryDepth;

static NESTED_TRY_META: RuleMeta = RuleMeta::new(
    "nested-try-depth",
    "`try` statements should not be nested too deep",
)
.checkstyle("NestedTryDepth")
.opt_in()
.options(&[OptionSpec {
    name: "max",
    default: OptionDefault::Int(1),
    help: "how many `try` statements a `try` may be nested in",
}]);

impl Rule for NestedTryDepth {
    fn meta(&self) -> &'static RuleMeta {
        &NESTED_TRY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[TRY_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let depth = node
            .ancestors()
            .skip(1)
            .filter(|ancestor| ancestor.kind() == TRY_STMT)
            .count();
        report_depth(
            &NESTED_TRY_META,
            node,
            TRY_KW,
            depth,
            limit(ctx, "max"),
            "`try`",
            out,
        );
    }
}

// --- Counting -------------------------------------------------------------------

/// Whether a method returns nothing.
fn returns_void(method: &SyntaxNode) -> bool {
    ast::declared_type(method).is_some_and(|ty| child_token(&ty, VOID_KW).is_some())
}

/// A method that returns from many places is hard to follow: each `return`
/// is another way out to keep in mind. Methods named `equals`, which
/// usually return early on each difference, are left alone by default.
pub(crate) struct ReturnCount;

static RETURN_COUNT_META: RuleMeta = RuleMeta::new(
    "return-count",
    "methods should not have too many `return` statements",
)
.checkstyle("ReturnCount")
.opt_in()
.options(&[
    OptionSpec {
        name: "max",
        default: OptionDefault::Int(2),
        help: "the most `return` statements a method or lambda that returns a value may have",
    },
    OptionSpec {
        name: "max-for-void",
        default: OptionDefault::Int(1),
        help: "the most `return` statements a method, constructor or lambda that returns nothing may have",
    },
    OptionSpec {
        name: "format",
        default: OptionDefault::Regex("^equals$"),
        help: "the names of methods not to check",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&["constructor", "method", "lambda"]),
        help: "what to check: `constructor`, `method`, `lambda`",
    },
]);

impl Rule for ReturnCount {
    fn meta(&self) -> &'static RuleMeta {
        &RETURN_COUNT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL, CONSTRUCTOR_DECL, LAMBDA_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let token = match node.kind() {
            METHOD_DECL => "method",
            CONSTRUCTOR_DECL => "constructor",
            LAMBDA_EXPR => "lambda",
            _ => return,
        };
        if !lists(ctx, "tokens", token) {
            return;
        }
        if node.kind() != LAMBDA_EXPR
            && ctx
                .options
                .regex("format")
                .is_some_and(|format| format.is_match(&ast::name_text(node)))
        {
            return;
        }
        let Some(body) = node.children().last() else {
            return;
        };
        // A lambda's `return` statements are its own when lambdas are
        // checked; otherwise they count toward the method around it.
        let returns = if lists(ctx, "tokens", "lambda") {
            own_descendants(&body, RETURN_STMT)
        } else {
            let mut found = Vec::new();
            complexity::walk(&body, &mut |child| {
                if is_boundary(child) && child.kind() != LAMBDA_EXPR {
                    return false;
                }
                if child.kind() == RETURN_STMT {
                    found.push(child.clone());
                }
                true
            });
            found
        };
        let is_void = match node.kind() {
            METHOD_DECL => returns_void(node),
            CONSTRUCTOR_DECL => true,
            _ => returns.iter().any(|ret| ret.children().next().is_none()),
        };
        let max = limit(ctx, if is_void { "max-for-void" } else { "max" });
        if returns.len() > max {
            let what = match node.kind() {
                LAMBDA_EXPR => "lambda",
                CONSTRUCTOR_DECL => "constructor",
                _ => "method",
            };
            out.push(Diagnostic::new(
                &RETURN_COUNT_META,
                operation_range(node),
                format!(
                    "this {what} has {} `return` statements; the limit is {max}",
                    returns.len()
                ),
            ));
        }
    }
}

/// A method that declares many exceptions burdens every caller with
/// handling them; they are often better wrapped in fewer, broader ones.
/// Methods that override another cannot change what they declare, and are
/// left alone.
pub(crate) struct ThrowsCount;

static THROWS_COUNT_META: RuleMeta = RuleMeta::new(
    "throws-count",
    "methods should not declare too many exceptions",
)
.checkstyle("ThrowsCount")
.opt_in()
.options(&[
    OptionSpec {
        name: "max",
        default: OptionDefault::Int(4),
        help: "the most exceptions a `throws` clause may list",
    },
    OptionSpec {
        name: "ignore-private-methods",
        default: OptionDefault::Bool(true),
        help: "leave `private` methods alone",
    },
]);

impl Rule for ThrowsCount {
    fn meta(&self) -> &'static RuleMeta {
        &THROWS_COUNT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[THROWS_CLAUSE]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(method) = node.parent() else {
            return;
        };
        if ast::has_annotation(&method, "Override")
            || (ctx.options.bool("ignore-private-methods")
                && ast::has_modifier(&method, PRIVATE_KW))
        {
            return;
        }
        let count = node
            .children()
            .filter(|child| ast::is_type(child.kind()))
            .count();
        let max = limit(ctx, "max");
        if count > max
            && let Some(keyword) = child_token(node, THROWS_KW)
        {
            out.push(Diagnostic::new(
                &THROWS_COUNT_META,
                keyword.text_range(),
                format!("this `throws` clause lists {count} exceptions; the limit is {max}"),
            ));
        }
    }
}

/// A record with many components is hard to construct correctly: callers
/// must pass every value, in order, with nothing to name them.
pub(crate) struct RecordComponentNumber;

static RECORD_COMPONENTS_META: RuleMeta = RuleMeta::new(
    "record-component-number",
    "records should not have too many components",
)
.checkstyle("RecordComponentNumber")
.opt_in()
.options(&[
    OptionSpec {
        name: "max",
        default: OptionDefault::Int(8),
        help: "the most components a record may have",
    },
    OptionSpec {
        name: "access-modifiers",
        default: OptionDefault::List(&["public", "protected", "package", "private"]),
        help: "the access of the records to check: `public`, `protected`, `package`, `private`",
    },
]);

/// The access a declaration is written with: `public`, `protected`,
/// `private`, or `package` when it has none of them.
fn access(node: &SyntaxNode) -> &'static str {
    [
        (PUBLIC_KW, "public"),
        (PROTECTED_KW, "protected"),
        (PRIVATE_KW, "private"),
    ]
    .into_iter()
    .find(|(keyword, _)| ast::has_modifier(node, *keyword))
    .map_or("package", |(_, name)| name)
}

impl Rule for RecordComponentNumber {
    fn meta(&self) -> &'static RuleMeta {
        &RECORD_COMPONENTS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[RECORD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !lists(ctx, "access-modifiers", access(node)) {
            return;
        }
        let count = ast::params(node).len();
        let max = limit(ctx, "max");
        if count > max {
            out.push(Diagnostic::new(
                &RECORD_COMPONENTS_META,
                first_token_range(node),
                format!("this record has {count} components; the limit is {max}"),
            ));
        }
    }
}

/// Each top-level type belongs in a file of its own, where it can be found
/// by its name.
pub(crate) struct OuterTypeNumber;

static OUTER_TYPES_META: RuleMeta = RuleMeta::new(
    "outer-type-number",
    "files should not declare too many top-level types",
)
.checkstyle("OuterTypeNumber")
.opt_in()
.options(&[OptionSpec {
    name: "max",
    default: OptionDefault::Int(1),
    help: "the most top-level types a file may declare",
}]);

impl Rule for OuterTypeNumber {
    fn meta(&self) -> &'static RuleMeta {
        &OUTER_TYPES_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let count = ctx
            .root
            .children()
            .filter(|child| child.kind().is_type_decl())
            .count();
        let max = limit(ctx, "max");
        if count > max
            && let Some(first) = weavejig_syntax::first_token(ctx.root)
        {
            out.push(Diagnostic::new(
                &OUTER_TYPES_META,
                first.text_range(),
                format!("this file declares {count} top-level types; the limit is {max}"),
            ));
        }
    }
}

// --- Statements per method ------------------------------------------------------

/// The token a kind of code is named by in the `tokens` option of
/// `ExecutableStatementCount`.
fn statement_count_token(node: &SyntaxNode) -> Option<&'static str> {
    Some(match node.kind() {
        METHOD_DECL => "method",
        CONSTRUCTOR_DECL if child_node(node, PARAM_LIST).is_none() => "compact-constructor",
        CONSTRUCTOR_DECL => "constructor",
        INITIALIZER_BLOCK if ast::has_modifier(node, STATIC_KW) => "static-init",
        INITIALIZER_BLOCK => "instance-init",
        LAMBDA_EXPR => "lambda",
        _ => return None,
    })
}

/// How many statements a block counts for, as Checkstyle counts them:
/// half the parts of the block, where a statement ending in its own `;`
/// is two parts, one that holds its `;` (or needs none) is one, and the
/// closing brace is one more.
fn block_statements(block: &SyntaxNode) -> usize {
    let parts: usize = ast::statements(block)
        .iter()
        .map(|statement| match statement.kind() {
            EXPR_STMT => {
                // `this(…)` and `super(…)` hold their `;`.
                let explicit_constructor_call = statement
                    .children()
                    .next()
                    .is_some_and(|call| call.kind() == METHOD_CALL && ast::call(&call).is_none());
                if explicit_constructor_call { 1 } else { 2 }
            }
            LOCAL_VAR_DECL => {
                2 * statement
                    .children()
                    .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                    .count()
            }
            _ => 1,
        })
        .sum();
    let brace = usize::from(child_token(block, R_BRACE).is_some());
    (parts + brace) / 2
}

/// A method with many statements does many things, and is hard to read
/// and to test; parts of it are better as methods of their own.
pub(crate) struct ExecutableStatementCount;

static STATEMENT_COUNT_META: RuleMeta = RuleMeta::new(
    "executable-statement-count",
    "methods should not have too many statements",
)
.checkstyle("ExecutableStatementCount")
.opt_in()
.options(&[
    OptionSpec {
        name: "max",
        default: OptionDefault::Int(30),
        help: "the most statements a method, constructor, initializer or lambda may have",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "constructor",
            "method",
            "instance-init",
            "static-init",
            "compact-constructor",
            "lambda",
        ]),
        help: "what to check: `constructor`, `method`, `instance-init`, `static-init`, `compact-constructor`, `lambda`",
    },
]);

impl Rule for ExecutableStatementCount {
    fn meta(&self) -> &'static RuleMeta {
        &STATEMENT_COUNT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[
            METHOD_DECL,
            CONSTRUCTOR_DECL,
            INITIALIZER_BLOCK,
            LAMBDA_EXPR,
        ]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(token) = statement_count_token(node) else {
            return;
        };
        if !lists(ctx, "tokens", token) {
            return;
        }
        let is_checked = |candidate: &SyntaxNode| {
            statement_count_token(candidate).is_some_and(|token| lists(ctx, "tokens", token))
        };
        // The blocks and `case` groups of this code, not of code inside it
        // that is counted on its own.
        let mut count = 0;
        let mut visit = |child: &SyntaxNode| {
            if matches!(child.kind(), BLOCK | SWITCH_GROUP) {
                count += block_statements(child);
            }
        };
        if let Some(body) = node.children().last() {
            visit(&body);
            complexity::walk(&body, &mut |child| {
                if is_checked(child)
                    || child.kind() == CLASS_BODY && !child.ancestors().any(|a| is_checked(&a))
                {
                    return false;
                }
                visit(child);
                true
            });
        }
        let max = limit(ctx, "max");
        if count > max {
            out.push(Diagnostic::new(
                &STATEMENT_COUNT_META,
                operation_range(node),
                format!("this code has {count} statements; the limit is {max}"),
            ));
        }
    }
}

// --- Methods per class ----------------------------------------------------------

/// A class with many methods does many things; the methods are better
/// split among several classes. The methods of each access are counted
/// too, against limits of their own.
pub(crate) struct MethodCount;

static METHOD_COUNT_META: RuleMeta =
    RuleMeta::new("method-count", "classes should not have too many methods")
        .checkstyle("MethodCount")
        .opt_in()
        .options(&[
            OptionSpec {
                name: "tokens",
                default: OptionDefault::List(&[
                    "class",
                    "enum-constant",
                    "enum",
                    "interface",
                    "annotation",
                    "record",
                ]),
                help: "the kinds of type whose methods are counted",
            },
            OptionSpec {
                name: "max-total",
                default: OptionDefault::Int(100),
                help: "the most methods a type may have",
            },
            OptionSpec {
                name: "max-private",
                default: OptionDefault::Int(100),
                help: "the most `private` methods a type may have",
            },
            OptionSpec {
                name: "max-package",
                default: OptionDefault::Int(100),
                help: "the most package-private methods a type may have",
            },
            OptionSpec {
                name: "max-protected",
                default: OptionDefault::Int(100),
                help: "the most `protected` methods a type may have",
            },
            OptionSpec {
                name: "max-public",
                default: OptionDefault::Int(100),
                help: "the most `public` methods a type may have",
            },
        ]);

impl Rule for MethodCount {
    fn meta(&self) -> &'static RuleMeta {
        &METHOD_COUNT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[
            CLASS_DECL,
            INTERFACE_DECL,
            ENUM_DECL,
            RECORD_DECL,
            ANNOTATION_TYPE_DECL,
            ENUM_CONSTANT,
        ]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let is_enum_constant =
            node.kind() == ENUM_CONSTANT && child_node(node, CLASS_BODY).is_some();
        if (!node.kind().is_type_decl() && !is_enum_constant)
            || !ast::in_tokens(ctx.options.list("tokens"), node)
        {
            return;
        }
        let methods: Vec<SyntaxNode> = ast::members(node)
            .into_iter()
            // The elements of an annotation type are not methods.
            .filter(|member| member.kind() == METHOD_DECL && node.kind() != ANNOTATION_TYPE_DECL)
            .collect();
        let implied_public = ast::is_interface(node);
        let access_of = |method: &SyntaxNode| match access(method) {
            "package" if implied_public => "public",
            other => other,
        };
        let mut over = Vec::new();
        for (option, what) in [
            ("max-private", "private"),
            ("max-package", "package"),
            ("max-protected", "protected"),
            ("max-public", "public"),
        ] {
            let count = methods
                .iter()
                .filter(|method| access_of(method) == what)
                .count();
            let max = limit(ctx, option);
            if count > max {
                over.push(format!("{count} {what} methods; the limit is {max}"));
            }
        }
        let max = limit(ctx, "max-total");
        if methods.len() > max {
            over.push(format!(
                "{} methods in all; the limit is {max}",
                methods.len()
            ));
        }
        if !over.is_empty() {
            out.push(Diagnostic::new(
                &METHOD_COUNT_META,
                first_token_range(node),
                format!("this type has {}", over.join(", and ")),
            ));
        }
    }
}

// --- Length of anonymous classes and lambdas -------------------------------------

/// The lines from one token to another, counting both.
fn lines_between(ctx: &Context<'_>, first: &SyntaxToken, last: &SyntaxToken) -> usize {
    (ctx.line_of(last) - ctx.line_of(first) + 1) as usize
}

/// A long anonymous class hides a class's worth of code inside an
/// expression, where it is hard to find and cannot be reused; it is better
/// as a named class.
pub(crate) struct AnonInnerLength;

static ANON_LENGTH_META: RuleMeta = RuleMeta::new(
    "anon-inner-length",
    "anonymous classes should not be too long",
)
.checkstyle("AnonInnerLength")
.opt_in()
.options(&[OptionSpec {
    name: "max",
    default: OptionDefault::Int(20),
    help: "the most lines the body of an anonymous class may span, from brace to brace",
}]);

impl Rule for AnonInnerLength {
    fn meta(&self) -> &'static RuleMeta {
        &ANON_LENGTH_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NEW_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(new) = child_token(node, NEW_KW) else {
            return;
        };
        let Some(body) = child_node(node, CLASS_BODY) else {
            return;
        };
        let (Some(open), Some(close)) = (
            weavejig_syntax::first_token(&body),
            weavejig_syntax::last_token(&body),
        ) else {
            return;
        };
        let length = lines_between(ctx, &open, &close);
        let max = limit(ctx, "max");
        if length > max {
            out.push(Diagnostic::new(
                &ANON_LENGTH_META,
                new.text_range(),
                format!("this anonymous class is {length} lines long; the limit is {max}"),
            ));
        }
    }
}

/// A long lambda hides a method's worth of code inside an expression; it
/// is easier to read and to test as a method of its own.
pub(crate) struct LambdaBodyLength;

static LAMBDA_LENGTH_META: RuleMeta =
    RuleMeta::new("lambda-body-length", "lambdas should not be too long")
        .checkstyle("LambdaBodyLength")
        .opt_in()
        .options(&[OptionSpec {
            name: "max",
            default: OptionDefault::Int(10),
            help: "the most lines the body of a lambda may span",
        }]);

impl Rule for LambdaBodyLength {
    fn meta(&self) -> &'static RuleMeta {
        &LAMBDA_LENGTH_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[LAMBDA_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(body) = node
            .children()
            .last()
            .filter(|body| body.kind() != LAMBDA_PARAMS)
        else {
            return;
        };
        let (Some(first), Some(last)) = (
            weavejig_syntax::first_token(&body),
            weavejig_syntax::last_token(&body),
        ) else {
            return;
        };
        let length = lines_between(ctx, &first, &last);
        let max = limit(ctx, "max");
        if length > max {
            out.push(Diagnostic::new(
                &LAMBDA_LENGTH_META,
                operation_range(node),
                format!("the body of this lambda is {length} lines long; the limit is {max}"),
            ));
        }
    }
}
