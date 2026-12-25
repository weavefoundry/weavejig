//! Rules about strings and string builders: text handled in ways that
//! cost more than they need to, or that do not mean what they seem to.
//!
//! Most of them turn on whether an expression is a `String` or a
//! `StringBuilder`. One file says that for its own variables and methods,
//! and `java.lang` is known well enough to follow a chain of calls on
//! them; what a method of some other class returns is not known, and the
//! rules say nothing about it.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node};

use crate::options::{OptionDefault, OptionSpec};
use crate::types::Type;
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, scope, usages};

// --- What type an expression has ---------------------------------------------

const STRING: &str = "String";

fn is_builder(ty: &str) -> bool {
    matches!(ty, "StringBuilder" | "StringBuffer")
}

/// A type name without the `java.lang.` it may be written with.
fn normalised(ty: String) -> String {
    match ty.strip_prefix("java.lang.") {
        Some(simple) if !simple.contains('.') => simple.to_string(),
        _ => ty,
    }
}

/// The type of an expression, as far as the file and the methods of
/// `String` and the builders show it; `None` where they do not.
pub(super) fn expr_type(expr: &SyntaxNode) -> Option<String> {
    typed(expr, 0)
}

fn is_string(expr: &SyntaxNode) -> bool {
    expr_type(expr).as_deref() == Some(STRING)
}

fn typed(expr: &SyntaxNode, depth: usize) -> Option<String> {
    if depth > 12 {
        return None;
    }
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        NAME_EXPR | FIELD_ACCESS => match variable(&expr) {
            Some(declared) => variable_type(&declared, depth),
            None if expr.kind() == FIELD_ACCESS => {
                // A field of another object of one of the file's classes.
                let owner = typed(&ast::receiver(&expr)?, depth + 1)?;
                let name = ast::tokens(&expr).filter(|t| t.kind() == IDENT).last()?;
                let field = scope::field(&file_class(&expr, &owner)?, name.text())?;
                variable_type(&field, depth)
            }
            None => None,
        },
        ARRAY_ACCESS => typed(&expr.children().next()?, depth + 1)?
            .strip_suffix("[]")
            .map(str::to_string),
        BINARY_EXPR if ast::operator(&expr) == "+" => {
            let mut operands = expr.children();
            let (left, right) = (operands.next()?, operands.next()?);
            let is_string =
                |operand: &SyntaxNode| typed(operand, depth + 1).as_deref() == Some(STRING);
            (is_string(&left) || is_string(&right)).then(|| STRING.to_string())
        }
        METHOD_CALL => call_type(&expr, depth),
        CONDITIONAL_EXPR => {
            let mut parts = expr.children().skip(1);
            let (then, otherwise) = (parts.next()?, parts.next()?);
            let ty = typed(&then, depth + 1)?;
            (typed(&otherwise, depth + 1).as_ref() == Some(&ty)).then_some(ty)
        }
        ASSIGN_EXPR => typed(&expr.children().next()?, depth + 1),
        _ => scope::evident_type(&expr).map(normalised),
    }
}

/// The declaration a name, or `this.name`, refers to.
pub(super) fn variable(expr: &SyntaxNode) -> Option<scope::Declared> {
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        NAME_EXPR => scope::resolve(&expr, ast::name(&expr)?.text()),
        FIELD_ACCESS => {
            let name = ast::tokens(&expr).filter(|t| t.kind() == IDENT).last()?;
            usages::is_this_access(&expr, name.text())
                .then(|| ast::enclosing_type(&expr))
                .flatten()
                .and_then(|owner| scope::field(&owner, name.text()))
        }
        _ => None,
    }
}

/// The type a variable is declared with, or for `var` the type of what it
/// is initialized with.
fn variable_type(declared: &scope::Declared, depth: usize) -> Option<String> {
    if let Some(ty) = scope::declared_type_text(declared) {
        return Some(normalised(ty));
    }
    if declared.node.kind() != VARIABLE_DECLARATOR || declared.ty.is_none() {
        return None;
    }
    typed(&initializer(&declared.node)?, depth + 1)
}

/// What a variable declarator is initialized with.
pub(super) fn initializer(declarator: &SyntaxNode) -> Option<SyntaxNode> {
    declarator.children().next()
}

fn call_type(call: &SyntaxNode, depth: usize) -> Option<String> {
    let (name, args) = ast::call(call)?;
    let name = name.text();
    let argc = ast::arguments(&args).len();
    let Some(receiver) = ast::receiver(call) else {
        return own_method_type(call, name, argc);
    };
    match receiver.kind() {
        THIS_EXPR if receiver.children().next().is_none() => {
            return own_method_type(call, name, argc);
        }
        SUPER_EXPR => return (name == "toString" && argc == 0).then(|| STRING.to_string()),
        _ => {}
    }
    // A class named for one of its static methods.
    if is_class_name(&receiver) {
        let class = normalised(ast::compact(&receiver));
        return static_type(&class, name, argc).map(str::to_string);
    }
    // Every object has `toString()`, whatever its class.
    if name == "toString" && argc == 0 {
        return Some(STRING.to_string());
    }
    if let Some(element) = element_type(&receiver, name, argc) {
        return Some(element);
    }
    let receiver_type = typed(&receiver, depth + 1)?;
    member_type(call, &receiver_type, name, argc)
}

/// What a few methods of the collections return: the type argument the
/// variable they are called on is declared with, as `String` for `next()`
/// on an `Iterator<String>`.
fn element_type(receiver: &SyntaxNode, name: &str, argc: usize) -> Option<String> {
    let ty = variable(receiver)?
        .ty
        .filter(|ty| ty.kind() == NAMED_TYPE)?;
    let written = scope::type_text(&ty);
    let index = match (classes::simple_name(&written), name, argc) {
        ("Iterator" | "ListIterator", "next", 0) => 0,
        ("List" | "ArrayList" | "LinkedList", "get", 1) => 0,
        ("Optional", "get" | "orElseThrow", 0) => 0,
        ("Supplier", "get", 0) => 0,
        ("Entry", "getKey", 0) => 0,
        ("Entry", "getValue", 0) => 1,
        ("Map" | "HashMap" | "LinkedHashMap" | "TreeMap", "get", 1) => 1,
        _ => return None,
    };
    child_node(&ty, TYPE_ARGS)?
        .children()
        .filter(|argument| ast::is_type(argument.kind()))
        .nth(index)
        .filter(|argument| matches!(argument.kind(), NAMED_TYPE | ARRAY_TYPE))
        .map(|argument| normalised(scope::type_text(&argument)))
}

/// The return type of a method the file's own classes declare, called by
/// its simple name. Overloads have to agree on it.
fn own_method_type(site: &SyntaxNode, name: &str, argc: usize) -> Option<String> {
    for owner in site.ancestors().filter(|node| {
        node.kind().is_type_decl()
            || (matches!(node.kind(), NEW_EXPR | ENUM_CONSTANT)
                && child_node(node, CLASS_BODY).is_some())
    }) {
        if let Some(ty) = method_type(&owner, name) {
            return ty;
        }
    }
    (name == "toString" && argc == 0).then(|| STRING.to_string())
}

/// What some static methods of `java.lang` return.
fn static_type(class: &str, name: &str, argc: usize) -> Option<&'static str> {
    match (class, name) {
        ("String", "valueOf" | "format" | "join" | "copyValueOf") => Some(STRING),
        (
            "Integer" | "Long" | "Short" | "Byte" | "Double" | "Float" | "Boolean" | "Character",
            "toString" | "toHexString" | "toBinaryString" | "toOctalString",
        ) => Some(STRING),
        ("Objects", "toString") => Some(STRING),
        ("Arrays", "toString" | "deepToString") => Some(STRING),
        ("System", "lineSeparator") => Some(STRING),
        ("System", "getProperty") => Some(STRING),
        ("System", "getenv") if argc == 1 => Some(STRING),
        _ => None,
    }
}

/// What a method of `String`, of a builder, or of every object returns.
fn member_type(site: &SyntaxNode, receiver: &str, name: &str, argc: usize) -> Option<String> {
    let known = match receiver {
        STRING => match name {
            "toString" | "trim" | "strip" | "stripLeading" | "stripTrailing" | "substring"
            | "concat" | "replace" | "replaceAll" | "replaceFirst" | "toLowerCase"
            | "toUpperCase" | "intern" | "repeat" | "formatted" | "translateEscapes"
            | "stripIndent" | "indent" => Some(STRING),
            "length"
            | "indexOf"
            | "lastIndexOf"
            | "compareTo"
            | "compareToIgnoreCase"
            | "hashCode"
            | "codePointAt" => Some("int"),
            "isEmpty" | "isBlank" | "equals" | "equalsIgnoreCase" | "startsWith" | "endsWith"
            | "contains" | "matches" => Some("boolean"),
            "charAt" => Some("char"),
            "toCharArray" => Some("char[]"),
            "getBytes" => Some("byte[]"),
            "split" => Some("String[]"),
            _ => None,
        },
        "StringBuilder" | "StringBuffer" => match name {
            "append" | "insert" | "reverse" | "replace" | "delete" | "deleteCharAt"
            | "appendCodePoint" => Some(receiver),
            "toString" | "substring" => Some(STRING),
            "length" | "indexOf" | "lastIndexOf" | "capacity" | "hashCode" => Some("int"),
            "charAt" => Some("char"),
            _ => None,
        },
        "Class" => match name {
            "getName" | "getSimpleName" | "getCanonicalName" | "getTypeName" | "toString" => {
                Some(STRING)
            }
            _ => None,
        },
        _ => None,
    };
    if let Some(known) = known {
        return Some(known.to_string());
    }
    if let Some(class) = file_class(site, receiver)
        && let Some(ty) = method_type(&class, name)
    {
        return ty;
    }
    match name {
        "getClass" if argc == 0 => Some("Class".to_string()),
        _ => None,
    }
}

/// The class named `name` that the file declares.
fn file_class(site: &SyntaxNode, name: &str) -> Option<SyntaxNode> {
    site.ancestors()
        .last()?
        .descendants()
        .find(|node| node.kind().is_type_decl() && ast::name_text(node) == name)
}

/// The return type of the methods named `name` that `class` declares:
/// `None` if it declares none, `Some(None)` if they do not agree on one.
fn method_type(class: &SyntaxNode, name: &str) -> Option<Option<String>> {
    let mut types = ast::members(class)
        .into_iter()
        .filter(|member| member.kind() == METHOD_DECL && ast::name_text(member) == name)
        .map(|method| ast::declared_type(&method).map(|ty| normalised(scope::type_text(&ty))));
    let first = types.next()?;
    Some(first.filter(|first| types.all(|ty| ty.as_ref() == Some(first))))
}

/// Whether a type is a class that is not known without the rest of the
/// program. Its type arguments do not matter: a `List<Other>` is a list.
fn is_unknown_class(ty: &SyntaxNode) -> bool {
    let named = match ty.kind() {
        NAMED_TYPE => ty.clone(),
        ARRAY_TYPE => match ty.children().find(|child| ast::is_type(child.kind())) {
            Some(element) => return is_unknown_class(&element),
            None => return false,
        },
        _ => return false,
    };
    let name: String = ast::tokens(&named)
        .filter(|token| matches!(token.kind(), IDENT | DOT))
        .map(|token| token.text().to_string())
        .collect();
    !name.is_empty() && name != "var" && !is_known_class(&named, &normalised(name))
}

/// Whether an expression has, as its declared type, a class that is not
/// known without the rest of the program: a variable of a class from
/// elsewhere, a `new` of one. Which overload of a method takes such an
/// argument cannot be told. (What a method of such a class returns is not
/// known at all, and is taken to fit.)
fn is_of_unknown_class(expr: &SyntaxNode) -> bool {
    of_unknown_class(expr, 0)
}

fn of_unknown_class(expr: &SyntaxNode, depth: usize) -> bool {
    if depth > 12 {
        return false;
    }
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        NAME_EXPR | FIELD_ACCESS => variable(&expr).is_some_and(|declared| match &declared.ty {
            Some(ty) if scope::type_text(ty) == "var" => {
                initializer(&declared.node).is_some_and(|value| of_unknown_class(&value, depth + 1))
            }
            Some(ty) => is_unknown_class(ty),
            None => false,
        }),
        METHOD_CALL => {
            let Some(call) = call(&expr) else {
                return false;
            };
            let own = match &call.receiver {
                None => true,
                Some(receiver) => {
                    receiver.kind() == THIS_EXPR && receiver.children().next().is_none()
                }
            };
            own && expr
                .ancestors()
                .filter(|owner| child_node(owner, CLASS_BODY).is_some())
                .find_map(|owner| {
                    ast::members(&owner).into_iter().find(|member| {
                        member.kind() == METHOD_DECL && ast::name_text(member) == call.name
                    })
                })
                .and_then(|method| ast::declared_type(&method))
                .is_some_and(|ty| is_unknown_class(&ty))
        }
        CAST_EXPR | NEW_EXPR => ast::declared_type(&expr).is_some_and(|ty| is_unknown_class(&ty)),
        ARRAY_ACCESS => expr
            .children()
            .next()
            .is_some_and(|array| of_unknown_class(&array, depth + 1)),
        _ => false,
    }
}

/// Whether an expression names a class rather than a variable: `Integer`,
/// `java.util.Arrays`.
fn is_class_name(expr: &SyntaxNode) -> bool {
    match expr.kind() {
        NAME_EXPR => {
            variable(expr).is_none()
                && ast::name(expr)
                    .is_some_and(|name| name.text().starts_with(|c: char| c.is_ascii_uppercase()))
        }
        FIELD_ACCESS => {
            variable(expr).is_none()
                && ast::receiver(expr).is_some_and(|receiver| {
                    matches!(receiver.kind(), NAME_EXPR | FIELD_ACCESS)
                        && variable(&receiver).is_none()
                        && !is_class_name(&receiver)
                })
                && ast::tokens(expr)
                    .filter(|token| token.kind() == IDENT)
                    .last()
                    .is_some_and(|name| name.text().starts_with(|c: char| c.is_ascii_uppercase()))
        }
        _ => false,
    }
}

/// Whether a type is one whose methods are known without the rest of the
/// program: an array, a class of `java.lang` or one imported from the JDK,
/// or a class the file declares.
fn is_known_class(site: &SyntaxNode, ty: &str) -> bool {
    const JAVA_LANG: [&str; 40] = [
        "Appendable",
        "ArithmeticException",
        "AutoCloseable",
        "Boolean",
        "Byte",
        "CharSequence",
        "Character",
        "Class",
        "ClassLoader",
        "Cloneable",
        "Comparable",
        "Double",
        "Enum",
        "Error",
        "Exception",
        "Float",
        "IllegalArgumentException",
        "IllegalStateException",
        "IndexOutOfBoundsException",
        "Integer",
        "InterruptedException",
        "Iterable",
        "Long",
        "Math",
        "NullPointerException",
        "Number",
        "Object",
        "Record",
        "Runnable",
        "RuntimeException",
        "Short",
        "StackTraceElement",
        "String",
        "StringBuffer",
        "StringBuilder",
        "System",
        "Thread",
        "Throwable",
        "UnsupportedOperationException",
        "Void",
    ];
    if matches!(
        ty,
        "boolean" | "byte" | "char" | "short" | "int" | "long" | "float" | "double" | "void"
    ) {
        return true;
    }
    if ty.ends_with("[]") {
        return true;
    }
    if ty.contains('.') {
        return ty.starts_with("java.") || ty.starts_with("javax.");
    }
    if JAVA_LANG.contains(&ty) {
        return true;
    }
    let Some(root) = site.ancestors().last() else {
        return false;
    };
    let names = ast::names(&root);
    names.imports.iter().any(|import| {
        !import.is_static
            && import.simple_name() == Some(ty)
            && (import.name.starts_with("java.") || import.name.starts_with("javax."))
    }) || !names.types(ty).is_empty()
        || root
            .descendants()
            .any(|node| node.kind() == TYPE_PARAM && ast::name_text(&node) == ty)
}

// --- Shapes -------------------------------------------------------------------

/// A method call taken apart: its receiver, its name, its arguments.
struct Call {
    receiver: Option<SyntaxNode>,
    name: String,
    args: Vec<SyntaxNode>,
}

fn call(expr: &SyntaxNode) -> Option<Call> {
    let (name, args) = ast::call(expr)?;
    Some(Call {
        receiver: ast::receiver(expr),
        name: name.text().to_string(),
        args: ast::arguments(&args),
    })
}

/// The arguments of a `new` expression.
fn new_arguments(new: &SyntaxNode) -> Vec<SyntaxNode> {
    child_node(new, ARG_LIST)
        .map(|list| ast::arguments(&list))
        .unwrap_or_default()
}

/// The class a `new` expression makes, as written, if it makes a class and
/// not an anonymous subclass of it.
fn new_class(new: &SyntaxNode) -> Option<String> {
    if new.kind() != NEW_EXPR || child_node(new, CLASS_BODY).is_some() {
        return None;
    }
    ast::declared_type(new).map(|ty| scope::type_text(&ty))
}

/// How many `char`s the string a literal stands for has; `None` for an
/// expression that is not a string literal.
fn string_literal_length(expr: &SyntaxNode) -> Option<usize> {
    let token = ast::literal(&ast::unparenthesized(expr))?;
    if token.kind() != STRING_LITERAL {
        return None;
    }
    let text = token.text();
    let content = text.get(1..text.len().checked_sub(1)?)?;
    let mut length = 0;
    let mut chars = content.chars().peekable();
    while let Some(c) = chars.next() {
        length += c.len_utf16();
        if c != BACKSLASH {
            continue;
        }
        match chars.next() {
            Some('u') => {
                while chars.peek() == Some(&'u') {
                    chars.next();
                }
                for _ in 0..4 {
                    chars.next_if(char::is_ascii_hexdigit);
                }
            }
            Some(first @ '0'..='7') => {
                // Up to three octal digits, if the first is at most `3`.
                for _ in 0..(if first <= '3' { 2 } else { 1 }) {
                    chars.next_if(|c| ('0'..='7').contains(c));
                }
            }
            _ => {}
        }
    }
    Some(length)
}

const BACKSLASH: char = 92 as char;

/// The operands of a chain of `+`, from the left.
fn concatenated(expr: &SyntaxNode) -> Vec<SyntaxNode> {
    let mut operands = Vec::new();
    let mut current = expr.clone();
    while current.kind() == BINARY_EXPR && ast::operator(&current) == "+" {
        let mut children = current.children();
        let (Some(left), Some(right)) = (children.next(), children.next()) else {
            break;
        };
        operands.push(right);
        current = left;
    }
    operands.push(current);
    operands.reverse();
    operands
}

// --- A single character appended as a string ---------------------------------

/// `sb.append("a")` goes through the general code for strings; `sb.append('a')`
/// stores one `char`.
pub(crate) struct AppendCharacterWithChar;

static APPEND_CHAR_META: RuleMeta = RuleMeta::new(
    "append-character-with-char",
    "a single character should be appended to a string builder as a `char`",
)
.pmd("performance", "AppendCharacterWithChar")
.opt_in();

impl Rule for AppendCharacterWithChar {
    fn meta(&self) -> &'static RuleMeta {
        &APPEND_CHAR_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(call) = call(node) else {
            return;
        };
        let [argument] = call.args.as_slice() else {
            return;
        };
        if call.name != "append" || string_literal_length(argument) != Some(1) {
            return;
        }
        if call
            .receiver
            .and_then(|receiver| expr_type(&receiver))
            .is_some_and(|ty| is_builder(&ty))
        {
            out.push(Diagnostic::new(
                &APPEND_CHAR_META,
                argument.text_range(),
                "append the character as a `char`, in single quotes",
            ));
        }
    }
}

// --- Appends that could be one chain ------------------------------------------

/// `append` returns the builder so that calls can be chained. Two
/// statements that each append to the same builder load it twice, where
/// one chain would not.
pub(crate) struct ConsecutiveAppendsShouldReuse;

static REUSE_META: RuleMeta = RuleMeta::new(
    "consecutive-appends-should-reuse",
    "consecutive `append` calls on a string builder should be chained",
)
.pmd("performance", "ConsecutiveAppendsShouldReuse")
.opt_in();

/// The variable a chain of nothing but `append` calls starts from.
fn append_chain_variable(expr: &SyntaxNode) -> Option<scope::Declared> {
    let mut current = ast::unparenthesized(expr);
    let mut appended = false;
    while let Some(call) = call(&current) {
        if call.name != "append" || call.args.iter().any(is_of_unknown_class) {
            return None;
        }
        appended = true;
        current = ast::unparenthesized(&call.receiver?);
    }
    appended.then(|| variable(&current)).flatten()
}

/// Whether an expression is a call of `append`, on whatever.
fn is_append_call(expr: &SyntaxNode) -> bool {
    call(&ast::unparenthesized(expr))
        .is_some_and(|call| call.name == "append" && !call.args.iter().any(is_of_unknown_class))
}

/// The builder a statement appends to last: an `append` chain on it, or a
/// declaration or assignment of it whose value is the result of `append`.
fn appended_by(statement: &SyntaxNode) -> Option<scope::Declared> {
    match statement.kind() {
        EXPR_STMT => {
            let expr = statement.children().next()?;
            if expr.kind() == ASSIGN_EXPR && ast::operator(&expr) == "=" {
                let mut sides = expr.children();
                let (target, value) = (sides.next()?, sides.next()?);
                return is_append_call(&value).then(|| variable(&target)).flatten();
            }
            append_chain_variable(&expr)
        }
        LOCAL_VAR_DECL => {
            let mut declarators = statement
                .children()
                .filter(|child| child.kind() == VARIABLE_DECLARATOR);
            let declarator = declarators.next()?;
            if declarators.next().is_some() || !is_append_call(&initializer(&declarator)?) {
                return None;
            }
            Some(scope::Declared {
                ty: ast::declared_type(statement),
                node: declarator,
                is_field: false,
            })
        }
        _ => None,
    }
}

impl Rule for ConsecutiveAppendsShouldReuse {
    fn meta(&self) -> &'static RuleMeta {
        &REUSE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[EXPR_STMT, LOCAL_VAR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // Statements of one block; the branches of an `if` without braces
        // are siblings too, but do not follow one another.
        if !node
            .parent()
            .is_some_and(|parent| matches!(parent.kind(), BLOCK | SWITCH_GROUP | SWITCH_RULE))
        {
            return;
        }
        let Some(next) = node.next_sibling().filter(|next| next.kind() == EXPR_STMT) else {
            return;
        };
        let Some(first) = appended_by(node) else {
            return;
        };
        let again = next
            .children()
            .next()
            .and_then(|expr| append_chain_variable(&expr));
        if again.is_some_and(|again| again.node == first.node)
            && variable_type(&first, 0).is_some_and(|ty| is_builder(&ty))
        {
            out.push(Diagnostic::new(
                &REUSE_META,
                node.text_range(),
                "chain the next `append` onto this one instead of naming the builder again",
            ));
        }
    }
}

// --- new String(...) ----------------------------------------------------------

/// Strings cannot change, so a copy of one is never needed: `new String("a")`
/// is `"a"` and an allocation.
pub(crate) struct StringInstantiation;

static INSTANTIATION_META: RuleMeta = RuleMeta::new(
    "string-instantiation",
    "`new String(...)` should not copy a string",
)
.pmd("performance", "StringInstantiation")
.opt_in();

impl Rule for StringInstantiation {
    fn meta(&self) -> &'static RuleMeta {
        &INSTANTIATION_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NEW_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if new_class(node).map(normalised).as_deref() != Some(STRING) {
            return;
        }
        // Made from an array of bytes or chars, a string is not a copy;
        // nor is it known to be one where the argument's type is not.
        let copies = match new_arguments(node).as_slice() {
            [] => true,
            [argument] => expr_type(argument).is_some_and(|ty| !ty.ends_with("[]")),
            _ => false,
        };
        if copies {
            out.push(Diagnostic::new(
                &INSTANTIATION_META,
                node.text_range(),
                "use the string itself instead of a `new String` of it",
            ));
        }
    }
}

// --- += on strings -------------------------------------------------------------

/// Each `s += x` makes a new string and copies the old one into it. A
/// variable that is added to more than once, or in a loop, should be a
/// `StringBuilder`.
pub(crate) struct UseStringBufferForStringAppends;

static APPENDS_META: RuleMeta = RuleMeta::new(
    "use-string-buffer-for-string-appends",
    "a string built up with `+=` should be a `StringBuilder`",
)
.pmd("performance", "UseStringBufferForStringAppends")
.opt_in();

/// Whether `usage`, a use of the variable `declarator` declares, is the
/// target of an assignment that adds to the variable: `s += x`, or
/// `s = s + x`. Returns the assignment.
fn appending_assignment(usage: &SyntaxNode, declarator: &SyntaxNode) -> Option<SyntaxNode> {
    let assignment = usage
        .parent()
        .filter(|parent| parent.kind() == ASSIGN_EXPR)?;
    let mut sides = assignment.children();
    let (target, value) = (sides.next()?, sides.next()?);
    if target != *usage {
        return None;
    }
    let adds = match ast::operator(&assignment).as_str() {
        "+=" => true,
        "=" => {
            let value = ast::unparenthesized(&value);
            value.kind() == BINARY_EXPR
                && concatenated(&value)
                    .iter()
                    .any(|operand| variable(operand).is_some_and(|found| found.node == *declarator))
        }
        _ => false,
    };
    adds.then_some(assignment)
}

/// Whether a node is in a loop of the method or lambda it is in.
fn in_loop(node: &SyntaxNode) -> bool {
    node.ancestors()
        .skip(1)
        .take_while(|ancestor| {
            !matches!(
                ancestor.kind(),
                METHOD_DECL | CONSTRUCTOR_DECL | INITIALIZER_BLOCK | LAMBDA_EXPR | CLASS_BODY
            )
        })
        .any(|ancestor| {
            matches!(
                ancestor.kind(),
                FOR_STMT | FOREACH_STMT | WHILE_STMT | DO_STMT
            )
        })
}

impl Rule for UseStringBufferForStringAppends {
    fn meta(&self) -> &'static RuleMeta {
        &APPENDS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[LOCAL_VAR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // Local variables only: a field or a parameter is what it is for
        // reasons outside the method.
        if node.kind() != LOCAL_VAR_DECL
            || !ast::declared_type(node)
                .is_some_and(|ty| normalised(scope::type_text(&ty)) == STRING)
        {
            return;
        }
        let Some(scope) = usages::scope_of(node) else {
            return;
        };
        for declarator in node
            .children()
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
        {
            // `String[] a` is declared with dimensions after the name.
            if ast::tokens(&declarator).any(|token| token.kind() == L_BRACK) {
                continue;
            }
            let appends: Vec<SyntaxNode> = usages::uses(&scope, &declarator)
                .iter()
                .filter_map(|usage| appending_assignment(usage, &declarator))
                .collect();
            if appends.len() < 2 && !appends.iter().any(in_loop) {
                continue;
            }
            for assignment in appends {
                out.push(Diagnostic::new(
                    &APPENDS_META,
                    assignment.text_range(),
                    format!(
                        "`{}` is added to repeatedly; build it with a `StringBuilder`",
                        ast::name_text(&declarator)
                    ),
                ));
            }
        }
    }
}

// --- Strings compared with == ---------------------------------------------------

/// `==` on strings asks whether they are the same object, which two equal
/// strings need not be.
pub(crate) struct UseEqualsToCompareStrings;

static EQUALS_META: RuleMeta = RuleMeta::new(
    "use-equals-to-compare-strings",
    "strings should be compared with `equals`, not `==` or `!=`",
)
.pmd("errorprone", "UseEqualsToCompareStrings")
.opt_in();

impl Rule for UseEqualsToCompareStrings {
    fn meta(&self) -> &'static RuleMeta {
        &EQUALS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[BINARY_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let operator = ast::operator(node);
        if !matches!(operator.as_str(), "==" | "!=") {
            return;
        }
        let mut operands = node.children();
        let (Some(left), Some(right)) = (operands.next(), operands.next()) else {
            return;
        };
        if is_string(&left) && is_string(&right) {
            out.push(Diagnostic::new(
                &EQUALS_META,
                node.text_range(),
                format!("`{operator}` compares which objects these strings are; use `equals`"),
            ));
        }
    }
}

// --- indexOf("x") ----------------------------------------------------------------

/// Searching for a one-character string is searching for a character,
/// which `indexOf(char)` does without the setup of a string search.
pub(crate) struct UseIndexOfChar;

static INDEX_OF_META: RuleMeta = RuleMeta::new(
    "use-index-of-char",
    "`indexOf` should be given a `char` when looking for one character",
)
.pmd("performance", "UseIndexOfChar")
.opt_in();

impl Rule for UseIndexOfChar {
    fn meta(&self) -> &'static RuleMeta {
        &INDEX_OF_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(call) = call(node) else {
            return;
        };
        if !matches!(call.name.as_str(), "indexOf" | "lastIndexOf")
            || call.args.first().and_then(string_literal_length) != Some(1)
        {
            return;
        }
        if call.receiver.is_some_and(|receiver| is_string(&receiver)) {
            out.push(Diagnostic::new(
                &INDEX_OF_META,
                node.text_range(),
                format!("pass the character to `{}` as a `char`", call.name),
            ));
        }
    }
}

// --- SimpleDateFormat without a locale -------------------------------------------

/// A `SimpleDateFormat` made without a locale writes month and day names
/// in the language of the machine it runs on.
pub(crate) struct SimpleDateFormatNeedsLocale;

static DATE_FORMAT_META: RuleMeta = RuleMeta::new(
    "simple-date-format-needs-locale",
    "a `SimpleDateFormat` should be made with a locale",
)
.pmd("errorprone", "SimpleDateFormatNeedsLocale")
.opt_in();

impl Rule for SimpleDateFormatNeedsLocale {
    fn meta(&self) -> &'static RuleMeta {
        &DATE_FORMAT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NEW_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(class) = new_class(node) else {
            return;
        };
        if new_arguments(node).len() == 1
            && classes::refers_to(ctx.root, &class, "java.text.SimpleDateFormat")
        {
            out.push(Diagnostic::new(
                &DATE_FORMAT_META,
                node.text_range(),
                "pass a `Locale` as well as the pattern",
            ));
        }
    }
}

// --- toString() for the length ----------------------------------------------------

/// A builder knows its length; `sb.toString().length()` copies everything
/// in it to find out.
pub(crate) struct UseStringBufferLength;

static LENGTH_META: RuleMeta = RuleMeta::new(
    "use-string-buffer-length",
    "the length of a string builder should be asked of the builder, not of its `toString()`",
)
.pmd("performance", "UseStringBufferLength")
.opt_in();

/// The type of `x` in `x.toString()`, if `expr` is that.
fn to_string_receiver_type(expr: &SyntaxNode) -> Option<String> {
    let call = call(&ast::unparenthesized(expr))?;
    if call.name != "toString" || !call.args.is_empty() {
        return None;
    }
    expr_type(&call.receiver?)
}

impl Rule for UseStringBufferLength {
    fn meta(&self) -> &'static RuleMeta {
        &LENGTH_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(call) = call(node) else {
            return;
        };
        let Some(converted) = call.receiver.as_ref().and_then(to_string_receiver_type) else {
            return;
        };
        let found = match (call.name.as_str(), call.args.as_slice()) {
            ("length", []) => {
                is_builder(&converted) || matches!(converted.as_str(), STRING | "CharSequence")
            }
            ("equals", [argument]) => {
                is_builder(&converted) && string_literal_length(argument) == Some(0)
            }
            _ => false,
        };
        if found {
            out.push(Diagnostic::new(
                &LENGTH_META,
                node.text_range(),
                "call `length()` on the character sequence itself, without `toString()`",
            ));
        }
    }
}

// --- Concatenation inside append ---------------------------------------------------

/// `sb.append("a" + b)` builds a second, hidden builder for the `+` and
/// then copies its result into `sb`. `sb.append("a").append(b)` does not.
pub(crate) struct InefficientStringBuffering;

static BUFFERING_META: RuleMeta = RuleMeta::new(
    "inefficient-string-buffering",
    "strings should not be concatenated in the argument of a string builder's `append` or constructor",
)
.pmd("performance", "InefficientStringBuffering")
.opt_in();

/// Whether an expression is a constant as the compiler sees it, as far as
/// the file shows: a literal, or a `final` variable initialized with one.
pub(super) fn is_constant(expr: &SyntaxNode, depth: usize) -> bool {
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        LITERAL => !ast::is_literal(&expr, NULL_KW),
        BINARY_EXPR => expr.children().all(|operand| is_constant(&operand, depth)),
        PREFIX_EXPR => {
            !matches!(ast::operator(&expr).as_str(), "++" | "--")
                && expr.children().all(|operand| is_constant(&operand, depth))
        }
        NAME_EXPR | FIELD_ACCESS if depth < 4 => variable(&expr).is_some_and(|declared| {
            let holder = match declared.node.kind() {
                VARIABLE_DECLARATOR => declared.node.parent(),
                _ => None,
            };
            holder.is_some_and(|decl| ast::has_modifier(&decl, FINAL_KW))
                && initializer(&declared.node).is_some_and(|value| is_constant(&value, depth + 1))
        }),
        _ => false,
    }
}

impl Rule for InefficientStringBuffering {
    fn meta(&self) -> &'static RuleMeta {
        &BUFFERING_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let arguments = match node.kind() {
            METHOD_CALL => {
                let Some(call) = call(node) else {
                    return;
                };
                if call.name != "append"
                    || !call
                        .receiver
                        .and_then(|receiver| expr_type(&receiver))
                        .is_some_and(|ty| is_builder(&ty))
                {
                    return;
                }
                call.args
            }
            NEW_EXPR => {
                if !new_class(node).is_some_and(|class| is_builder(&normalised(class))) {
                    return;
                }
                new_arguments(node)
            }
            _ => return,
        };
        let [argument] = arguments.as_slice() else {
            return;
        };
        let argument = ast::unparenthesized(argument);
        if argument.kind() == BINARY_EXPR && is_string(&argument) && !is_constant(&argument, 0) {
            out.push(Diagnostic::new(
                &BUFFERING_META,
                argument.text_range(),
                "append the parts one by one instead of concatenating them first",
            ));
        }
    }
}

// --- trim() to test for blank --------------------------------------------------------

/// `s.trim().length() == 0` makes a trimmed copy of the string only to
/// see whether anything is left of it. `isBlank()`, or a loop over the
/// characters, tells without the copy.
pub(crate) struct InefficientEmptyStringCheck;

static EMPTY_CHECK_META: RuleMeta = RuleMeta::new(
    "inefficient-empty-string-check",
    "a string should not be trimmed only to see whether it is blank",
)
.pmd("performance", "InefficientEmptyStringCheck")
.opt_in();

/// Whether an expression is `s.trim()` or `s.strip()` on a string.
fn is_trimmed_string(expr: &SyntaxNode) -> bool {
    call(&ast::unparenthesized(expr)).is_some_and(|call| {
        matches!(call.name.as_str(), "trim" | "strip")
            && call.args.is_empty()
            && call.receiver.is_some_and(|receiver| is_string(&receiver))
    })
}

/// Whether an expression is `s.trim().length()`.
fn is_trimmed_length(expr: &SyntaxNode) -> bool {
    call(&ast::unparenthesized(expr)).is_some_and(|call| {
        call.name == "length"
            && call.args.is_empty()
            && call
                .receiver
                .is_some_and(|receiver| is_trimmed_string(&receiver))
    })
}

/// The value of an expression that is a plain decimal `int` literal.
fn int_literal(expr: &SyntaxNode) -> Option<u32> {
    let token = ast::literal(&ast::unparenthesized(expr))?;
    (token.kind() == INT_LITERAL)
        .then(|| token.text().parse().ok())
        .flatten()
}

/// Whether `length <operator> number` asks if the length is zero, or if it
/// is not.
fn asks_whether_empty(operator: &str, number: u32) -> bool {
    match number {
        0 => matches!(operator, "==" | "!=" | ">" | "<=" | "<" | ">="),
        1 => matches!(operator, "<" | ">="),
        _ => false,
    }
}

/// A comparison's operator as it reads with its operands swapped.
pub(super) fn mirrored(operator: &str) -> &str {
    match operator {
        "<" => ">",
        ">" => "<",
        "<=" => ">=",
        ">=" => "<=",
        other => other,
    }
}

impl Rule for InefficientEmptyStringCheck {
    fn meta(&self) -> &'static RuleMeta {
        &EMPTY_CHECK_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let found = match node.kind() {
            METHOD_CALL => call(node).is_some_and(|call| {
                matches!(call.name.as_str(), "isEmpty" | "isBlank")
                    && call.args.is_empty()
                    && call
                        .receiver
                        .is_some_and(|receiver| is_trimmed_string(&receiver))
            }),
            BINARY_EXPR => {
                let operator = ast::operator(node);
                let mut operands = node.children();
                let (Some(left), Some(right)) = (operands.next(), operands.next()) else {
                    return;
                };
                if is_trimmed_length(&left) {
                    int_literal(&right).is_some_and(|number| asks_whether_empty(&operator, number))
                } else if is_trimmed_length(&right) {
                    int_literal(&left)
                        .is_some_and(|number| asks_whether_empty(mirrored(&operator), number))
                } else {
                    false
                }
            }
            _ => false,
        };
        if found {
            out.push(Diagnostic::new(
                &EMPTY_CHECK_META,
                node.text_range(),
                "this trims a copy of the string only to see whether it is blank",
            ));
        }
    }
}

// --- toString() on a string ------------------------------------------------------------

/// A string's `toString()` is the string.
pub(crate) struct StringToString;

static TO_STRING_META: RuleMeta = RuleMeta::new(
    "string-to-string",
    "`toString()` should not be called on a string",
)
.pmd("performance", "StringToString")
.opt_in();

impl Rule for StringToString {
    fn meta(&self) -> &'static RuleMeta {
        &TO_STRING_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(call) = call(node) else {
            return;
        };
        if call.name == "toString"
            && call.args.is_empty()
            && call.receiver.is_some_and(|receiver| is_string(&receiver))
        {
            out.push(Diagnostic::new(
                &TO_STRING_META,
                node.text_range(),
                "this is already a string; `toString()` returns it unchanged",
            ));
        }
    }
}

// --- String.valueOf in a concatenation ---------------------------------------------------

/// `"a" + String.valueOf(i)` is `"a" + i`: concatenation converts its
/// operands itself.
pub(crate) struct UselessStringValueOf;

static VALUE_OF_META: RuleMeta = RuleMeta::new(
    "useless-string-value-of",
    "`String.valueOf` is not needed on an operand of a string concatenation",
)
.pmd("performance", "UselessStringValueOf")
.opt_in();

impl Rule for UselessStringValueOf {
    fn meta(&self) -> &'static RuleMeta {
        &VALUE_OF_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(call) = call(node) else {
            return;
        };
        let [argument] = call.args.as_slice() else {
            return;
        };
        if call.name != "valueOf"
            || !call
                .receiver
                .is_some_and(|receiver| normalised(ast::compact(&receiver)) == STRING)
        {
            return;
        }
        // `String.valueOf(char[])` is the characters; the array itself
        // would concatenate as its address.
        if expr_type(argument).is_some_and(|ty| ty.ends_with("[]")) {
            return;
        }
        let Some(parent) = node
            .parent()
            .filter(|parent| parent.kind() == BINARY_EXPR && ast::operator(parent) == "+")
        else {
            return;
        };
        if parent
            .children()
            .any(|operand| operand != *node && is_string(&operand))
        {
            out.push(Diagnostic::new(
                &VALUE_OF_META,
                node.text_range(),
                "concatenation converts the operand already; drop `String.valueOf`",
            ));
        }
    }
}

// --- Literals appended one after another -------------------------------------------------

/// `sb.append("Hello").append(" ").append("World")` does at run time, three
/// times over, what the compiler does for `sb.append("Hello World")`.
pub(crate) struct ConsecutiveLiteralAppends;

static LITERAL_APPENDS_META: RuleMeta = RuleMeta::new(
    "consecutive-literal-appends",
    "literals appended to a string builder one after another should be one literal",
)
.pmd("performance", "ConsecutiveLiteralAppends")
.opt_in()
.options(&[OptionSpec {
    name: "threshold",
    default: OptionDefault::Int(1),
    help: "how many literals may be appended in a row",
}]);

/// What appending an argument does to a run of appended literals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Appended {
    /// One more literal.
    Literal,
    /// Something else, after which the run goes on: a concatenation that
    /// does not end in a literal.
    Other,
    /// Something that ends the run.
    End,
}

/// Whether an expression is a literal, possibly negated or cast.
fn is_literal_value(expr: &SyntaxNode) -> bool {
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        LITERAL => true,
        PREFIX_EXPR if matches!(ast::operator(&expr).as_str(), "-" | "+") => expr
            .children()
            .next()
            .is_some_and(|operand| is_literal_value(&operand)),
        CAST_EXPR => expr
            .children()
            .filter(|child| !ast::is_type(child.kind()))
            .last()
            .is_some_and(|operand| is_literal_value(&operand)),
        _ => false,
    }
}

fn appended(argument: &SyntaxNode) -> Appended {
    let argument = ast::unparenthesized(argument);
    if is_literal_value(&argument) {
        return Appended::Literal;
    }
    if argument.kind() != BINARY_EXPR || ast::operator(&argument) != "+" {
        return Appended::End;
    }
    let operands = concatenated(&argument);
    if operands.iter().all(is_literal_value) {
        Appended::Literal
    } else if !is_string(&argument) {
        Appended::End
    } else if operands
        .last()
        .is_some_and(|last| ast::is_literal(&ast::unparenthesized(last), STRING_LITERAL))
    {
        Appended::Literal
    } else {
        Appended::Other
    }
}

/// The part of the code a use of a variable is in, such that a run of
/// appends does not go on from one part into another: a branch of an `if`,
/// a loop, a `case`, a `catch` or `finally`, a lambda, a method.
fn branch(usage: &SyntaxNode, scope: &SyntaxNode) -> Option<SyntaxNode> {
    let mut child = usage.clone();
    for ancestor in usage.ancestors().skip(1) {
        match ancestor.kind() {
            IF_STMT | CONDITIONAL_EXPR => return Some(child),
            FOR_STMT | FOREACH_STMT | WHILE_STMT | DO_STMT | SWITCH_GROUP | SWITCH_RULE
            | CATCH_CLAUSE | FINALLY_CLAUSE | LAMBDA_EXPR | METHOD_DECL | CONSTRUCTOR_DECL
            | INITIALIZER_BLOCK => return Some(ancestor),
            _ => {}
        }
        if ancestor == *scope {
            break;
        }
        child = ancestor;
    }
    None
}

/// A run of literals appended to one builder.
struct Run<'a> {
    threshold: i64,
    count: i64,
    first: Option<SyntaxNode>,
    out: &'a mut Vec<Diagnostic>,
}

impl Run<'_> {
    fn literal(&mut self, argument: &SyntaxNode) {
        if self.count == 0 {
            self.first = Some(argument.clone());
        }
        self.count += 1;
    }

    fn end(&mut self) {
        if self.count > self.threshold
            && let Some(first) = self.first.take()
        {
            self.out.push(Diagnostic::new(
                &LITERAL_APPENDS_META,
                first.text_range(),
                format!(
                    "{} literals are appended in a row; append them as one",
                    self.count
                ),
            ));
        }
        self.count = 0;
        self.first = None;
    }

    /// Follows the calls chained onto `start`, a builder.
    fn chain(&mut self, start: &SyntaxNode) {
        let mut current = start.clone();
        loop {
            let Some(parent) = current.parent() else {
                break;
            };
            if parent.kind() == PAREN_EXPR {
                current = parent;
                continue;
            }
            let Some(call) = call(&parent).filter(|call| call.receiver.as_ref() == Some(&current))
            else {
                break;
            };
            match (call.name.as_str(), call.args.first()) {
                ("append", Some(argument)) => match appended(argument) {
                    Appended::Literal => self.literal(argument),
                    Appended::Other => {}
                    Appended::End => self.end(),
                },
                _ => self.end(),
            }
            if !matches!(
                call.name.as_str(),
                "append" | "insert" | "reverse" | "replace" | "delete" | "deleteCharAt"
            ) {
                break;
            }
            current = parent;
        }
    }
}

/// The builder variables a node declares: fields, local variables and
/// parameters declared as `StringBuilder` or `StringBuffer`.
fn declared_builders(node: &SyntaxNode) -> Vec<scope::Declared> {
    let is_field = node.kind() == FIELD_DECL;
    let declares = |declaration: SyntaxNode| scope::Declared {
        ty: ast::declared_type(node),
        node: declaration,
        is_field,
    };
    let declared: Vec<scope::Declared> = match node.kind() {
        FIELD_DECL | LOCAL_VAR_DECL => node
            .children()
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
            .map(declares)
            .collect(),
        PARAM => vec![declares(node.clone())],
        _ => return Vec::new(),
    };
    declared
        .into_iter()
        .filter(|declared| variable_type(declared, 0).is_some_and(|ty| is_builder(&ty)))
        .collect()
}

/// Where the uses of a variable are to be found.
fn uses_scope(declared: &scope::Declared) -> Option<SyntaxNode> {
    if declared.is_field {
        declared
            .node
            .ancestors()
            .find(|node| node.kind() == CLASS_BODY)
    } else {
        usages::scope_of(&declared.node)
    }
}

impl Rule for ConsecutiveLiteralAppends {
    fn meta(&self) -> &'static RuleMeta {
        &LITERAL_APPENDS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for builder in declared_builders(node) {
            let Some(scope) = uses_scope(&builder) else {
                continue;
            };
            let mut run = Run {
                threshold: ctx.options.int("threshold"),
                count: 0,
                first: None,
                out,
            };
            let mut within = branch(&builder.node, &scope);
            // What the builder is made with: `new StringBuilder("a")`
            // starts a run, and appends may be chained onto it.
            if builder.node.kind() == VARIABLE_DECLARATOR
                && let Some(made) = initializer(&builder.node)
                && let Some(new) = made
                    .descendants()
                    .chain(std::iter::once(made.clone()))
                    .find(|inner| {
                        new_class(inner).is_some_and(|class| is_builder(&normalised(class)))
                            && chain_root(&made) == *inner
                    })
            {
                if let [argument] = new_arguments(&new).as_slice()
                    && ast::is_literal(&ast::unparenthesized(argument), STRING_LITERAL)
                {
                    run.literal(argument);
                }
                run.chain(&new);
            }
            for usage in usages::uses(&scope, &builder.node) {
                let here = branch(&usage, &scope);
                if here != within {
                    run.end();
                    within = here;
                }
                let is_receiver = usage
                    .parent()
                    .and_then(|parent| call(&parent))
                    .is_some_and(|call| call.receiver.as_ref() == Some(&usage));
                if is_receiver {
                    run.chain(&usage);
                } else {
                    run.end();
                }
            }
            run.end();
        }
    }
}

/// What a chain of calls starts from: the receiver of its first call.
fn chain_root(expr: &SyntaxNode) -> SyntaxNode {
    let mut current = ast::unparenthesized(expr);
    while let Some(receiver) = call(&current).and_then(|call| call.receiver) {
        current = ast::unparenthesized(&receiver);
    }
    current
}

// --- Builders made too small ------------------------------------------------------------

/// A builder that outgrows its buffer copies everything into a bigger
/// one. Where the literals appended to a builder alone come to more than
/// the size it was made with (sixteen, if none was given), it should be
/// made bigger.
pub(crate) struct InsufficientStringBufferDeclaration;

static INSUFFICIENT_META: RuleMeta = RuleMeta::new(
    "insufficient-string-buffer-declaration",
    "a string builder should be made big enough for what is known to be appended to it",
)
.pmd("performance", "InsufficientStringBufferDeclaration")
.opt_in();

/// The value of an `int` expression the compiler can work out: literals,
/// `final` variables initialized with such, and arithmetic on them.
fn constant_int(expr: &SyntaxNode, depth: usize) -> Option<i64> {
    let expr = ast::unparenthesized(expr);
    match expr.kind() {
        LITERAL => {
            let token = ast::literal(&expr)?;
            (token.kind() == INT_LITERAL)
                .then(|| token.text().replace('_', "").parse().ok())
                .flatten()
        }
        BINARY_EXPR => {
            let mut operands = expr.children();
            let left = constant_int(&operands.next()?, depth)?;
            let right = constant_int(&operands.next()?, depth)?;
            match ast::operator(&expr).as_str() {
                "+" => left.checked_add(right),
                "-" => left.checked_sub(right),
                "*" => left.checked_mul(right),
                _ => None,
            }
        }
        NAME_EXPR | FIELD_ACCESS if depth < 4 => {
            constant_value(&expr).and_then(|value| constant_int(&value, depth + 1))
        }
        _ => None,
    }
}

/// What a name stands for, if it names a `final` variable with an
/// initializer.
fn constant_value(name: &SyntaxNode) -> Option<SyntaxNode> {
    let declared = variable(name)?;
    let holder = declared
        .node
        .parent()
        .filter(|_| declared.node.kind() == VARIABLE_DECLARATOR)?;
    ast::has_modifier(&holder, FINAL_KW)
        .then(|| initializer(&declared.node))
        .flatten()
}

/// How many characters appending an expression is known to add: the
/// length of a literal as it prints, of the literals in a concatenation,
/// of the longer branch of a conditional; nothing for what is not known.
fn appended_length(expr: &SyntaxNode, depth: usize) -> i64 {
    let expr = ast::unparenthesized(expr);
    let length = |count: usize| i64::try_from(count).unwrap_or(0);
    match expr.kind() {
        LITERAL => {
            if let Some(count) = string_literal_length(&expr) {
                return length(count);
            }
            let Some(token) = ast::literal(&expr) else {
                return 0;
            };
            match token.kind() {
                CHAR_LITERAL => 1,
                INT_LITERAL | FLOAT_LITERAL => length(
                    token
                        .text()
                        .trim_end_matches(['l', 'L', 'f', 'F', 'd', 'D'])
                        .len(),
                ),
                TEXT_BLOCK => 0,
                _ => length(token.text().len()),
            }
        }
        CAST_EXPR => expr
            .children()
            .filter(|child| !ast::is_type(child.kind()))
            .last()
            .map_or(0, |operand| appended_length(&operand, depth)),
        BINARY_EXPR if ast::operator(&expr) == "+" => concatenated(&expr)
            .iter()
            .map(|operand| appended_length(operand, depth))
            .sum(),
        CONDITIONAL_EXPR => expr
            .children()
            .skip(1)
            .map(|branch| appended_length(&branch, depth))
            .max()
            .unwrap_or(0),
        NAME_EXPR | FIELD_ACCESS if depth < 4 => {
            constant_value(&expr).map_or(0, |value| appended_length(&value, depth + 1))
        }
        _ => 0,
    }
}

/// A builder as it was made, and what has been appended to it since.
struct Sized {
    made: SyntaxNode,
    capacity: i64,
    /// Appended wherever control goes.
    always: i64,
    /// Appended in the branches of an `if` or `switch`: for each such
    /// statement, each branch with what is appended in it. Only one branch
    /// runs, so the statement counts for its longest.
    branches: Vec<(SyntaxNode, Vec<(SyntaxNode, i64)>)>,
}

impl Sized {
    /// A builder made by `new`, if how big it is made can be told.
    fn made_by(new: &SyntaxNode) -> Option<Sized> {
        if !new_class(new).is_some_and(|class| is_builder(&normalised(class))) {
            return None;
        }
        let (capacity, always) = match new_arguments(new).as_slice() {
            [] => (16, 0),
            [argument] => match string_literal_length(argument) {
                Some(count) => {
                    let count = i64::try_from(count).unwrap_or(0);
                    (16 + count, count)
                }
                None => (constant_int(argument, 0)?, 0),
            },
            _ => return None,
        };
        Some(Sized {
            made: new.clone(),
            capacity,
            always,
            branches: Vec::new(),
        })
    }

    fn total(&self) -> i64 {
        self.always
            + self
                .branches
                .iter()
                .map(|(_, branches)| branches.iter().map(|(_, sum)| *sum).max().unwrap_or(0))
                .sum::<i64>()
    }

    fn add(&mut self, length: i64, place: Option<(SyntaxNode, SyntaxNode)>) {
        let Some((statement, branch)) = place else {
            self.always += length;
            return;
        };
        let index = match self.branches.iter().position(|(s, _)| *s == statement) {
            Some(index) => index,
            None => {
                self.branches.push((statement, Vec::new()));
                self.branches.len() - 1
            }
        };
        let branches = &mut self.branches[index].1;
        match branches.iter_mut().find(|(b, _)| *b == branch) {
            Some((_, sum)) => *sum += length,
            None => branches.push((branch, length)),
        }
    }

    /// Follows the calls chained onto `start`, the builder.
    fn chain(&mut self, start: &SyntaxNode, scope: &SyntaxNode) {
        let place = branching(start, scope);
        let mut current = start.clone();
        loop {
            let Some(parent) = current.parent() else {
                break;
            };
            if parent.kind() == PAREN_EXPR {
                current = parent;
                continue;
            }
            let Some(call) = call(&parent).filter(|call| call.receiver.as_ref() == Some(&current))
            else {
                break;
            };
            match (call.name.as_str(), call.args.as_slice()) {
                ("append", arguments) => {
                    let length = arguments
                        .iter()
                        .map(|argument| appended_length(argument, 0))
                        .sum();
                    self.add(length, place.clone());
                }
                ("setLength", [length]) => {
                    if let Some(length) = constant_int(length, 0) {
                        self.always = length;
                        self.branches.clear();
                    }
                }
                ("ensureCapacity", [capacity]) => {
                    if let Some(capacity) = constant_int(capacity, 0) {
                        self.capacity = self.capacity.max(capacity);
                    }
                }
                _ => {}
            }
            if !matches!(
                call.name.as_str(),
                "append" | "insert" | "reverse" | "replace" | "delete" | "deleteCharAt"
            ) {
                break;
            }
            current = parent;
        }
    }

    fn check(&self, out: &mut Vec<Diagnostic>) {
        let total = self.total();
        if total > self.capacity {
            out.push(Diagnostic::new(
                &INSUFFICIENT_META,
                self.made.text_range(),
                format!(
                    "this builder is made with room for {} characters, but at least {total} are appended",
                    self.capacity
                ),
            ));
        }
    }
}

/// The outermost `if` or `switch` a use is in, below `scope`, and the
/// branch of the innermost one that it is in.
fn branching(usage: &SyntaxNode, scope: &SyntaxNode) -> Option<(SyntaxNode, SyntaxNode)> {
    let mut found: Option<(SyntaxNode, SyntaxNode)> = None;
    let mut child = usage.clone();
    for ancestor in usage.ancestors().skip(1) {
        if ancestor == *scope {
            break;
        }
        let branch = match ancestor.kind() {
            IF_STMT => Some(child.clone()),
            SWITCH_STMT | SWITCH_EXPR => usage.ancestors().find(|node| {
                matches!(node.kind(), SWITCH_GROUP | SWITCH_RULE)
                    && node.parent().and_then(|block| block.parent()).as_ref() == Some(&ancestor)
            }),
            _ => None,
        };
        if let Some(branch) = branch {
            found = Some(match found {
                Some((_, innermost)) => (ancestor.clone(), innermost),
                None => (ancestor.clone(), branch),
            });
        }
        child = ancestor;
    }
    found
}

impl Rule for InsufficientStringBufferDeclaration {
    fn meta(&self) -> &'static RuleMeta {
        &INSUFFICIENT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if node.kind() == PARAM {
            return;
        }
        for builder in declared_builders(node) {
            let Some(scope) = uses_scope(&builder) else {
                continue;
            };
            let made = |value: &SyntaxNode| {
                let new = chain_root(value);
                let mut sized = Sized::made_by(&new)?;
                sized.chain(&new, &scope);
                Some(sized)
            };
            let mut sized = initializer(&builder.node).and_then(|value| made(&value));
            for usage in usages::uses(&scope, &builder.node) {
                let assigned = usage
                    .parent()
                    .filter(|parent| {
                        parent.kind() == ASSIGN_EXPR
                            && ast::operator(parent) == "="
                            && parent.children().next().as_ref() == Some(&usage)
                    })
                    .and_then(|assignment| assignment.children().nth(1));
                if let Some(value) = assigned {
                    if let Some(sized) = &sized {
                        sized.check(out);
                    }
                    sized = made(&value);
                } else if let Some(sized) = &mut sized {
                    sized.chain(&usage, &scope);
                }
            }
            if let Some(sized) = &sized {
                sized.check(out);
            }
        }
    }
}

/// `new StringBuilder('a')` is empty: the character is taken for a number,
/// the 97 characters to make room for.
pub(crate) struct StringBufferInstantiationWithChar;

static WITH_CHAR_META: RuleMeta = RuleMeta::new(
    "string-buffer-instantiation-with-char",
    "a `StringBuilder` made with a `char` does not start with it",
)
.pmd("errorprone", "StringBufferInstantiationWithChar")
.opt_in();

impl Rule for StringBufferInstantiationWithChar {
    fn meta(&self) -> &'static RuleMeta {
        &WITH_CHAR_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NEW_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let [argument] = &new_arguments(node)[..] else {
            return;
        };
        let types = ctx.types();
        let is_builder = ast::declared_type(node)
            .map(|ty| types.written(&ty))
            .is_some_and(|ty| {
                ty.is_class("java.lang.StringBuilder") || ty.is_class("java.lang.StringBuffer")
            });
        if is_builder && types.of(argument) == Type::Primitive("char") {
            out.push(Diagnostic::new(
                &WITH_CHAR_META,
                node.text_range(),
                "the `char` is taken for a capacity; pass a string to start with",
            ));
        }
    }
}

/// `equalsIgnoreCase` compares without making a copy in lower case first,
/// and does not depend on the language of the machine.
pub(crate) struct UnnecessaryCaseChange;

static CASE_CHANGE_META: RuleMeta = RuleMeta::new(
    "unnecessary-case-change",
    "compare with `equalsIgnoreCase`, not by changing the case first",
)
.pmd("errorprone", "UnnecessaryCaseChange")
.opt_in();

impl Rule for UnnecessaryCaseChange {
    fn meta(&self) -> &'static RuleMeta {
        &CASE_CHANGE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(comparison) = call(node) else {
            return;
        };
        let ([argument], "equals" | "equalsIgnoreCase") =
            (&comparison.args[..], comparison.name.as_str())
        else {
            return;
        };
        let changes_case = |expr: &SyntaxNode| {
            call(&ast::unparenthesized(expr)).is_some_and(|call| {
                matches!(call.name.as_str(), "toLowerCase" | "toUpperCase") && call.args.is_empty()
            })
        };
        if changes_case(argument) || comparison.receiver.as_ref().is_some_and(changes_case) {
            out.push(Diagnostic::new(
                &CASE_CHANGE_META,
                node.text_range(),
                "`equalsIgnoreCase` compares without changing the case first",
            ));
        }
    }
}
