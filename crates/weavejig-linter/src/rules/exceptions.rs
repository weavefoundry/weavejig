//! Rules about exceptions: which to throw, which to catch, and what a
//! `catch` should do with what it caught.

use std::collections::HashSet;

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange, child_node, child_token};

use crate::options::{OptionDefault, OptionSpec};
use crate::types::{Type, Types};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, scope, usages};

// --- Shared: the shape of `try` and `throw` ----------------------------------

/// The types a `catch` clause catches: one, or the alternatives of a union.
pub(super) fn caught_types(clause: &SyntaxNode) -> Vec<SyntaxNode> {
    let Some(ty) = child_node(clause, PARAM).and_then(|param| ast::declared_type(&param)) else {
        return Vec::new();
    };
    if ty.kind() == UNION_TYPE {
        ty.children()
            .filter(|child| ast::is_type(child.kind()))
            .collect()
    } else {
        vec![ty]
    }
}

/// The name a `catch` clause gives to what it caught.
pub(super) fn caught_name(clause: &SyntaxNode) -> Option<String> {
    let param = child_node(clause, PARAM)?;
    Some(ast::name(&param)?.text().to_string())
}

/// The head of a `catch` clause, `catch (… e)`: where a diagnostic about the
/// whole clause goes.
fn catch_head(clause: &SyntaxNode) -> TextRange {
    let start = clause.text_range().start();
    let end = child_token(clause, R_PAREN)
        .map_or(clause.text_range().end(), |paren| paren.text_range().end());
    TextRange::new(start, end)
}

/// The `catch` clauses of a `try` statement, in order.
fn catch_clauses(try_stmt: &SyntaxNode) -> Vec<SyntaxNode> {
    try_stmt
        .children()
        .filter(|child| child.kind() == CATCH_CLAUSE)
        .collect()
}

/// The expression a `throw` statement throws, without parentheses.
fn thrown(throw: &SyntaxNode) -> Option<SyntaxNode> {
    throw
        .children()
        .next()
        .map(|expr| ast::unparenthesized(&expr))
}

/// The only statement of the block of a `catch` clause, if it has just one.
fn only_statement(clause: &SyntaxNode) -> Option<SyntaxNode> {
    let body = ast::body(clause)?;
    let mut statements = body.children();
    let first = statements.next()?;
    statements.next().is_none().then_some(first)
}

/// `new T(…)` up to the end of `T`: where a diagnostic about what is made
/// goes, so that an anonymous class body is not all underlined.
fn new_head(new: &SyntaxNode) -> TextRange {
    let end = classes::instantiated(new).map_or(new.text_range().end(), |ty| ty.text_range().end());
    TextRange::new(new.text_range().start(), end)
}

/// Whether `node` is inside `ancestor_kind` without a lambda, method or
/// class body in between: whether its control flow is part of it.
fn flows_within(node: &SyntaxNode, ancestor_kind: weavejig_syntax::SyntaxKind) -> bool {
    for ancestor in node.ancestors().skip(1) {
        if ancestor.kind() == ancestor_kind {
            return true;
        }
        if matches!(
            ancestor.kind(),
            LAMBDA_EXPR | METHOD_DECL | CONSTRUCTOR_DECL | INITIALIZER_BLOCK | CLASS_BODY
        ) {
            return false;
        }
    }
    false
}

// --- Shared: what one file knows about exception classes -----------------------

/// The exceptions of the JDK that code commonly names, each with the simple
/// name of the class it extends. Simple names are unique in the table.
const JDK_EXCEPTIONS: &[(&str, &str)] = &[
    ("java.lang.Throwable", ""),
    ("java.lang.Exception", "Throwable"),
    ("java.lang.Error", "Throwable"),
    ("java.lang.RuntimeException", "Exception"),
    // Checked, java.lang.
    ("java.lang.CloneNotSupportedException", "Exception"),
    ("java.lang.InterruptedException", "Exception"),
    ("java.lang.ReflectiveOperationException", "Exception"),
    (
        "java.lang.ClassNotFoundException",
        "ReflectiveOperationException",
    ),
    (
        "java.lang.IllegalAccessException",
        "ReflectiveOperationException",
    ),
    (
        "java.lang.InstantiationException",
        "ReflectiveOperationException",
    ),
    (
        "java.lang.NoSuchFieldException",
        "ReflectiveOperationException",
    ),
    (
        "java.lang.NoSuchMethodException",
        "ReflectiveOperationException",
    ),
    (
        "java.lang.reflect.InvocationTargetException",
        "ReflectiveOperationException",
    ),
    // Unchecked, java.lang.
    ("java.lang.ArithmeticException", "RuntimeException"),
    ("java.lang.ArrayStoreException", "RuntimeException"),
    ("java.lang.ClassCastException", "RuntimeException"),
    (
        "java.lang.EnumConstantNotPresentException",
        "RuntimeException",
    ),
    ("java.lang.IllegalArgumentException", "RuntimeException"),
    ("java.lang.IllegalCallerException", "RuntimeException"),
    ("java.lang.IllegalMonitorStateException", "RuntimeException"),
    ("java.lang.IllegalStateException", "RuntimeException"),
    ("java.lang.IndexOutOfBoundsException", "RuntimeException"),
    ("java.lang.LayerInstantiationException", "RuntimeException"),
    ("java.lang.MatchException", "RuntimeException"),
    ("java.lang.NegativeArraySizeException", "RuntimeException"),
    ("java.lang.NullPointerException", "RuntimeException"),
    ("java.lang.SecurityException", "RuntimeException"),
    ("java.lang.TypeNotPresentException", "RuntimeException"),
    (
        "java.lang.UnsupportedOperationException",
        "RuntimeException",
    ),
    ("java.lang.WrongThreadException", "RuntimeException"),
    (
        "java.lang.NumberFormatException",
        "IllegalArgumentException",
    ),
    (
        "java.lang.IllegalThreadStateException",
        "IllegalArgumentException",
    ),
    (
        "java.lang.ArrayIndexOutOfBoundsException",
        "IndexOutOfBoundsException",
    ),
    (
        "java.lang.StringIndexOutOfBoundsException",
        "IndexOutOfBoundsException",
    ),
    (
        "java.lang.annotation.AnnotationTypeMismatchException",
        "RuntimeException",
    ),
    (
        "java.lang.annotation.IncompleteAnnotationException",
        "RuntimeException",
    ),
    (
        "java.lang.invoke.WrongMethodTypeException",
        "RuntimeException",
    ),
    ("java.lang.invoke.LambdaConversionException", "Exception"),
    (
        "java.lang.reflect.InaccessibleObjectException",
        "RuntimeException",
    ),
    (
        "java.lang.reflect.MalformedParameterizedTypeException",
        "RuntimeException",
    ),
    (
        "java.lang.reflect.MalformedParametersException",
        "RuntimeException",
    ),
    (
        "java.lang.reflect.UndeclaredThrowableException",
        "RuntimeException",
    ),
    // Errors.
    ("java.lang.AssertionError", "Error"),
    ("java.lang.LinkageError", "Error"),
    ("java.lang.ThreadDeath", "Error"),
    ("java.lang.VirtualMachineError", "Error"),
    ("java.lang.InternalError", "VirtualMachineError"),
    ("java.lang.OutOfMemoryError", "VirtualMachineError"),
    ("java.lang.StackOverflowError", "VirtualMachineError"),
    ("java.lang.UnknownError", "VirtualMachineError"),
    ("java.lang.BootstrapMethodError", "LinkageError"),
    ("java.lang.ClassCircularityError", "LinkageError"),
    ("java.lang.ClassFormatError", "LinkageError"),
    ("java.lang.ExceptionInInitializerError", "LinkageError"),
    ("java.lang.IncompatibleClassChangeError", "LinkageError"),
    ("java.lang.NoClassDefFoundError", "LinkageError"),
    ("java.lang.UnsatisfiedLinkError", "LinkageError"),
    ("java.lang.VerifyError", "LinkageError"),
    ("java.lang.UnsupportedClassVersionError", "ClassFormatError"),
    (
        "java.lang.reflect.GenericSignatureFormatError",
        "ClassFormatError",
    ),
    (
        "java.lang.AbstractMethodError",
        "IncompatibleClassChangeError",
    ),
    (
        "java.lang.IllegalAccessError",
        "IncompatibleClassChangeError",
    ),
    (
        "java.lang.InstantiationError",
        "IncompatibleClassChangeError",
    ),
    ("java.lang.NoSuchFieldError", "IncompatibleClassChangeError"),
    (
        "java.lang.NoSuchMethodError",
        "IncompatibleClassChangeError",
    ),
    ("java.lang.annotation.AnnotationFormatError", "Error"),
    ("java.io.IOError", "Error"),
    ("java.nio.charset.CoderMalfunctionError", "Error"),
    ("java.util.ServiceConfigurationError", "Error"),
    ("java.util.zip.ZipError", "InternalError"),
    // java.io.
    ("java.io.IOException", "Exception"),
    ("java.io.UncheckedIOException", "RuntimeException"),
    ("java.io.CharConversionException", "IOException"),
    ("java.io.EOFException", "IOException"),
    ("java.io.FileNotFoundException", "IOException"),
    ("java.io.InterruptedIOException", "IOException"),
    ("java.io.ObjectStreamException", "IOException"),
    ("java.io.SyncFailedException", "IOException"),
    ("java.io.UnsupportedEncodingException", "IOException"),
    ("java.io.UTFDataFormatException", "IOException"),
    ("java.io.InvalidClassException", "ObjectStreamException"),
    ("java.io.InvalidObjectException", "ObjectStreamException"),
    ("java.io.NotActiveException", "ObjectStreamException"),
    ("java.io.NotSerializableException", "ObjectStreamException"),
    ("java.io.OptionalDataException", "ObjectStreamException"),
    ("java.io.StreamCorruptedException", "ObjectStreamException"),
    ("java.io.WriteAbortedException", "ObjectStreamException"),
    // java.net.
    ("java.net.HttpRetryException", "IOException"),
    ("java.net.MalformedURLException", "IOException"),
    ("java.net.ProtocolException", "IOException"),
    ("java.net.SocketException", "IOException"),
    ("java.net.UnknownHostException", "IOException"),
    ("java.net.UnknownServiceException", "IOException"),
    ("java.net.BindException", "SocketException"),
    ("java.net.ConnectException", "SocketException"),
    ("java.net.NoRouteToHostException", "SocketException"),
    ("java.net.PortUnreachableException", "SocketException"),
    ("java.net.SocketTimeoutException", "InterruptedIOException"),
    ("java.net.URISyntaxException", "Exception"),
    ("java.net.http.HttpTimeoutException", "IOException"),
    (
        "java.net.http.HttpConnectTimeoutException",
        "HttpTimeoutException",
    ),
    ("javax.net.ssl.SSLException", "IOException"),
    ("javax.net.ssl.SSLHandshakeException", "SSLException"),
    ("javax.net.ssl.SSLPeerUnverifiedException", "SSLException"),
    ("java.rmi.RemoteException", "IOException"),
    // java.nio.
    ("java.nio.BufferOverflowException", "RuntimeException"),
    ("java.nio.BufferUnderflowException", "RuntimeException"),
    ("java.nio.InvalidMarkException", "IllegalStateException"),
    (
        "java.nio.ReadOnlyBufferException",
        "UnsupportedOperationException",
    ),
    ("java.nio.channels.ClosedChannelException", "IOException"),
    (
        "java.nio.channels.AsynchronousCloseException",
        "ClosedChannelException",
    ),
    (
        "java.nio.channels.ClosedByInterruptException",
        "AsynchronousCloseException",
    ),
    (
        "java.nio.channels.FileLockInterruptionException",
        "IOException",
    ),
    (
        "java.nio.channels.NonReadableChannelException",
        "IllegalStateException",
    ),
    (
        "java.nio.channels.NonWritableChannelException",
        "IllegalStateException",
    ),
    (
        "java.nio.channels.OverlappingFileLockException",
        "IllegalStateException",
    ),
    ("java.nio.charset.CharacterCodingException", "IOException"),
    (
        "java.nio.charset.MalformedInputException",
        "CharacterCodingException",
    ),
    (
        "java.nio.charset.UnmappableCharacterException",
        "CharacterCodingException",
    ),
    (
        "java.nio.charset.IllegalCharsetNameException",
        "IllegalArgumentException",
    ),
    (
        "java.nio.charset.UnsupportedCharsetException",
        "IllegalArgumentException",
    ),
    ("java.nio.file.FileSystemException", "IOException"),
    ("java.nio.file.AccessDeniedException", "FileSystemException"),
    (
        "java.nio.file.AtomicMoveNotSupportedException",
        "FileSystemException",
    ),
    (
        "java.nio.file.DirectoryNotEmptyException",
        "FileSystemException",
    ),
    (
        "java.nio.file.FileAlreadyExistsException",
        "FileSystemException",
    ),
    (
        "java.nio.file.FileSystemLoopException",
        "FileSystemException",
    ),
    ("java.nio.file.NoSuchFileException", "FileSystemException"),
    ("java.nio.file.NotDirectoryException", "FileSystemException"),
    ("java.nio.file.NotLinkException", "FileSystemException"),
    (
        "java.nio.file.ClosedFileSystemException",
        "IllegalStateException",
    ),
    (
        "java.nio.file.ClosedWatchServiceException",
        "IllegalStateException",
    ),
    (
        "java.nio.file.DirectoryIteratorException",
        "ConcurrentModificationException",
    ),
    (
        "java.nio.file.FileSystemNotFoundException",
        "RuntimeException",
    ),
    (
        "java.nio.file.InvalidPathException",
        "IllegalArgumentException",
    ),
    (
        "java.nio.file.ProviderNotFoundException",
        "RuntimeException",
    ),
    (
        "java.nio.file.ReadOnlyFileSystemException",
        "UnsupportedOperationException",
    ),
    // java.util.
    (
        "java.util.ConcurrentModificationException",
        "RuntimeException",
    ),
    ("java.util.EmptyStackException", "RuntimeException"),
    ("java.util.IllformedLocaleException", "RuntimeException"),
    ("java.util.MissingResourceException", "RuntimeException"),
    ("java.util.NoSuchElementException", "RuntimeException"),
    ("java.util.InputMismatchException", "NoSuchElementException"),
    (
        "java.util.FormatterClosedException",
        "IllegalStateException",
    ),
    (
        "java.util.IllegalFormatException",
        "IllegalArgumentException",
    ),
    (
        "java.util.DuplicateFormatFlagsException",
        "IllegalFormatException",
    ),
    (
        "java.util.FormatFlagsConversionMismatchException",
        "IllegalFormatException",
    ),
    (
        "java.util.IllegalFormatCodePointException",
        "IllegalFormatException",
    ),
    (
        "java.util.IllegalFormatConversionException",
        "IllegalFormatException",
    ),
    (
        "java.util.IllegalFormatFlagsException",
        "IllegalFormatException",
    ),
    (
        "java.util.IllegalFormatPrecisionException",
        "IllegalFormatException",
    ),
    (
        "java.util.IllegalFormatWidthException",
        "IllegalFormatException",
    ),
    (
        "java.util.MissingFormatArgumentException",
        "IllegalFormatException",
    ),
    (
        "java.util.MissingFormatWidthException",
        "IllegalFormatException",
    ),
    (
        "java.util.UnknownFormatConversionException",
        "IllegalFormatException",
    ),
    (
        "java.util.UnknownFormatFlagsException",
        "IllegalFormatException",
    ),
    ("java.util.InvalidPropertiesFormatException", "IOException"),
    ("java.util.TooManyListenersException", "Exception"),
    ("java.util.concurrent.BrokenBarrierException", "Exception"),
    ("java.util.concurrent.ExecutionException", "Exception"),
    ("java.util.concurrent.TimeoutException", "Exception"),
    (
        "java.util.concurrent.CancellationException",
        "IllegalStateException",
    ),
    (
        "java.util.concurrent.CompletionException",
        "RuntimeException",
    ),
    (
        "java.util.concurrent.RejectedExecutionException",
        "RuntimeException",
    ),
    ("java.util.jar.JarException", "ZipException"),
    ("java.util.prefs.BackingStoreException", "Exception"),
    (
        "java.util.regex.PatternSyntaxException",
        "IllegalArgumentException",
    ),
    ("java.util.zip.DataFormatException", "Exception"),
    ("java.util.zip.ZipException", "IOException"),
    // java.security and javax.crypto.
    ("java.security.GeneralSecurityException", "Exception"),
    ("java.security.PrivilegedActionException", "Exception"),
    ("java.security.AccessControlException", "SecurityException"),
    (
        "java.security.InvalidParameterException",
        "IllegalArgumentException",
    ),
    ("java.security.ProviderException", "RuntimeException"),
    ("java.security.DigestException", "GeneralSecurityException"),
    (
        "java.security.InvalidAlgorithmParameterException",
        "GeneralSecurityException",
    ),
    ("java.security.KeyException", "GeneralSecurityException"),
    (
        "java.security.KeyStoreException",
        "GeneralSecurityException",
    ),
    (
        "java.security.NoSuchAlgorithmException",
        "GeneralSecurityException",
    ),
    (
        "java.security.NoSuchProviderException",
        "GeneralSecurityException",
    ),
    (
        "java.security.SignatureException",
        "GeneralSecurityException",
    ),
    (
        "java.security.UnrecoverableEntryException",
        "GeneralSecurityException",
    ),
    ("java.security.InvalidKeyException", "KeyException"),
    ("java.security.KeyManagementException", "KeyException"),
    (
        "java.security.UnrecoverableKeyException",
        "UnrecoverableEntryException",
    ),
    (
        "java.security.cert.CertificateException",
        "GeneralSecurityException",
    ),
    (
        "java.security.spec.InvalidKeySpecException",
        "GeneralSecurityException",
    ),
    (
        "javax.crypto.BadPaddingException",
        "GeneralSecurityException",
    ),
    (
        "javax.crypto.IllegalBlockSizeException",
        "GeneralSecurityException",
    ),
    (
        "javax.crypto.NoSuchPaddingException",
        "GeneralSecurityException",
    ),
    (
        "javax.crypto.ShortBufferException",
        "GeneralSecurityException",
    ),
    // The rest.
    (
        "java.awt.HeadlessException",
        "UnsupportedOperationException",
    ),
    ("java.sql.SQLException", "Exception"),
    ("java.text.ParseException", "Exception"),
    ("java.time.DateTimeException", "RuntimeException"),
    (
        "java.time.format.DateTimeParseException",
        "DateTimeException",
    ),
    (
        "java.time.temporal.UnsupportedTemporalTypeException",
        "DateTimeException",
    ),
    ("java.time.zone.ZoneRulesException", "DateTimeException"),
    ("javax.management.JMException", "Exception"),
    ("javax.naming.NamingException", "Exception"),
    (
        "javax.security.auth.login.LoginException",
        "GeneralSecurityException",
    ),
    (
        "javax.xml.parsers.ParserConfigurationException",
        "Exception",
    ),
    ("javax.xml.stream.XMLStreamException", "Exception"),
    ("javax.xml.transform.TransformerException", "Exception"),
    ("org.w3c.dom.DOMException", "RuntimeException"),
    ("org.xml.sax.SAXException", "Exception"),
    ("org.xml.sax.SAXParseException", "SAXException"),
];

/// A class the file can say something about: one it declares, or one of
/// the JDK's exceptions.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Class {
    Declared(SyntaxNode),
    Jdk(&'static str),
}

/// The class a type name written in the file refers to, where that is a
/// class the file declares or a JDK exception its imports bring in.
fn class_named(root: &SyntaxNode, written: &str) -> Option<Class> {
    if !written.contains('.')
        && let Some(decl) = ast::names(root)
            .types(written)
            .iter()
            .find(|node| node.kind() == CLASS_DECL)
    {
        return Some(Class::Declared(decl.clone()));
    }
    let simple = classes::simple_name(written);
    JDK_EXCEPTIONS
        .iter()
        .map(|(qualified, _)| *qualified)
        .find(|qualified| {
            classes::simple_name(qualified) == simple
                && classes::refers_to(root, written, qualified)
        })
        .map(Class::Jdk)
}

/// A class and the classes it extends, nearest first, for as far up as they
/// are known.
fn lineage(root: &SyntaxNode, class: Class) -> Vec<Class> {
    let mut found = Vec::new();
    let mut current = Some(class);
    while let Some(class) = current {
        if found.contains(&class) || found.len() > 32 {
            break;
        }
        current = match &class {
            Class::Declared(decl) => {
                classes::superclass(decl).and_then(|written| class_named(root, &written))
            }
            Class::Jdk(qualified) => JDK_EXCEPTIONS
                .iter()
                .find(|(name, _)| name == qualified)
                .and_then(|(_, parent)| {
                    JDK_EXCEPTIONS
                        .iter()
                        .map(|(name, _)| *name)
                        .find(|name| classes::simple_name(name) == *parent)
                })
                .map(Class::Jdk),
        };
        found.push(class);
    }
    found
}

/// Whether the class written as `written` is known to be an exception or
/// error.
pub(super) fn is_throwable(root: &SyntaxNode, written: &str) -> bool {
    class_named(root, written).is_some_and(|class| {
        matches!(
            lineage(root, class).last(),
            Some(Class::Jdk("java.lang.Throwable"))
        )
    })
}

/// Whether an exception of the class written as `thrown` would be caught by
/// a `catch` of the class written as `caught`, as far as the file can tell.
/// A thrown class that is not known could be anything, and so is taken to
/// be caught; a known one is caught only by a class it is known to extend.
/// `thrown` is `None` where the expression thrown has no evident class.
fn is_caught_by(root: &SyntaxNode, thrown: Option<&str>, caught: &str) -> bool {
    let Some(thrown) = thrown.and_then(|written| class_named(root, written)) else {
        return true;
    };
    class_named(root, caught).is_some_and(|caught| lineage(root, thrown).contains(&caught))
}

/// Whether one of the types of a `catch` clause catches `thrown`.
fn clause_catches(root: &SyntaxNode, thrown: Option<&str>, clause: &SyntaxNode) -> bool {
    caught_types(clause)
        .iter()
        .any(|ty| is_caught_by(root, thrown, &scope::type_text(ty)))
}

// --- Catching generic exceptions ----------------------------------------------

/// A `catch` of `Exception`, `RuntimeException`, `Throwable` or `Error`
/// catches far more than the code in the `try` is known to throw, and with
/// it the bugs that should have surfaced. Catching `NullPointerException`
/// hides a missing null check.
pub(crate) struct AvoidCatchingGenericException;

static CATCH_GENERIC_META: RuleMeta = RuleMeta::new(
    "avoid-catching-generic-exception",
    "`catch` clauses should not catch exceptions as general as `Exception`",
)
.pmd("errorprone", "AvoidCatchingGenericException")
.opt_in()
.options(&[OptionSpec {
    name: "types-that-should-not-be-caught",
    default: OptionDefault::List(&[
        "java.lang.NullPointerException",
        "java.lang.Exception",
        "java.lang.RuntimeException",
        "java.lang.Throwable",
        "java.lang.Error",
    ]),
    help: "the exception classes that a `catch` should not name",
}]);

impl Rule for AvoidCatchingGenericException {
    fn meta(&self) -> &'static RuleMeta {
        &CATCH_GENERIC_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CATCH_CLAUSE]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for ty in caught_types(node) {
            let written = scope::type_text(&ty);
            let generic = ctx
                .options
                .list("types-that-should-not-be-caught")
                .iter()
                .any(|qualified| classes::refers_to(ctx.root, &written, qualified));
            if generic {
                out.push(Diagnostic::new(
                    &CATCH_GENERIC_META,
                    ty.text_range(),
                    format!(
                        "`{}` is too general to catch",
                        classes::simple_name(&written)
                    ),
                ));
            }
        }
    }
}

// --- Throwing raw exception types ---------------------------------------------

/// `throw new RuntimeException(…)` tells the caller nothing about what went
/// wrong, and leaves it nothing narrower to catch. The same goes for
/// `Exception`, `Throwable` and `Error`.
pub(crate) struct AvoidThrowingRawExceptionTypes;

static THROW_RAW_META: RuleMeta = RuleMeta::new(
    "avoid-throwing-raw-exception-types",
    "`RuntimeException`, `Exception`, `Throwable` and `Error` should not be thrown as they are",
)
.pmd("design", "AvoidThrowingRawExceptionTypes")
.opt_in();

const RAW_TYPES: [&str; 4] = [
    "java.lang.RuntimeException",
    "java.lang.Exception",
    "java.lang.Throwable",
    "java.lang.Error",
];

/// Whether `expr` is `new T(…)` for the class `qualified`.
fn makes(root: &SyntaxNode, expr: &SyntaxNode, qualified: &str) -> bool {
    classes::instantiated(expr)
        .is_some_and(|ty| classes::refers_to(root, &scope::type_text(&ty), qualified))
}

impl Rule for AvoidThrowingRawExceptionTypes {
    fn meta(&self) -> &'static RuleMeta {
        &THROW_RAW_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[THROW_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(expr) = thrown(node) else {
            return;
        };
        if let Some(raw) = RAW_TYPES
            .iter()
            .find(|qualified| makes(ctx.root, &expr, qualified))
        {
            out.push(Diagnostic::new(
                &THROW_RAW_META,
                new_head(&expr),
                format!(
                    "`{}` says nothing about what went wrong; throw a subclass of it",
                    classes::simple_name(raw)
                ),
            ));
        }
    }
}

// --- Throwing NullPointerException --------------------------------------------

/// A `NullPointerException` thrown by hand reads as if the virtual machine
/// had thrown it. `Objects.requireNonNull` checks and throws in one call,
/// and says so.
pub(crate) struct AvoidThrowingNullPointerException;

static THROW_NPE_META: RuleMeta = RuleMeta::new(
    "avoid-throwing-null-pointer-exception",
    "`NullPointerException` should not be thrown by hand",
)
.pmd("design", "AvoidThrowingNullPointerException")
.opt_in();

const NPE: &str = "java.lang.NullPointerException";

/// Whether a variable thrown at `site` may hold a new
/// `NullPointerException`: a local by its declaration or an assignment, a
/// field by an assignment in the method around `site`.
fn holds_new_npe(root: &SyntaxNode, site: &SyntaxNode, declared: &scope::Declared) -> bool {
    let declaration = &declared.node;
    if declaration.kind() != VARIABLE_DECLARATOR {
        return false;
    }
    let initialized = !declared.is_field
        && declaration
            .children()
            .last()
            .is_some_and(|value| makes(root, &ast::unparenthesized(&value), NPE));
    if initialized {
        return true;
    }
    let within = if declared.is_field {
        site.ancestors()
            .filter(|node| {
                matches!(
                    node.kind(),
                    METHOD_DECL | CONSTRUCTOR_DECL | INITIALIZER_BLOCK
                )
            })
            .last()
    } else {
        usages::scope_of(declaration)
    };
    let Some(within) = within else {
        return false;
    };
    usages::uses(&within, declaration).iter().any(|usage| {
        usages::access(usage) == usages::Access::Write
            && usage
                .ancestors()
                .find(|node| node.kind() == ASSIGN_EXPR)
                .and_then(|assign| assign.children().nth(1))
                .is_some_and(|value| makes(root, &ast::unparenthesized(&value), NPE))
    })
}

impl Rule for AvoidThrowingNullPointerException {
    fn meta(&self) -> &'static RuleMeta {
        &THROW_NPE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[THROW_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(expr) = thrown(node) else {
            return;
        };
        let npe = match expr.kind() {
            NEW_EXPR => makes(ctx.root, &expr, NPE),
            NAME_EXPR => ast::name(&expr)
                .and_then(|name| scope::resolve(&expr, name.text()))
                .is_some_and(|declared| holds_new_npe(ctx.root, &expr, &declared)),
            _ => false,
        };
        if npe {
            let end = match expr.kind() {
                NEW_EXPR => new_head(&expr).end(),
                _ => expr.text_range().end(),
            };
            out.push(Diagnostic::new(
                &THROW_NPE_META,
                TextRange::new(node.text_range().start(), end),
                "`NullPointerException` is thrown by hand; `Objects.requireNonNull` says what was null",
            ));
        }
    }
}

// --- Declaring `throws Exception` ---------------------------------------------

/// `throws Exception` says only that something may go wrong. Callers cannot
/// tell which failures to expect, and must catch everything or pass the
/// vagueness on.
pub(crate) struct SignatureDeclareThrowsException;

static THROWS_EXCEPTION_META: RuleMeta = RuleMeta::new(
    "signature-declare-throws-exception",
    "methods and constructors should not declare `throws Exception`",
)
.pmd("design", "SignatureDeclareThrowsException")
.opt_in()
.options(&[OptionSpec {
    name: "ignore-junit-completely",
    default: OptionDefault::Bool(false),
    help: "allow every method of a JUnit test class to declare `throws Exception`",
}]);

/// The method or constructor a `throws` clause belongs to.
fn thrower(clause: &SyntaxNode) -> Option<SyntaxNode> {
    (clause.kind() == THROWS_CLAUSE)
        .then(|| clause.parent())
        .flatten()
        .filter(|parent| matches!(parent.kind(), METHOD_DECL | CONSTRUCTOR_DECL))
}

/// The types a `throws` clause lists.
fn declared_exceptions(clause: &SyntaxNode) -> Vec<SyntaxNode> {
    clause
        .children()
        .filter(|child| ast::is_type(child.kind()))
        .collect()
}

impl Rule for SignatureDeclareThrowsException {
    fn meta(&self) -> &'static RuleMeta {
        &THROWS_EXCEPTION_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[THROWS_CLAUSE]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(method) = thrower(node) else {
            return;
        };
        let generic = declared_exceptions(node)
            .iter()
            .any(|ty| classes::refers_to(ctx.root, &scope::type_text(ty), "java.lang.Exception"));
        if !generic
            || is_exempt(
                ctx.root,
                &method,
                ctx.options.bool("ignore-junit-completely"),
            )
        {
            return;
        }
        out.push(Diagnostic::new(
            &THROWS_EXCEPTION_META,
            node.text_range(),
            "`throws Exception` does not say what can go wrong; declare the exceptions that are thrown",
        ));
    }
}

/// Nobody has to handle an unchecked exception, so `throws` does nothing for
/// it that `@throws` in the documentation does not do better.
pub(crate) struct AvoidUncheckedExceptionsInSignatures;

static UNCHECKED_META: RuleMeta = RuleMeta::new(
    "avoid-unchecked-exceptions-in-signatures",
    "methods and constructors should not declare unchecked exceptions",
)
.pmd("design", "AvoidUncheckedExceptionsInSignatures")
.opt_in();

impl Rule for AvoidUncheckedExceptionsInSignatures {
    fn meta(&self) -> &'static RuleMeta {
        &UNCHECKED_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[THROWS_CLAUSE]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let types = ctx.types();
        for ty in declared_exceptions(node) {
            if types.is_a(&types.written(&ty), "java.lang.RuntimeException") {
                out.push(Diagnostic::new(
                    &UNCHECKED_META,
                    ty.text_range(),
                    format!(
                        "`{}` is unchecked; say when it is thrown with `@throws` instead",
                        scope::type_text(&ty)
                    ),
                ));
            }
        }
    }
}

/// Whether `written` names the class `qualified` beyond doubt: in full, or
/// by a simple name that the file imports by itself. A wildcard import of
/// a library leaves it open what the name is.
fn names_imported(root: &SyntaxNode, written: &str, qualified: &str) -> bool {
    written == qualified
        || (written == classes::simple_name(qualified)
            && ast::names(root)
                .imports
                .iter()
                .any(|import| !import.is_static && !import.is_wildcard && import.name == qualified))
}

/// The annotations that mark a method as one JUnit or TestNG calls: a test,
/// or set-up or tear-down for tests.
const TEST_ANNOTATIONS: [&str; 25] = [
    "org.junit.Test",
    "org.junit.Before",
    "org.junit.After",
    "org.junit.BeforeClass",
    "org.junit.AfterClass",
    "org.junit.jupiter.api.Test",
    "org.junit.jupiter.api.BeforeEach",
    "org.junit.jupiter.api.AfterEach",
    "org.junit.jupiter.api.BeforeAll",
    "org.junit.jupiter.api.AfterAll",
    "org.junit.jupiter.api.RepeatedTest",
    "org.junit.jupiter.api.TestFactory",
    "org.junit.jupiter.api.TestTemplate",
    "org.junit.jupiter.params.ParameterizedTest",
    "org.testng.annotations.Test",
    "org.testng.annotations.BeforeClass",
    "org.testng.annotations.AfterClass",
    "org.testng.annotations.BeforeGroups",
    "org.testng.annotations.AfterGroups",
    "org.testng.annotations.BeforeMethod",
    "org.testng.annotations.AfterMethod",
    "org.testng.annotations.BeforeSuite",
    "org.testng.annotations.AfterSuite",
    "org.testng.annotations.BeforeTest",
    "org.testng.annotations.AfterTest",
];

/// Whether a class is a JUnit 3 test class: a concrete top-level class that
/// extends `TestCase`, directly or by way of other classes of the file.
fn is_junit3_class(root: &SyntaxNode, class: &SyntaxNode) -> bool {
    if class.kind() != CLASS_DECL
        || ast::has_modifier(class, ABSTRACT_KW)
        || class
            .parent()
            .is_none_or(|parent| parent.kind() != COMPILATION_UNIT)
    {
        return false;
    }
    let mut current = class.clone();
    for _ in 0..32 {
        let Some(written) = classes::superclass(&current) else {
            return false;
        };
        if names_imported(root, &written, "junit.framework.TestCase") {
            return true;
        }
        let parent = root
            .descendants()
            .find(|node| node.kind() == CLASS_DECL && ast::name_text(node) == written);
        match parent {
            Some(parent) => current = parent,
            None => return false,
        }
    }
    false
}

/// Whether a method is one that a test framework calls, or that overrides
/// another, and so does not choose what it declares.
fn is_exempt(root: &SyntaxNode, method: &SyntaxNode, junit_completely: bool) -> bool {
    let annotated = ast::annotations(method).iter().any(|annotation| {
        let written = ast::annotation_name(annotation);
        written == "Override"
            || written == "java.lang.Override"
            || TEST_ANNOTATIONS
                .iter()
                .any(|qualified| names_imported(root, &written, qualified))
    });
    if annotated {
        return true;
    }
    if !ast::owner(method).is_some_and(|owner| is_junit3_class(root, &owner)) {
        return false;
    }
    if junit_completely {
        return true;
    }
    if method.kind() != METHOD_DECL {
        return false;
    }
    let name = ast::name_text(method);
    name == "setUp"
        || name == "tearDown"
        || (name.starts_with("test")
            && ast::has_modifier(method, PUBLIC_KW)
            && !ast::has_modifier(method, STATIC_KW)
            && ast::declared_type(method).is_some_and(|ty| ast::compact(&ty) == "void"))
}

// --- Identical catch branches -------------------------------------------------

/// Two `catch` clauses that do the same thing say it twice. One clause
/// that lists both exceptions, `catch (A | B e)`, says it once.
pub(crate) struct IdenticalCatchBranches;

static IDENTICAL_CATCH_META: RuleMeta = RuleMeta::new(
    "identical-catch-branches",
    "`catch` clauses that do the same should be one multi-catch",
)
.pmd("codestyle", "IdenticalCatchBranches")
.opt_in();

/// The block of a `catch` clause as its tokens, with the name of the
/// exception replaced by a placeholder: what two clauses that do the same
/// have in common.
fn branch_shape(clause: &SyntaxNode) -> Option<Vec<String>> {
    let name = caught_name(clause)?;
    let body = ast::body(clause)?;
    Some(
        body.descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .filter(|token| !token.kind().is_trivia())
            .map(|token| {
                if token.kind() == IDENT && token.text() == name {
                    "\0".to_string()
                } else {
                    token.text().to_string()
                }
            })
            .collect(),
    )
}

impl Rule for IdenticalCatchBranches {
    fn meta(&self) -> &'static RuleMeta {
        &IDENTICAL_CATCH_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[TRY_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let clauses = catch_clauses(node);
        let shapes: Vec<_> = clauses.iter().map(branch_shape).collect();
        for (index, clause) in clauses.iter().enumerate() {
            let Some(shape) = &shapes[index] else {
                continue;
            };
            let Some(first) = shapes[..index]
                .iter()
                .position(|earlier| earlier.as_ref() == Some(shape))
            else {
                continue;
            };
            let other = caught_types(&clauses[first])
                .first()
                .map(|ty| classes::simple_name(&scope::type_text(ty)).to_string())
                .unwrap_or_default();
            out.push(Diagnostic::new(
                &IDENTICAL_CATCH_META,
                catch_head(clause),
                format!(
                    "this `catch` does the same as the one for `{other}`; catch both in one clause"
                ),
            ));
        }
    }
}

// --- Extending Error and Throwable --------------------------------------------

/// `Error` is for failures of the virtual machine that a program cannot
/// recover from. An application's own exception that extends it slips past
/// every `catch (Exception e)`.
pub(crate) struct DoNotExtendJavaLangError;

static EXTEND_ERROR_META: RuleMeta = RuleMeta::new(
    "do-not-extend-java-lang-error",
    "classes should not extend `Error`",
)
.pmd("design", "DoNotExtendJavaLangError")
.opt_in();

/// `Throwable` is the root of both exceptions and errors. A class that
/// extends it directly is neither, and handlers written for either miss it.
pub(crate) struct DoNotExtendJavaLangThrowable;

static EXTEND_THROWABLE_META: RuleMeta = RuleMeta::new(
    "do-not-extend-java-lang-throwable",
    "classes should not extend `Throwable` directly",
)
.pmd("errorprone", "DoNotExtendJavaLangThrowable")
.opt_in();

/// Reports a class that extends `qualified`, at its name.
fn check_extends(
    node: &SyntaxNode,
    ctx: &Context<'_>,
    qualified: &str,
    meta: &'static RuleMeta,
    message: &str,
    out: &mut Vec<Diagnostic>,
) {
    if node.kind() != CLASS_DECL {
        return;
    }
    let extends = classes::superclass(node)
        .is_some_and(|written| classes::refers_to(ctx.root, &written, qualified));
    if extends && let Some(name) = ast::name(node) {
        out.push(Diagnostic::new(meta, name.text_range(), message));
    }
}

impl Rule for DoNotExtendJavaLangError {
    fn meta(&self) -> &'static RuleMeta {
        &EXTEND_ERROR_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        check_extends(
            node,
            ctx,
            "java.lang.Error",
            &EXTEND_ERROR_META,
            "`Error` is for failures of the virtual machine; extend `Exception` or `RuntimeException`",
            out,
        );
    }
}

impl Rule for DoNotExtendJavaLangThrowable {
    fn meta(&self) -> &'static RuleMeta {
        &EXTEND_THROWABLE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        check_extends(
            node,
            ctx,
            "java.lang.Throwable",
            &EXTEND_THROWABLE_META,
            "extend `Exception` or `RuntimeException` rather than `Throwable`",
            out,
        );
    }
}

// --- instanceof on a caught exception -----------------------------------------

/// A `catch` that asks what it caught with `instanceof` is doing by hand
/// what `catch` clauses are for. One clause per exception class keeps each
/// handler with the exception it handles.
///
/// Inside `catch` clauses nested in one another, PMD reports such a test
/// once for each clause around it; this rule reports it once.
pub(crate) struct AvoidInstanceofChecksInCatchClause;

static INSTANCEOF_META: RuleMeta = RuleMeta::new(
    "avoid-instanceof-checks-in-catch-clause",
    "caught exceptions should be told apart by `catch` clauses, not `instanceof`",
)
.pmd("errorprone", "AvoidInstanceofChecksInCatchClause")
.opt_in();

impl Rule for AvoidInstanceofChecksInCatchClause {
    fn meta(&self) -> &'static RuleMeta {
        &INSTANCEOF_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[INSTANCEOF_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(tested) = node
            .children()
            .next()
            .map(|expr| ast::unparenthesized(&expr))
        else {
            return;
        };
        if tested.kind() != NAME_EXPR {
            return;
        }
        let caught = ast::name(&tested)
            .and_then(|name| scope::resolve(&tested, name.text()))
            .is_some_and(|declared| {
                declared.node.kind() == PARAM
                    && declared
                        .node
                        .parent()
                        .is_some_and(|parent| parent.kind() == CATCH_CLAUSE)
            });
        if caught {
            out.push(Diagnostic::new(
                &INSTANCEOF_META,
                node.text_range(),
                format!(
                    "`{}` is a caught exception; give the class tested for a `catch` clause of its own",
                    ast::name_text(&tested)
                ),
            ));
        }
    }
}

// --- printStackTrace ----------------------------------------------------------

/// `printStackTrace()` writes to standard error, where nothing collects
/// it, timestamps it, or decides whether it matters. A logger does.
pub(crate) struct AvoidPrintStackTrace;

static PRINT_STACK_TRACE_META: RuleMeta = RuleMeta::new(
    "avoid-print-stack-trace",
    "exceptions should be logged, not printed with `printStackTrace()`",
)
.pmd("bestpractices", "AvoidPrintStackTrace")
.opt_in();

impl Rule for AvoidPrintStackTrace {
    fn meta(&self) -> &'static RuleMeta {
        &PRINT_STACK_TRACE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some((name, args)) = ast::call(node) else {
            return;
        };
        if name.text() == "printStackTrace"
            && ast::arguments(&args).is_empty()
            && ast::receiver(node).is_some()
        {
            out.push(Diagnostic::new(
                &PRINT_STACK_TRACE_META,
                node.text_range(),
                "`printStackTrace()` writes to standard error; log the exception instead",
            ));
        }
    }
}

// --- Wrapping an exception in its own class ------------------------------------

/// `catch (E e) { throw new E(e); }` replaces an exception with another of
/// the same class that says nothing more. Letting the first one through is
/// shorter, and keeps its stack trace on top.
pub(crate) struct AvoidThrowingNewInstanceOfSameException;

static THROW_SAME_META: RuleMeta = RuleMeta::new(
    "avoid-throwing-new-instance-of-same-exception",
    "a `catch` should not only wrap the exception in a new one of the same class",
)
.pmd("design", "AvoidThrowingNewInstanceOfSameException")
.opt_in();

/// Whether `expr` mentions the variable `name`.
fn mentions(expr: &SyntaxNode, name: &str) -> bool {
    expr.descendants()
        .any(|node| node.kind() == NAME_EXPR && ast::name_text(&node) == name)
}

impl Rule for AvoidThrowingNewInstanceOfSameException {
    fn meta(&self) -> &'static RuleMeta {
        &THROW_SAME_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CATCH_CLAUSE]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let types = caught_types(node);
        let (Some(throw), Some(name), [caught]) = (
            only_statement(node).filter(|statement| statement.kind() == THROW_STMT),
            caught_name(node),
            types.as_slice(),
        ) else {
            return;
        };
        let Some(new) = thrown(&throw).filter(|expr| expr.kind() == NEW_EXPR) else {
            return;
        };
        let same = classes::instantiated(&new).is_some_and(|made| {
            classes::simple_name(&scope::type_text(&made))
                == classes::simple_name(&scope::type_text(caught))
        });
        let wraps = child_node(&new, ARG_LIST)
            .map(|list| ast::arguments(&list))
            .is_some_and(|args| matches!(args.as_slice(), [only] if mentions(only, &name)));
        if same && wraps {
            out.push(Diagnostic::new(
                &THROW_SAME_META,
                TextRange::new(throw.text_range().start(), new_head(&new).end()),
                format!(
                    "`{name}` is wrapped in a new exception of its own class; let it through instead"
                ),
            ));
        }
    }
}

// --- throw and return in finally ----------------------------------------------

/// An exception thrown from a `finally` block replaces whatever the `try`
/// was about to throw or return. The original failure is lost without a
/// trace.
pub(crate) struct DoNotThrowExceptionInFinally;

static THROW_IN_FINALLY_META: RuleMeta = RuleMeta::new(
    "do-not-throw-exception-in-finally",
    "`finally` blocks should not throw",
)
.pmd("errorprone", "DoNotThrowExceptionInFinally")
.opt_in();

impl Rule for DoNotThrowExceptionInFinally {
    fn meta(&self) -> &'static RuleMeta {
        &THROW_IN_FINALLY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[FINALLY_CLAUSE]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !node.descendants().any(|inner| inner.kind() == THROW_STMT) {
            return;
        }
        let range = child_token(node, FINALLY_KW).map_or(node.text_range(), |kw| kw.text_range());
        out.push(Diagnostic::new(
            &THROW_IN_FINALLY_META,
            range,
            "a `throw` in this `finally` block can replace the exception the `try` threw",
        ));
    }
}

/// A `return` in a `finally` block wins over everything: the value the
/// `try` returned, and any exception it threw, which is silently dropped.
pub(crate) struct ReturnFromFinallyBlock;

static RETURN_IN_FINALLY_META: RuleMeta = RuleMeta::new(
    "return-from-finally-block",
    "`finally` blocks should not return",
)
.pmd("errorprone", "ReturnFromFinallyBlock")
.opt_in();

impl Rule for ReturnFromFinallyBlock {
    fn meta(&self) -> &'static RuleMeta {
        &RETURN_IN_FINALLY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[RETURN_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if flows_within(node, FINALLY_CLAUSE) {
            out.push(Diagnostic::new(
                &RETURN_IN_FINALLY_META,
                node.text_range(),
                "a `return` in a `finally` block discards any exception the `try` threw",
            ));
        }
    }
}

// --- Rethrowing what was caught -----------------------------------------------

/// Whether a `catch` clause does nothing but `throw` what it caught, as
/// it is: `catch (E e) { throw e; }`.
fn only_rethrows(clause: &SyntaxNode) -> bool {
    let (Some(name), Some(statement)) = (caught_name(clause), only_statement(clause)) else {
        return false;
    };
    statement.kind() == THROW_STMT
        && thrown(&statement).is_some_and(|thrown| {
            let thrown = ast::unparenthesized(&thrown);
            thrown.kind() == NAME_EXPR && ast::name_text(&thrown) == name
        })
}

/// `catch (E e) { throw e; }` does what having no `catch` would do. It is
/// only of use before a `catch` of a superclass, which it keeps `E` away
/// from.
pub(crate) struct AvoidRethrowingException;

static RETHROW_META: RuleMeta = RuleMeta::new(
    "avoid-rethrowing-exception",
    "a `catch` should do more than rethrow what it caught",
)
.pmd("design", "AvoidRethrowingException")
.opt_in();

impl Rule for AvoidRethrowingException {
    fn meta(&self) -> &'static RuleMeta {
        &RETHROW_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CATCH_CLAUSE]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !only_rethrows(node) {
            return;
        }
        let name = caught_name(node).unwrap_or_default();
        // A later clause that would catch it otherwise gives the rethrow a
        // point.
        let later: Vec<SyntaxNode> = node
            .parent()
            .map(|try_stmt| {
                catch_clauses(&try_stmt)
                    .into_iter()
                    .skip_while(|clause| clause != node)
                    .skip(1)
                    .collect()
            })
            .unwrap_or_default();
        let shields = caught_types(node).iter().any(|ty| {
            let written = scope::type_text(ty);
            later
                .iter()
                .any(|clause| clause_catches(ctx.root, Some(&written), clause))
        });
        if !shields {
            out.push(Diagnostic::new(
                &RETHROW_META,
                catch_head(node),
                format!("this `catch` only rethrows `{name}`; leave it out"),
            ));
        }
    }
}

// --- Losing the cause -----------------------------------------------------------

/// An exception thrown from a `catch` without a word of the one it caught
/// hides where the failure came from: the stack trace of the first is what
/// says where to look.
pub(crate) struct PreserveStackTrace;

static PRESERVE_META: RuleMeta = RuleMeta::new(
    "preserve-stack-trace",
    "an exception thrown from a `catch` should have the caught one as its cause",
)
.pmd("bestpractices", "PreserveStackTrace")
.opt_in();

/// Exceptions that only wrap another, and the methods that return it. The
/// wrapper's own stack trace says nothing.
const WRAPPERS: [&str; 2] = [
    "java.lang.reflect.InvocationTargetException",
    "java.security.PrivilegedActionException",
];
const UNWRAPPING: [&str; 3] = ["getCause", "getException", "getTargetException"];

/// What a `catch` clause caught.
struct Caught {
    param: SyntaxNode,
    name: String,
    /// Whether its cause is as good as the exception itself.
    is_wrapper: bool,
}

impl Caught {
    fn of(root: &SyntaxNode, clause: &SyntaxNode) -> Option<Caught> {
        let types = caught_types(clause);
        Some(Caught {
            param: child_node(clause, PARAM)?,
            name: caught_name(clause)?,
            is_wrapper: matches!(types.as_slice(), [only] if WRAPPERS
                .iter()
                .any(|wrapper| names_imported(root, &scope::type_text(only), wrapper))),
        })
    }

    /// Whether an exception thrown as `expr` leads back to the caught one.
    /// Whatever takes it as an argument is taken to keep it.
    fn is_kept_by(&self, expr: &SyntaxNode, depth: usize) -> bool {
        let expr = ast::unparenthesized(expr);
        match expr.kind() {
            CAST_EXPR => expr
                .children()
                .last()
                .is_some_and(|inner| self.is_kept_by(&inner, depth)),
            // Whichever it turns out to be.
            CONDITIONAL_EXPR => expr
                .children()
                .skip(1)
                .all(|branch| self.is_kept_by(&branch, depth)),
            NAME_EXPR => self.is_held_by(&expr, depth),
            NEW_EXPR => child_node(&expr, ARG_LIST)
                .is_some_and(|list| list.children().any(|arg| self.is_kept_by(&arg, depth))),
            METHOD_CALL => {
                let Some((method, list)) = ast::call(&expr) else {
                    return false;
                };
                if list.children().any(|arg| self.is_kept_by(&arg, depth)) {
                    return true;
                }
                let Some(receiver) = ast::receiver(&expr).map(|expr| ast::unparenthesized(&expr))
                else {
                    return false;
                };
                if is_name(&receiver, &self.name) {
                    return method.text() == "fillInStackTrace"
                        || (self.is_wrapper && UNWRAPPING.contains(&method.text()));
                }
                match receiver.kind() {
                    METHOD_CALL | NEW_EXPR => self.is_kept_by(&receiver, depth),
                    // A builder, say, that was given it.
                    NAME_EXPR => {
                        scope::resolve(&receiver, &ast::name_text(&receiver)).is_some()
                            && self.is_held_by(&receiver, depth)
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }

    /// Whether the variable `name` holds the caught exception, or another
    /// that was given it. Of a variable that is not declared in this file,
    /// such as an inherited field, the file does not say, and it is given
    /// the benefit of the doubt.
    fn is_held_by(&self, name: &SyntaxNode, depth: usize) -> bool {
        let Some(declared) = scope::resolve(name, &ast::name_text(name)) else {
            return true;
        };
        if declared.node == self.param {
            return true;
        }
        if depth > 4 {
            return false;
        }
        // What the variable has from its declaration: the value given to
        // it, or what a pattern found it to be.
        let initial = match declared.node.kind() {
            VARIABLE_DECLARATOR => declared.node.children().next(),
            TYPE_PATTERN => declared
                .node
                .parent()
                .filter(|parent| parent.kind() == INSTANCEOF_EXPR)
                .and_then(|test| test.children().next()),
            _ => None,
        };
        if initial.is_some_and(|value| self.is_kept_by(&value, depth + 1)) {
            return true;
        }
        // And from the `catch` block.
        self.param
            .parent()
            .and_then(|clause| ast::body(&clause))
            .is_some_and(|block| {
                usages::uses(&block, &declared.node)
                    .iter()
                    .any(|usage| self.is_given_at(usage, depth))
            })
    }

    /// Whether the variable used at `usage` gets hold of the caught
    /// exception there: `r = new X(e)`, `r.initCause(e)`.
    fn is_given_at(&self, usage: &SyntaxNode, depth: usize) -> bool {
        if usages::access(usage) == usages::Access::Write {
            return usage
                .parent()
                .and_then(|assign| assign.children().nth(1))
                .is_some_and(|value| self.is_kept_by(&value, depth + 1));
        }
        // The calls in a chain that starts with the variable.
        std::iter::successors(usage.parent(), SyntaxNode::parent)
            .take_while(|node| matches!(node.kind(), METHOD_CALL | FIELD_ACCESS))
            .filter_map(|call| child_node(&call, ARG_LIST))
            .any(|list| list.children().any(|arg| self.is_kept_by(&arg, depth + 1)))
    }
}

fn is_name(expr: &SyntaxNode, name: &str) -> bool {
    let expr = ast::unparenthesized(expr);
    expr.kind() == NAME_EXPR && ast::name_text(&expr) == name
}

impl Rule for PreserveStackTrace {
    fn meta(&self) -> &'static RuleMeta {
        &PRESERVE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[THROW_STMT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(expr) = thrown(node) else {
            return;
        };
        let lost = node
            .ancestors()
            .take_while(|ancestor| !matches!(ancestor.kind(), LAMBDA_EXPR | CLASS_BODY))
            .filter(|ancestor| ancestor.kind() == CATCH_CLAUSE)
            .filter_map(|clause| Caught::of(ctx.root, &clause))
            .filter(|caught| !super::unused::is_meant_unused(&caught.name))
            .find(|caught| !caught.is_kept_by(&expr, 0));
        if let Some(caught) = lost {
            out.push(Diagnostic::new(
                &PRESERVE_META,
                node.text_range(),
                format!(
                    "the stack trace of `{}` is lost; pass it on as the cause",
                    caught.name
                ),
            ));
        }
    }
}

// --- ExceptionAsFlowControl -------------------------------------------------

/// An exception that is thrown and caught in the same method is a jump to
/// the `catch` clause, and one that is hard to follow.
pub(crate) struct ExceptionAsFlowControl;

static FLOW_CONTROL_META: RuleMeta = RuleMeta::new(
    "exception-as-flow-control",
    "exceptions should not be thrown just to be caught in the same method",
)
.pmd("design", "ExceptionAsFlowControl")
.opt_in();

/// Whether a clause catches an exception of the type `thrown`: `None`
/// where too little is known about it.
fn catches(types: &Types, clause: &SyntaxNode, thrown: &Type) -> Option<bool> {
    let mut is_certain = true;
    for ty in caught_types(clause) {
        let caught = types.written(&ty);
        // What is not known to be anything else is an exception.
        let is_exception = || {
            matches!(
                caught.class_name(),
                Some("java.lang.Exception" | "java.lang.Throwable")
            ) && thrown
                .class_name()
                .is_some_and(|name| !name.ends_with("Error"))
        };
        match types.is_subtype(thrown, &caught) {
            Some(true) => return Some(true),
            None if is_exception() => return Some(true),
            None => is_certain = false,
            Some(false) => {}
        }
    }
    is_certain.then_some(false)
}

/// The clause that catches what a statement throws, within the same method.
fn caught_by(types: &Types, statement: &SyntaxNode) -> Option<SyntaxNode> {
    let thrown = types.of(&thrown(statement)?);
    let mut inner = statement.clone();
    while let Some(node) = inner.parent() {
        if matches!(node.kind(), LAMBDA_EXPR | CLASS_BODY) {
            return None;
        }
        // Not from a `catch` or `finally` of the same statement.
        if node.kind() == TRY_STMT && inner.kind() == BLOCK {
            for clause in catch_clauses(&node) {
                if catches(types, &clause, &thrown)? {
                    if only_rethrows(&clause) {
                        break;
                    }
                    return Some(clause);
                }
            }
        }
        inner = node;
    }
    None
}

impl Rule for ExceptionAsFlowControl {
    fn meta(&self) -> &'static RuleMeta {
        &FLOW_CONTROL_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let throws = ctx
            .root
            .descendants()
            .filter(|node| node.kind() == THROW_STMT);
        let mut reported: HashSet<SyntaxNode> = HashSet::new();
        for statement in throws {
            let Some(clause) = caught_by(ctx.types(), &statement) else {
                continue;
            };
            let head = catch_head(&clause);
            let line = ctx.first_line(&statement);
            if reported.insert(clause) {
                out.push(Diagnostic::new(
                    &FLOW_CONTROL_META,
                    head,
                    format!("this catches the exception thrown on line {line}, like a `goto`"),
                ));
            }
        }
    }
}
