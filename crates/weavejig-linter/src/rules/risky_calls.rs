//! Calls that are a mistake because of what they are made on: a result
//! nobody looks at, a thread run like a method, a lock checked twice.
//!
//! What a call is made on is known as far as the file says: the declared
//! type of a variable, the class the call is written in, and the classes
//! of the JDK that the rules name.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node, first_token};

use super::jdk_usage::{declared_here, is_a, var_type};
use super::needless::is_jdk_class;
use crate::types::{Method, Type, Types};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, scope};

/// The class a call without a receiver, or on `this` or `super`, is made
/// on: the name of the class around it, or of the class an anonymous one
/// extends.
fn own_type(node: &SyntaxNode) -> Option<String> {
    let owner = ast::enclosing_type(node)?;
    match owner.kind() {
        NEW_EXPR => Some(scope::type_text(&classes::instantiated(&owner)?)),
        ENUM_CONSTANT => None,
        _ => Some(ast::name_text(&owner)),
    }
}

/// The method of the classes around `site` that an unqualified call to
/// `name` reaches, going by its name alone.
fn method_in_scope(site: &SyntaxNode, name: &str) -> Option<SyntaxNode> {
    site.ancestors()
        .filter(|ancestor| {
            ancestor.kind().is_type_decl()
                || matches!(ancestor.kind(), NEW_EXPR | ENUM_CONSTANT)
                    && child_node(ancestor, CLASS_BODY).is_some()
        })
        .find_map(|ty| {
            ast::members(&ty)
                .into_iter()
                .find(|member| member.kind() == METHOD_DECL && ast::name_text(member) == name)
        })
}

/// Whether `receiver` is `this` or `super`, with no class named before it.
fn is_this_or_super(receiver: &SyntaxNode) -> bool {
    matches!(receiver.kind(), THIS_EXPR | SUPER_EXPR) && receiver.children().next().is_none()
}

/// The type of an expression as the file writes it, where the file says:
/// what [`scope::evident_type`] finds, the type a `var` is given, and what
/// a method of the file is declared to return.
fn written_type(expr: &SyntaxNode) -> Option<String> {
    let expr = ast::unparenthesized(expr);
    if is_this_or_super(&expr) {
        return own_type(&expr);
    }
    if let Some((name, _)) = ast::call(&expr) {
        let unqualified = ast::receiver(&expr).is_none_or(|receiver| is_this_or_super(&receiver));
        if !unqualified {
            return None;
        }
        let method = method_in_scope(&expr, name.text())?;
        return Some(scope::type_text(&ast::declared_type(&method)?));
    }
    if expr.kind() == ARRAY_ACCESS {
        let array = written_type(&expr.children().next()?)?;
        return array.strip_suffix("[]").map(str::to_string);
    }
    scope::evident_type(&expr).or_else(|| var_type(&expr))
}

/// The type a call is made on: of its receiver, or the class it is in.
fn receiver_type(call: &SyntaxNode) -> Option<String> {
    match ast::receiver(call) {
        Some(receiver) => written_type(&receiver),
        None => own_type(call),
    }
}

/// Whether `node` is a call of `name` with `arity` arguments.
fn calls(node: &SyntaxNode, names: &[&str], arity: usize) -> bool {
    ast::call(node).is_some_and(|(name, arguments)| {
        names.contains(&name.text()) && ast::arguments(&arguments).len() == arity
    })
}

/// Reports an expression where PMD has it: at the parentheses around it,
/// if there are any.
fn report(meta: &'static RuleMeta, node: &SyntaxNode, message: &str, out: &mut Vec<Diagnostic>) {
    let outermost = node
        .ancestors()
        .take_while(|ancestor| ancestor == node || ancestor.kind() == PAREN_EXPR)
        .last();
    if let Some(token) = outermost.as_ref().and_then(first_token) {
        out.push(Diagnostic::new(meta, token.text_range(), message));
    }
}

/// `ResultSet.next()` says whether there is a row to read. Code that does
/// not look at the answer reads a row that may not be there.
pub(crate) struct CheckResultSet;

static CHECK_RESULT_SET_META: RuleMeta = RuleMeta::new(
    "check-result-set",
    "the result of moving through a `ResultSet` should be checked",
)
.pmd("bestpractices", "CheckResultSet")
.opt_in();

const RESULT_SETS: &[&str] = &[
    "java.sql.ResultSet",
    "javax.sql.RowSet",
    "javax.sql.rowset.CachedRowSet",
    "javax.sql.rowset.JdbcRowSet",
    "javax.sql.rowset.WebRowSet",
    "javax.sql.rowset.FilteredRowSet",
    "javax.sql.rowset.JoinRowSet",
];

const STATEMENTS: &[&str] = &[
    "java.sql.Statement",
    "java.sql.PreparedStatement",
    "java.sql.CallableStatement",
];

/// Whether an expression is a `ResultSet`: declared as one, or what a
/// statement hands out.
fn is_result_set(expr: &SyntaxNode, ctx: &Context<'_>) -> bool {
    let expr = ast::unparenthesized(expr);
    if calls(
        &expr,
        &["executeQuery", "getResultSet", "getGeneratedKeys"],
        0,
    ) || calls(&expr, &["executeQuery"], 1)
    {
        return ast::receiver(&expr)
            .and_then(|statement| written_type(&statement))
            .is_some_and(|ty| is_a(ctx, &ty, &[STATEMENTS]));
    }
    if written_type(&expr).is_some_and(|ty| is_a(ctx, &ty, &[RESULT_SETS])) {
        return true;
    }
    // A `var` is what it is given.
    expr.kind() == NAME_EXPR
        && scope::resolve(&expr, &ast::name_text(&expr)).is_some_and(|declared| {
            declared.node.kind() == VARIABLE_DECLARATOR
                && declared
                    .ty
                    .as_ref()
                    .is_some_and(|ty| ast::compact(ty) == "var")
                && declared
                    .node
                    .children()
                    .last()
                    .is_some_and(|init| init.kind() == METHOD_CALL && is_result_set(&init, ctx))
        })
}

impl Rule for CheckResultSet {
    fn meta(&self) -> &'static RuleMeta {
        &CHECK_RESULT_SET_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !calls(node, &["next", "previous", "first", "last"], 0) {
            return;
        }
        let Some(receiver) = ast::receiver(node) else {
            return;
        };
        // PMD takes anything inside an `if`, a `while` or a `return` as
        // checked, and the condition of a `?:`.
        let checked = node
            .ancestors()
            .any(|ancestor| matches!(ancestor.kind(), IF_STMT | WHILE_STMT | RETURN_STMT))
            || node.parent().is_some_and(|parent| {
                parent.kind() == CONDITIONAL_EXPR && parent.children().next().as_ref() == Some(node)
            });
        if checked || !is_result_set(&receiver, ctx) {
            return;
        }
        let name = ast::call(node).map_or_else(String::new, |(name, _)| name.text().to_string());
        report(
            &CHECK_RESULT_SET_META,
            node,
            &format!("check what `{name}()` returns before reading from the `ResultSet`"),
            out,
        );
    }
}

/// `InputStream.skip` may skip fewer bytes than it is asked to, and says
/// how many it did. A call that ignores the answer has skipped some number
/// of bytes.
pub(crate) struct CheckSkipResult;

static CHECK_SKIP_RESULT_META: RuleMeta = RuleMeta::new(
    "check-skip-result",
    "the result of `InputStream.skip` should be checked",
)
.pmd("errorprone", "CheckSkipResult")
.opt_in();

const INPUT_STREAMS: &[&str] = &[
    "java.io.InputStream",
    "java.io.FileInputStream",
    "java.io.FilterInputStream",
    "java.io.BufferedInputStream",
    "java.io.ByteArrayInputStream",
    "java.io.DataInputStream",
    "java.io.LineNumberInputStream",
    "java.io.ObjectInputStream",
    "java.io.PipedInputStream",
    "java.io.PushbackInputStream",
    "java.io.SequenceInputStream",
    "java.io.StringBufferInputStream",
    "java.security.DigestInputStream",
    "java.util.jar.JarInputStream",
    "java.util.zip.CheckedInputStream",
    "java.util.zip.DeflaterInputStream",
    "java.util.zip.GZIPInputStream",
    "java.util.zip.InflaterInputStream",
    "java.util.zip.ZipInputStream",
    "javax.crypto.CipherInputStream",
    "javax.sound.sampled.AudioInputStream",
    "javax.swing.ProgressMonitorInputStream",
];

/// PMD also knows the classes of the libraries it is built with, of which
/// Commons IO has input streams.
const COMMONS_IO_INPUT_STREAMS: &[&str] = &[
    "org.apache.commons.io.input.AutoCloseInputStream",
    "org.apache.commons.io.input.BOMInputStream",
    "org.apache.commons.io.input.BoundedInputStream",
    "org.apache.commons.io.input.BrokenInputStream",
    "org.apache.commons.io.input.BufferedFileChannelInputStream",
    "org.apache.commons.io.input.CharSequenceInputStream",
    "org.apache.commons.io.input.ChecksumInputStream",
    "org.apache.commons.io.input.CircularInputStream",
    "org.apache.commons.io.input.ClassLoaderObjectInputStream",
    "org.apache.commons.io.input.CloseShieldInputStream",
    "org.apache.commons.io.input.ClosedInputStream",
    "org.apache.commons.io.input.CountingInputStream",
    "org.apache.commons.io.input.DemuxInputStream",
    "org.apache.commons.io.input.InfiniteCircularInputStream",
    "org.apache.commons.io.input.MarkShieldInputStream",
    "org.apache.commons.io.input.MemoryMappedFileInputStream",
    "org.apache.commons.io.input.MessageDigestCalculatingInputStream",
    "org.apache.commons.io.input.MessageDigestInputStream",
    "org.apache.commons.io.input.NullInputStream",
    "org.apache.commons.io.input.ObservableInputStream",
    "org.apache.commons.io.input.ProxyInputStream",
    "org.apache.commons.io.input.QueueInputStream",
    "org.apache.commons.io.input.RandomAccessFileInputStream",
    "org.apache.commons.io.input.ReadAheadInputStream",
    "org.apache.commons.io.input.ReaderInputStream",
    "org.apache.commons.io.input.SwappedDataInputStream",
    "org.apache.commons.io.input.TaggedInputStream",
    "org.apache.commons.io.input.TeeInputStream",
    "org.apache.commons.io.input.ThrottledInputStream",
    "org.apache.commons.io.input.UnixLineEndingInputStream",
    "org.apache.commons.io.input.UnsynchronizedBufferedInputStream",
    "org.apache.commons.io.input.UnsynchronizedByteArrayInputStream",
    "org.apache.commons.io.input.UnsynchronizedFilterInputStream",
    "org.apache.commons.io.input.WindowsLineEndingInputStream",
];

impl Rule for CheckSkipResult {
    fn meta(&self) -> &'static RuleMeta {
        &CHECK_SKIP_RESULT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !calls(node, &["skip"], 1)
            || node
                .parent()
                .is_none_or(|parent| parent.kind() != EXPR_STMT)
        {
            return;
        }
        let on_stream = match ast::receiver(node).map(|receiver| ast::unparenthesized(&receiver)) {
            // `System.in`.
            Some(receiver) if receiver.kind() == FIELD_ACCESS => {
                ast::compact(&receiver) == "System.in"
            }
            _ => receiver_type(node)
                .is_some_and(|ty| is_a(ctx, &ty, &[INPUT_STREAMS, COMMONS_IO_INPUT_STREAMS])),
        };
        if on_stream {
            report(
                &CHECK_SKIP_RESULT_META,
                node,
                "check how many bytes `skip` skipped: it may be fewer than asked for",
                out,
            );
        }
    }
}

/// `Thread.run()` runs the thread's code in the caller's thread. The call
/// that starts a thread is `start()`.
pub(crate) struct DontCallThreadRun;

static DONT_CALL_THREAD_RUN_META: RuleMeta = RuleMeta::new(
    "dont-call-thread-run",
    "a `Thread` should be started, not have `run` called",
)
.pmd("multithreading", "DontCallThreadRun")
.opt_in();

const THREADS: &[&str] = &["java.lang.Thread"];

impl Rule for DontCallThreadRun {
    fn meta(&self) -> &'static RuleMeta {
        &DONT_CALL_THREAD_RUN_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !calls(node, &["run"], 0) {
            return;
        }
        let on_thread = match ast::receiver(node).map(|receiver| ast::unparenthesized(&receiver)) {
            Some(receiver) if calls(&receiver, &["currentThread"], 0) => {
                ast::receiver(&receiver).is_some_and(|class| ast::compact(&class) == "Thread")
            }
            _ => receiver_type(node).is_some_and(|ty| is_a(ctx, &ty, &[THREADS])),
        };
        if on_thread {
            report(
                &DONT_CALL_THREAD_RUN_META,
                node,
                "`run()` runs in this thread; `start()` starts the other",
                out,
            );
        }
    }
}

/// A loop that counts in `float` stops counting: past 2^24 adding one to a
/// `float` leaves it as it was.
pub(crate) struct DontUseFloatTypeForLoopIndices;

static DONT_USE_FLOAT_TYPE_FOR_LOOP_INDICES_META: RuleMeta = RuleMeta::new(
    "dont-use-float-type-for-loop-indices",
    "a `for` loop should not count in `float`",
)
.pmd("errorprone", "DontUseFloatTypeForLoopIndices")
.opt_in();

impl Rule for DontUseFloatTypeForLoopIndices {
    fn meta(&self) -> &'static RuleMeta {
        &DONT_USE_FLOAT_TYPE_FOR_LOOP_INDICES_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FOR_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // The parts before the body: what the loop declares, and what it
        // changes after each round.
        let mut section = 0;
        let mut counts_in_float = false;
        for element in node.children_with_tokens() {
            if let Some(token) = element.as_token() {
                match token.kind() {
                    SEMI => section += 1,
                    R_PAREN => break,
                    _ => {}
                }
                continue;
            }
            let Some(part) = element.as_node() else {
                continue;
            };
            counts_in_float |= match section {
                0 => {
                    part.kind() == LOCAL_VAR_DECL
                        && ast::declared_type(part).is_some_and(|ty| ast::compact(&ty) == "float")
                }
                2 => part.descendants().any(|name| {
                    name.kind() == NAME_EXPR
                        && scope::evident_type(&name).is_some_and(|ty| ty == "float")
                }),
                _ => false,
            };
        }
        if counts_in_float {
            report(
                &DONT_USE_FLOAT_TYPE_FOR_LOOP_INDICES_META,
                node,
                "count in an `int` or a `double`: a `float` stops at 16,777,216",
                out,
            );
        }
    }
}

/// Checking a field for `null`, locking, and checking again does not make
/// lazy initialization safe unless the field is `volatile`: another thread
/// may see the object before its constructor has finished.
pub(crate) struct DoubleCheckedLocking;

static DOUBLE_CHECKED_LOCKING_META: RuleMeta = RuleMeta::new(
    "double-checked-locking",
    "double-checked locking needs a `volatile` field",
)
.pmd("multithreading", "DoubleCheckedLocking")
.opt_in();

/// The variable an expression names: `name`, or `this.name`.
fn variable_named(expr: &SyntaxNode) -> Option<String> {
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        NAME_EXPR => Some(ast::name_text(&expr)),
        FIELD_ACCESS
            if ast::receiver(&expr).is_some_and(|receiver| is_this_or_super(&receiver)) =>
        {
            ast::tokens(&expr)
                .filter(|token| token.kind() == IDENT)
                .last()
                .map(|token| token.text().to_string())
        }
        _ => None,
    }
}

/// Whether `condition` compares the variable `name` with `null`.
fn is_null_check(condition: &SyntaxNode, name: &str) -> bool {
    let condition = ast::unparenthesized(condition);
    if condition.kind() != BINARY_EXPR || ast::operator(&condition) != "==" {
        return false;
    }
    let sides: Vec<SyntaxNode> = condition
        .children()
        .map(|side| ast::unparenthesized(&side))
        .collect();
    sides.iter().any(|side| ast::is_literal(side, NULL_KW))
        && sides
            .iter()
            .any(|side| variable_named(side).as_deref() == Some(name))
}

/// The nodes of `kind` under `node`.
fn under(node: &SyntaxNode, kind: weavejig_syntax::SyntaxKind) -> Vec<SyntaxNode> {
    node.descendants()
        .skip(1)
        .filter(|child| child.kind() == kind)
        .collect()
}

/// Whether an expression reads a `volatile` field of the class.
fn is_volatile_field(expr: &SyntaxNode) -> bool {
    let expr = ast::unparenthesized(expr);
    let declared = match expr.kind() {
        NAME_EXPR => scope::resolve(&expr, &ast::name_text(&expr)),
        FIELD_ACCESS => variable_named(&expr).and_then(|name| {
            ast::enclosing_type(&expr).and_then(|owner| scope::field(&owner, &name))
        }),
        _ => None,
    };
    declared.is_some_and(|declared| {
        declared.is_field
            && declared
                .node
                .parent()
                .is_some_and(|field| ast::has_modifier(&field, VOLATILE_KW))
    })
}

impl Rule for DoubleCheckedLocking {
    fn meta(&self) -> &'static RuleMeta {
        &DOUBLE_CHECKED_LOCKING_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(body) = ast::body(node) else {
            return;
        };
        if ast::declared_type(node).is_none_or(|ty| ty.kind() == PRIMITIVE_TYPE) {
            return;
        }
        // The method returns one variable, in one place.
        let returns = under(&body, RETURN_STMT);
        let [returned] = returns.as_slice() else {
            return;
        };
        let Some(value) = returned.children().next() else {
            return;
        };
        let Some(name) = variable_named(&value) else {
            return;
        };
        if is_volatile_field(&value) {
            return;
        }
        // A local variable that only ever holds what a `volatile` field
        // holds is as good as the field.
        let declared = scope::resolve(&ast::unparenthesized(&value), &name);
        if let Some(local) = declared.filter(|declared| !declared.is_field) {
            let mut stored: Vec<SyntaxNode> = under(&body, ASSIGN_EXPR)
                .into_iter()
                .filter(|assignment| {
                    assignment
                        .children()
                        .next()
                        .is_some_and(|target| variable_named(&target).as_deref() == Some(&name))
                })
                .filter_map(|assignment| assignment.children().last())
                .collect();
            if local.node.kind() == VARIABLE_DECLARATOR {
                stored.extend(local.node.children().last());
            }
            if !stored.is_empty() && stored.iter().all(is_volatile_field) {
                return;
            }
        }
        // The first `if` asks whether the variable is null, locks, and
        // asks again; then the variable is assigned, and nothing else is.
        let checks = |statement: &SyntaxNode| {
            statement
                .children()
                .next()
                .is_some_and(|condition| is_null_check(&condition, &name))
        };
        let Some(outer) = under(&body, IF_STMT).into_iter().next().filter(checks) else {
            return;
        };
        let locks = under(&outer, SYNCHRONIZED_STMT);
        let [locked] = locks.as_slice() else {
            return;
        };
        let Some(inner) = under(locked, IF_STMT).into_iter().next().filter(checks) else {
            return;
        };
        let assignments = under(&inner, ASSIGN_EXPR);
        let assigned = matches!(assignments.as_slice(), [assignment]
            if assignment
                .children()
                .next()
                .is_some_and(|target| variable_named(&target).as_deref() == Some(&name)));
        if assigned && let Some(method) = ast::name(node) {
            out.push(Diagnostic::new(
                &DOUBLE_CHECKED_LOCKING_META,
                method.text_range(),
                format!("`{name}` should be `volatile` for double-checked locking to work"),
            ));
        }
    }
}

/// `a != null && b.equals(a)` checked the wrong object: it is `b` that the
/// call needs, and `a.equals(b)` is what the check allows.
pub(crate) struct UnusedNullCheckInEquals;

static UNUSED_NULL_CHECK_IN_EQUALS_META: RuleMeta = RuleMeta::new(
    "unused-null-check-in-equals",
    "`equals` should be called on the object that was checked for null",
)
.pmd("errorprone", "UnusedNullCheckInEquals")
.opt_in();

/// Whether a name is a constant the compiler knows the value of: `final`,
/// and given a literal where it is declared.
fn is_compile_time_constant(expr: &SyntaxNode) -> bool {
    if expr.kind() != NAME_EXPR {
        return false;
    }
    scope::resolve(expr, &ast::name_text(expr)).is_some_and(|declared| {
        declared
            .node
            .parent()
            .is_some_and(|declaration| ast::has_modifier(&declaration, FINAL_KW))
            && declared
                .node
                .children()
                .last()
                .is_some_and(|init| ast::unparenthesized(&init).kind() == LITERAL)
    })
}

/// Whether PMD can tell what `equals` a call on `receiver` reaches: it
/// can for a variable of a class of the JDK or of this file, and for what
/// the methods of one return.
fn is_of_known_type(receiver: &SyntaxNode, ctx: &Context<'_>) -> bool {
    let receiver = ast::unparenthesized(receiver);
    if ast::call(&receiver).is_some()
        && let Some(inner) = ast::receiver(&receiver)
        && !is_this_or_super(&inner)
    {
        // What a method of a JDK class returns is a JDK class too, most
        // of the time.
        return written_type(&inner).is_some_and(|ty| is_jdk_class(ctx, &ty));
    }
    written_type(&receiver)
        .is_some_and(|ty| is_jdk_class(ctx, &ty) || declared_here(ctx, &ty).is_some())
}

impl Rule for UnusedNullCheckInEquals {
    fn meta(&self) -> &'static RuleMeta {
        &UNUSED_NULL_CHECK_IN_EQUALS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !calls(node, &["equals"], 1) {
            return;
        }
        let Some(all) = node
            .parent()
            .filter(|parent| parent.kind() == BINARY_EXPR && ast::operator(parent) == "&&")
        else {
            return;
        };
        let Some(argument) = ast::call(node)
            .and_then(|(_, arguments)| ast::arguments(&arguments).into_iter().next())
            .filter(|argument| argument.kind() == NAME_EXPR)
        else {
            return;
        };
        if ast::receiver(node).is_some_and(|receiver| {
            ast::is_literal(&receiver, STRING_LITERAL)
                || is_compile_time_constant(&receiver)
                || !is_of_known_type(&receiver, ctx)
        }) {
            return;
        }
        let name = ast::name_text(&argument);
        let checked = all.descendants().any(|check| {
            check.kind() == BINARY_EXPR
                && ast::operator(&check) == "!="
                && check.children().any(|side| ast::is_literal(&side, NULL_KW))
                && check
                    .children()
                    .any(|side| side.kind() == NAME_EXPR && ast::name_text(&side) == name)
        });
        if checked {
            report(
                &UNUSED_NULL_CHECK_IN_EQUALS_META,
                node,
                &format!("`{name}` was checked for null: call `equals` on it"),
                out,
            );
        }
    }
}

// --- UseIOStreamsWithApacheCommonsFileItem ----------------------------------

/// `FileItem.get()` and `getString()` read an uploaded file into memory,
/// however large it is.
pub(crate) struct UseIoStreamsWithFileItem;

static FILE_ITEM_META: RuleMeta = RuleMeta::new(
    "use-io-streams-with-apache-commons-file-item",
    "uploaded files should be read as a stream, not into memory",
)
.pmd("performance", "UseIOStreamsWithApacheCommonsFileItem")
.opt_in();

impl Rule for UseIoStreamsWithFileItem {
    fn meta(&self) -> &'static RuleMeta {
        &FILE_ITEM_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, _)) = ast::call(node) else {
            return;
        };
        if !matches!(name.text(), "get" | "getString") {
            return;
        }
        let Some(receiver) = ast::receiver(node) else {
            return;
        };
        let types = ctx.types();
        if types.is_a(
            &types.of(&receiver),
            "org.apache.commons.fileupload.FileItem",
        ) {
            out.push(Diagnostic::new(
                &FILE_ITEM_META,
                node.text_range(),
                format!(
                    "`{}` reads the whole file into memory; use `getInputStream`",
                    name.text()
                ),
            ));
        }
    }
}

/// `name.trim();` does nothing: `trim` returns a new string. The result of
/// a method without a side effect is all there is to it, and that of a
/// method like `InputStream.read` says how far it got.
pub(crate) struct UnusedReturnValue;

static UNUSED_RETURN_VALUE_META: RuleMeta = RuleMeta::new(
    "unused-return-value",
    "the result of a method that is called for its result should be used",
)
.pmd("errorprone", "UnusedReturnValue")
.opt_in();

/// Classes whose objects never change, or that are used up by a call, so
/// that all their methods are called for the result.
const PURE_CLASSES: &[&str] = &[
    "java.lang.String",
    "java.math.BigDecimal",
    "java.math.BigInteger",
    "java.time.Duration",
    "java.time.Period",
    "java.util.stream.BaseStream",
];

/// Methods that are called for their result, in any class that has them
/// from the one named: the class, the name, and the number of arguments.
const PURE_METHODS: &[(&str, &str, usize)] = &[
    ("java.lang.Comparable", "compareTo", 1),
    ("java.lang.Iterable", "iterator", 0),
    ("java.util.Collection", "contains", 1),
    ("java.util.Collection", "size", 0),
    ("java.util.List", "get", 1),
    ("java.util.Map", "get", 1),
];

/// Whether a method has the name of one that looks something up.
fn has_getter_name(name: &str) -> bool {
    ["get", "is"].iter().any(|prefix| {
        name.strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with(|first: char| first.is_ascii_uppercase()))
    })
}

/// Whether a method of the JDK is a getter by its name. Those of the
/// network and of files do more than to look something up.
fn is_jdk_getter(method: &Method) -> bool {
    let name = &*method.name;
    has_getter_name(name)
        && method.owner.starts_with("java.")
        && !["java.net.", "java.nio."]
            .iter()
            .any(|package| method.owner.starts_with(package))
        // `getAndIncrement` and its like, and what moves a stream on.
        && !name.starts_with("getAnd")
        && name != "getNextEntry"
}

/// Whether a method declared in the file has to have its result used, going
/// by its annotations and those of its class.
fn asks_to_be_checked(method: &SyntaxNode) -> bool {
    let asks = |node: &SyntaxNode| ast::has_annotation(node, "CheckReturnValue");
    asks(method)
        || !ast::has_annotation(method, "CanIgnoreReturnValue")
            && ast::owner(method).is_some_and(|class| asks(&class))
}

/// The type a call is made on: for one without a receiver, the class that
/// declares the method.
fn called_on(types: &Types, call: &SyntaxNode, method: &Method) -> Type {
    match ast::receiver(call) {
        Some(receiver) => types
            .class_named(&receiver)
            .unwrap_or_else(|| types.of(&receiver)),
        None => Type::class(&method.owner),
    }
}

/// Whether a method of the JDK does nothing but to give a result.
fn is_pure(types: &Types, on: &Type, method: &Method, args: usize) -> bool {
    let name = &*method.name;
    match (name, args) {
        ("toString" | "hashCode", 0) => return true,
        ("equals", 1) => {
            return method
                .params
                .first()
                .is_some_and(|param| param.erased().is_class("java.lang.Object"));
        }
        _ => {}
    }
    PURE_CLASSES.iter().any(|class| types.is_a(on, class))
        // The time does not change what is made from it.
        || !method.is_static && types.is_a(on, "java.time.temporal.Temporal")
        || PURE_METHODS.iter().any(|(class, pure, count)| {
            name == *pure && args == *count && types.is_a(on, class)
        })
}

/// Whether a method of a stream says how much of what it was asked for it
/// did, which may be less.
fn does_some(types: &Types, on: &Type, method: &Method) -> bool {
    let long = Type::Primitive("long");
    let is_partial = match &*method.name {
        "read" => !method.params.is_empty(),
        "skip" => method.params[..] == [long],
        _ => false,
    };
    is_partial && types.is_a(on, "java.io.InputStream")
}

/// Whether a call has no effect, as far as its name and the JDK tell: what
/// has the name of a getter is taken to be one.
pub(super) fn is_pure_call(types: &Types, call: &SyntaxNode) -> bool {
    let Some((name, list)) = ast::call(call) else {
        return false;
    };
    let args = ast::arguments(&list).len();
    args == 0 && has_getter_name(name.text())
        || types.resolve(call, false).is_some_and(|found| {
            let on = called_on(types, call, &found.method);
            is_pure(types, &on, &found.method, args)
        })
}

impl Rule for UnusedReturnValue {
    fn meta(&self) -> &'static RuleMeta {
        &UNUSED_RETURN_VALUE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[EXPR_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // `case 1 -> size();` may be an expression.
        if node
            .parent()
            .is_some_and(|parent| parent.kind() == SWITCH_RULE)
        {
            return;
        }
        let Some(call) = node
            .children()
            .next()
            .map(|expr| ast::unparenthesized(&expr))
        else {
            return;
        };
        let Some((name, list)) = ast::call(&call) else {
            return;
        };
        let types = ctx.types();
        let Some(found) = types.resolve(&call, false) else {
            return;
        };
        let method = &found.method;
        let on = called_on(types, &call, method);
        let args = ast::arguments(&list).len();
        let is_for_result = method.node.as_ref().is_some_and(asks_to_be_checked)
            || is_pure(types, &on, method, args)
            || args == 0 && is_jdk_getter(method)
            || does_some(types, &on, method);
        if method.returns != Type::Primitive("void") && is_for_result {
            out.push(Diagnostic::new(
                &UNUSED_RETURN_VALUE_META,
                call.text_range(),
                format!("the result of `{}()` is not used", name.text()),
            ));
        }
    }
}
